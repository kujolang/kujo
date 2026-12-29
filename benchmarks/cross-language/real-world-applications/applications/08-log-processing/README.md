# Mixed log rollup

Use case.prepare(path, 10000000, 1) in a new scratch directory.
Run `python3 /absolute/path/main.py` or `kujo run /absolute/path/main.kujo`
there. Both use only stock runtimes and local reads and writes.

Use 10 MB, 100 MB and 1 GB decimal, in alternating one MB JSONL
and text shards of 500-byte padded records. Stream by shard in Kujo
(read_lines is capped at 8 MiB), by line in Python. Input fields are UTC
timestamp, severity, synthetic address, status and UTF-8 message.
Count broken records. Match ERROR categories with config.json pattern
(timeout|denied). Group matches by IP, status, HH:MM UTC on the fixed
fixture day and first message word. Output lines, counts and top five
IP keys as JSON and top frequencies in report.txt. Break ties by ascending
key. case.validate checks every bucket and ordering by position.

Controller measures process elapsed and bytes, without cache eviction.
Changing the pattern to absent or denied exercises no or sparse matches
outside the default oracle. No single-file gigabyte or cold-cache claim.
