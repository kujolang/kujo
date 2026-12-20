# Intel engineering controls

These runs exercise diagnostic tools. They do not enter any production
gate. Both binaries predate Phase VII. The local launch campaign used
the prior Phase V and VI controls from the Phase VI engineering worktree.
The residency campaign used the same Phase VI executable in both slots.
Toolchain, page cache and background work differ from hosted release runs.

The 100 startup pairs returned 58.273 → 57.333 ms, median paired ratio
0.992 with bootstrap interval 0.969–1.005. The p95 ratio was 1.034.
For check, 63.378 → 60.169 ms with paired ratio 0.964 and interval
0.953–0.975. The identical candidate startup p95 ratio was 1.042.
These observations cannot establish a Phase VII startup fix.

In both automatic children, the first call brought in 3,346,432 bytes
of main executable text. The observed live heap delta was 8,272 bytes
and resident stack delta was 143,360 bytes. From call 1 to 1,000, main
text increased by 4,096 bytes and heap by 672. A separate trace reported
one 200-byte emitted worker. Do not equate emitted code with the pages
touched to generate it or sum overlapping memory counters.
