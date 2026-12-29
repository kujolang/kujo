import json

with open("input", encoding="utf-8") as file:
    result = [row["id"] for row in map(json.loads, file) if row["cost"] >= 750]
print(json.dumps(result))
