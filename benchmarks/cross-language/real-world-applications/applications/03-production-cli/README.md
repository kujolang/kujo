# Tree inventory

From this directory run `KUJO_BIN=/absolute/path/kujo python3 -B test_cache.py`
for both standard runtimes. It uses case.prepare in fresh directories.
For manual use put config.json with root, include and exclude regexes
and a boolean cache in a writable directory. Run either
`kujo run /path/main.kujo -- scan` or `python3 /path/main.py scan`.
Replace scan with report for text, help or version for metadata. Scan and
report take optional --no-cache and root override. Exit 0 on success,
2 with JSON diagnostic for bad commands or missing roots.

Walk regular files in trusted readable trees without following links.
Sort by relative path and export SHA-256, path and size to files.csv.
Summarize file count, total and maximum bytes, extension counts,
duplicates beyond first digest and cache hits. Cache by path, byte
length and modified second in cache.json. Same-size changes within a
second require --no-cache. Use stable trees, UTF-8 names, matching
extensions and unique output directories. Permission races are outside
the comparison. Large cache reloads can exceed Kujo's read limit.

Controller measures a fresh scan with cache creation at 1k/10k/100k files.
case.validate checks every CSV and cache entry and summary. Select --profile rescan for incremental scans.
Metadata commands have correctness checks only.
