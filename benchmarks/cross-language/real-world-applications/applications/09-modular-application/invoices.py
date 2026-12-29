def issue(ident, buyer, net, levy):
    return [ident, buyer["name"], buyer["region"], net, levy, net+levy]
