import {execFile} from 'node:child_process'
import {existsSync, readSync} from 'node:fs'
import {resolve} from 'node:path'

const [runner, entry, milliseconds, cancel] = process.argv.slice(2)
function reject(host_error) {
  process.stdout.write(JSON.stringify({host_error}) + '\n')
  process.exitCode = 6
}

const input = Buffer.alloc(65537)
let size = 0
while (size < input.length) {
  const n = readSync(0, input, size, input.length - size)
  if (!n) break
  size += n
}
if (size > 65536) {
  reject('input')
} else {
  let cancelled = false
  const child = execFile(runner, ['run', '--untrusted', '--isolated-imports', entry], {
    env: {KUJO_MODULE_PATH: resolve('modules')}, maxBuffer: 8192,
    timeout: Number(milliseconds), killSignal: 'SIGKILL', encoding: 'buffer'
  }, (error, stdout) => {
    clearInterval(timer)
    if (cancelled) return reject('cancelled')
    if (error?.code === 'ERR_CHILD_PROCESS_STDIO_MAXBUFFER') return reject('oversize')
    if (error?.killed) return reject('timeout')
    const code = error?.code ?? 0
    let value
    try { value = JSON.parse(new TextDecoder('utf-8', {fatal:true}).decode(stdout)) }
    catch { return reject('protocol') }
    const failure = value?.error
    const position = n => n === null || (Number.isSafeInteger(n) && n > 0)
    const success = code === 0 && value?.ok === true &&
      Array.isArray(value.results) && !Object.hasOwn(value, 'error')
    const rejected = code === 4 && value?.ok === false &&
      !Object.hasOwn(value, 'results') && typeof failure?.code === 'string' &&
      failure.code.length > 0 && Object.hasOwn(failure, 'call') && Object.hasOwn(failure, 'row') &&
      position(failure.call) && position(failure.row)
    if (value?.v !== 1 || !(success || rejected)) return reject('protocol')
    process.stdout.write(stdout)
    process.exitCode = code
  })
  const timer = setInterval(() => {
    if (cancel && existsSync(cancel) && child.kill('SIGKILL')) cancelled = true
  }, 10)
  child.stdin.on('error', () => {}) // Early exit is classified by the completed child.
  child.stdin.end(input.subarray(0, size))
}
