# Invoicing and inventory

In a new scratch directory populated by case.prepare(path, 1000, 1),
run `kujo run /absolute/path/main.kujo` or
`python3 -B /absolute/path/main.py`. Entry points use nine local modules
and no external dependencies. Verify the Kujo manifest in this source
directory with `kujo package-install --frozen`. Measure one new process
per batch (1k, 10k or 100k orders), including imports and persistence.

Load shop.json and orders.json. Each order is ID, buyer key, product
key and quantity. Use known keys and integer minor units. Reject
nonpositive quantities or stock deficits and leave inventory unchanged.
Issue invoices in input order. Persist ledger.json (updated shop),
audit.json (ID, status) and invoices.json (ID, buyer, region, net,
tax, total). Print issued/rejected counts and total sales per region.

## Controlled maintenance exercise

From this directory, run

```sh
KUJO_BIN=/absolute/path/kujo python3 -B maintenance/exercise.py | cmp - maintenance/changes.json
```

Pass an empty scratch directory as a positional argument to retain all
eight versions and their input/output files per language. The generator
reverses explicit edits from the measured source, refusing source drift
at the edit sites. Stage 7 uses the application files unchanged. Every
version executes in a separate process with the same orders. Its acceptance
contract checks both invoices, a rejected order, stock, audit, ledger
schema, region and summary against hand-calculated values. Stage 7 also
runs the legacy customer input. Earlier stages intentionally encode the
seeded tax defect until stage 5.

| Stage | Acceptance | Kujo +/− lines | Python +/− lines |
|---|---|---:|---:|
| 1 | Five units trigger 15% bulk discount over VIP 10% | 2/1 | 1/1 |
| 2 | Include explicit region on invoices | 1/1 | 1/1 |
| 3 | Upgrade persisted schema marker from 1 to 2 | 1/0 | 1/0 |
| 4 | Report regional sales including tax | 11/1 | 11/1 |
| 5 | Round 6.65 cents tax to 7 instead of 6 | 1/1 | 1/1 |
| 6 | Extract discount calculation from products into its own module | 8/9 | 5/6 |
| 7 | Migrate customers without region to local and retain explicit values | 11/0 | 4/0 |

[changes.json](maintenance/changes.json) records sorted filename-to-text
JSON SHA-256, affected files, line additions/removals (difflib.ndiff),
UTF-8 byte deltas and acceptance. The checked record reproduced twice
using CPython 3.10.5 and a historical Kujo 1.11.0 VM
(`85d957c683e055517d8a7c4098e69cb8a85d2db70b0d850838050c3700b1e6e5`).
This measures edit size for a prescribed sequence. It provides no
independent agent authoring or developer productivity measurement.
