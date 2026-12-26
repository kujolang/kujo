# First compact build

[427659ca](https://github.com/kujolang/kujo/actions/runs/51499175940)
produced a 91,173-byte grep. All three hosted jobs had ten lower medians
than GNU, but ten of twelve grep medians took longer than the preceding
Kujo build in paired measurements. That prompted a second build with
vector delimiter searches and single-copy output. The primary results
in the parent directory use only the second build.

This directory retains all three hosted timing sets, the one local timing
set completed before the revision (no local forced-I/O run), and the local
test results. See the linked Actions run for the upstream jobs. The
hosted CPUs in matrix order were EPYC 7763, 9V45 and 9V74. The local
Intel host was running other work during these trials.
