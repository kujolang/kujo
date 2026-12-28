import json

with open("input", encoding="utf-8") as file:
    data = json.load(file)
schema = data["schema"]


def valid(sample):
    if not isinstance(sample, dict) or not all(k in sample for k in schema["required"]):
        return False
    for key, rule in schema["properties"].items():
        if key not in sample:
            continue
        value = sample[key]
        if "enum" in rule and value not in rule["enum"]:
            return False
        if rule.get("type") == "integer" and (
            type(value) is not int or value < rule["minimum"]
        ):
            return False
    return True


result = [i for i, sample in enumerate(data["samples"]) if valid(sample)]
print(json.dumps(result))
