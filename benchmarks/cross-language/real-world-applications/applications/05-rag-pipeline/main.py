import heapq
import json
import math
import operator
from pathlib import Path
from time import perf_counter_ns as clock


def normalize(v):
    norm = math.hypot(*v)
    return [x / norm for x in v]


def top(query, rows, k):
    q = normalize(query)
    scores = [sum(map(operator.mul, q, row["v"])) / math.hypot(*row["v"]) for row in rows]
    return heapq.nlargest(k, range(len(rows)), key=scores.__getitem__), scores


def run(unit=normalize, rank=top):
    begin = clock()
    req = json.loads(Path("request.json").read_text())
    candidates = [[] for _ in req["queries"]]
    phases = dict(ingest=0, chunk_index=0, reload=0, select=0, context=0)
    for shard in range(req["shards"]):
        t = clock()
        docs = json.loads(Path(f"docs{shard}.json").read_text())
        phases["ingest"] += clock()-t
        t = clock()
        rows = []
        for doc in docs:
            words = doc["body"].strip().lower().split(" ")
            for start, vector in zip((0, 4), doc["embeddings"]):
                rows.append(dict(ref=f'{doc["id"]}/{start}', tenant=doc["tenant"],
                                 text=" ".join(words[start:start+8]), v=unit(vector)))
        dest = Path(f"index{shard}.json")
        dest.write_text(json.dumps(rows, separators=(",", ":")))
        phases["chunk_index"] += clock()-t
        t = clock()
        rows = json.loads(dest.read_text())
        phases["reload"] += clock()-t
        t = clock()
        for i, q in enumerate(req["queries"]):
            if q["tenant"] == rows[0]["tenant"]:
                winners, _ = rank(q["v"], rows, req["k"])
                candidates[i].extend(rows[j] for j in sorted(winners))
        phases["select"] += clock()-t
    result = []
    for q, rows in zip(req["queries"], candidates):
        t = clock()
        winners, scores = rank(q["v"], rows, req["k"])
        phases["select"] += clock()-t
        t = clock()
        hits = [dict(ref=rows[j]["ref"], score=scores[j]) for j in winners]
        context, citations = [], []
        left = req["budget"]
        for j in winners:
            text = rows[j]["text"]
            left -= (len(text)+3)//4
            if left < 0:
                break
            context.append(text)
            citations.append(rows[j]["ref"])
        result.append(dict(hits=hits, context=context, citations=citations,
                           answer=q["reply"] + ": " + ", ".join(citations)))
        phases["context"] += clock()-t
    phases["workflow"] = clock()-begin
    Path("phases.ns.json").write_text(json.dumps(phases))
    print(json.dumps(result))


if __name__ == "__main__":
    run()
