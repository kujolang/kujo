# Build and share the orders report

The example is a directory application. It includes the published Kujo
1.11.0 runtime, two readable Kujo files, a sample CSV, licenses and
verification metadata. Recipients need no Kujo installation or network.

## Try the source

Run from the repository root with 1.11.0 or a development checkout.

```sh
kujo run examples/orders-report/report.kujo -- --help
kujo run examples/orders-report/report.kujo -- examples/orders-report/orders.csv --json
kujo run examples/orders-report/report.kujo -- -m 300 examples/orders-report/orders.csv
```

The CSV header is `currency,minor,paid`. Use three uppercase letters,
one to eighteen decimal digits and a lowercase true or false. A minimum
filters individual paid orders before addition. The example prints
`{"EUR":200,"USD":500}` in JSON mode or sorted lines without --json.
At minimum 300 only the USD 375 order qualifies. Inputs are read into
memory. See [command helpers](CLI_PARSER_PACKAGE.md#command-descriptions)
for config, environment precedence and completion.

## Build a directory

Use the target executable extracted from the corresponding
[official release](https://github.com/kujolang/kujo/releases/tag/v1.11.0).
A matching published runtime is also available in each platform npm package.
The [workflow](../.github/workflows/orders-report.yml) checks the archive
against the [publication record](../release/kujo-1.11.0-publication.json)
before running it. Assembly also checks the supplied executable digest.
A development binary works as the builder, but supply the pinned release
as the payload.

For example, on Linux x64 with the release executable at /opt/kujo/bin/kujo,
from the checkout root, use new output directories under a trusted parent.

```sh
kujo run scripts/orders-bundle/build.kujo -- linux-x64 /opt/kujo/bin/kujo first
kujo run scripts/orders-bundle/build.kujo -- linux-x64 /opt/kujo/bin/kujo second
scripts/orders-bundle/verify.sh first second
```

Target keys are linux-x64, linux-arm64, macos-x64, macos-arm64 and
windows-x64. Check [target evidence](audits/serious-scripting-phase-b.md)
before distribution. Keep the complete folder and preserve execute bits.
Discard partial output after an error. Authenticate the entire directory
separately. Hashes detect drift and cannot authenticate the launcher.

The builder accepts only a fixed reviewed closure. The entry imports cli
and cli has no imports. The [source lock](../scripts/orders-bundle/orders.lock.json)
pins both files and the sample. No Kennel dependencies or project lockfile
are required. Changes to the files require explicit review of all imports
and embedded data, then updating the affected SHA-256 digests. Keep
credentials, personal data and local configuration out of the sources.
The builder never copies arbitrary project directories.

## Run the delivered tool

On Linux and macOS, use the POSIX launcher with the system checksum tool
(sha256sum or shasum). Windows x64 uses PowerShell 7 and orders-report.ps1.

```sh
./first/orders-report --sample --json
./first/orders-report "my orders.csv" --json > totals.json
./first/orders-report --use-env "my orders.csv"
```

```powershell
pwsh -NoProfile -File .\first\orders-report.ps1 --sample --json
```

Put the launcher switch --sample first to select the bundled CSV. For
external files, put --use-env first if opting into ORDERS_MINIMUM.
The launcher starts the isolated VM with filesystem read access. Only the
explicit environment form also grants environment reads and forwards the
selected setting. Host system variables needed by Windows remain available.
There are no network, process or write grants. File access covers readable
paths under the caller's identity. Kujo is not a sandbox.

Keep the application read-only and write results outside it via stdout.
User CSV and config paths resolve from the caller's working directory.
On a missing or modified asset the launcher exits 5 before invoking Kujo.
Restore the entire previous directory and run its sample again. Do not
patch the checksum list. See [verification](audits/serious-scripting-phase-b.md)
for the experimental one-file comparison.
