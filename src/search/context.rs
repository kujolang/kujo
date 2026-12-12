use std::collections::VecDeque;
use std::io;
use std::ops::{ControlFlow, Range};

use super::Record;

const COPY_ALLOCATION_OVERHEAD: usize = 32;

struct SavedRecord {
    line: u64,
    offset: u64,
    bytes: Vec<u8>,
    matches: Vec<Range<usize>>,
}

/// Select matching records and their adjacent context without retaining the input.
pub struct Context {
    before: usize,
    after: usize,
    limit: Option<u64>,
    selected: u64,
    remaining: usize,
    classify_trailing_matches: bool,
    passthru: bool,
    before_bytes_left: Option<usize>,
    pending: VecDeque<SavedRecord>,
}

impl Context {
    pub fn new(before: usize, after: usize, limit: Option<u64>) -> Self {
        Self {
            before,
            after,
            limit,
            selected: 0,
            remaining: 0,
            classify_trailing_matches: false,
            passthru: false,
            before_bytes_left: None,
            pending: VecDeque::new(),
        }
    }

    /// Bound native before-context storage. Native context events omit match spans.
    pub(crate) fn bounded_before(mut self, max_bytes: usize) -> io::Result<Self> {
        let slot_size = std::mem::size_of::<SavedRecord>();
        if self.before > max_bytes / slot_size {
            return Err(before_context_limit());
        }
        self.pending = VecDeque::with_capacity(self.before);
        // Reserve the entire queue budget so its allocated capacity stays charged
        // even when the number of currently pending records drops.
        let queue_bytes = self.pending.capacity() * slot_size;
        self.before_bytes_left =
            Some(max_bytes.checked_sub(queue_bytes).ok_or_else(before_context_limit)?);
        Ok(self)
    }

    fn pop_pending(&mut self) -> Option<SavedRecord> {
        let saved = self.pending.pop_front()?;
        if let Some(left) = &mut self.before_bytes_left {
            *left += saved.bytes.len() + COPY_ALLOCATION_OVERHEAD;
        }
        Some(saved)
    }

    fn save_pending(&mut self, record: Record<'_>) -> io::Result<()> {
        if self.pending.len() == self.before {
            self.pop_pending();
        }
        let matches = if let Some(left) = &mut self.before_bytes_left {
            *left = left
                .checked_sub(record.bytes.len() + COPY_ALLOCATION_OVERHEAD)
                .ok_or_else(before_context_limit)?;
            Vec::new()
        } else {
            record.matches.to_vec()
        };
        self.pending.push_back(SavedRecord {
            line: record.line,
            offset: record.offset,
            bytes: record.bytes.to_vec(),
            matches,
        });
        Ok(())
    }

    /// Preserve match classification within the final after-context window.
    pub(super) fn classify_trailing_matches(mut self) -> Self {
        self.classify_trailing_matches = true;
        self
    }

    pub(super) fn passthru(mut self, enabled: bool) -> Self {
        self.passthru = enabled;
        self
    }

    /// A callback receives selected records and their preceding/following context.
    pub fn push(
        &mut self,
        record: Record<'_>,
        mut emit: impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
    ) -> io::Result<ControlFlow<()>> {
        if self.before == 0 && self.after == 0 && self.limit.is_none() {
            return if record.selected || self.passthru {
                emit(record)
            } else {
                Ok(ControlFlow::Continue(()))
            };
        }
        let limited = self.limit.is_some_and(|limit| self.selected >= limit);
        if self.passthru {
            let selected = record.selected && !limited;
            self.selected += u64::from(selected);
            let matches = if limited && record.selected { &[] } else { record.matches };
            return emit(Record { selected, matches, ..record });
        }
        if limited && self.remaining == 0 {
            return Ok(ControlFlow::Break(()));
        }
        if record.selected && !limited {
            while let Some(saved) = self.pop_pending() {
                let flow = emit(Record {
                    line: saved.line,
                    offset: saved.offset,
                    bytes: &saved.bytes,
                    matches: &saved.matches,
                    selected: false,
                })?;
                if flow.is_break() {
                    return Ok(flow);
                }
            }
            self.selected += 1;
            self.remaining = self.after;
            if emit(record)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
        } else if self.remaining > 0 {
            self.remaining -= 1;
            if emit(Record {
                selected: self.classify_trailing_matches && record.selected,
                ..record
            })?
            .is_break()
            {
                return Ok(ControlFlow::Break(()));
            }
        } else if self.before > 0 {
            self.save_pending(record)?;
        }
        Ok(if self.remaining == 0 && self.limit.is_some_and(|limit| self.selected >= limit) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        })
    }
}

fn before_context_limit() -> io::Error {
    io::Error::other("search before-context memory limit exceeded")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthru_continues_after_selection_limit_without_promoting_matches() {
        let mut context = Context::new(0, 0, Some(1)).passthru(true);
        let selected = [false, true, true, false];
        let spans = [0..1];
        let mut emitted = Vec::new();
        for (i, selected) in selected.into_iter().enumerate() {
            let flow = context
                .push(
                    Record {
                        line: i as u64 + 1,
                        offset: i as u64 * 2,
                        bytes: b"x\n",
                        matches: if selected { &spans } else { &[] },
                        selected,
                    },
                    |record| {
                        emitted.push((record.line, record.selected, record.matches.len()));
                        Ok(ControlFlow::Continue(()))
                    },
                )
                .unwrap();
            assert!(matches!(flow, ControlFlow::Continue(())));
        }
        assert_eq!(emitted, [(1, false, 0), (2, true, 1), (3, false, 0), (4, false, 0)]);
    }

    #[test]
    fn native_inverted_before_context_discards_spans_but_cli_keeps_them() {
        let bytes = vec![b'a'; 4096];
        let spans: Vec<_> = (0..bytes.len()).map(|start| start..start + 1).collect();
        let rejected =
            Record { line: 1, offset: 0, bytes: &bytes, matches: &spans, selected: false };
        let selected = Record {
            line: 2,
            offset: bytes.len() as u64,
            bytes: b"keep",
            matches: &[],
            selected: true,
        };

        let mut native = Context::new(1, 0, None).bounded_before(8192).unwrap();
        let _ = native.push(rejected, |_| unreachable!()).unwrap();
        assert_eq!(native.pending[0].matches.capacity(), 0);
        let mut seen = 0;
        let _ = native
            .push(selected, |event| {
                if !event.selected {
                    assert_eq!(event.bytes, bytes);
                    assert!(event.matches.is_empty());
                    seen += 1;
                }
                Ok(ControlFlow::Continue(()))
            })
            .unwrap();
        assert_eq!(seen, 1);

        let mut cli = Context::new(1, 1, Some(1)).classify_trailing_matches();
        let _ = cli.push(rejected, |_| unreachable!()).unwrap();
        let _ = cli
            .push(selected, |event| {
                if !event.selected {
                    assert_eq!(event.matches, spans);
                }
                Ok(ControlFlow::Continue(()))
            })
            .unwrap();
        let mut trailing_seen = false;
        let _ = cli
            .push(selected, |event| {
                trailing_seen = event.selected;
                Ok(ControlFlow::Continue(()))
            })
            .unwrap();
        assert!(trailing_seen);
    }

    #[test]
    fn native_before_context_charges_queue_slots_and_refunds_expired_records() {
        let per_record = std::mem::size_of::<SavedRecord>() + COPY_ALLOCATION_OVERHEAD;
        assert!(Context::new(2, 0, None).bounded_before(per_record).is_err());
        let record = Record { line: 1, offset: 0, bytes: b"123", matches: &[], selected: false };
        let mut context = Context::new(1, 0, None).bounded_before(per_record + 3).unwrap();
        let _ = context.push(record, |_| unreachable!()).unwrap();
        let _ = context.push(record, |_| unreachable!()).unwrap();
        assert_eq!(context.before_bytes_left, Some(0));
        let oversized = Record { bytes: b"1234", ..record };
        assert!(context.push(oversized, |_| unreachable!()).is_err());
        assert!(context.pending.is_empty());

        let mut context = Context::new(2, 0, None).bounded_before(per_record * 2 + 5).unwrap();
        let _ = context.push(record, |_| unreachable!()).unwrap();
        assert!(context.push(record, |_| unreachable!()).is_err());
        assert_eq!(context.pending.len(), 1);
    }
}
