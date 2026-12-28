const data = require('node:fs').readFileSync('input', 'utf8')
// Node has no built-in CSV parser. Keep quoted commas and doubled quotes.
let result = 0,
    field = '',
    column = 0,
    quoted = false
for (let i = 0; i <= data.length; i++) {
    const ch = data[i] ?? '\n'
    if (ch === '"') {
        if (quoted && data[i + 1] === '"') {
            field += '"'
            i++
        } else quoted = !quoted
    } else if (!quoted && (ch === ',' || ch === '\n')) {
        if (column === 2) result += Number(field)
        field = ''
        column = ch === '\n' ? 0 : column + 1
    } else field += ch
}
console.log(JSON.stringify(result))
