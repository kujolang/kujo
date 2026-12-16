//! Find the first NUL or literal anchor. Long negative spans dominate
//! sparse counts. Keep short probes and exact position recovery in memchr.

/// Every literal covered by a probe must contain at least one of its
/// bytes. A positive probe always falls back to the full matcher.
#[derive(Clone, Copy, Debug)]
pub(super) enum Anchors {
    One(u8),
    Two(u8, u8),
}

impl Anchors {
    pub(super) fn dictionary(patterns: &[String]) -> Option<Self> {
        if !(2..=8).contains(&patterns.len()) {
            return None;
        }
        let mut anchors = None;
        for pattern in patterns {
            let bytes = pattern.as_bytes();
            if let Some(Self::Two(a, b)) = anchors {
                if memchr::memchr2(a, b, bytes).is_none() {
                    return None;
                }
                continue;
            }
            if let Some(Self::One(a)) = anchors {
                if bytes.contains(&a) {
                    continue;
                }
            }
            // Prefer a sparse marker to a common ASCII word character.
            let key = pattern.bytes().find(|b| b.is_ascii_uppercase() || !b.is_ascii())?;
            anchors = Some(match anchors {
                None => Self::One(key),
                Some(Self::One(a)) => Self::Two(a, key),
                Some(Self::Two(..)) => unreachable!(),
            });
        }
        anchors
    }

    #[inline]
    pub(super) fn first(self, bytes: &[u8]) -> Option<usize> {
        match self {
            Self::One(key) => nul_or_anchor(key, bytes),
            Self::Two(a, b) => memchr::memchr3(0, a, b, bytes),
        }
    }
}

#[inline]
pub(super) fn nul_or_anchor(anchor: u8, bytes: &[u8]) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 4096 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: the runtime check covers the target feature of the callee.
        return unsafe { first_avx2(anchor, bytes) };
    }
    memchr::memchr2(0, anchor, bytes)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn first_avx2(anchor: u8, bytes: &[u8]) -> Option<usize> {
    use std::arch::x86_64::*;

    let key = _mm256_set1_epi8(anchor as i8);
    let (blocks, tail) = bytes.as_chunks::<256>();
    for (index, block) in blocks.iter().enumerate() {
        let candidate = |lane: usize| {
            let lane = &block.as_chunks::<32>().0[lane];
            // SAFETY: lane contains exactly 32 readable bytes. The load
            // accepts any alignment and never crosses a borrowed block.
            let v = unsafe { _mm256_loadu_si256(lane.as_ptr().cast()) };
            // min(x, x XOR key) is zero exactly for x == 0 or x == key.
            _mm256_min_epu8(v, _mm256_xor_si256(v, key))
        };
        let pair = |i| _mm256_min_epu8(candidate(i), candidate(i + 1));
        let lo = _mm256_min_epu8(pair(0), pair(2));
        let hi = _mm256_min_epu8(pair(4), pair(6));
        let zeros = _mm256_cmpeq_epi8(_mm256_min_epu8(lo, hi), _mm256_setzero_si256());
        if _mm256_movemask_epi8(zeros) != 0 {
            return memchr::memchr2(0, anchor, block).map(|pos| index * 256 + pos);
        }
    }
    memchr::memchr2(0, anchor, tail).map(|pos| blocks.len() * 256 + pos)
}

#[test]
fn nul_or_anchor_matches_ordered_byte_search() {
    for anchor in 0..=255 {
        let other = if anchor == 1 { 2 } else { 1 };
        let mut storage = [other; 8192 + 32];
        let shift = anchor as usize % 32;
        let bytes = &mut storage[shift..];
        for len in [0, 255, 4095, 4096, 4097, 4351, 8192] {
            assert_eq!(nul_or_anchor(anchor, &bytes[..len]), None);
        }
        bytes[255] = anchor;
        bytes[256] = 0;
        assert_eq!(nul_or_anchor(anchor, bytes), Some(255));
        bytes[255..=256].fill(other);
        for at in [anchor as usize, 255, 256, 4095, 4096, 7936 + anchor as usize, bytes.len() - 1] {
            bytes[at] = anchor;
            assert_eq!(nul_or_anchor(anchor, bytes), Some(at));
            bytes[at / 2] = 0;
            assert_eq!(nul_or_anchor(anchor, bytes), Some(at / 2));
            bytes[at / 2] = other;
            bytes[at] = other;
        }
    }
}
