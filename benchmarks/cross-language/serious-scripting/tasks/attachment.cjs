const data = require('node:fs').readFileSync('input')
const result = data.toString('base64')
console.log(JSON.stringify(result))
