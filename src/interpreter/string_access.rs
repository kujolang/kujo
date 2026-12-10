//! Bounded, non-owning metadata for immutable string allocations. Arc::make_mut
//! dissociates weak references before mutation, so cached lengths cannot go stale.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::{Arc, Weak};

const CAPACITY: usize = 64;
const MAX_CHECKPOINTS: usize = 256;
const MIN_CHECKPOINT_STRIDE: usize = 64;

enum Checkpoints {
    Unindexed { scanned: usize },
    Indexed { stride: usize, offsets: Vec<usize> },
}

struct Entry {
    key: Weak<String>,
    len: usize,
    checkpoints: Checkpoints,
}

impl Entry {
    fn suffix<'a>(&mut self, text: &'a str, index: usize) -> Option<&'a str> {
        if index > self.len {
            return None;
        }
        if index == self.len {
            return Some(&text[text.len()..]);
        }
        if self.len == text.len() {
            return Some(&text[index..]);
        }
        let mut chars = text.chars();
        let mut skip = index;
        if index >= MIN_CHECKPOINT_STRIDE * 2 {
            // Amortize indexing against prefix scans already requested for
            // this allocation. A single lookup never builds checkpoints.
            match &self.checkpoints {
                Checkpoints::Unindexed { scanned } if scanned + index >= self.len => {
                    let stride = self.len.div_ceil(MAX_CHECKPOINTS).max(MIN_CHECKPOINT_STRIDE);
                    let mut offsets = Vec::with_capacity(self.len.div_ceil(stride));
                    offsets.extend(text.char_indices().step_by(stride).map(|(offset, _)| offset));
                    self.checkpoints = Checkpoints::Indexed { stride, offsets };
                }
                Checkpoints::Unindexed { scanned } => {
                    self.checkpoints = Checkpoints::Unindexed { scanned: scanned + index };
                }
                Checkpoints::Indexed { .. } => {}
            }
            if let Checkpoints::Indexed { stride, offsets } = &self.checkpoints {
                chars = text[offsets[index / stride]..].chars();
                skip %= stride;
            }
        }
        if skip > 0 {
            chars.nth(skip - 1)?;
        }
        Some(chars.as_str())
    }
}

#[derive(Default)]
struct Cache {
    entries: VecDeque<Entry>,
    #[cfg(test)]
    scans: usize,
}
impl Cache {
    fn entry(&mut self, text: &Arc<String>) -> &mut Entry {
        if let Some(index) =
            self.entries.iter().position(|entry| entry.key.as_ptr() == Arc::as_ptr(text))
        {
            if index != 0 {
                let entry = self.entries.remove(index).unwrap();
                self.entries.push_front(entry);
            }
            return &mut self.entries[0];
        }
        let len = text.chars().count();
        #[cfg(test)]
        {
            self.scans += 1;
        }
        if self.entries.len() == CAPACITY {
            self.entries.pop_back();
        }
        self.entries.push_front(Entry {
            key: Arc::downgrade(text),
            len,
            checkpoints: Checkpoints::Unindexed { scanned: 0 },
        });
        &mut self.entries[0]
    }
}
thread_local! { static CACHE: RefCell<Cache> = RefCell::new(Cache::default()); }

pub(crate) fn len(text: &Arc<String>) -> usize {
    // Short strings are cheaper to scan than to put into the metadata cache.
    if text.len() <= 32 {
        text.chars().count()
    } else {
        CACHE.with(|cache| cache.borrow_mut().entry(text).len)
    }
}

pub(crate) fn char_at(text: &Arc<String>, index: i64) -> Option<char> {
    let resolve_index = |count: usize| {
        let index = if index < 0 { (count as i64).checked_add(index)? } else { index };
        usize::try_from(index).ok()
    };
    if text.len() <= 32 {
        return text.chars().nth(resolve_index(text.chars().count())?);
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let entry = cache.entry(text);
        entry.suffix(text, resolve_index(entry.len)?)?.chars().next()
    })
}

pub(crate) fn char_at_nonnegative(text: &Arc<String>, index: usize) -> Option<char> {
    if index >= text.len() {
        None
    } else if index >= (text.len() / 8).max(MIN_CHECKPOINT_STRIDE * 2) {
        // UTF-8 can use four bytes per scalar. This threshold includes deep
        // lookups even when the entire string uses four-byte scalars.
        char_at(text, index as i64)
    } else {
        text.chars().nth(index)
    }
}

pub(crate) fn substring(text: &Arc<String>, start: usize, end: usize) -> String {
    if text.len() <= 32 {
        return text.chars().skip(start).take(end.saturating_sub(start)).collect();
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let entry = cache.entry(text);
        let start = start.min(entry.len);
        let end = end.min(entry.len);
        if entry.len == text.len() {
            return text[start..end].to_owned();
        }
        let suffix = entry.suffix(text, start).expect("clamped character offset");
        if end == entry.len {
            return suffix.to_owned();
        }
        let end_byte = suffix
            .char_indices()
            .nth(end.saturating_sub(start))
            .map_or(suffix.len(), |(offset, _)| offset);
        suffix[..end_byte].to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_allocations_scan_once_and_mutation_invalidates_without_retention() {
        let mut cache = Cache::default();
        let mut text = Arc::new("a".repeat(100));
        for _ in 0..100 {
            assert_eq!(cache.entry(&text).len, 100);
        }
        assert_eq!(cache.scans, 1);
        let alias = text.clone();
        Arc::make_mut(&mut text).push('é');
        assert_eq!(cache.entry(&text).len, 101);
        assert_eq!(cache.entry(&alias).len, 100);
        drop(alias);
        Arc::make_mut(&mut text).push('🙂');
        assert_eq!(cache.entry(&text).len, 102);
        assert_eq!(cache.scans, 3);
        drop(text);
        assert!(cache.entries.iter().all(|entry| entry.key.upgrade().is_none()));
        for _ in 0..100 {
            cache.entry(&Arc::new("x".repeat(100)));
        }
        assert_eq!(cache.entries.len(), CAPACITY);
    }

    #[test]
    fn repeated_unicode_lookups_are_bounded_and_follow_arc_mutation() {
        let mut text = Arc::new("aé🙂漢\u{301}".repeat(4000));
        let expected: Vec<char> = text.chars().collect();
        for index in [128, 127, 129, 10001, 19999, 20000] {
            assert_eq!(char_at(&text, index as i64), expected.get(index).copied());
        }
        assert_eq!(char_at(&text, -1), expected.last().copied());
        assert_eq!(char_at_nonnegative(&text, 15000), Some('a'));
        assert_eq!(substring(&text, 9998, 10003), "漢\u{301}aé🙂");
        assert_eq!(substring(&text, 19998, usize::MAX), "漢\u{301}");
        assert!(substring(&text, usize::MAX, usize::MAX).is_empty());
        CACHE.with(|cache| {
            let cache = cache.borrow();
            let Checkpoints::Indexed { offsets, .. } = &cache.entries[0].checkpoints else {
                panic!("repeated Unicode indexing should create checkpoints");
            };
            assert!(offsets.len() <= MAX_CHECKPOINTS);
        });
        Arc::make_mut(&mut text).insert(0, '🦀');
        assert_eq!(char_at(&text, 0), Some('🦀'));
        assert_eq!(char_at(&text, 10001), Some('a'));
    }
}
