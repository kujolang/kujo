//! Store Unicode aliases in one read-only byte table with compact offsets.

use super::{NameSpan, PropertyValues};
use crate::unicode_tables::property_names::PROPERTY_NAMES;
use crate::unicode_tables::property_values::PROPERTY_VALUES;

type Aliases = &'static [(&'static str, &'static str)];
const GROUP_COUNT: usize = PROPERTY_VALUES.len() + 1;
const EMPTY: NameSpan = NameSpan { start: 0, end: 0 };

// Property names occupy the first group. The remaining groups preserve the
// generated order so property and alias lookups can still use binary search.
const fn input(index: usize) -> (&'static str, Aliases) {
    if index == 0 {
        ("", PROPERTY_NAMES)
    } else {
        PROPERTY_VALUES[index - 1]
    }
}

const fn dimensions() -> (usize, usize) {
    let mut aliases = 0;
    let mut bytes = 0;
    let mut index = 0;
    while index < GROUP_COUNT {
        let (name, pairs) = input(index);
        bytes += name.len();
        aliases += pairs.len();
        let mut pair = 0;
        while pair < pairs.len() {
            bytes += pairs[pair].0.len() + pairs[pair].1.len();
            pair += 1;
        }
        index += 1;
    }
    (aliases, bytes)
}

#[derive(Clone, Copy)]
struct Group {
    name: NameSpan,
    start: u16,
    end: u16,
}

impl Group {
    fn values(self) -> PropertyValues {
        PropertyValues {
            names: &PACKED.names,
            aliases: &PACKED.aliases[usize::from(self.start)..usize::from(self.end)],
        }
    }
}

struct Packed {
    groups: [Group; GROUP_COUNT],
    aliases: [(NameSpan, NameSpan); dimensions().0],
    names: [u8; dimensions().1],
}

const fn pack() -> Packed {
    let (count, bytes) = dimensions();
    assert!(count <= u16::MAX as usize && bytes <= u16::MAX as usize);
    let mut table = Packed {
        groups: [Group { name: EMPTY, start: 0, end: 0 }; GROUP_COUNT],
        aliases: [(EMPTY, EMPTY); dimensions().0],
        names: [0; dimensions().1],
    };
    let mut group = 0;
    let mut offset = 0;
    let mut entry = 0;
    while group < GROUP_COUNT {
        let (name, pairs) = input(group);
        let name_start = offset;
        let mut byte = 0;
        while byte < name.len() {
            table.names[offset] = name.as_bytes()[byte];
            offset += 1;
            byte += 1;
        }
        let name = NameSpan { start: name_start as u16, end: offset as u16 };
        let start = entry;
        let mut index = 0;
        while index < pairs.len() {
            let (key, value) = pairs[index];
            let key_start = offset;
            byte = 0;
            while byte < key.len() {
                table.names[offset] = key.as_bytes()[byte];
                offset += 1;
                byte += 1;
            }
            let key = NameSpan { start: key_start as u16, end: offset as u16 };
            let value_start = offset;
            byte = 0;
            while byte < value.len() {
                table.names[offset] = value.as_bytes()[byte];
                offset += 1;
                byte += 1;
            }
            let value = NameSpan { start: value_start as u16, end: offset as u16 };
            table.aliases[entry] = (key, value);
            entry += 1;
            index += 1;
        }
        table.groups[group] =
            Group { name, start: start as u16, end: entry as u16 };
        group += 1;
    }
    table
}

static PACKED: Packed = pack();

pub(super) fn property_names() -> PropertyValues {
    PACKED.groups[0].values()
}

pub(super) fn property_values(name: &str) -> Option<PropertyValues> {
    let groups = &PACKED.groups[1..];
    groups
        .binary_search_by(|group| group.name.bytes(&PACKED.names).cmp(name.as_bytes()))
        .ok()
        .map(|index| groups[index].values())
}

#[cfg(test)]
#[test]
fn preserves_all_property_names_and_value_aliases() {
    use super::canonical_value;
    for &(name, expected) in PROPERTY_NAMES {
        assert_eq!(canonical_value(property_names(), name), Some(expected));
    }
    for &(property, aliases) in PROPERTY_VALUES {
        assert_eq!(property_values(property).unwrap().aliases.len(), aliases.len());
        for &(name, expected) in aliases {
            let values = property_values(property).unwrap();
            assert_eq!(canonical_value(values, name), Some(expected));
        }
    }
    assert!(property_values("").is_none());
    assert!(canonical_value(property_names(), "notaproperty").is_none());
}
