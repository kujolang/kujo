# Order settlement

Run case.prepare(Path.cwd(), 10000, 1) from case.py in an empty scratch
directory. Then run either `kujo run /absolute/path/main.kujo` or
`python3 /absolute/path/main.py` in that directory. Both need only stock
runtimes with SQLite and read/write access. Use separate directories.

Process orders.csv (no header), then orders.jsonl (arrays). Six string
fields are transaction ID, customer and product keys, decimal units,
YYYY/MM/DDThh:mm:ss and status. Reject missing or malformed units first,
ignore unpaid transactions, join against trusted catalog.json and retain
the first paid transaction per ID. Persist integer cents, normalized day,
customer name and ID into sales.db, recording invalid and duplicate
positions in rejects. Export sales.csv by ascending ID. Return summary.json
on stdout with group totals and loaded/rejected counts. case.validate
reconstructs all rows and rejection reasons by position, independently of
the parser. Broken syntax and unknown catalog references are fatal.

Default bounded input uses the database for deduplication. Change catalog
mode from stream to memory before either invocation for full input retention.
Use 10k, 100k and 1M rows for process-level scaling. Larger runs need a
separate disk and oracle memory budget. Select --profile memory for full retention.

## Optional Track B

Use a separate CPython 3.10 environment for pandas, isolated from the
NumPy retrieval environment. From the suite directory on POSIX run

```sh
python3.10 -m venv /tmp/kujo-pandas
/tmp/kujo-pandas/bin/python -m pip install -r applications/02-etl-pipeline/requirements.txt
/tmp/kujo-pandas/bin/python campaign.py smoke --apps 02 --track B --out output/pandas
```

The comparison includes pandas import and DataFrame operations. Both
input readers use 4,096-row chunks. pandas validates, filters, joins
and transforms records. The primary key, transaction, duplicate policy,
outputs and exhaustive validation match Track A. The Python runtime
and packages must be reported with each result.
