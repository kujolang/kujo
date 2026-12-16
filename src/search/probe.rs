//! Find the first NUL or literal anchor. Long negative spans dominate
//! sparse counts. Keep short probes and exact position recovery in memchr.

#[inline]
pub(super) fn nul_or_anchor(anchor: u8, bytes: &[u8]) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 16 * 1024 && std::is_x86_feature_detected!("avx512bw") {
        // SAFETY: runtime detection includes OS support for the vector state.
        return unsafe { first_avx512(anchor, bytes) };
    }
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 4096 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: the runtime check covers the target feature of the callee.
        return unsafe { first_avx2(anchor, bytes) };
    }
    memchr::memchr2(0, anchor, bytes)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512bw")]
unsafe fn first_avx512(anchor: u8, bytes: &[u8]) -> Option<usize> {
    use std::arch::x86_64::*;

    let key = _mm512_set1_epi8(anchor as i8);
    let (blocks, tail) = bytes.as_chunks::<512>();
    for (index, block) in blocks.iter().enumerate() {
        let lanes = block.as_chunks::<64>().0;
        let candidate = |i: usize| {
            // SAFETY: each lane is a complete 64-byte array. No alignment
            // is required and no load extends into the next lane.
            let v = unsafe { _mm512_loadu_si512(lanes[i].as_ptr().cast()) };
            _mm512_min_epu8(v, _mm512_xor_si512(v, key))
        };
        let pair = |i| _mm512_min_epu8(candidate(i), candidate(i + 1));
        let lo = _mm512_min_epu8(pair(0), pair(2));
        let hi = _mm512_min_epu8(pair(4), pair(6));
        if _mm512_cmpeq_epi8_mask(_mm512_min_epu8(lo, hi), _mm512_setzero_si512()) != 0 {
            return memchr::memchr2(0, anchor, block).map(|pos| index * 512 + pos);
        }
    }
    memchr::memchr2(0, anchor, tail).map(|pos| blocks.len() * 512 + pos)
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
        let mut storage = [other; 32768 + 64];
        let shift = anchor as usize % 64;
        let bytes = &mut storage[shift..];
        for len in [0, 255, 4095, 4096, 4097, 4351, 8192, 16383, 16384, 16385, 32768] {
            assert_eq!(nul_or_anchor(anchor, &bytes[..len]), None);
        }
        bytes[255] = anchor;
        bytes[256] = 0;
        assert_eq!(nul_or_anchor(anchor, bytes), Some(255));
        bytes[255..=256].fill(other);
        for at in [
            anchor as usize,
            255,
            256,
            4095,
            4096,
            7936 + anchor as usize,
            16383,
            16384,
            32256 + anchor as usize,
            32512 + anchor as usize,
            bytes.len() - 1,
        ] {
            bytes[at] = anchor;
            assert_eq!(nul_or_anchor(anchor, bytes), Some(at));
            if at < 8192 {
                assert_eq!(nul_or_anchor(anchor, &bytes[..8192]), Some(at));
            }
            bytes[at / 2] = 0;
            assert_eq!(nul_or_anchor(anchor, bytes), Some(at / 2));
            bytes[at / 2] = other;
            bytes[at] = other;
        }
    }
}
