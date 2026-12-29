def summary(issued, orders, sales):
    return {"issued": issued, "rejected": orders - issued, "sales": sales}
