def stock_levels(products):
    return {sku: p["stock"] for sku, p in products.items()}


def apply_stock(products, levels):
    for sku, remaining in levels.items():
        products[sku]["stock"] = remaining
    return products
