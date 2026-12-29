import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = list(dict.fromkeys(data))
print(json.dumps(result))
