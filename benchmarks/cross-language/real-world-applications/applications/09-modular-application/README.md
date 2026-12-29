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

## Maintenance acceptance

case.validate checks the final state for these changes in both languages.
Use at least 1000 orders to exercise all branches.

1. Apply 15% bulk discount for five units or more instead of VIP 10%.
2. Preserve a buyer's explicit region.
3. Migrate schema 1 to 2, filling absent regions with local.
4. Add regional sales including tax.
5. Prevent flooring tax cents by rounding to nearest, half up. Changing
   the tax offset from 50 to 0 seeds the floor defect.
6. Keep discount computation in a shared module. Round discount down.
7. Continue accepting legacy customers without region and audit rejects.

These are end-state acceptance criteria. No independent authoring times,
staged change sizes or developer productivity conclusions follow.
