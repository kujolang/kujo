//! One fixed-address, read/execute Linux load segment.
pub(super) const BASE: u64 = 0x400000;
pub(super) const HEADER: usize = 64 + 56;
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
    for x in [64u16, 56, 1, 0, 0, 0] {
        out.extend(x.to_le_bytes());
    }
    out.extend(1u32.to_le_bytes()); // PT_LOAD
    out.extend(5u32.to_le_bytes()); // PF_R | PF_X
    for x in [0, BASE, BASE, size, size, 4096] {
        out.extend(x.to_le_bytes());
    }
    debug_assert_eq!(out.len(), HEADER);
    out.extend_from_slice(code);
    out.extend_from_slice(data);
    out
}

// Check the exact single-segment layout, including both file lengths.
pub(super) fn valid(bytes: &[u8]) -> bool {
    if bytes.len() <= HEADER {
        return false;
    }
    let word = |offset: usize| u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
    bytes.starts_with(b"\x7fELF\x02\x01\x01")
        && bytes[16..20] == [2, 0, 62, 0]
        && word(24) == BASE + HEADER as u64
        && word(32) == 64
        && bytes[52..58] == [64, 0, 56, 0, 1, 0]
        && word(64) == (5u64 << 32) + 1
        && word(72) == 0
        && word(80) == BASE
        && word(96) == bytes.len() as u64
        && word(104) == word(96)
        && word(112) == 4096
}
