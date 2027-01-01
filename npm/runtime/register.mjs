import { registerHooks } from 'node:module'
import { realpathSync } from 'node:fs'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { inspect } from './bridge.mjs'

const bridge = new URL('./bridge.mjs', import.meta.url).href
function check(url, context) {
  if (url.protocol !== 'file:' || url.href.includes('?') || url.href.includes('#') ||
      Object.keys(context.importAttributes ?? {}).length || context.conditions?.includes('require')) {
    throw Object.assign(Error('Expected an unqualified local .kujo ESM import'), { code: 'KUJO_RESOLVE', phase: 'link' })
  }
}

registerHooks({
  resolve(specifier, context, next) {
    if (!specifier.split(/[?#]/, 1)[0].endsWith('.kujo')) return next(specifier, context)
    try {
      const result = next(specifier, context)
      const url = new URL(result.url)
      check(url, context)
      return { ...result, url: pathToFileURL(realpathSync(fileURLToPath(url))).href }
    } catch (cause) {
      throw Object.assign(new Error(cause.message, { cause }), { code: 'KUJO_RESOLVE', phase: 'link', file: specifier })
    }
  },
  load(url, context, next) {
    if (!url.split(/[?#]/, 1)[0].endsWith('.kujo')) return next(url, context)
    check(new URL(url), context)
    const file = fileURLToPath(url)
    const { names, digest } = inspect(file)
    const quote = JSON.stringify
    const source = [
      `import { instantiate } from ${quote(bridge)}`,
      `const bind = instantiate(${quote(file)}, ${quote(digest)})`,
      ...names.map((name, i) => `const f${i} = bind(${quote(name)}); export { f${i} as ${quote(name)} }`)
    ].join('\n')
    return { format: 'module', shortCircuit: true, source }
  }
})
