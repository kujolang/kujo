const data = require('node:fs').readFileSync('input', 'utf8')
const words = data.split(' '),
    result = []
for (let i = 0; i < words.length; i += 48)
    result.push(words.slice(i, i + 64).join(' '))
console.log(JSON.stringify(result))
