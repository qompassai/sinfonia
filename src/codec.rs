//! The frame-return codec ladder.
//!
//! Finished frames travel back to the client as an encoded video
//! leg. The platform's preference order is fixed: AV1 where the
//! host's encoder and the client's decoder both reach it, HEVC next,
//! and H.264 as the universal floor. [`select`] is the whole
//! negotiation — the highest rung both sides hold.

/// A codec the frame-return leg can use.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Codec {
    /// AV1: the top of the ladder (newest hardware on both ends).
    Av1,
    /// H.264: the floor every client can decode.
    H264,
    /// HEVC: the middle rung (the dual-A6000 host's best leg).
    Hevc,
}

impl Codec {
    /// Every codec, in ladder preference order.
    pub const LADDER: [Codec; 3] = [Codec::Av1, Codec::Hevc, Codec::H264];

    /// This codec's rung on the ladder; lower is more preferred.
    #[must_use]
    pub const fn preference_rank(self) -> u8 {
        match self {
            Codec::Av1 => 0,
            Codec::Hevc => 1,
            Codec::H264 => 2,
        }
    }
}

/// Negotiate the frame-return codec: the most preferred codec that
/// appears in both the host's encoder list and the client's decoder
/// list, or `None` when the two lists share no codec.
///
/// Pure and deterministic; duplicate entries are harmless. Runs in
/// constant-bounded time (the ladder has three rungs).
#[must_use]
pub fn select(host_codecs: &[Codec], client_codecs: &[Codec]) -> Option<Codec> {
    Codec::LADDER
        .into_iter()
        .find(|codec| host_codecs.contains(codec) && client_codecs.contains(codec))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn av1_wins_when_both_sides_hold_it() {
        let host = [Codec::H264, Codec::Hevc, Codec::Av1];
        let client = [Codec::Av1, Codec::H264];
        assert_eq!(select(&host, &client), Some(Codec::Av1));
    }

    #[test]
    fn hevc_is_the_middle_rung() {
        let host = [Codec::H264, Codec::Hevc];
        let client = [Codec::Hevc, Codec::H264];
        assert_eq!(select(&host, &client), Some(Codec::Hevc));
    }

    #[test]
    fn h264_is_the_floor() {
        let host = [Codec::Av1, Codec::H264];
        let client = [Codec::H264];
        assert_eq!(select(&host, &client), Some(Codec::H264));
    }

    #[test]
    fn disjoint_lists_negotiate_nothing() {
        let host = [Codec::Av1];
        let client = [Codec::H264];
        assert_eq!(select(&host, &client), None);
    }

    #[test]
    fn empty_lists_negotiate_nothing() {
        assert_eq!(select(&[], &[]), None);
        assert_eq!(select(&[Codec::Av1], &[]), None);
        assert_eq!(select(&[], &[Codec::Av1]), None);
    }

    #[test]
    fn ladder_order_matches_preference_ranks() {
        let ranks: Vec<u8> = Codec::LADDER
            .iter()
            .map(|codec| codec.preference_rank())
            .collect();
        assert_eq!(ranks, vec![0, 1, 2]);
    }
}
