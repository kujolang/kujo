import json
from collections import defaultdict

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = defaultdict(list)
for i, doc in enumerate(data):
    for word in set(doc):
        result[word].append(i)
print(json.dumps(result))
