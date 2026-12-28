import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
query = data["query"]
result = [sum(a * b for a, b in zip(query, row)) for row in data["rows"]]
print(json.dumps(result))
