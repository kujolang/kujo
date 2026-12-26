# First input path comparison

[Workflow 51491750771](https://github.com/kujolang/kujo/actions/runs/51491750771)
built 9d447747. All hosted binaries matched locally compiled executables
byte for byte. The unmodified ten comparisons recorded 9/10 on Intel Xeon
Platinum 8573C (1), 10/10 on AMD EPYC 7763 (2), and 7/10 on Intel Xeon
6975P-C (3). All four losses came from grep.

Each hosted-io file contains 18 repeated comparisons on the same host.
Columns are the same scanner with buffered reads forced, mapped input
forced and the installed GNU grep. Mapping lowered median time 11.9–13.9%
in job 1 and 10.1–10.8% in job 3. It raised median time 26.2–29.9% in
job 2. These observations informed the next experiment. Performance across
different runner allocations also depends on load and memory bandwidth.
