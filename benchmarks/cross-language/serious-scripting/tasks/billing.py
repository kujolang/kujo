import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
rates = {"read": 2, "search": 5, "delete": 7}
result = sum(rates[call["tool"]] * call["units"] for call in data)
print(json.dumps(result))
