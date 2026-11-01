//! Admission contract tests: half validation (the rules admit what
//! they should), half adversarial (every denial path, at and around
//! its boundary).

use sinfonia::admission::{FREE_CPU_THREADS_MIN, FREE_RAM_MIN_GIB, INTERACTIVE_SESSION_MAX};
use sinfonia::{
    admit, Admission, Codec, DenyReason, Device, DeviceClass, HostState, SessionClass,
    SessionRequest,
};

fn device(class: DeviceClass, name: &str) -> Device {
    Device::new(class, name).expect("test device names are within bounds")
}

fn host(devices: Vec<Device>) -> HostState {
    HostState::new(devices, 0, 16, 64, false).expect("test host states are within bounds")
}

fn interactive(needs_cuda: bool) -> SessionRequest {
    SessionRequest::new(SessionClass::Interactive, 1920, 1080, 60, needs_cuda)
        .expect("test requests are within bounds")
}

fn batch(needs_cuda: bool) -> SessionRequest {
    SessionRequest::new(SessionClass::Batch, 1920, 1080, 30, needs_cuda)
        .expect("test requests are within bounds")
}

fn preview() -> SessionRequest {
    SessionRequest::new(SessionClass::Preview, 1280, 720, 30, false)
        .expect("test requests are within bounds")
}

#[test]
fn interactive_session_is_admitted_to_an_nvidia_host() {
    let state = host(vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")]);
    let verdict = admit(
        &state,
        &[Codec::Hevc],
        &[Codec::Hevc, Codec::H264],
        &interactive(false),
    );
    assert_eq!(
        verdict,
        Admission::Admitted {
            device_index: 0,
            codec: Some(Codec::Hevc),
        }
    );
}

#[test]
fn interactive_session_is_admitted_to_an_intel_host_without_cuda() {
    let state = host(vec![device(DeviceClass::IntelIntegrated, "Iris Xe")]);
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &interactive(false));
    assert_eq!(
        verdict,
        Admission::Admitted {
            device_index: 0,
            codec: Some(Codec::H264),
        }
    );
}

#[test]
fn cuda_batch_prefers_the_first_capable_device_in_host_order() {
    let state = host(vec![
        device(DeviceClass::IntelIntegrated, "Iris Xe"),
        device(DeviceClass::NvidiaExternal, "RTX A6000 eGPU"),
    ]);
    let verdict = admit(&state, &[Codec::Av1], &[Codec::Av1], &batch(true));
    assert_eq!(
        verdict,
        Admission::Admitted {
            device_index: 1,
            codec: Some(Codec::Av1),
        }
    );
}

#[test]
fn preview_is_admitted_below_the_heavy_headroom_floor() {
    let state = HostState::new(
        vec![device(DeviceClass::IntelIntegrated, "Iris Xe")],
        0,
        FREE_CPU_THREADS_MIN - 1,
        FREE_RAM_MIN_GIB - 1,
        false,
    )
    .expect("test host states are within bounds");
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &preview());
    assert!(matches!(verdict, Admission::Admitted { .. }));
}

#[test]
fn headroom_floor_is_inclusive_at_the_boundary() {
    let state = HostState::new(
        vec![device(DeviceClass::NvidiaDiscrete, "RTX 4070")],
        0,
        FREE_CPU_THREADS_MIN,
        FREE_RAM_MIN_GIB,
        false,
    )
    .expect("test host states are within bounds");
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &batch(false));
    assert!(matches!(verdict, Admission::Admitted { .. }));
}

#[test]
fn cuda_work_is_denied_on_an_intel_only_host() {
    let state = host(vec![device(DeviceClass::IntelIntegrated, "Iris Xe")]);
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &batch(true));
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::NoCapableDevice,
        }
    );
}

#[test]
fn a_software_only_host_admits_nothing() {
    let state = host(vec![device(DeviceClass::Software, "llvmpipe")]);
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &interactive(false));
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::NoCapableDevice,
        }
    );
}

#[test]
fn a_power_gated_host_denies_even_a_preview() {
    let state = HostState::new(
        vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")],
        0,
        16,
        64,
        true,
    )
    .expect("test host states are within bounds");
    let verdict = admit(&state, &[Codec::Av1], &[Codec::Av1], &preview());
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::PowerGated,
        }
    );
}

#[test]
fn heavy_work_below_the_headroom_floor_is_denied() {
    let state = HostState::new(
        vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")],
        0,
        FREE_CPU_THREADS_MIN - 1,
        64,
        false,
    )
    .expect("test host states are within bounds");
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &batch(false));
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::InsufficientHeadroom,
        }
    );
}

#[test]
fn batch_yields_to_an_active_interactive_session() {
    let state = HostState::new(
        vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")],
        1,
        16,
        64,
        false,
    )
    .expect("test host states are within bounds");
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &batch(false));
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::InteractivePriority,
        }
    );
}

#[test]
fn a_second_interactive_session_is_denied() {
    assert_eq!(INTERACTIVE_SESSION_MAX, 1);
    let state = HostState::new(
        vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")],
        INTERACTIVE_SESSION_MAX,
        16,
        64,
        false,
    )
    .expect("test host states are within bounds");
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &interactive(false));
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::SessionLimitReached,
        }
    );
}

#[test]
fn no_common_codec_denies_a_frame_returning_session() {
    let state = host(vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")]);
    let verdict = admit(&state, &[Codec::Av1], &[Codec::H264], &interactive(false));
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::NoCommonCodec,
        }
    );
}

#[test]
fn batch_is_not_blocked_by_the_codec_ladder() {
    let state = host(vec![device(DeviceClass::NvidiaDiscrete, "RTX A6000")]);
    let verdict = admit(&state, &[Codec::Av1], &[Codec::H264], &batch(false));
    assert_eq!(
        verdict,
        Admission::Admitted {
            device_index: 0,
            codec: None,
        }
    );
}

#[test]
fn an_empty_host_denies_everything_as_no_capable_device() {
    let state = host(vec![]);
    let verdict = admit(&state, &[Codec::H264], &[Codec::H264], &preview());
    assert_eq!(
        verdict,
        Admission::Denied {
            reason: DenyReason::NoCapableDevice,
        }
    );
}
