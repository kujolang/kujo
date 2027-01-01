import assert from 'node:assert/strict'
import { writeFileSync, mkdirSync, symlinkSync } from 'node:fs'
import { Worker } from 'node:worker_threads'
import { registerHooks } from 'node:module'
import { once } from 'node:events'
import '@kujolang/kujo-runtime/register'

const write = (file, source) => writeFileSync(file + '.kujo', source)
write('state', `
mut count := 0
export func bump() { count += 1 return count }
export func current() { return count }
export func identity(v) { return v }
export func blocked() { exit(4) }
export func hiddenValue() { return secret("sensitive") }
export func recurse(n) { if n == 0 { return 1 } return n * recurse(n-1) }
`)
const start = performance.now()
const { identity, bump, current, blocked, hiddenValue, recurse } = await import('./state.kujo')
const cold = performance.now() - start
assert.equal(bump(), 1)
assert.equal(current(), 1)
assert.equal(recurse(5), 120)
assert.throws(blocked, { code: 'KUJO_CAPABILITY', phase: 'call' })
assert.throws(hiddenValue, e => e.code === 'KUJO_CONVERSION' && !e.message.includes('sensitive'))
assert.throws(() => identity(), { code: 'KUJO_ARITY' })
assert.equal(identity(123), 123)
for (const value of [null, false, true, '🐕\0', 0, -0, 0.125, Number.MIN_VALUE,
  Number.MAX_SAFE_INTEGER, Number.MIN_SAFE_INTEGER, -(2n ** 63n), 2n ** 63n - 1n]) {
  assert.equal(identity(value), value)
}
assert.equal(identity(1n), 1)
const record = Object.create(null)
record.__proto__ = [null, new Uint8Array([0, 255])]
assert.deepEqual(identity(record), record)
assert.deepEqual(identity(Buffer.from([1, 2])), new Uint8Array([1, 2]))
let touched = false
const cycle = {}
cycle.self = cycle
for (const invalid of [cycle, new Date(), Symbol(), undefined, () => {}, 2n ** 63n, -(2n ** 63n) - 1n,
  NaN, Infinity, 2 ** 53, '\ud800', [, 1], { [Symbol()]: 1 }, { get trap() { touched = true } },
  new Proxy({}, { ownKeys() { touched = true } })]) {
  assert.throws(() => identity(invalid), { code: 'KUJO_CONVERSION' })
}
assert.equal(touched, false)
for (const delta of [-1, 0, 1]) {
  for (const input of [Array(65535 + delta).fill(null), 'x'.repeat(1048576 + delta),
    Array.from({ length: 32 + delta }).reduce(v => [v], 1)]) {
    if (delta > 0) assert.throws(() => identity(input), { code: 'KUJO_LIMIT' })
    else assert.deepEqual(identity(input), input)
  }
}
const large = ['a'.repeat(524289)]
assert.throws(() => identity([large, large]), { code: 'KUJO_LIMIT' })
write('unsupported', 'export func f() { return f }')
assert.throws((await import('./unsupported.kujo')).f, { code: 'KUJO_CONVERSION' })
write('noEffects', 'export func read() { return read_file("math.kujo") }')
assert.throws((await import('./noEffects.kujo')).read, { code: 'KUJO_CAPABILITY' })
write('empty', '')
assert.deepEqual(Object.keys(await import('./empty.kujo')), [])
write('bad', 'export func invalid(')
write('reserved', 'export func then() { return 1 }')
write('duplicate', 'export func f() {} export func f() {}')
write('data', 'export value := 1')
write('denied', 'exit(0)')
write('nested', 'import denied')
write('read', 'let x := read_file("math.kujo")')
write('a', 'import b')
write('b', 'import a')
for (const [name, code] of Object.entries({
  bad: 'KUJO_PARSE', reserved: 'KUJO_EXPORT', duplicate: 'KUJO_EXPORT', data: 'KUJO_EXPORT',
  denied: 'KUJO_CAPABILITY', nested: 'KUJO_CAPABILITY', read: 'KUJO_CAPABILITY', a: 'KUJO_INIT',
  missing: 'KUJO_RESOLVE'
})) await assert.rejects(import(`./${name}.kujo`), { code })
for (const name of ['./math.kujo?t', './math.kujo#f', 'https://example.invalid/math.kujo']) {
  await assert.rejects(import(name), { code: 'KUJO_RESOLVE' })
}
await assert.rejects(import('./math.kujo', { with: { type: 'json' } }), { code: 'KUJO_RESOLVE' })
writeFileSync('link.mjs', 'import { missing } from "./denied.kujo"')
writeFileSync('private.mjs', 'import { twice } from "./math.kujo"')
for (const file of ['link', 'private']) await assert.rejects(import('./' + file + '.mjs'), SyntaxError)
for (const name of ['first', 'second']) {
  mkdirSync(name)
  write(name + '/same', `export func which() { return "${name}" }`)
  assert.equal((await import('./' + name + '/same.kujo')).which(), name)
}
write("quote' ü.test", 'export func f() { return 1 }')
assert.equal((await import("./quote' ü.test.kujo")).f(), 1)
if (process.platform !== 'win32') {
  symlinkSync('state.kujo', 'alias.kujo')
  assert.equal((await import('./alias.kujo')).current, current)
}
write('reuse', 'from state import current export func value() { return current() }')
assert.equal((await import('./reuse.kujo')).value(), 1)
const hook = registerHooks({ load(url, context, next) { return next(url, context) } })
assert.equal((await import('./math.kujo')).calculate(2), 4)
assert.equal((await import('./package.json', { with: { type: 'json' } })).default.private, true)
hook.deregister()
write('pinned', 'export func answer() { return 7 }')
const pinned = await import('./pinned.kujo')
write('pinned', 'exit(1)')
assert.equal((await import('./pinned.kujo')).answer, pinned.answer)
assert.equal(pinned.answer(), 7)
const warm = performance.now()
for (let i = 0; i < 1000; i++) assert.equal(identity(i), i)
const elapsed = performance.now() - warm
writeFileSync('worker.mjs', 'import { bump } from "./state.kujo"; if (bump() !== 1) throw Error("shared state")')
const rss = [process.memoryUsage().rss]
for (let i = 0; i < 5; i++) {
  assert.equal((await once(new Worker(new URL('./worker.mjs', import.meta.url)), 'exit'))[0], 0)
  rss.push(process.memoryUsage().rss)
}
assert.equal(current(), 1)
console.log(JSON.stringify({ cold, warm1000: elapsed, rss }))
console.log('survived')
