# Settlement and log processing experiments

These source alternatives use the unchanged [settlement](../../applications/02-etl-pipeline/README.md)
and [log](../../applications/08-log-processing/README.md) contracts, generators and
validators. Run the small correctness checks from the suite directory with
`python3 -B experiments/data/test_data.py`. The default Kujo path is the
worktree's target/release/kujo. Set KUJO_BIN for an alternate executable.
Each program runs in a fresh fixture directory with no arguments. Both use
standard libraries. Keep these separate from archived results and the first
Track C log attempt.

## 02 — Bind multiple orders per SQLite statement

Kujo reads up to 1,024 rows per page and flattens 128 orders into 768 bound
values. SQLite's temporary tables hold indexed customer and product catalogs
and a page of incoming orders. The generated validity field checks ASCII
decimal units before filtering unpaid rows. Two temporary triggers record
invalid positions and resolve paid orders in sequence. An insert with a
conflicting primary key leaves the first sale intact. SQLite changes()
distinguishes those conflicts for the duplicate report. An autoincrement
sequence keeps zero-based positions continuous across pages and files.
Missing catalog entries fail the sale's NOT NULL constraints. A single
transaction still covers the import. Temporary rows are cleared per page.
The memory profile retains all source pages before importing.

This moves joins and record routing into SQLite to reduce VM calls at the
cost of temporary writes, more complex SQL and per-row trigger work.
The Python alternative retains its direct catalog dictionaries and uses a
reusable cursor, local bindings, a fixed-width date slice and a single
summary serialization. Both preserve integer cents, explicit transaction
commit and SQLite durability. The contract assumes six string fields,
nonnegative integer IDs, fixed-format timestamps and trusted catalog types.
Short JSONL arrays count as invalid. Corrupt transport syntax remains fatal.

## 08 — Filter by severity and batch frequency tables

Kujo reads a single shard, counts line endings (including a final
unterminated record), then scans for complete non-error rows of common
levels. Only simple five-string JSON arrays with no escapes can bypass the
general decoder. A conservative text expression requires at least five
fields. All other records go through normal decoding, including malformed
rows, unfamiliar severity levels and escaped values. Matches use the
configured regex, followed by four native count_by passes over the hits.
Only distinct frequencies need to be merged per shard.

This adds a whole-shard scan, regex compilation and a temporary list of
hits. The prospective savings depend on selectivity, field diversity and
the fraction of simple records. The Python alternative uses a bound
decoder and matcher, function locals, bounded splitting for text, UTC
slicing and a defaultdict. Both preserve lexicographic tie-breaking.
The original one-MB sharded format and plain-text single-space field
contract apply. These experiments do not claim arbitrary file sizes,
new runtime features or any measured improvement on their own.
