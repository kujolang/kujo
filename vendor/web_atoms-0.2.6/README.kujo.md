# web_atoms in Kujo

Based on crates.io web_atoms 0.2.6 (crate SHA-256
`ba8b815c1b593dc0baf78dd0f4fc8fdb2de53198fb1163738093e9a311c33fb3`),
licensed under MIT or Apache-2.0. The entity list, generated atom names and
license files come from that release.

Build the same entity table and perfect hash, then store entity names as
offsets into one string in the executable. Materialize the normal PHF map
on demand in a process-wide `LazyLock`. The HTML tokenizer still performs
the same map lookup after initialization. This avoids thousands of dynamic
loader relocations for commands that never parse entity references.
