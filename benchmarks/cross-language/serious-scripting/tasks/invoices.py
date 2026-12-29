import json
import csv

with open("input", newline="", encoding="utf-8") as file:
    result = sum(int(row[2]) for row in csv.reader(file))
print(json.dumps(result))
