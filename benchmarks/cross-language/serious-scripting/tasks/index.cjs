const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const result = Object.create(null)
data.forEach((doc, i) => {
    for (const word of new Set(doc)) (result[word] ??= []).push(i)
})
console.log(JSON.stringify(result))
