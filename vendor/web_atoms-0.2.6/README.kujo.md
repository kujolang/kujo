# web_atoms in Kujo

Based on crates.io web_atoms 0.2.6 (crate SHA-256
`ba8b815c1b593dc0baf78dd0f4fc8fdb2de53198fb1163738093e9a311c33fb3`),
licensed under MIT or Apache-2.0. The entity list, generated atom names and
license files come from that release.

Build the same entity table and perfect hash, then store entity names as
offsets into one string in the executable. The tokenizer's lookup uses the
original PHF hash and checks the packed key directly. The standard PHF map
remains available on demand to use its remaining operations. This keeps
entity lookup allocation-free and avoids thousands of loader relocations.
