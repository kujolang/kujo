const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
let total = 0
const result = []
for (let i = 0; i < data.length; i++) {
    total += data[i]
    if (i >= 16) total -= data[i - 16]
    if (i >= 15) result.push(total)
}
console.log(JSON.stringify(result))
