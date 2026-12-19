//! Find the first NUL or literal anchor. Long negative spans dominate
//! sparse counts. Keep short probes and exact position recovery in memchr.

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

    // Bulk reads carry a three-byte probe. Peel the short prefix so
    // subsequent vector loads do not straddle cache lines.
    // The caller supplies at least 4096 bytes and the prefix is at most 31.
    let prefix = bytes.as_ptr().align_offset(32);
    if prefix != 0 {
        if let Some(hit) = memchr::memchr2(0, anchor, &bytes[..prefix]) {
            return Some(hit);
        }
    }
    let bytes = &bytes[prefix..];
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
            return memchr::memchr2(0, anchor, block).map(|pos| prefix + index * 256 + pos);
        }
    }
    memchr::memchr2(0, anchor, tail).map(|pos| prefix + blocks.len() * 256 + pos)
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
        let boundary = bytes.as_ptr().align_offset(32);
        for at in
            [boundary.saturating_sub(1), boundary, boundary + 255, boundary + 256, bytes.len() - 1]
        {
            bytes[at] = 0;
            assert_eq!(nul_or_anchor(anchor, bytes), Some(at));
            bytes[at] = other;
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
