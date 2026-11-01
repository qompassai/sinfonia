//! Admission: the conductor's decision.
//!
//! [`admit`] is a pure function from a host state and a session
//! request to a verdict. It reads no clock, draws no randomness, and
//! performs no I/O, so every Sinfonia component reaches the same
//! verdict from the same inputs — and the verdict can be tested
//! exhaustively.
//!
//! The rules, in the order they are applied:
//!
//! 1. A power-gated host admits nothing. Waking a host is an
//!    operator act; in particular, a preview session may never by
//!    itself wake one.
//! 2. Heavy classes (batch and interactive) must clear the
//!    good-neighbour floor: the host keeps at least
//!    [`FREE_CPU_THREADS_MIN`] CPU threads and [`FREE_RAM_MIN_GIB`]
//!    GiB of RAM for its owner's interactive work, which always wins.
//! 3. While an interactive session is active, new batch work is
//!    denied — interactive priority.
//! 4. At most [`INTERACTIVE_SESSION_MAX`] interactive session runs
//!    on a host at once: one heavy performance at a time.
//! 5. The first device, in host order, whose capabilities serve the
//!    request is chosen. Host order is the host's preference order.
//! 6. A frame-returning class must negotiate a codec from the
//!    ladder; no common codec is a denial, never a silent fallback.

use crate::codec::{self, Codec};
use crate::device::{Device, HOST_DEVICE_MAX};
use crate::error::ContractError;
use crate::session::{SessionClass, SessionRequest};

/// CPU threads a host must keep free for its owner before heavy work
/// is admitted.
pub const FREE_CPU_THREADS_MIN: u32 = 4;
/// RAM a host must keep free for its owner, in GiB, before heavy
/// work is admitted.
pub const FREE_RAM_MIN_GIB: u32 = 16;
/// Interactive sessions one host may run at once.
pub const INTERACTIVE_SESSION_MAX: u32 = 1;

/// A snapshot of one host at decision time: its devices, its current
/// load, and whether it is power-gated. Built only through
/// [`HostState::new`], which enforces the device-count bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostState {
    active_interactive_sessions: u32,
    devices: Vec<Device>,
    free_cpu_threads: u32,
    free_ram_gib: u32,
    power_gated: bool,
}

impl HostState {
    /// Build a host state.
    ///
    /// # Errors
    ///
    /// Returns [`ContractError::DeviceCountOutOfRange`] when more
    /// than [`HOST_DEVICE_MAX`] devices are supplied. An empty device
    /// list is representable (a host mid-maintenance); admission
    /// denies every request to such a host as
    /// [`DenyReason::NoCapableDevice`].
    pub fn new(
        devices: Vec<Device>,
        active_interactive_sessions: u32,
        free_cpu_threads: u32,
        free_ram_gib: u32,
        power_gated: bool,
    ) -> Result<Self, ContractError> {
        if devices.len() > HOST_DEVICE_MAX {
            return Err(ContractError::DeviceCountOutOfRange {
                actual: devices.len(),
                max: HOST_DEVICE_MAX,
            });
        }
        Ok(HostState {
            active_interactive_sessions,
            devices,
            free_cpu_threads,
            free_ram_gib,
            power_gated,
        })
    }

    /// Interactive sessions currently running on the host.
    #[must_use]
    pub fn active_interactive_sessions(&self) -> u32 {
        self.active_interactive_sessions
    }

    /// The host's devices, in the host's preference order.
    #[must_use]
    pub fn devices(&self) -> &[Device] {
        &self.devices
    }

    /// CPU threads currently free on the host.
    #[must_use]
    pub fn free_cpu_threads(&self) -> u32 {
        self.free_cpu_threads
    }

    /// RAM currently free on the host, in GiB.
    #[must_use]
    pub fn free_ram_gib(&self) -> u32 {
        self.free_ram_gib
    }

    /// Whether the host is power-gated (asleep until an operator
    /// wakes it).
    #[must_use]
    pub fn power_gated(&self) -> bool {
        self.power_gated
    }
}

/// Why admission was denied. Each variant names exactly one rule
/// from the module documentation, so a denial is always explainable
/// to the client that received it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DenyReason {
    /// The host cannot keep the good-neighbour floor free.
    InsufficientHeadroom,
    /// An interactive session is active; batch work waits.
    InteractivePriority,
    /// No device on the host can serve the request.
    NoCapableDevice,
    /// Host and client share no frame-return codec.
    NoCommonCodec,
    /// The host is power-gated; waking it is an operator act.
    PowerGated,
    /// The host is already running its interactive session.
    SessionLimitReached,
}

/// The admission verdict.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admission {
    /// The session may start on the named device. The codec is the
    /// negotiated frame-return codec, or `None` for a batch session
    /// whose sides share no codec (batch work returns its results
    /// out of band; it is never blocked on the video ladder).
    Admitted {
        /// Index into [`HostState::devices`].
        device_index: usize,
        /// The negotiated codec, when one was negotiated.
        codec: Option<Codec>,
    },
    /// The session may not start; the reason names the rule.
    Denied {
        /// The rule that denied the request.
        reason: DenyReason,
    },
}

/// Decide whether `host` admits `request`, negotiating the
/// frame-return codec between `host_codecs` and `client_codecs`.
///
/// Pure and deterministic: same inputs, same verdict, on every
/// component, forever.
#[must_use]
pub fn admit(
    host: &HostState,
    host_codecs: &[Codec],
    client_codecs: &[Codec],
    request: &SessionRequest,
) -> Admission {
    if host.power_gated {
        return Admission::Denied {
            reason: DenyReason::PowerGated,
        };
    }
    let class = request.class();
    if class.is_heavy()
        && (host.free_cpu_threads < FREE_CPU_THREADS_MIN || host.free_ram_gib < FREE_RAM_MIN_GIB)
    {
        return Admission::Denied {
            reason: DenyReason::InsufficientHeadroom,
        };
    }
    if class == SessionClass::Batch && host.active_interactive_sessions > 0 {
        return Admission::Denied {
            reason: DenyReason::InteractivePriority,
        };
    }
    if class == SessionClass::Interactive
        && host.active_interactive_sessions >= INTERACTIVE_SESSION_MAX
    {
        return Admission::Denied {
            reason: DenyReason::SessionLimitReached,
        };
    }
    let Some(device_index) = host
        .devices
        .iter()
        .position(|device| serves(device, request))
    else {
        return Admission::Denied {
            reason: DenyReason::NoCapableDevice,
        };
    };
    let codec = codec::select(host_codecs, client_codecs);
    if class.needs_frame_return() && codec.is_none() {
        return Admission::Denied {
            reason: DenyReason::NoCommonCodec,
        };
    }
    Admission::Admitted {
        device_index,
        codec,
    }
}

/// Whether one device can serve one request, by capability.
fn serves(device: &Device, request: &SessionRequest) -> bool {
    let capabilities = device.capabilities();
    if request.needs_cuda() && !capabilities.cuda {
        return false;
    }
    match request.class() {
        SessionClass::Batch => capabilities.vulkan_remoting || capabilities.cuda,
        SessionClass::Interactive | SessionClass::Preview => {
            capabilities.hardware_encode && capabilities.vulkan_remoting
        }
    }
}
