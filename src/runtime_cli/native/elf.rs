//! One fixed-address, read/execute Linux load segment.
pub(super) const BASE: u64 = 0x400000;
pub(super) const HEADER: usize = 64 + 2 * 56;
pub(super) fn image(code: &[u8], data: &[u8]) -> Vec<u8> {
    let size = (HEADER + code.len() + data.len()) as u64;
    let mut out = Vec::with_capacity(size as usize);
    out.extend(b"\x7fELF\x02\x01\x01");
    out.resize(16, 0);
    out.extend(2u16.to_le_bytes()); // ET_EXEC
    out.extend(62u16.to_le_bytes()); // EM_X86_64
    out.extend(1u32.to_le_bytes());
    for x in [BASE + HEADER as u64, 64, 0] {
        out.extend(x.to_le_bytes());
    }
    out.extend(0u32.to_le_bytes());
    for x in [64u16, 56, 2, 0, 0, 0] {
        out.extend(x.to_le_bytes());
    }
    out.extend(1u32.to_le_bytes()); // PT_LOAD
    out.extend(5u32.to_le_bytes()); // PF_R | PF_X
    for x in [0, BASE, BASE, size, size, 4096] {
        out.extend(x.to_le_bytes());
    }
    // PT_GNU_STACK, read/write without execute, no file contents.
    out.extend(0x6474_e551u32.to_le_bytes());
    out.extend(6u32.to_le_bytes());
    out.extend([0; 40]);
    out.extend(16u64.to_le_bytes());
    debug_assert_eq!(out.len(), HEADER);
    out.extend_from_slice(code);
    out.extend_from_slice(data);
    out
}

// Reject noncanonical headers, additional segments and truncated images.
pub(super) fn valid(bytes: &[u8]) -> bool {
    if bytes.len() <= HEADER {
        return false;
    }
    let word = |offset: usize| u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
    bytes.starts_with(b"\x7fELF\x02\x01\x01")
        && bytes[7..16] == [0; 9]
        && bytes[16..24] == [2, 0, 62, 0, 1, 0, 0, 0]
        && word(24) == BASE + HEADER as u64
        && word(32) == 64
        && bytes[40..52] == [0; 12]
        && bytes[52..64] == [64, 0, 56, 0, 2, 0, 0, 0, 0, 0, 0, 0]
        && word(64) == (5u64 << 32) + 1
        && word(72) == 0
        && word(80) == BASE
        && word(88) == BASE
        && word(80) % 4096 == word(72) % 4096
        && word(96) == bytes.len() as u64
        && word(104) == word(96)
        && word(112) == 4096
        && word(120) == (6u64 << 32) + 0x6474_e551
        && bytes[128..168] == [0; 40]
        && word(168) == 16
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_header_corruption_and_truncation() {
        let mut bytes = image(&[0xcc], b"literal");
        assert!(valid(&bytes));
        for i in 0..HEADER {
            bytes[i] ^= 1;
            assert!(!valid(&bytes), "header byte {i}");
            bytes[i] ^= 1;
        }
        for n in 0..bytes.len() {
            assert!(!valid(&bytes[..n]));
        }
        assert!(!valid(&image(&[], &[])));
    }
}
