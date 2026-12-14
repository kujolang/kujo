//! Store Unicode class names and ranges without pointers for each property.

type Range = (char, char);

pub(crate) struct RangeTable {
    pub(crate) names: &'static str,
    pub(crate) ranges: &'static [Range],
    pub(crate) entries: &'static [Entry],
}

#[derive(Clone, Copy)]
pub(crate) struct Entry {
    name_start: u16,
    name_end: u16,
    range_start: u32,
    range_end: u32,
}

impl RangeTable {
    pub(crate) fn get(&self, name: &str) -> Option<&'static [Range]> {
        let index = self
            .entries
            .binary_search_by(|entry| {
                self.names.as_bytes()[entry.name_start as usize..entry.name_end as usize]
                    .cmp(name.as_bytes())
            })
            .ok()?;
        let entry = self.entries[index];
        Some(&self.ranges[entry.range_start as usize..entry.range_end as usize])
    }
}

pub(crate) const fn entries<const N: usize>(source: [(&str, &[Range]); N]) -> [Entry; N] {
    let mut output = [Entry {
        name_start: 0,
        name_end: 0,
        range_start: 0,
        range_end: 0,
    }; N];
    let mut name = 0;
    let mut range = 0;
    let mut i = 0;
    while i < N {
        let name_end = name + source[i].0.len();
        let range_end = range + source[i].1.len();
        assert!(name_end <= u16::MAX as usize && range_end <= u32::MAX as usize);
        output[i] = Entry {
            name_start: name as u16,
            name_end: name_end as u16,
            range_start: range as u32,
            range_end: range_end as u32,
        };
        name = name_end;
        range = range_end;
        i += 1;
    }
    output
}

pub(crate) const fn ranges<const N: usize>(source: &[&[Range]]) -> [Range; N] {
    let mut output = [('\0', '\0'); N];
    let mut index = 0;
    let mut i = 0;
    while i < source.len() {
        let mut j = 0;
        while j < source[i].len() {
            output[index] = source[i][j];
            index += 1;
            j += 1;
        }
        i += 1;
    }
    assert!(index == N);
    output
}

macro_rules! range_table {
    ($(($name:literal, $ranges:ident),)+) => {
        pub(crate) const BY_NAME: super::range_table::RangeTable = {
            static RANGES: [(char, char); 0 $(+ $ranges.len())+] =
                super::range_table::ranges(&[$($ranges),+]);
            super::range_table::RangeTable {
                names: concat!($($name),+),
                ranges: &RANGES,
                entries: &super::range_table::entries([$(($name, $ranges)),+]),
            }
        };

        #[cfg(test)]
        #[test]
        fn packed_ranges_match_all_generated_classes() {
            $(assert_eq!(BY_NAME.get($name), Some($ranges));)+
            assert_eq!(BY_NAME.get("unknown property"), None);
        }
    };
}
pub(crate) use range_table;
