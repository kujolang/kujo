const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const last = new Map(data.map((e) => [e.run, e.status]))
const result = [...last]
    .filter(([, s]) => s === 429 || s === 503)
    .map(([run]) => run)
    .sort()
console.log(JSON.stringify(result))
