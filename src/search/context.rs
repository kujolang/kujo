use std::collections::VecDeque;
use std::io;
use std::ops::{ControlFlow, Range};

use super::Record;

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
            pending: VecDeque::new(),
        }
    }

    /// Preserve match classification within the final after-context window.
    pub(super) fn classify_trailing_matches(mut self) -> Self {
        self.classify_trailing_matches = true;
        self
    }

    /// A callback receives selected records and their preceding/following context.
    pub fn push(
        &mut self,
        record: Record<'_>,
        mut emit: impl FnMut(Record<'_>) -> io::Result<ControlFlow<()>>,
    ) -> io::Result<ControlFlow<()>> {
        let limited = self.limit.is_some_and(|limit| self.selected >= limit);
        if limited && self.remaining == 0 {
            return Ok(ControlFlow::Break(()));
        }
        if record.selected && !limited {
            while let Some(saved) = self.pending.pop_front() {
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
            if self.pending.len() == self.before {
                self.pending.pop_front();
            }
            self.pending.push_back(SavedRecord {
                line: record.line,
                offset: record.offset,
                bytes: record.bytes.to_vec(),
                matches: record.matches.to_vec(),
            });
        }
        Ok(if self.remaining == 0 && self.limit.is_some_and(|limit| self.selected >= limit) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        })
    }
}
