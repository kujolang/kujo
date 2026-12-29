# Fixed-width timestamps

Use the original mixed log corpus and spec. Both variants select the
minute by offset within the canonical ISO timestamp, and only split the
category again in structured records. Python uses defaultdict, Kujo
uses indexed increment. No change to parsing, per-line validation, shard
boundaries, severity or regex checks. Reject extrapolation to timestamps
outside this schema. The benchmark includes loading and reporting.
