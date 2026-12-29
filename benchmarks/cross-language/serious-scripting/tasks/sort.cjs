const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = data.sort((a, b) => a - b)
console.log(JSON.stringify(result))
