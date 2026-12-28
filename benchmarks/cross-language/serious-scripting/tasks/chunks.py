import json

with open("input", encoding="utf-8") as file:
    words = file.read().split(" ")
result = [" ".join(words[i : i + 64]) for i in range(0, len(words), 48)]
print(json.dumps(result))
