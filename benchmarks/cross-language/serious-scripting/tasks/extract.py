import json
import re

with open("input", encoding="utf-8") as file:
    result = re.findall("user=u[0-9]+", file.read())
print(json.dumps(result))
