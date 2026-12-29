import json
import re

with open("input", encoding="utf-8") as file:
    result = re.sub("user=u[0-9]+", "user=[hidden]", file.read())
print(json.dumps(result))
