import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = sorted(data)
print(json.dumps(result))
