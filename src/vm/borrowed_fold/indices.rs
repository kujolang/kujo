//! One repeated read-only input per VM. This stores only integers and a
//! weak identity, never guest storage or references into its allocation.
use super::Value;
use std::sync::{Arc, Weak};

// A single pass over a small array is cheaper than preparing a second view.
// Cap the packed allocation at 64 KiB and avoid retaining its predecessor.
const MIN_ROWS: usize = 2048;
const MAX_ROWS: usize = 32 * 1024;

#[derive(Default)]
pub(in crate::vm) struct IndexView {
    source: Weak<Vec<Value>>,
    keys: Vec<u16>,
    rejected: bool,
}

impl IndexView {
    pub(super) fn eligible(len: usize) -> bool {
        (MIN_ROWS..=MAX_ROWS).contains(&len)
    }

    pub(super) fn repeated(&mut self, rows: &Arc<Vec<Value>>) -> Option<&[u16]> {
        if !Self::eligible(rows.len()) {
            return None;
        }
        // The weak owner prevents address reuse. Arc::make_mut either
        // detaches another strong owner or dissociates this Weak before a
        // write. Arc::try_unwrap also invalidates the old allocation. The
        // caller's strong reference stays live throughout this comparison.
        if self.source.as_ptr() != Arc::as_ptr(rows) {
            self.source = Arc::downgrade(rows);
            self.keys = Vec::new();
            self.rejected = false;
            return None;
        }
        if self.rejected {
            return None;
        }
        if self.keys.is_empty() {
            // Delay conversion until the second traversal. Negative indices,
            // mixed values and out-of-range integers keep normal VM handling.
            let mut keys = Vec::new();
            keys.try_reserve_exact(rows.len()).ok()?;
            // Do not repeatedly allocate for the same incompatible input.
            self.rejected = true;
            for row in rows.iter() {
                let Value::Int(key) = row else { return None };
                keys.push(u16::try_from(*key).ok()?);
            }
            self.keys = keys;
            self.rejected = false;
        }
        Some(&self.keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_is_bounded_and_cannot_observe_stale_cow_storage() {
        let mut view = IndexView::default();
        assert!(!IndexView::eligible(MIN_ROWS - 1));
        assert!(IndexView::eligible(MAX_ROWS));
        assert!(!IndexView::eligible(MAX_ROWS + 1));
        let mut rows = Arc::new(vec![Value::Int(2); MIN_ROWS]);
        assert!(view.repeated(&rows).is_none());
        assert_eq!(view.keys.capacity(), 0);
        assert_eq!(view.repeated(&rows).unwrap(), &[2; MIN_ROWS]);
        assert_eq!(Arc::strong_count(&rows), 1);
        Arc::make_mut(&mut rows)[0] = Value::Int(7);
        assert!(view.repeated(&rows).is_none());
        assert_eq!(view.repeated(&rows).unwrap()[0], 7);
        let alias = rows.clone();
        Arc::make_mut(&mut rows)[0] = Value::Int(0);
        assert_eq!(view.repeated(&alias).unwrap()[0], 7);
        assert!(view.repeated(&rows).is_none());
        assert_eq!(view.repeated(&rows).unwrap()[0], 0);
        drop(rows);
        assert!(view.source.upgrade().is_none());
    }

    #[test]
    fn rejected_conversion_never_publishes_a_partial_prefix() {
        for bad in [Value::Int(-1), Value::Int(65536), Value::Bool(true)] {
            let mut rows = vec![Value::Int(65535); MIN_ROWS];
            rows[MIN_ROWS - 1] = bad;
            let input = Arc::new(rows);
            let mut view = IndexView::default();
            for _ in 0..3 {
                assert!(view.repeated(&input).is_none());
                assert_eq!(view.keys.capacity(), 0);
            }
            assert!(view.rejected);
        }
    }
}
