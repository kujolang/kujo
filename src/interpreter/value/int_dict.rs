//! Keep sparse integers inline. A bucket never reserves space for the
//! largest runtime value. The same table and hasher serve mixed dictionaries,
//! so changing a value's type does not rebuild or reorder the map.
use super::{BuildHasherDefault, HashMap, NoHashHasher, Value};
use std::sync::OnceLock;

type Table = HashMap<i64, Cell, BuildHasherDefault<NoHashHasher<i64>>>;

// A borrowed &Value needs stable storage. Only materialize a box for such
// borrows or for non-integers. Once present, the box is authoritative,
// including after mutation through get_mut. Ordinary VM reads take copies.
#[derive(Debug)]
struct Cell {
    integer: i64,
    boxed: OnceLock<Box<Value>>,
}

impl Cell {
    fn new(value: Value) -> Self {
        match value {
            Value::Int(integer) => Self { integer, boxed: OnceLock::new() },
            other => Self { integer: 0, boxed: OnceLock::from(Box::new(other)) },
        }
    }

    fn borrow(&self) -> &Value {
        self.boxed.get_or_init(|| Box::new(Value::Int(self.integer)))
    }

    fn copy_value(&self) -> Value {
        match self.boxed.get() {
            Some(v) => (**v).clone(),
            None => Value::Int(self.integer),
        }
    }

    fn into_value(self) -> Value {
        match self.boxed.into_inner() {
            Some(v) => *v,
            None => Value::Int(self.integer),
        }
    }
}

impl Clone for Cell {
    fn clone(&self) -> Self {
        Self::new(self.copy_value())
    }
}

/// Integer-keyed dictionary with compact scalar storage.
#[derive(Clone, Debug, Default)]
pub struct IntDictMap(Table);

impl IntDictMap {
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn reserve(&mut self, n: usize) {
        self.0.reserve(n)
    }
    pub fn contains_key(&self, key: &i64) -> bool {
        self.0.contains_key(key)
    }
    pub fn get(&self, key: &i64) -> Option<&Value> {
        self.0.get(key).map(Cell::borrow)
    }
    pub fn get_mut(&mut self, key: &i64) -> Option<&mut Value> {
        let cell = self.0.get_mut(key)?;
        cell.borrow();
        cell.boxed.get_mut().map(Box::as_mut)
    }
    pub(crate) fn get_int(&self, key: &i64) -> Option<i64> {
        let v = self.0.get(key)?;
        match v.boxed.get() {
            None => Some(v.integer),
            Some(value) => match value.as_ref() {
                Value::Int(n) => Some(*n),
                _ => None,
            },
        }
    }
    pub(super) fn same_entries(&self, other: &Self) -> bool {
        self.len() == other.len()
            && self.0.iter().all(|(k, v)| {
                other.0.get(k).is_some_and(|rhs| match (v.boxed.get(), rhs.boxed.get()) {
                    (None, None) => v.integer == rhs.integer,
                    (a, b) => Value::equals(
                        a.map(Box::as_ref).unwrap_or(&Value::Int(v.integer)),
                        b.map(Box::as_ref).unwrap_or(&Value::Int(rhs.integer)),
                    ),
                })
            })
    }
    pub(crate) fn get_cloned(&self, key: &i64) -> Option<Value> {
        self.0.get(key).map(Cell::copy_value)
    }
    pub(crate) fn insert_int(&mut self, key: i64, integer: i64) {
        self.0.insert(key, Cell { integer, boxed: OnceLock::new() });
    }
    pub fn insert(&mut self, key: i64, value: Value) -> Option<Value> {
        self.0.insert(key, Cell::new(value)).map(Cell::into_value)
    }
    pub(crate) fn discard(&mut self, key: &i64) {
        self.0.remove(key);
    }
    pub fn remove(&mut self, key: &i64) -> Option<Value> {
        self.0.remove(key).map(Cell::into_value)
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&i64, &Value)> {
        self.0.iter().map(|(k, v)| (k, v.borrow()))
    }
    pub fn values(&self) -> impl ExactSizeIterator<Item = &Value> {
        self.0.values().map(Cell::borrow)
    }
    pub fn keys(&self) -> impl ExactSizeIterator<Item = &i64> {
        self.0.keys()
    }
}
impl FromIterator<(i64, Value)> for IntDictMap {
    fn from_iter<I: IntoIterator<Item = (i64, Value)>>(iter: I) -> Self {
        Self(iter.into_iter().map(|(k, v)| (k, Cell::new(v))).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_reads_keep_buckets_compact_and_borrowed_updates_survive() {
        assert!(std::mem::size_of::<Cell>() < std::mem::size_of::<Value>());
        let mut map = IntDictMap::default();
        for key in [i64::MIN, -3, 0, i64::MAX] {
            map.insert(key, Value::Int(key));
            assert!(matches!(map.get_cloned(&key),Some(Value::Int(n)) if n==key));
            assert_eq!(map.get_int(&key), Some(key));
        }
        let copy = map.clone();
        assert!(copy.same_entries(&map));
        assert!(map.0.values().all(|v| v.boxed.get().is_none()));
        let key = i64::MIN;
        assert!(matches!(map.get(&key), Some(Value::Int(i64::MIN))));
        *map.get_mut(&key).unwrap() = Value::Bool(true);
        assert_eq!(map.get_int(&key), None);
        assert!(!copy.same_entries(&map));
        assert_eq!(copy.get_int(&key), Some(key));
        assert!(matches!(map.insert(key, Value::Null), Some(Value::Bool(true))));
        *map.get_mut(&key).unwrap() = Value::Int(42);
        assert_eq!(map.get_int(&key), Some(42));
        assert!(matches!(map.remove(&key), Some(Value::Int(42))));
        assert!(!map.contains_key(&key));
    }
}
