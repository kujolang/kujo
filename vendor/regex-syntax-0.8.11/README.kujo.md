# regex-syntax in Kujo

Based on crates.io regex-syntax 0.8.11 (crate SHA-256
`d6f6ff9a378485b298a5286656da665ba74413d36db0979633275d2e708145d4`),
licensed under MIT or Apache-2.0. The upstream generated Unicode tables
are unchanged.

The compiler builds the simple case folding table from the upstream
data as one array of Unicode scalars and one array of keys with offsets.
The runtime lookup keeps its existing binary search and sequential cursor
and returns slices of the static scalar array. The original per-key
pointers are used at compile time only.

Unicode property names and property-value aliases use the original sorted
tables at compile time to build a name blob and offset arrays. Lookups retain
their binary search and return the same canonical property strings.
