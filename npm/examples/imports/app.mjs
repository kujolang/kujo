import assert from 'node:assert/strict'
import { calculate } from './math.kujo'
import * as math from './math.kujo'
assert.equal(calculate(42), 84)
assert.equal(math.calculate, calculate)
assert.equal('twice' in math, false)
assert.equal(await import('./math.kujo'), math)
console.log(calculate(21))
