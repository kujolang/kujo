"""Deterministic task contracts. Expected values are computed outside timed runs."""

import base64
import hashlib
import json
import math
import random
from collections import Counter, defaultdict
from itertools import accumulate


def cases(scale=1, seed=431):
    rng = random.Random(seed)
    n = 512 * scale
    numbers = rng.choices(range(1000), k=n * 8)
    text = "".join(
        f"job={i} user=u{x} status={x % 7} café\n" for i, x in enumerate(numbers)
    )

    def task(name, spec, data, expected):
        raw = data if isinstance(data, str) else json.dumps(data)
        return name, (group, spec, raw.encode(), expected)

    group = "Shell & files"
    yield task("startup", "Ignore the input and emit the integer 1.", "", 1)
    yield task(
        "digest",
        "Return the lowercase SHA-256 hex digest of the file.",
        text,
        hashlib.sha256(text.encode()).hexdigest(),
    )
    yield task(
        "attachment",
        "Return standard padded base64 of the entire file.",
        text,
        base64.b64encode(text.encode()).decode(),
    )
    yield task(
        "extract",
        "Return all user=u followed by digits matches, including prefix, in order.",
        text,
        [f"user=u{x}" for x in numbers],
    )
    masked = "".join(
        f"job={i} user=[hidden] status={x % 7} café\n" for i, x in enumerate(numbers)
    )
    yield task(
        "redact",
        "Replace every user=u followed by digits with user=[hidden]. Return full text.",
        text,
        masked,
    )

    group = "Data processing"
    csv = "".join(f'{i},"item, {x}",{x}\n' for i, x in enumerate(numbers))
    yield task(
        "invoices",
        "Headerless CSV with quoted commas. Sum column three as integers.",
        csv,
        sum(numbers),
    )
    yield task(
        "sort",
        "Sort JSON integers ascending, retaining duplicates.",
        numbers,
        [i for i, count in sorted(Counter(numbers).items()) for _ in range(count)],
    )
    yield task(
        "dedup",
        "Return distinct JSON integers in first appearance order.",
        numbers,
        sorted(set(numbers), key=numbers.index),
    )
    rows = [dict(id=i, team=f"t{x % 11}", cost=x) for i, x in enumerate(numbers[:n])]
    yield task(
        "jsonl",
        "One JSON object per line. Return ids with cost >= 750 in file order.",
        "\n".join(map(json.dumps, rows)),
        [i for i, x in enumerate(numbers[:n]) if x >= 750],
    )
    totals = Counter()
    for row in rows:
        totals[row["team"]] += row["cost"]
    yield task(
        "group", "JSON array of objects. Sum cost by team into an object.", rows, totals
    )

    group = "Algorithms"
    yield task(
        "rolling",
        "JSON array of integers. Return all width-16 sliding sums, stride one, no padding.",
        numbers,
        [sum(numbers[i : i + 16]) for i in range(len(numbers) - 15)],
    )
    yield task(
        "pairs",
        "JSON array of integers. Count distinct pairs of positions i<j whose values sum to 999.",
        numbers,
        sum(numbers.count(x) * numbers.count(999 - x) for x in range(500)),
    )
    limit = 10000 * scale + seed % 97
    yield task(
        "primes",
        "JSON integer N. Count primes up to and including N.",
        limit,
        sum(
            all(i % d for d in range(2, math.isqrt(i) + 1)) for i in range(2, limit + 1)
        ),
    )
    edges = [[i, rng.randrange(i + 1, n)] for i in range(n - 1)]
    edges += [[i, i + 1] for i in range(n - 1)]
    dist = [0] + [n] * (n - 1)
    for i, j in sorted(edges):
        dist[j] = min(dist[j], dist[i] + 1)
    yield task(
        "graph",
        "JSON array of directed edge pairs [from,to] with contiguous nodes from zero. Return minimum hops from 0 to highest node.",
        edges,
        dist[-1],
    )
    prices = numbers[:n]
    yield task(
        "drawdown",
        "JSON array of prices. Return largest earlier peak minus later price, minimum 0.",
        prices,
        max(a - b for a, b in zip(accumulate(prices, max), prices)),
    )

    group = "Retrieval & context"
    query = rng.choices(range(-50, 51), k=64)
    matrix = [rng.choices(range(-50, 51), k=64) for _ in range(n)]
    dots = [sum(map(int.__mul__, query, v)) for v in matrix]
    data = dict(query=query, rows=matrix)
    yield task(
        "dot",
        "JSON object with query vector and rows matrix. Return each row's dot product with query as an integer.",
        data,
        dots,
    )
    ranked = sorted(range(n), key=lambda i: -dots[i] / math.hypot(*matrix[i]))
    yield task(
        "retrieve",
        "JSON object with query vector and rows matrix, all vectors nonzero. Return indices of top 10 by cosine descending, ties by index.",
        data,
        ranked[:10],
    )
    words = [f"word{x % 89}" for x in numbers]
    yield task(
        "chunks",
        "Single-space separated words. Return chunks of 64 words starting every 48 words until end, including partials, joined internally by single spaces.",
        " ".join(words),
        [" ".join(words[i : i + 64]) for i in range(0, len(words), 48)],
    )
    costs = [x % 60 + 1 for x in numbers[:n]]
    yield task(
        "context",
        "JSON array of positive message token costs. Keep first (system) plus longest contiguous suffix of remaining messages within 512 total. Return retained costs in order.",
        costs,
        [costs[0]]
        + costs[next(i for i in range(1, n + 1) if sum(costs[i:]) + costs[0] <= 512) :],
    )
    docs = [words[i : i + 8] for i in range(0, len(words), 8)]
    postings = defaultdict(list)
    for i, doc in enumerate(docs):
        for word in set(doc):
            postings[word].append(i)
    yield task(
        "index",
        "JSON array of word arrays. Map each word to ascending unique zero-based document indices.",
        docs,
        postings,
    )

    group = "Agent workflows"
    calls = [
        dict(tool=["read", "search", "delete"][x % 3], id=i, units=x)
        for i, x in enumerate(numbers[:n])
    ]
    yield task(
        "dispatch",
        "JSON array of {id, tool, units} objects. Return ids for read or search with units <= 500 in order.",
        calls,
        [i for i, x in enumerate(numbers[:n]) if x % 3 != 2 and x <= 500],
    )
    schema = dict(
        type="object",
        required=["tool", "units"],
        properties=dict(
            tool=dict(enum=["read", "search"]), units=dict(type="integer", minimum=1)
        ),
    )
    samples = [c if i % 5 else {"tool": "read"} for i, c in enumerate(calls)]
    yield task(
        "schema",
        "JSON object with schema and samples array. Return zero-based valid indices. Support object type, required, property enum and integer minimum.",
        dict(schema=schema, samples=samples),
        [i for i, x in enumerate(numbers[:n]) if i % 5 and x % 3 != 2 and x > 0],
    )
    tape = {f"k{i}": i * i for i in range(700)}
    yield task(
        "replay",
        "JSON object with tape dictionary and ordered keys array. Return replayed values with -1 for misses.",
        dict(tape=tape, keys=[f"k{x}" for x in numbers]),
        [x * x if x < 700 else -1 for x in numbers],
    )
    yield task(
        "billing",
        "JSON array of {id, tool, units} objects. Sum units times rate (read 2, search 5, delete 7) across all calls.",
        calls,
        sum(x * [2, 5, 7][x % 3] for x in numbers[:n]),
    )
    events = [
        dict(run=f"r{i % 73}", status=[200, 429, 503, 400][x % 4])
        for i, x in enumerate(numbers)
    ]
    yield task(
        "retry",
        "JSON array of {run, status} objects in time order. Return sorted run names whose last status is 429 or 503.",
        events,
        sorted(
            f"r{i % 73}"
            for i in range(len(numbers) - 73, len(numbers))
            if numbers[i] % 4 in (1, 2)
        ),
    )
