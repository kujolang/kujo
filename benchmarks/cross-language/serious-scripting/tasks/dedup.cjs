const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = [...new Set(data)]
console.log(JSON.stringify(result))
