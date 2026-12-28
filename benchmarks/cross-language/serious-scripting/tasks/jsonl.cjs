const data = require('node:fs').readFileSync('input', 'utf8')
const result = data
    .trimEnd()
    .split('\n')
    .map((s) => JSON.parse(s))
    .filter((r) => r.cost >= 750)
    .map((r) => r.id)
console.log(JSON.stringify(result))
