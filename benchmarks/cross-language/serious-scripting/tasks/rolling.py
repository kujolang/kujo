import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = []
total = 0
for i, value in enumerate(data):
    total += value
    if i >= 16:
        total -= data[i - 16]
    if i >= 15:
        result.append(total)
print(json.dumps(result))
