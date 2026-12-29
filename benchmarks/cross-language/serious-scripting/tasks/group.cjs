const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = Object.create(null)
for (const { team, cost } of data) result[team] = (result[team] ?? 0) + cost
console.log(JSON.stringify(result))
