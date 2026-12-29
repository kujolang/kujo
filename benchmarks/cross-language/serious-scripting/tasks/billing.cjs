const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const rates = { read: 2, search: 5, delete: 7 }
const result = data.reduce((n, c) => n + rates[c.tool] * c.units, 0)
console.log(JSON.stringify(result))
