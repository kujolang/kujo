import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = [
    call["id"]
    for call in data
    if call["tool"] in ("read", "search") and call["units"] <= 500
]
print(json.dumps(result))
