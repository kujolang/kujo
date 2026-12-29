from collections import Counter


def regional_sales(invoices):
    totals = Counter()
    for invoice in invoices:
        totals[invoice[2]] += invoice[5]
    return totals
