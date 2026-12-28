const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = data
    .filter((c) => (c.tool === 'read' || c.tool === 'search') && c.units <= 500)
    .map((c) => c.id)
console.log(JSON.stringify(result))
