# Rejected cross-architecture experiment

These two campaigns measured 554f25fc before restricting constant-size
cycles to ARM64. Each JSON file records 36 rotated triples of historical
main, XII and trial measurements. The archive indexes preserve upstream
digests. Each ratio is the paired median of warm trial / XII elapsed
time from phase12/compare.kujo. Lower is better.

| Host | [First](50698165947/) | [Repeat](50698170645/) |
|---|---:|---:|
| Linux x64 | 1.356 | 1.358 |
| Linux ARM64 | 0.824 | 0.770 |
| Intel Mac | 1.102 | 1.102 |
| Apple Silicon | 0.705 | 0.712 |
| Windows x64 | 1.441 | 1.440 |

Both intervals excluded 1 for every host. The x64 losses outweighed
the isolated kernel results. The new qualification uses 274dfea6.
