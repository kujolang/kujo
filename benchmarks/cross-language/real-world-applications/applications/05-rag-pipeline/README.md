# Warehouse retrieval • exact search

From this directory run `KUJO_BIN=/absolute/path/to/kujo python3 -B -m unittest test_rag`.
For standalone runs, set `app=$PWD`, generate inputs with
`python3 -B -c 'import case,pathlib; case.prepare(pathlib.Path("sandbox"),100,1,128)'`
after `mkdir sandbox`. Inside sandbox run either `"$KUJO_BIN" run "$app/main.kujo"`
or `python3 -B "$app/main.py"`. Both require ordinary local file read/write
and monotonic time, no provider. For Track B install
`python3 -m pip install -r requirements.txt` in an isolated CPython 3.10–3.13
environment from the application directory and substitute ecosystem.py.
Use one BLAS thread. NumPy computes exact float64 matrix scores with stable sorting.

Input consists of request.json (four recorded query embeddings and replies,
k=5, 32 estimated context tokens), and docsN.json shards of 50 same-tenant
documents with two prerecorded integer embeddings each. Use multiples of
100 documents and 128, 384, 768 or 1536 dimensions. Sizes 100, 1000,
10000 default to 128. Generate larger sets only with sufficient disk
for text float indexes (~5 KB/document at 128 dimensions plus input).
Use a fresh directory per invocation. Malformed inputs and missing files
are invalid runs. Only generated ASCII single-space bodies are in scope.

Normalize case and outer whitespace. Extract eight-word windows starting
at 0 and 4. Write indexN.json with tenant, normalized vector, chunk and
document/offset reference. Reload, filter by shard tenant, retain local
cosine top five in source order, then rerank the union. Ties favor earlier
chunks. Return a JSON array in query order with all five hits and scores,
the longest prefix fitting the budget (ceil ASCII length/4 per chunk),
citations and deterministic recorded answer plus references.
The oracle checks every index row and ranks the entire filtered raw corpus
without pruning, allowing absolute score error 1e-10. This tests retrieval
plumbing, without measuring embedding latency or generation quality.
phases.ns.json groups monotonic durations by ingestion, chunking plus index
write, reload, selection including reranking, context and total workflow.
These are batched queries, so workflow time divided by four is amortized cost.
