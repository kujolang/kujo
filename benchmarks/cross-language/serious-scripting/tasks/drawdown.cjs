const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
let peak = data[0],
    result = 0
for (const x of data) {
    peak = Math.max(x, peak)
    result = Math.max(result, peak - x)
}
console.log(JSON.stringify(result))
