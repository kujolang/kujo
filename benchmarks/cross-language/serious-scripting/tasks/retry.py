import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
latest = {event["run"]: event["status"] for event in data}
result = sorted(name for name, status in latest.items() if status in (429, 503))
print(json.dumps(result))
