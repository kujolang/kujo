import json


def save(shop, audit, invoices):
    for name, rows in [("ledger", shop), ("audit", audit), ("invoices", invoices)]:
        with open(name + ".json", "w", encoding="utf-8") as out:
            out.write(json.dumps(rows, ensure_ascii=False, separators=(",", ":")))
