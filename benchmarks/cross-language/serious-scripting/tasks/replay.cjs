const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = data.keys.map((k) =>
    Object.hasOwn(data.tape, k) ? data.tape[k] : -1,
)
console.log(JSON.stringify(result))
