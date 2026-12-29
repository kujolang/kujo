def available(product, units):
    return 0 < units <= product["stock"]
