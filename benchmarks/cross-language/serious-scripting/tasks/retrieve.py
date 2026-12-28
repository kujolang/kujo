import json
import heapq
import math

with open("input", encoding="utf-8") as file:
    data = json.load(file)
query = data["query"]
rows = data["rows"]


def score(i):
    # Query norm is constant across rows.
    return sum(a * b for a, b in zip(query, rows[i])) / math.hypot(*rows[i])


result = heapq.nlargest(10, range(len(rows)), key=score)
print(json.dumps(result))
