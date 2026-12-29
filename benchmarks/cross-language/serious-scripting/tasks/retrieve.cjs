const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const scores = data.rows.map(
    (row) =>
        row.reduce((sum, n, j) => sum + n * data.query[j], 0) /
        Math.hypot(...row),
)
const result = Array.from(scores.keys())
    .sort((a, b) => scores[b] - scores[a] || a - b)
    .slice(0, 10)
console.log(JSON.stringify(result))
