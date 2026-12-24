//! Inclusive ceilings. Check before growing a frame, table or work queue.
pub(super) const CALLS: usize = 32;
pub(super) const EXPANSION: usize = 50_000;
pub(super) const BUFFERS: usize = 262_144;
pub(super) const FRAME: usize = 524_288;
pub(super) const WORK: usize = 4_000_000;
pub(super) const TABLE: usize = 4 * EXPANSION;
pub(super) const CODE: usize = 1_048_576;
pub(super) const PASSES: usize = 64;

pub(super) fn check(value: usize, max: usize, what: &str) -> Result<(), String> {
    if value > max {
        Err(format!("native {what} limit exceeded"))
    } else {
        Ok(())
    }
}
pub(super) fn charge(left: &mut usize, n: usize, what: &str) -> Result<(), String> {
    check(n, *left, what)?;
    *left -= n;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inclusive_boundaries() {
        for cap in [CALLS, EXPANSION, BUFFERS, FRAME, WORK, TABLE, CODE, PASSES] {
            let mut left = cap;
            charge(&mut left, cap - 1, "test").unwrap();
            charge(&mut left, 1, "test").unwrap();
            assert!(charge(&mut left, 1, "test").is_err());
            for n in [cap - 1, cap, cap + 1] {
                assert_eq!(check(n, cap, "test").is_ok(), n <= cap);
            }
        }
    }
}
