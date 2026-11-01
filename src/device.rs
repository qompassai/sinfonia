//! Host devices: the classes Sinfonia can conduct, and what each
//! class can play.
//!
//! Capability claims in this module are platform facts, not
//! measurements: an NVIDIA device carries CUDA and NVENC, an Intel
//! integrated GPU carries Quick Sync but never CUDA, and a software
//! rasteriser is a fallback renderer that hosts nothing.

use crate::error::ContractError;

/// The longest device name the platform accepts, in bytes.
pub const DEVICE_NAME_MAX_BYTES: usize = 64;

/// The most devices one host may offer.
pub const HOST_DEVICE_MAX: usize = 16;

/// What one device can do for the platform.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Capabilities {
    /// The device can run scoped CUDA shim workloads.
    pub cuda: bool,
    /// The device can hardware-encode the frame-return leg
    /// (NVENC, Quick Sync, or AMF/VA-API).
    pub hardware_encode: bool,
    /// The device can serve as a Venus/Zink remoting target.
    pub vulkan_remoting: bool,
}

/// The class of a host device.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DeviceClass {
    /// A discrete AMD GPU.
    AmdDiscrete,
    /// An Intel integrated GPU. First-class as a light-render host
    /// (Quick Sync is its frame encoder) and as a client; never a
    /// CUDA target.
    IntelIntegrated,
    /// A discrete NVIDIA GPU fitted inside the host.
    NvidiaDiscrete,
    /// An NVIDIA GPU attached externally (eGPU enclosure).
    NvidiaExternal,
    /// A software rasteriser. Renders, hosts nothing.
    Software,
}

impl DeviceClass {
    /// The capabilities this class carries, by platform fact.
    #[must_use]
    pub const fn capabilities(self) -> Capabilities {
        match self {
            DeviceClass::AmdDiscrete => Capabilities {
                cuda: false,
                hardware_encode: true,
                vulkan_remoting: true,
            },
            DeviceClass::IntelIntegrated => Capabilities {
                cuda: false,
                hardware_encode: true,
                vulkan_remoting: true,
            },
            DeviceClass::NvidiaDiscrete | DeviceClass::NvidiaExternal => Capabilities {
                cuda: true,
                hardware_encode: true,
                vulkan_remoting: true,
            },
            DeviceClass::Software => Capabilities {
                cuda: false,
                hardware_encode: false,
                vulkan_remoting: false,
            },
        }
    }
}

/// One device on one host: a class plus the name the host reports
/// for it. Built only through [`Device::new`], which enforces the
/// name bounds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Device {
    class: DeviceClass,
    name: String,
}

impl Device {
    /// Build a device from its class and reported name.
    ///
    /// # Errors
    ///
    /// Returns [`ContractError::DeviceNameEmpty`] for an empty name
    /// and [`ContractError::DeviceNameTooLong`] for a name over
    /// [`DEVICE_NAME_MAX_BYTES`] bytes. The name is inspected, never
    /// copied, before validation passes.
    pub fn new(class: DeviceClass, name: &str) -> Result<Self, ContractError> {
        if name.is_empty() {
            return Err(ContractError::DeviceNameEmpty);
        }
        if name.len() > DEVICE_NAME_MAX_BYTES {
            return Err(ContractError::DeviceNameTooLong {
                actual_bytes: name.len(),
                max_bytes: DEVICE_NAME_MAX_BYTES,
            });
        }
        Ok(Device {
            class,
            name: name.to_owned(),
        })
    }

    /// The device's class.
    #[must_use]
    pub fn class(&self) -> DeviceClass {
        self.class
    }

    /// The device's capabilities, by class.
    #[must_use]
    pub fn capabilities(&self) -> Capabilities {
        self.class.capabilities()
    }

    /// The name the host reports for the device.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvidia_classes_carry_cuda() {
        assert!(DeviceClass::NvidiaDiscrete.capabilities().cuda);
        assert!(DeviceClass::NvidiaExternal.capabilities().cuda);
    }

    #[test]
    fn intel_never_carries_cuda_but_encodes() {
        let capabilities = DeviceClass::IntelIntegrated.capabilities();
        assert!(!capabilities.cuda);
        assert!(capabilities.hardware_encode);
        assert!(capabilities.vulkan_remoting);
    }

    #[test]
    fn software_hosts_nothing() {
        let capabilities = DeviceClass::Software.capabilities();
        assert!(!capabilities.cuda);
        assert!(!capabilities.hardware_encode);
        assert!(!capabilities.vulkan_remoting);
    }

    #[test]
    fn device_name_at_the_bound_is_accepted() {
        let name = "x".repeat(DEVICE_NAME_MAX_BYTES);
        let device = Device::new(DeviceClass::NvidiaDiscrete, &name);
        assert!(device.is_ok());
    }

    #[test]
    fn device_name_over_the_bound_is_rejected() {
        let name = "x".repeat(DEVICE_NAME_MAX_BYTES + 1);
        let error = Device::new(DeviceClass::NvidiaDiscrete, &name).unwrap_err();
        assert_eq!(
            error,
            ContractError::DeviceNameTooLong {
                actual_bytes: DEVICE_NAME_MAX_BYTES + 1,
                max_bytes: DEVICE_NAME_MAX_BYTES,
            }
        );
    }

    #[test]
    fn empty_device_name_is_rejected() {
        let error = Device::new(DeviceClass::IntelIntegrated, "").unwrap_err();
        assert_eq!(error, ContractError::DeviceNameEmpty);
    }
}
