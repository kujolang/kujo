# Parallel two-page client

Run suite 04 with 100, 1,000 or 10,000 IDs. config.json sets count and
batch limit. A local standard-library threaded HTTP fixture on a transient
port (port file) serves GET /id/page/attempt with numeric id, page, value
and 8 or 32768 padding bytes. No external packages.

Both programs issue bounded batches of futures and sum two validated
pages per ID. HTTP 404 and malformed JSON are terminal. 429, 500, socket
close and timeout (ID 999 at medium and above) receive one retry after
2 ms, with one-second request timeout (Python socket, Kujo request).
Fixed and modular delays are included. case.py checks every attempt and
aggregate failed, total and retries against independent formulas. Peak
fixture handlers can include a still-sleeping timed-out request. Fresh
connections, no cancellation or reuse. Fixture CPU and thread scheduling
can limit throughput, especially at high concurrency. Interpret as local
end-to-end behavior, not isolated client capacity.
