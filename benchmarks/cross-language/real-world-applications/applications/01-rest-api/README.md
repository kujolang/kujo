# Inventory API

Use the suite entrypoint with 01 and 1,000 / 10,000 / 100,000 rows. Both
programs need only their standard libraries, an isolated cwd with stock.db
and a decimal loopback port file. case.py creates the indexed schema,
generates synthetic Gear rows and checks every response and final row.

GET /health returns 200 and ok=1. GET /stock/:id returns id, group_id
(1–4), name and qty. POST /stock and POST /bulk (1–100 such objects,
positive integers and nonempty names) return 201 and changed. PUT
/stock/:id accepts qty and DELETE removes one row, both return 200 and
changed. POST /list accepts group_id, LIKE fragment search and nonnegative
offset for ten rows sorted by descending quantity then ID. GET /summary
sums units per group. Errors are JSON error strings invalid (400),
duplicate (409, batch rollback) and missing (404). Only listed routes and
JSON shapes are in contract. Each request opens SQLite with FULL sync,
foreign keys and default DELETE journal. After drain POST /stop closes
without response. These fixture services have no authentication. Isolate locally.

Primary latency and rps cover 32 reads, 8 summaries, 8 pages then 16 creates.
Health warmup and six sequential mutation/error checks count only in full
process time. Startup includes health polling. No framework comparison here.

## Optional Track B

In a dedicated Python 3.10 environment run
`python -m pip install -r applications/01-rest-api/requirements.txt`
from the suite directory and select track B. Pins cover the measured
dependency closure. FastAPI synchronous endpoints call the same SQLite
dispatch function via the Starlette thread pool. Uvicorn runs one worker,
asyncio and h11, without WebSockets, proxies or access logs. POST /stop
returns 200 and {} before graceful shutdown. The same verifier checks
the route corpus and persistent state. Framework-specific validation of
requests outside that corpus can differ. Keep these local pins isolated.
