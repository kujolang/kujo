import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
result = 0
for i in range(2, data + 1):
    d = 2
    while d * d <= i and i % d != 0:
        d += 1
    if d * d > i:
        result += 1
print(json.dumps(result))
