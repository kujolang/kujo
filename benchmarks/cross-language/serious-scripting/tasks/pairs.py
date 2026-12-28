import json
from collections import Counter

with open("input", encoding="utf-8") as file:
    data = json.load(file)
counts = Counter(data)
result = sum(counts[x] * counts[999 - x] for x in range(500))
print(json.dumps(result))
