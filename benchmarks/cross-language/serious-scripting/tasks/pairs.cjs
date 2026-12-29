const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const counts = new Map()
let result = 0
for (const n of data) {
    result += counts.get(999 - n) ?? 0
    counts.set(n, (counts.get(n) ?? 0) + 1)
}
console.log(JSON.stringify(result))
