//! Find the first NUL or literal anchor. Long negative spans dominate
//! sparse counts. Keep short probes and exact position recovery in memchr.

#[inline]
pub(super) fn nul_or_anchor(anchor: u8, bytes: &[u8]) -> Option<usize> {
    memchr::memchr2(0, anchor, bytes)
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
