import { createRequire } from 'node:module'
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { dirname, join } from 'node:path'
import { encode, decode } from './data.mjs'
import runtime from './index.js'

const require = createRequire(import.meta.url)
const root = process.cwd()
let session
let busy = false

function load() {
  const target = runtime.targetFor()
  if (!target) throw new runtime.UnsupportedPlatformError(process.platform, process.arch)
  let manifest
  try {
    manifest = require.resolve(target.packageName + '/package.json')
  } catch (cause) {
    throw new runtime.MissingPlatformPackageError(process.platform, process.arch, target, cause)
  }
  const version = require('./package.json').version
  const dir = dirname(manifest)
  if (require(manifest).version !== version) throw Error('KUJO_VERSION: reinstall matching platform package')
  const addon = join(dir, 'bin', 'kujo.node')
  const metadata = require(join(dir, 'metadata.json'))
  if (metadata.runtimeVersion !== version || metadata.target !== process.platform + '-' + process.arch ||
      metadata.addonSha256 !== createHash('sha256').update(readFileSync(addon)).digest('hex')) {
    throw Error('KUJO_VERSION: incorrect addon metadata or checksum, reinstall the runtime')
  }
  const native = require(addon)
  if (native.runtimeVersion() !== version) throw Error('KUJO_VERSION: incompatible addon')
  return new native.Bridge(root)
}

function guarded(phase, file, exportName, operation) {
  if (busy) throw Error('KUJO_RUNTIME: reentrant bridge call')
  busy = true
  let fallback = 'KUJO_PLATFORM'
  try {
    session ??= load()
    fallback = { link: 'KUJO_RESOLVE', evaluate: 'KUJO_INIT', call: 'KUJO_RUNTIME' }[phase]
    return operation(session)
  } catch (cause) {
    const code = cause.message.match(/\b(KUJO_[A-Z_]+):/)?.[1] ??
      (cause.code?.startsWith('KUJO_') ? cause.code : fallback)
    const detail = code === 'KUJO_PLATFORM' ? 'Reinstall with optional dependencies. ' : ''
    throw Object.assign(new Error(`${file}: ${detail}${cause.message}`, { cause }), {
      code, phase, file, exportName, argumentPath: cause.argumentPath
    })
  } finally {
    busy = false
  }
}

export function inspect(file) {
  return guarded('link', file, undefined, s => JSON.parse(s.inspect(file)))
}

export function instantiate(file, digest) {
  const id = guarded('evaluate', file, undefined, s => s.instantiate(file, digest))
  return name => (...args) => guarded('call', file, name,
    s => decode(JSON.parse(s.call(id, name, encode(args)))))
}
