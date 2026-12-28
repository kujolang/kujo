const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = data.rows.map((row) =>
    row.reduce((sum, n, j) => sum + n * data.query[j], 0),
)
console.log(JSON.stringify(result))
