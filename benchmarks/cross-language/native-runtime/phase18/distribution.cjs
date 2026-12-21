// Verify both distribution paths using the actual generated-code workload.
const fs = require('node:fs')
const path = require('node:path')
const assert = require('node:assert/strict')
const {spawnSync} = require('node:child_process')
const sha = file => require('node:crypto').createHash('sha256').update(fs.readFileSync(file)).digest('hex')
const [candidate, installed, npm] = process.argv.slice(2)
const root = path.resolve(npm,'node_modules/@kujolang/kujo-runtime')
const info = require(root).getKujoRuntimeInfo()
assert.equal(info.source,'bundled')
const binary = sha(candidate)
assert.equal(sha(installed), binary)
assert.equal(sha(info.binaryPath), binary)
const results = []
for (const [kind, cmd, prefix] of [['native',installed,[]],['npm',process.execPath,[path.join(root,'bin/kujo.js')]]]) {
  for (const mode of ['default','vm','off','auto-jit','interpreter']) {
    const env = {...process.env,KUJO_JIT_DIAGNOSTICS:'record'}
    delete env.DISABLE_JIT
    if(mode==='off') env.DISABLE_JIT='1'
    const flags = ['default','off'].includes(mode) ? [] : ['--'+mode]
    const child = spawnSync(cmd,[...prefix,'run',...flags,'benchmarks/cross-language/native-runtime/qualification/generated.kujo'],{env,encoding:'utf8'})
    assert.equal(child.status,0,child.stderr)
    assert.equal(child.stdout.trim(),'42')
    const phases = [...child.stderr.matchAll(/^KUJO_JIT_PHASE (\w+) \d+\r?$/gm)].map(m=>m[1])
    if (['default','auto-jit'].includes(mode)) {
      assert.deepEqual(phases,['backend_start','isa_ready','symbols_ready','module_ready','worker_start','context_ready','ir_ready','code_ready','finalized','guard_passed','native_return','retired','module_freed'])
    } else assert.deepEqual(phases,[])
    results.push({kind,mode,phases,checksum:Number(child.stdout.trim())})
  }
}
console.log(JSON.stringify({binary,target:process.platform+'-'+process.arch,results}))
