'use strict';

const assert = require('node:assert/strict');
const test = require('node:test');

test('the bridge copies own data without invoking user hooks', async () => {
  const { encode, decode } = await import('../runtime/data.mjs');
  const convert = input => decode(JSON.parse(encode([input]))[0]);
  const object = { ['__proto__']: -0, value: [2n ** 62n, new Uint8Array([4])] };
  const copy = convert(object);
  assert.equal(Object.getPrototypeOf(copy), null);
  assert.equal(copy.__proto__, -0);
  assert.deepEqual(copy.value, object.value);
  assert.notEqual(copy.value[1], object.value[1]);
  let called = false;
  for (const v of [new Proxy({}, { ownKeys() { called = true; } }),
    { get test() { called = true; } }, { toJSON() { called = true; } }]) {
    assert.throws(() => convert({ nested: v }), { code: 'KUJO_CONVERSION' });
  }
  assert.equal(called, false);
});

test('wire data respects byte, element and nesting boundaries', async () => {
  const { encode } = await import('../runtime/data.mjs');
  for (const delta of [-1, 0, 1]) {
    for (const input of [Array(65535 + delta).fill(null), new Uint8Array(1048576 + delta),
      Array.from({ length: 32 + delta }).reduce(v => [v], 1)]) {
      if (delta > 0) assert.throws(() => encode([input]), { code: 'KUJO_LIMIT' });
      else assert.doesNotThrow(() => encode([input]));
    }
  }
  const repeated = ['🍎'.repeat(131073)];
  assert.throws(() => encode([repeated, repeated]), { code: 'KUJO_LIMIT' });
});
