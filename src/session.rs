//! Sessions: what a client asks a host to play.
//!
//! A [`SessionRequest`] is a validated value: the only constructor
//! checks every bound, so admission and scheduling downstream never
//! re-validate. Bounds are platform constants, named with units.

use crate::error::ContractError;

/// The smallest frame dimension the platform carries, in pixels.
pub const FRAME_DIMENSION_MIN_PX: u32 = 16;
/// The largest frame width the platform carries, in pixels (8K UHD).
pub const FRAME_WIDTH_MAX_PX: u32 = 7680;
/// The largest frame height the platform carries, in pixels (8K UHD).
pub const FRAME_HEIGHT_MAX_PX: u32 = 4320;
/// The slowest frame rate the platform carries, in frames per second.
pub const FRAME_RATE_MIN: u32 = 1;
/// The fastest frame rate the platform carries, in frames per second.
pub const FRAME_RATE_MAX: u32 = 240;
/// The interactive latency the platform designs to, in milliseconds:
/// the S0 return-leg spike's target for 1080p60.
pub const INTERACTIVE_LATENCY_TARGET_MS: u32 = 25;

/// The class of a session. Classes are the platform's scheduling
/// vocabulary: they decide priority, preemption, and which host
/// resources a request may consume.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SessionClass {
    /// Visual-media batch work (rendering, image and video jobs).
    /// Heavy, patient, and the first class to yield: an interactive
    /// session starting on the host denies new batch admissions.
    Batch,
    /// A live session: a game or application streaming to a client.
    /// Heavy, latency-bound, and never preempted by batch work.
    Interactive,
    /// A lightweight preview stream (for example, reviewing rendered
    /// work on a phone). Light enough to sit outside the heavy-work
    /// headroom floor — and, by platform rule, a preview may never by
    /// itself wake a power-gated host.
    Preview,
}

impl SessionClass {
    /// Whether the class consumes heavy-work resources (the headroom
    /// floor and the one-heavy-session rule apply to it).
    #[must_use]
    pub const fn is_heavy(self) -> bool {
        matches!(self, SessionClass::Batch | SessionClass::Interactive)
    }

    /// Whether the class returns encoded frames to the client (and
    /// therefore must negotiate a codec at admission).
    #[must_use]
    pub const fn needs_frame_return(self) -> bool {
        matches!(self, SessionClass::Interactive | SessionClass::Preview)
    }
}

/// A client's request for one session, fully validated at
/// construction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SessionRequest {
    class: SessionClass,
    frame_height_px: u32,
    frame_rate: u32,
    frame_width_px: u32,
    needs_cuda: bool,
}

impl SessionRequest {
    /// Build a request, checking every bound.
    ///
    /// # Errors
    ///
    /// Returns [`ContractError::FrameDimensionOutOfRange`] when the
    /// width is outside `16..=7680` pixels or the height outside
    /// `16..=4320` pixels, and [`ContractError::FrameRateOutOfRange`]
    /// when the frame rate is outside `1..=240`.
    pub fn new(
        class: SessionClass,
        frame_width_px: u32,
        frame_height_px: u32,
        frame_rate: u32,
        needs_cuda: bool,
    ) -> Result<Self, ContractError> {
        if !(FRAME_DIMENSION_MIN_PX..=FRAME_WIDTH_MAX_PX).contains(&frame_width_px) {
            return Err(ContractError::FrameDimensionOutOfRange {
                actual_px: frame_width_px,
                min_px: FRAME_DIMENSION_MIN_PX,
                max_px: FRAME_WIDTH_MAX_PX,
            });
        }
        if !(FRAME_DIMENSION_MIN_PX..=FRAME_HEIGHT_MAX_PX).contains(&frame_height_px) {
            return Err(ContractError::FrameDimensionOutOfRange {
                actual_px: frame_height_px,
                min_px: FRAME_DIMENSION_MIN_PX,
                max_px: FRAME_HEIGHT_MAX_PX,
            });
        }
        if !(FRAME_RATE_MIN..=FRAME_RATE_MAX).contains(&frame_rate) {
            return Err(ContractError::FrameRateOutOfRange {
                actual: frame_rate,
                min: FRAME_RATE_MIN,
                max: FRAME_RATE_MAX,
            });
        }
        Ok(SessionRequest {
            class,
            frame_height_px,
            frame_rate,
            frame_width_px,
            needs_cuda,
        })
    }

    /// The requested session class.
    #[must_use]
    pub fn class(&self) -> SessionClass {
        self.class
    }

    /// The requested frame height, in pixels.
    #[must_use]
    pub fn frame_height_px(&self) -> u32 {
        self.frame_height_px
    }

    /// The requested frame rate, in frames per second.
    #[must_use]
    pub fn frame_rate(&self) -> u32 {
        self.frame_rate
    }

    /// The requested frame width, in pixels.
    #[must_use]
    pub fn frame_width_px(&self) -> u32 {
        self.frame_width_px
    }

    /// Whether the workload calls the scoped CUDA shim (NVIDIA hosts
    /// only, by platform rule).
    #[must_use]
    pub fn needs_cuda(&self) -> bool {
        self.needs_cuda
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_1080p60_interactive_request_is_valid() {
        let request = SessionRequest::new(SessionClass::Interactive, 1920, 1080, 60, false);
        assert!(request.is_ok());
    }

    #[test]
    fn bounds_are_inclusive_at_the_edges() {
        let smallest = SessionRequest::new(
            SessionClass::Preview,
            FRAME_DIMENSION_MIN_PX,
            FRAME_DIMENSION_MIN_PX,
            FRAME_RATE_MIN,
            false,
        );
        let largest = SessionRequest::new(
            SessionClass::Batch,
            FRAME_WIDTH_MAX_PX,
            FRAME_HEIGHT_MAX_PX,
            FRAME_RATE_MAX,
            true,
        );
        assert!(smallest.is_ok());
        assert!(largest.is_ok());
    }

    #[test]
    fn zero_frame_rate_is_rejected() {
        let error =
            SessionRequest::new(SessionClass::Interactive, 1920, 1080, 0, false).unwrap_err();
        assert_eq!(
            error,
            ContractError::FrameRateOutOfRange {
                actual: 0,
                min: FRAME_RATE_MIN,
                max: FRAME_RATE_MAX,
            }
        );
    }

    #[test]
    fn oversized_width_is_rejected() {
        let error =
            SessionRequest::new(SessionClass::Batch, FRAME_WIDTH_MAX_PX + 1, 1080, 60, false)
                .unwrap_err();
        assert!(matches!(
            error,
            ContractError::FrameDimensionOutOfRange { .. }
        ));
    }

    #[test]
    fn undersized_height_is_rejected() {
        let error = SessionRequest::new(
            SessionClass::Preview,
            1920,
            FRAME_DIMENSION_MIN_PX - 1,
            30,
            false,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            ContractError::FrameDimensionOutOfRange { .. }
        ));
    }

    #[test]
    fn class_vocabulary_is_as_documented() {
        assert!(SessionClass::Batch.is_heavy());
        assert!(SessionClass::Interactive.is_heavy());
        assert!(!SessionClass::Preview.is_heavy());
        assert!(!SessionClass::Batch.needs_frame_return());
        assert!(SessionClass::Interactive.needs_frame_return());
        assert!(SessionClass::Preview.needs_frame_return());
    }
}
