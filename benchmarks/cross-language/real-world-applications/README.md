# Real-World Applications

Paired local application trials, separate from [serious scripting](../serious-scripting/README.md).
The runtime baseline is origin/main 04e4d11ab40f322c7b39bc233a88d9345b6378eb.
The historical db26ce9a script ratios describe another workload and revision.

## Case protocol

Each applications/NN-name directory owns main.kujo and main.py. Run these
from a private scratch directory populated by case.prepare(path,n,c).
n is the dataset size and c the concurrency. case.sizes gives three tiers.
Default protocol is one JSON value on stdout, no stderr and exit 0.
A custom run(path,n,c,command,measure) may drive a service with
measure(command,driver). The driver receives the process and returns
observations. case.validate(path,n,c,result) must reject incorrect output
and side effects independently. Numeric result.metrics fields are secondary
observations. Keep generators, drivers and oracles outside application source.
Only run reviewed local code. These are trusted processes with host access.

## Reproduce

Run from this directory on macOS or Linux with Rust, CPython 3.10+ and
SQLite 3.35+. Use clean virtual environments. Applications require no
paid services. Only the controller and optional Python tracks use Python
outside the measured Python applications.

```sh
python3 -m venv output/venv
export PYTHON="$PWD/output/venv/bin/python"
./suite build
./suite inspect
./suite check
./suite generate --apps 05 --out output/fixtures
./suite smoke --out output/smoke
./suite run --out output/release --resume
./suite scale --apps 06 --out output/scale
./suite concurrency --apps 04 --clients 1,4,8 --out output/http
./suite run --apps 10 --clients 4 --seconds 300 --rounds 1 --warmups 0 --out output/soak
./suite verify --out output/release
./suite report --out output/release
```

Select one or more two-digit IDs with --apps 01,02. --tier 0, 1 or 2
selects a dataset, --n overrides it up to the case ceiling. Use --profile
for an individual app. Options include read, write, pagination or aggregation
for 01, memory for 02, rescan for 03, dim384, dim768 or dim1536 for 05,
sparse, dense or none for 08. The default 05 dimension is 128.
Use --track B with 01, 02, 04 or 05 in a separate CPython 3.10 environment
per application installed with pip install -r applications/NN-name/requirements.txt.
For binary controls use ./suite compare OLD NEW NEW_OUTPUT_DIRECTORY.
For archive review use ./suite regression BEFORE.json AFTER.json.
All paths are relative to this directory unless absolute. Export KUJO_BIN
to use an absolute alternate binary. Commands exit 0 for success, 2 for
usage errors and 1 for failed checks or execution errors. Inspect emits
JSON. Trial progress is JSON Lines. Keep each trial root exclusive to one
campaign. Resume only interrupted runs with complete verified samples.
Use a new directory after failures or source changes.

A release run must be serialized on an otherwise idle controlled host.
Check free disk, memory pressure and thermal state first. Reserve 3 GiB
plus fixture and copy headroom. A 1 GB log case alone needs 2 GB for its
two trees. The runner bounds size, workers and process duration but does
not impose an OS memory sandbox. Run only reviewed cases. Use resource
isolation before large tiers. See [methodology](METHODOLOGY.md),
[results](RESULTS.md) and application READMEs.

### Release matrix

Set MODERN and HISTORICAL to absolute paths of virtual environment
interpreters and PACKAGES to a directory prefix such as /tmp/track-B-
with virtual environments ending in 01, 02, 04 and 05. Then run
`./suite matrix baseline`, `./suite matrix profiles`,
`./suite matrix historical`, `./suite matrix ecosystem` and
`./suite matrix soak` sequentially. DEST defaults to output/release.
Set SECONDS_PER_SERVER for extended endurance. Do not reuse a result
directory if changing revisions. Check the output against RESULTS.md
for the subset actually collected.

Track C uses a pair under optimizations/ with the unchanged case oracle.
Run `./suite run --apps 08 --track C --out output/variant`. To replay
an archived build, set KUJO_BIN to its preserved absolute path and
pass --runtime-reference with a verified raw JSON from the original
cohort (REFERENCE for matrix mode). The SHA-256 must match. On a fresh
machine rebuild the same source and record a separate campaign if hashes
differ. The suite revision records the application checkout. The runtime
revision identifies a checkout with the measured src and Cargo.lock.
