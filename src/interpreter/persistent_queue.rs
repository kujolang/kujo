//! Immutable shared queue spines. Updating a queue never edits another value.
use super::Value;
use std::sync::{Arc, OnceLock};

type Link = Option<Arc<Node>>;
struct Node {
    value: Arc<Value>,
    value_depth: usize,
    next: Link,
    len: usize,
    max_depth: usize,
    reversed: OnceLock<Link>,
}
impl Node {
    fn prepend(value: Value, next: Link) -> Arc<Self> {
        let depth = Value::nesting_depth(&value);
        Self::prepend_shared(Arc::new(value), depth, next)
    }
    fn prepend_shared(value: Arc<Value>, depth: usize, next: Link) -> Arc<Self> {
        Arc::new(Self {
            len: 1 + next.as_ref().map_or(0, |n| n.len),
            max_depth: depth.max(next.as_ref().map_or(0, |n| n.max_depth)),
            value,
            value_depth: depth,
            next,
            reversed: OnceLock::new(),
        })
    }
    fn reversed(head: &Arc<Self>) -> Link {
        head.reversed
            .get_or_init(|| {
                let mut out = None;
                let mut cursor = Some(head.as_ref());
                while let Some(node) = cursor {
                    out =
                        Some(Self::prepend_shared(Arc::clone(&node.value), node.value_depth, out));
                    cursor = node.next.as_deref();
                }
                out
            })
            .clone()
    }
}
impl Drop for Node {
    fn drop(&mut self) {
        // Releasing a long unique spine must not recurse once per queue item.
        let mut next = self.next.take();
        // Consume each reference atomically. With try_unwrap, two concurrent
        // releasers can both fail and the final Err drop reenters Node::drop.
        while let Some(mut node) = next.and_then(Arc::into_inner) {
            next = node.next.take();
        }
    }
}

#[derive(Clone, Default)]
pub struct PersistentQueue {
    front: Link,
    rear: Link,
}
impl PersistentQueue {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.front.as_ref().map_or(0, |n| n.len) + self.rear.as_ref().map_or(0, |n| n.len)
    }
    pub fn is_empty(&self) -> bool {
        self.front.is_none()
    }
    pub fn front(&self) -> Option<&Value> {
        self.front.as_ref().map(|n| n.value.as_ref())
    }
    pub fn push_back(&mut self, value: Value) {
        if self.front.is_none() {
            self.front = Some(Node::prepend(value, None));
        } else {
            self.rear = Some(Node::prepend(value, self.rear.take()));
        }
    }
    pub fn pop_front(&mut self) -> Option<Value> {
        let head = self.front.take()?;
        let value = head.value.as_ref().clone();
        self.front = head.next.clone();
        if self.front.is_none() {
            self.front = self.rear.take().as_ref().and_then(Node::reversed);
        }
        Some(value)
    }
    pub(crate) fn nesting_depth(&self) -> usize {
        if self.is_empty() {
            0
        } else {
            1 + self
                .front
                .as_ref()
                .map_or(0, |n| n.max_depth)
                .max(self.rear.as_ref().map_or(0, |n| n.max_depth))
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &Value> {
        let forward = std::iter::successors(self.front.as_deref(), |n| n.next.as_deref())
            .map(|n| n.value.as_ref());
        let backward: Vec<_> = std::iter::successors(self.rear.as_deref(), |n| n.next.as_deref())
            .map(|n| n.value.as_ref())
            .collect();
        forward.chain(backward.into_iter().rev())
    }
}
impl FromIterator<Value> for PersistentQueue {
    fn from_iter<T: IntoIterator<Item = Value>>(items: T) -> Self {
        let mut queue = Self::new();
        for item in items {
            queue.push_back(item);
        }
        queue
    }
}
impl From<std::collections::VecDeque<Value>> for PersistentQueue {
    fn from(items: std::collections::VecDeque<Value>) -> Self {
        items.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clones_and_updates_share_spines_and_cached_reversals() {
        let q: PersistentQueue = (0..10_000).map(Value::Int).collect();
        let mut a = q.clone();
        assert!(Arc::ptr_eq(q.front.as_ref().unwrap(), a.front.as_ref().unwrap()));
        assert!(Arc::ptr_eq(q.rear.as_ref().unwrap(), a.rear.as_ref().unwrap()));
        a.push_back(Value::Int(10_000));
        assert!(Arc::ptr_eq(
            q.rear.as_ref().unwrap(),
            a.rear.as_ref().unwrap().next.as_ref().unwrap()
        ));
        let mut b = q.clone();
        let mut c = q.clone();
        assert!(matches!(b.pop_front(), Some(Value::Int(0))));
        c.pop_front();
        assert!(Arc::ptr_eq(b.front.as_ref().unwrap(), c.front.as_ref().unwrap()));
        assert_eq!(q.len(), 10_000);
        assert_eq!(a.len(), 10_001);
        assert_eq!(b.nesting_depth(), 1);
        let mut visits = 0;
        assert_eq!(Value::walk_nesting_depth(&Value::Queue(q.clone()), || visits += 1), 1);
        assert_eq!(visits, 1, "queue validation scanned its elements");
        for i in 1..10_000 {
            assert!(matches!(b.pop_front(), Some(Value::Int(n)) if n == i));
        }
        assert!(b.pop_front().is_none());
    }
    #[test]
    fn long_spines_drop_without_recursive_stack_growth() {
        let q: PersistentQueue = (0..100_000).map(Value::Int).collect();
        drop(q);
    }

    #[test]
    fn concurrent_drops_release_shared_suffix_on_small_stacks() {
        let suffix: PersistentStack = (0..40_000).map(Value::Int).collect();
        let tail = Arc::downgrade(suffix.top.as_ref().unwrap());
        let mut left = suffix.clone();
        let mut right = suffix;
        left.push(Value::Int(-1));
        right.push(Value::Int(-2));
        let barrier = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            for stack in [left, right] {
                let barrier = &barrier;
                std::thread::Builder::new()
                    .stack_size(128 * 1024)
                    .spawn_scoped(scope, move || {
                        barrier.wait();
                        drop(stack);
                    })
                    .unwrap();
            }
        });
        assert!(tail.upgrade().is_none());
    }
    #[test]
    fn depth_metadata_tracks_removal_and_preserves_snapshots() {
        let mut q = PersistentQueue::new();
        q.push_back(Value::array(vec![Value::array(vec![Value::Int(0)])]));
        q.push_back(Value::Int(2));
        let copy = q.clone();
        assert_eq!(q.nesting_depth(), 3);
        q.pop_front();
        assert_eq!(q.nesting_depth(), 1);
        assert_eq!(copy.nesting_depth(), 3);
        q.pop_front();
        assert_eq!(q.nesting_depth(), 0);
    }
}

impl From<Vec<Value>> for PersistentQueue {
    fn from(items: Vec<Value>) -> Self {
        items.into_iter().collect()
    }
}
/// Persistent LIFO storage. Iteration remains bottom-to-top for the public
/// stack-to-array/debug contracts; push/pop/peek only touch the top link.
#[derive(Clone, Default)]
pub struct PersistentStack {
    top: Link,
}
impl PersistentStack {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn len(&self) -> usize {
        self.top.as_ref().map_or(0, |n| n.len)
    }
    pub fn is_empty(&self) -> bool {
        self.top.is_none()
    }
    pub fn last(&self) -> Option<&Value> {
        self.top.as_ref().map(|n| n.value.as_ref())
    }
    pub fn push(&mut self, value: Value) {
        self.top = Some(Node::prepend(value, self.top.take()));
    }
    pub fn pop(&mut self) -> Option<Value> {
        let head = self.top.take()?;
        self.top = head.next.clone();
        Some(head.value.as_ref().clone())
    }
    pub(crate) fn nesting_depth(&self) -> usize {
        self.top.as_ref().map_or(0, |n| n.max_depth + 1)
    }
    pub fn iter(&self) -> impl Iterator<Item = &Value> {
        let values: Vec<_> = std::iter::successors(self.top.as_deref(), |n| n.next.as_deref())
            .map(|n| n.value.as_ref())
            .collect();
        values.into_iter().rev()
    }
}
impl FromIterator<Value> for PersistentStack {
    fn from_iter<T: IntoIterator<Item = Value>>(items: T) -> Self {
        let mut stack = Self::new();
        for item in items {
            stack.push(item);
        }
        stack
    }
}
impl From<Vec<Value>> for PersistentStack {
    fn from(items: Vec<Value>) -> Self {
        items.into_iter().collect()
    }
}

#[cfg(test)]
mod stack_tests {
    use super::*;
    #[test]
    fn stack_updates_share_spines_preserve_depth_and_drop_iteratively() {
        let original: PersistentStack = (0..100_000).map(Value::Int).collect();
        let mut changed = original.clone();
        changed.push(Value::array(vec![Value::array(vec![Value::Int(7)])]));
        assert!(Arc::ptr_eq(
            original.top.as_ref().unwrap(),
            changed.top.as_ref().unwrap().next.as_ref().unwrap()
        ));
        assert_eq!(changed.nesting_depth(), 3);
        changed.pop();
        assert!(Arc::ptr_eq(original.top.as_ref().unwrap(), changed.top.as_ref().unwrap()));
        assert_eq!(changed.nesting_depth(), 1);
        assert_eq!(changed.iter().count(), 100_000);
        for i in (0..100_000).rev() {
            assert!(matches!(changed.pop(), Some(Value::Int(n)) if n == i));
        }
        assert!(changed.pop().is_none());
        assert_eq!(original.len(), 100_000);
        let value = Value::Stack(original);
        let mut visits = 0;
        assert_eq!(Value::walk_nesting_depth(&value, || visits += 1), 1);
        assert_eq!(visits, 1);
        drop(value);
    }
}
