import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
peak = data[0]
result = 0
for price in data:
    peak = max(peak, price)
    result = max(result, peak - price)
print(json.dumps(result))
