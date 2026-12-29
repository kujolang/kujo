import json
from pathlib import Path


def save(shop, audit, invoices):
    for name, rows in [("ledger", shop), ("audit", audit), ("invoices", invoices)]:
        Path(name + ".json").write_text(json.dumps(rows))
