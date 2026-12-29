import json
from pathlib import Path

from configuration import load_shop
from customers import migrate
from discounts import subtotal
from inventory import available
from invoices import issue
from persistence import save
from products import price
from reports import regional_sales
from taxes import tax

shop = load_shop()
shop["customers"] = migrate(shop["customers"])
shop["schema"] = 2
orders = json.loads(Path("orders.json").read_text())
audit = []
invoices = []
for ident, customer, sku, units in orders:
    product = shop["products"][sku]
    buyer = shop["customers"][customer]
    if not available(product, units):
        audit.append([ident, "rejected"])
        continue
    product["stock"] -= units
    net = subtotal(price(product, units), buyer["vip"], units)
    invoices.append(issue(ident, buyer, net, tax(net, shop["rate"])))
    audit.append([ident, "issued"])
save(shop, audit, invoices)
print(json.dumps(dict(issued=len(invoices), rejected=len(orders)-len(invoices),
                      sales=regional_sales(invoices))))
