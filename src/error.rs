//! Typed failures for contract construction.
//!
//! Every validated type in this crate is built through a constructor
//! that returns [`ContractError`] on out-of-contract input. There are
//! no panics on external data anywhere in the crate.

use core::fmt;

/// Everything that can go wrong while constructing a validated
/// contract value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContractError {
    /// A host was described with more devices than the platform bound.
    DeviceCountOutOfRange {
        /// How many devices were supplied.
        actual: usize,
        /// The platform bound ([`crate::device::HOST_DEVICE_MAX`]).
        max: usize,
    },
    /// A device name was empty.
    DeviceNameEmpty,
    /// A device name exceeded the byte bound.
    DeviceNameTooLong {
        /// The supplied name length, in bytes.
        actual_bytes: usize,
        /// The platform bound ([`crate::device::DEVICE_NAME_MAX_BYTES`]).
        max_bytes: usize,
    },
    /// A frame dimension fell outside the supported range.
    FrameDimensionOutOfRange {
        /// The supplied dimension, in pixels.
        actual_px: u32,
        /// The smallest supported dimension, in pixels.
        min_px: u32,
        /// The largest supported dimension, in pixels.
        max_px: u32,
    },
    /// A frame rate fell outside the supported range.
    FrameRateOutOfRange {
        /// The supplied frame rate, in frames per second.
        actual: u32,
        /// The smallest supported frame rate.
        min: u32,
        /// The largest supported frame rate.
        max: u32,
    },
}

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContractError::DeviceCountOutOfRange { actual, max } => {
                write!(
                    formatter,
                    "device count {actual} exceeds the maximum of {max}"
                )
            }
            ContractError::DeviceNameEmpty => {
                write!(formatter, "device name must not be empty")
            }
            ContractError::DeviceNameTooLong {
                actual_bytes,
                max_bytes,
            } => write!(
                formatter,
                "device name is {actual_bytes} bytes, over the maximum of {max_bytes}"
            ),
            ContractError::FrameDimensionOutOfRange {
                actual_px,
                min_px,
                max_px,
            } => write!(
                formatter,
                "frame dimension {actual_px}px is outside {min_px}..={max_px}px"
            ),
            ContractError::FrameRateOutOfRange { actual, min, max } => {
                write!(formatter, "frame rate {actual} is outside {min}..={max}")
            }
        }
    }
}

impl std::error::Error for ContractError {}
