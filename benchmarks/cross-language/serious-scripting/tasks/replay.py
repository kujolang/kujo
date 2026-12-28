import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
tape = data["tape"]
result = [tape.get(key, -1) for key in data["keys"]]
print(json.dumps(result))
