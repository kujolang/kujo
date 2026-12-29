import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
budget = 512 - data[0]
i = len(data)
while i > 1 and data[i - 1] <= budget:
    budget -= data[i - 1]
    i -= 1
result = [data[0], *data[i:]]
print(json.dumps(result))
