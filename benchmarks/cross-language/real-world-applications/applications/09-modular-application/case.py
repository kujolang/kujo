import json
from collections import Counter

sizes = [1000, 10000, 100000]


def prepare(path, n, c):
    shop = {"schema": 1, "rate": 7, "customers": {
        str(i): {"name": f"Buyer {i}", "vip": i % 2 == 0} for i in range(7)},
        "products": {str(i): {"cents": 105 + i, "stock": n} for i in range(5)}}
    shop["customers"]["3"]["region"] = "west"
    shop["products"]["4"]["stock"] = 2
    (path / "shop.json").write_text(json.dumps(shop))
    orders = [[i, str(i%7), str(i%5), 0 if i%31 == 0 else i%6+1] for i in range(n)]
    (path / "orders.json").write_text(json.dumps(orders))


def validate(path, n, c, result):
    state = json.loads((path / "ledger.json").read_text())
    assert state["schema"] == 2
    assert state["customers"]["3"]["region"] == "west"
    assert state["customers"]["0"]["region"] == "local"
    stock = [n]*4 + [2]
    totals = Counter()
    audit = []
    invoices = []
    for i in range(n):
        p, buyer, qty = i%5, i%7, i%6+1
        if not i%31 or stock[p] < qty:
            audit.append([i, "rejected"])
            continue
        stock[p] -= qty
        gross = (105+p)*qty
        # Bulk beats VIP. Retain fractional discount cents in the net.
        pct = 15 if qty >= 5 else 10 if buyer%2 == 0 else 0
        net = (gross*(100-pct)+99)//100
        total = (net*107+50)//100
        region = "west" if buyer == 3 else "local"
        totals[region] += total
        invoices.append([i, f"Buyer {buyer}", region, net, total-net, total])
        audit.append([i, "issued"])
    assert [state["products"][str(i)]["stock"] for i in range(5)] == stock
    assert json.loads((path / "audit.json").read_text()) == audit
    assert json.loads((path / "invoices.json").read_text()) == invoices
    assert result == {"issued": len(invoices), "rejected": n-len(invoices), "sales": totals}
