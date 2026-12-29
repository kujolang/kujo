import json
import base64

with open("input", "rb") as file:
    result = base64.b64encode(file.read()).decode()
print(json.dumps(result))
