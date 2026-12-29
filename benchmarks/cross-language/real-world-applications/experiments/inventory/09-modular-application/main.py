import json

from configuration import load_shop
from customers import migrate
from discounts import subtotal
from inventory import stock_levels, apply_stock
from invoices import line
from persistence import save
from products import price
from reports import summary
from taxes import tax


def process():
    shop = load_shop()
    customers = shop["customers"] = migrate(shop["customers"])
    shop["schema"] = 2
    with open("orders.json", encoding="utf-8") as f:
        orders = json.load(f)
    products = shop["products"]
    stock = stock_levels(products)
    audit = []
    invoices = []
    sales = {}
    quotes = {}
    for ident, customer, sku, units in orders:
        remaining = stock[sku]
        if not 0 < units <= remaining:
            audit.append([ident, "rejected"])
            continue
        stock[sku] = remaining - units

        key = customer, sku, units
        quote = quotes.get(key)
        if quote is None:
            buyer = customers[customer]
            net = subtotal(price(products[sku], units), buyer["vip"], units)
            quote = line(buyer, net, tax(net, shop["rate"]))
            if len(quotes) < 4096:
                quotes[key] = quote
        invoices.append([ident, *quote])
        audit.append([ident, "issued"])
        region = quote[1]
        sales[region] = sales.get(region, 0) + quote[4]

    shop["products"] = apply_stock(products, stock)
    save(shop, audit, invoices)
    print(json.dumps(summary(len(invoices), len(orders), sales)))


process()
