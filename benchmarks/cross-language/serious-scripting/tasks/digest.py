import json
import hashlib

with open("input", "rb") as file:
    result = hashlib.sha256(file.read()).hexdigest()
print(json.dumps(result))
