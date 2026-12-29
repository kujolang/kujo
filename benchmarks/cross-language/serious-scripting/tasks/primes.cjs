const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
let result = 0
for (let n = 2; n <= data; n++) {
    let d = 2
    while (d * d <= n && n % d !== 0) d++
    if (d * d > n) result++
}
console.log(JSON.stringify(result))
