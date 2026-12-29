import json
from collections import defaultdict

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = defaultdict(int)
for row in data:
    result[row["team"]] += row["cost"]
print(json.dumps(result))
