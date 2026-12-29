const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
let budget = 512 - data[0],
    i = data.length
while (i > 1 && data[i - 1] <= budget) budget -= data[--i]
const result = [data[0], ...data.slice(i)]
console.log(JSON.stringify(result))
