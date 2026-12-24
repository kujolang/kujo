# Kujo Speed Race

[Watch the 22.5-second film](Speed-Race.mp4) · [Exact lane values](race.json) · [Reusable skill](https://github.com/kujolang/kujo-skills/tree/f7a4bbe46f9b39d52f025bedf2bed2516b177883/skills/kujo-speed-race)

Each square logo tile travels at a speed proportional to the reciprocal of its command's measured wall time. All lanes accelerate together. A tile reaching the end reverses direction. Read speed across each scene, since a still frame cannot establish rank.

## What was measured

The [December 22, 2026 comparison](https://github.com/kujolang/kujo/blob/4912b50864377d5169cd7be9298d668b5d385b51/docs/find/evidence/blood-1.11.0/README.md) includes two separate Linux runners. Each race uses the published Blood runner only, with warm caches and one thread. These three examples favor Kujo.

| Selected workload | Kujo | Blood | Rust tools | GNU | Blood time / Kujo time |
|---|---:|---:|---:|---:|---:|
| Count 320,000 matching lines in 17,281,248 bytes | 2.216 ms | 6.334 ms | 10.793 ms | 7.765 ms | 2.86× |
| 10,000 fixed patterns against 64 bytes | 2.032 ms | 9.498 ms | 21.826 ms | 6.978 ms | 4.67× |
| List all files in a generated million-file tree | 242.160 ms | 345.915 ms | 535.664 ms | 343.136 ms | 1.43× |

Search compares kujo grep, bgrep 0.1.9, ripgrep 16.0.0 and GNU grep 3.11. Each value is the median of three pass medians with 11 measurements each. Discovery compares kujo find, bfd 0.1.5, fd 10.5.2 and GNU find using three warm runs. Kujo 1.11.0 includes native Rust code. These are command-level measurements on specific inputs.

## Reuse

Extract the [raw archive](https://github.com/kujolang/kujo/raw/4912b50864377d5169cd7be9298d668b5d385b51/docs/find/evidence/blood-1.11.0/results.tar.gz) and follow the linked skill to verify or replace the dataset. This edit uses the Grid Rush instrumental. The [motion reference](https://x.com/tomaxxing/status/2135860926079549757) is silent.

[Logo sources and credits](https://github.com/kujolang/kujo-skills/blob/f7a4bbe46f9b39d52f025bedf2bed2516b177883/skills/kujo-speed-race/assets/marks.md) include the monochrome rendition of Blood’s favicon and A Bold GNU Head by Aurélio A. Heckert, © 2003 Free Software Foundation, Inc., [CC BY-SA 2.0](https://creativecommons.org/licenses/by-sa/2.0/).
