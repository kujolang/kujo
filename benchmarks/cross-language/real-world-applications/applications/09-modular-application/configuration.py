import json
from pathlib import Path


def load_shop():
    return json.loads(Path("shop.json").read_text())
