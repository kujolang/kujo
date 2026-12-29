# Application index

All commands start with `./suite run --apps NN --out output/NEW`.
Use --tier 0, 1 or 2 for generated sizes. Each linked specification describes
inputs, outputs and errors. Generation and independent checks live in
case.py beside the two entrypoints. See test_oracles.py for deliberate
corruptions. The presence of a configuration does not imply execution.

| ID | Specification | Unit | Tier sizes | Effect boundary |
|---|---|---|---|---|
|01|[Stock API](applications/01-rest-api/README.md)|rows|1k / 10k / 100k|loopback, SQLite, files|
|02|[Settlement](applications/02-etl-pipeline/README.md)|input rows|10k / 100k / 1M|files, SQLite|
|03|[Inventory](applications/03-production-cli/README.md)|files|1k / 10k / 100k|files, arguments|
|04|[HTTP](applications/04-concurrent-http/README.md)|logical IDs|100 / 1k / 10k|loopback, files, clock|
|05|[Retrieval](applications/05-rag-pipeline/README.md)|documents|100 / 1k / 10k|files, clock|
|06|[Replay](applications/06-ai-agent/README.md)|sessions|1 / 10 / 100|files, clock|
|07|[Queue](applications/07-job-processor/README.md)|unique jobs|1k / 10k / 100k|SQLite, files, sleep, worker processes|
|08|[Logs](applications/08-log-processing/README.md)|bytes|10M / 100M / 1G|files|
|09|[Invoices](applications/09-modular-application/README.md)|orders|1k / 10k / 100k|files and imports|
|10|[Service](applications/10-long-running-server/README.md)|items|1k / 10k / 100k|files, loopback, SQLite, clock|

Use the maintenance subdirectory in 09 to inspect the reconstructed
seven stages, acceptance criteria and line changes. Authoring tokens,
elapsed programmer time and independent model retries were not measured.
