# Cat follow-up · 5e40da84

[GitHub Actions 51489169328](https://github.com/kujolang/kujo/actions/runs/51489169328)
and a separate Lima Linux guest produced identical 16,746-byte Kujo cat executables.
Each passed 612 boundary comparisons and 174 CLI cases with four separate identity checks.
The full GNU ledgers in the parent folder still cover de182097.

## Original workload

The original-*.json files preserve all ten replicate.py rows against 9961b8dd and GNU.
16 MiB cat used 9.5% / 13.1% less median time on GitHub and 9.8% / 1.1% less locally
(file / redirected stdin). GitHub yielded 6/10 lower Kujo medians and Lima 10/10.
All four GitHub grep medians increased relative to GNU despite identical grep hashes
to the previous run. Cross-host wins vary. Both cat implementations can use Linux
copy_file_range. The direct comparisons below show no reliable raw improvement over de182097.

## Additional workloads

Run cat_edges.py CANDIDATE_DIR and cat_trials.py PREVIOUS_DIR CANDIDATE_DIR with
Python 3 on AVX2 Linux. The independent harness measures spawn through exit on one
CPU with /dev/shm input and output. It checks output hashes outside timing and
cycles through every launch order three times after warmup. hosted.json and local.json
contain raw nanoseconds ordered by columns. Paired wins compare the candidate to
de182097 then GNU. Redirected stdin is a regular file. These are warm synthetic
measurements with no physical disk or pipe throughput claim.

Across both hosts and input modes the 1 MiB tests used 72.9–75.4% less median
time than GNU for -T, 54.7–58.1% less for -s and 27.3–39.8% less for -n.
Sparse tabs and blank lines favor copying spans. Line numbering uses 64-byte lines.
