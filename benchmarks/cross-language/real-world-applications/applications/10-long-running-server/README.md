# Continuous catalog service

Use suite 10, 1,000 / 10,000 / 100,000 items, concurrent closed-loop clients
and --seconds 300, 1800, 7200, 28800 or 86400. Default zero runs one
32-request batch. Standard libraries only. A fresh SQLite file has ID i,
price 7i and zero orders. Settings start at version one. The fixture
atomically installs version two before the eight-call warmup.

One cycle opens eight fresh loopback connections. GET /health, /record,
/cache, /file and /report return ok, ID 1 and price, cached catalog hash,
fresh hash and summed prices respectively. POST /order atomically increments
one order balance by qty and returns changed. /reload refreshes the bounded
digest and version cache. /payload hashes the supplied 64 KiB content.
Background refresh also runs every 500 ms. Only generated valid requests
are supported. Any response mismatch or non-200 fails. The driver drains
requests before POST /stop (socket close without response). Offline checks
reopen the DB and verify every item, including the warmup increment.

Repeat 10 seconds of four-cycle bursts, 15 of single cycles and 5 with
200 ms idle gaps. Timed window ends at a batch boundary. Every five
seconds and at end sample ps and lsof where available between batches
(RSS KiB, platform ps CPU %, thread count, descriptors and established
connections, which can be zero after drain). Observation overhead counts
toward throughput. Per-window exact nearest ranks, overall nearest ranks
rounded up to 0.01 ms, monotonic request durations including client JSON
and checks. RSS growth alone cannot distinguish retained capacity and leaks.
