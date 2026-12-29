def migrate(customers):
    return {key: {"region": "local", **buyer} for key, buyer in customers.items()}
