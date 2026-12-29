def subtotal(gross, vip, units):
    percent = 15 if units >= 5 else 10 if vip else 0
    return gross - gross * percent // 100
