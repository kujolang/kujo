# Inventory and invoice candidates

These are paired application revisions for Track C. The reference cases,
fixtures and recorded results remain unchanged. Neither candidate changes the
runtime. No additional package installation is required.

Run from this directory using a release Kujo in the repository target
directory or set KUJO_BIN to the desired absolute executable path.

```sh
python3 -B check.py
(cd 09-modular-application && ../../../../../../target/release/kujo package-install --frozen)
```

For timed use, supply the candidate application directory to the controller
as the program source and use the matching original application directory
for the case and validation code. Compare original and candidate on the
same runtime in both languages. Check both cold process scan and rescan
on 03 and at least 1k and 10k orders on 09. Results from these programs
reflect the combined application changes. Treat performance as unknown
until paired measurements pass.

## 03 • Project inventory

The [original CLI contract](../../applications/03-production-cli/README.md)
still applies. Kujo's sorted find cursor provides metadata with each regular
file and avoids separate symlink, directory and stat checks. Discovery
includes hidden and ignored files, never follows symlinks and retains
application regexes for root-relative path matching. Python uses scandir,
compiled filters and a sorted path list. Both programs avoid building a
replacement cache when disabled. Both read a small file in one call when
its length matches metadata and stream otherwise. The 64 KiB cutoff
matches the hash block size. Each digest still covers the actual bytes.
Reports preserve the CSV header even when the filter selects no files.

Use stable UTF-8 trees within native discovery limits (one million visits,
64 MiB sort budget). Cache matches retain whole-second precision. Larger
files, a same-size edit within a second and filesystem races warrant
uncached scans or a stronger cache contract. The check covers empty
selection, hidden files, commas, a directory symlink and sizes around
64 KiB, alongside the original cache tests and fixture oracles.

## 09 • Order management

The [original invoice contract](../../applications/09-modular-application/README.md)
and the ten-module organization apply. Both versions retain one mutable
stock counter per SKU, check availability for every order in input order
and update the product records at persistence. Regional totals accumulate
as invoices are issued. Both use a per-batch cache of up to 4,096 distinct
invoice lines keyed by customer, SKU and quantity. Kujo length-prefixes
the customer after a delimited quantity. Python uses a tuple. The first
successful order for a key always invokes the pricing, discount and tax
modules. A hit reuses only the immutable quote. Order IDs, stock checks,
audit entries, inventory writes, invoice creation, totals and persistence
remain per-order work. All state starts fresh on every invocation.

This depends on immutable customer details, prices, discount policy and
tax rate throughout one batch. High-cardinality workloads may lose time
to cache probes. The standard fixture repeats many combinations, so
measurements would describe reuse on this distribution specifically.
The extra test checks overlapping customer/SKU spellings, repeated quotes,
stock exhaustion, quantity changes, full audit, invoices and ledger. This
revision does not replace the original maintenance experiment.
