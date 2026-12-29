"""Trusted generator and independent exhaustive raw integer-vector oracle."""
import json
import math
import random

sizes = [100, 1000, 10000]


def prepare(path, n, c, dimensions=128):
    if n < 100 or n % 100 or dimensions not in (128, 384, 768, 1536):
        raise ValueError("use multiples of 100 and supported dimensions")
    rng = random.Random(422)
    def vector():
        return rng.choices(range(-32, 33), k=dimensions)
    queries = [{"tenant": i % 2, "text": f"Check shipment {i}",
                "v": vector(), "reply": f"Shipment {i} evidence"} for i in range(4)]
    (path / "request.json").write_text(json.dumps({
        "shards": n // 50, "budget": 32, "k": 5, "queries": queries}))
    for start in range(0, n, 50):
        docs = []
        for i in range(start, start + 50):
            v = queries[0]["v"] if i < 2 else vector()
            docs.append({"id": i, "tenant": start // 50 % 2,
                         "body": f"  Parcel {i} STATUS held for review at Dock {i%17} until payment clears  ",
                         "embeddings": [v, vector()]})
        (path / f"docs{start//50}.json").write_text(json.dumps(docs))


def validate(path, n, c, result):
    request = json.loads((path / "request.json").read_text())
    ranks = [[] for _ in request["queries"]]
    for shard in range(n // 50):
        docs = json.loads((path / f"docs{shard}.json").read_text())
        rows = json.loads((path / f"index{shard}.json").read_text())
        if len(rows) != 100:
            raise ValueError("index size")
        for j, row in enumerate(rows):
            doc = docs[j // 2]
            start = 4 * (j % 2)
            chunk = " ".join(doc["body"].lower().split()[start:start+8])
            ref = f'{doc["id"]}/{start}'
            if (row["ref"], row["text"], row["tenant"]) != (ref, chunk, doc["tenant"]):
                raise ValueError("metadata")
            raw = doc["embeddings"][j % 2]
            norm = math.hypot(*raw)
            if len(row["v"]) != len(raw) or any(
                    not math.isclose(x/norm, y, rel_tol=0, abs_tol=1e-12) for x, y in zip(raw, row["v"])):
                raise ValueError("normalization")
            for i, query in enumerate(request["queries"]):
                if doc["tenant"] == query["tenant"]:
                    q = query["v"]
                    score = sum(a*b for a,b in zip(raw,q)) / (norm * math.hypot(*q))
                    ranks[i].append((score, ref, chunk))
    if len(result) != len(ranks):
        raise ValueError("query count")
    for i, answer in enumerate(result):
        best = sorted(ranks[i], key=lambda r: -r[0])[:request["k"]]
        if len(answer["hits"]) != len(best):
            raise ValueError("missing retrievals")
        context, citations = [], []
        for (score, ref, chunk), hit in zip(best, answer["hits"]):
            if hit["ref"] != ref or not math.isclose(score, hit["score"], rel_tol=0, abs_tol=1e-10):
                raise ValueError("ranking")
        for _, ref, chunk in best:
            if sum((len(t)+3)//4 for t in context+[chunk]) <= request["budget"]:
                citations.append(ref)
                context.append(chunk)
            else:
                break
        if (answer["context"], answer["citations"], answer["answer"]) != (
                context, citations, request["queries"][i]["reply"] + ": " + ", ".join(citations)):
            raise ValueError("replay")
