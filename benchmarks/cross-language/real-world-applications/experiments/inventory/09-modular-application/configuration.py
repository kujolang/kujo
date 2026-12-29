import json


def load_shop():
    with open("shop.json", encoding="utf-8") as f:
        return json.load(f)
