const data = require('node:fs').readFileSync('input', 'utf8')
const result = data.match(/user=u[0-9]+/g) ?? []
console.log(JSON.stringify(result))
