const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
const { schema, samples } = data
function valid(row) {
    if (
        !row ||
        typeof row !== 'object' ||
        Array.isArray(row) ||
        !schema.required.every((k) => Object.hasOwn(row, k))
    )
        return false
    for (const [k, rule] of Object.entries(schema.properties)) {
        if (!Object.hasOwn(row, k)) continue
        if (rule.enum && !rule.enum.includes(row[k])) return false
        if (
            rule.type === 'integer' &&
            (!Number.isInteger(row[k]) || row[k] < rule.minimum)
        )
            return false
    }
    return true
}
const result = []
samples.forEach((row, i) => {
    if (valid(row)) result.push(i)
})
console.log(JSON.stringify(result))
