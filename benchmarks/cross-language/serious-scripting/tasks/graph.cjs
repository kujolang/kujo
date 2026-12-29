const data = JSON.parse(require('node:fs').readFileSync('input', 'utf8'))
let last = 0
const adj = []
for (const [a, b] of data) {
    last = Math.max(last, a, b)
    ;(adj[a] ??= []).push(b)
}
const queue = [0],
    dist = [0]
for (let i = 0; i < queue.length; i++) {
    const n = queue[i]
    if (n === last) break
    for (const next of adj[n] ?? []) {
        if (dist[next] === undefined) {
            dist[next] = dist[n] + 1
            queue.push(next)
        }
    }
}
const result = dist[last]
console.log(JSON.stringify(result))
