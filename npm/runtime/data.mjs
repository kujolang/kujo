import { types } from 'node:util'

function fail(code, path, detail) {
  throw Object.assign(new TypeError(`${detail} at ${path}`), { code, argumentPath: path })
}

// A tagged wire format preserves i64, signed zero and bytes without reserving
// dictionary keys. No consumer object reaches JSON.stringify.
export function encode(args) {
  let remaining = 65536
  let bytes = 1048576
  const active = new Set()
  const limit = path => fail('KUJO_LIMIT', path, 'Conversion budget exceeded')
  function string(s, path) {
    if (!s.isWellFormed()) fail('KUJO_CONVERSION', path, 'Unpaired surrogate')
    if ((bytes -= Buffer.byteLength(s)) < 0) limit(path)
    return s
  }
  function visit(v, path, depth) {
    const invalid = reason => fail('KUJO_CONVERSION', path, reason)
    if (--remaining < 0 || depth > 32) limit(path)
    if (v === null) return ['n']
    switch (typeof v) {
      case 'boolean': return ['b', v]
      case 'string': return ['s', string(v, path)]
      case 'bigint':
        if (BigInt.asIntN(64, v) !== v) invalid('Expected signed i64')
        return ['i', String(v)]
      case 'number':
        if (Object.is(v, -0)) return ['f', '-0']
        if (!Number.isFinite(v)) invalid('Expected finite number')
        if (!Number.isInteger(v)) return ['f', String(v)]
        if (!Number.isSafeInteger(v)) invalid('Use BigInt for unsafe integers')
        return ['i', String(v)]
      case 'object': break
      default: invalid('Expected a data value')
    }
    if (types.isProxy(v) || active.has(v)) invalid('Proxy or cycle')
    if (types.isUint8Array(v)) {
      const length = Reflect.getOwnPropertyDescriptor(Object.getPrototypeOf(Uint8Array.prototype), 'length').get.call(v)
      if ((bytes -= length) < 0) limit(path)
      return ['y', Array.from(Uint8Array.prototype.values.call(v))]
    }
    const array = Array.isArray(v)
    const proto = Object.getPrototypeOf(v)
    if (!array && proto !== null && proto !== Object.prototype) invalid('Expected plain record')
    const keys = Reflect.ownKeys(v)
    if (array) {
      if (keys.length !== v.length + 1 || keys.at(-1) !== 'length') invalid('Expected dense array')
      keys.pop()
    }
    if (keys.length > remaining) limit(path)
    active.add(v)
    const items = keys.map((key, index) => {
      const property = Object.getOwnPropertyDescriptor(v, key)
      if (typeof key !== 'string' || !Object.hasOwn(property, 'value') ||
          (array && key !== String(index))) invalid('Expected own data properties')
      if (!array) string(key, path)
      const item = visit(property.value, `${path}[${JSON.stringify(key)}]`, depth + 1)
      return array ? item : [key, item]
    })
    active.delete(v)
    return [array ? 'a' : 'o', items]
  }
  return JSON.stringify(args.map((v, i) => visit(v, `args[${i}]`, 0)))
}

export function decode([kind, value]) {
  switch (kind) {
    case 'n': return null
    case 'b': case 's': return value
    case 'i': return Number.isSafeInteger(Number(value)) ? Number(value) : BigInt(value)
    case 'f': return Number(value)
    case 'y': return Uint8Array.from(value)
    case 'a': return value.map(decode)
    case 'o': {
      const result = Object.create(null)
      for (const [key, item] of value) result[key] = decode(item)
      return result
    }
    default: throw new TypeError('Unknown Kujo value tag')
  }
}
