const data = require('node:fs').readFileSync('input', 'utf8')
const result = data.replace(/user=u[0-9]+/g, 'user=[hidden]')
console.log(JSON.stringify(result))
