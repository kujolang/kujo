// Independent fixture generator and oracle. Run from repository root on Linux/macOS.
const fs = require('node:fs')
const os = require('node:os')
const path = require('node:path')
const assert = require('node:assert/strict')
const {spawnSync} = require('node:child_process')
const root = fs.mkdtempSync(path.join(os.tmpdir(),'kujo-records-'))
const runner = process.env.KUJO || 'target/debug/kujo'
const mac = process.platform === 'darwin'
function trial(n, groups, rows, format) {
  const input = path.join(root,'input')
  const output = path.join(root,'output')
  const expected = {}
  // Four repetitions per currency. Only the first and fourth are paid.
  let period = ''
  for (let i=0;i<groups;i++) {
    const currency = String.fromCharCode(65,65+Math.floor(i/26),65+i%26)
    expected[currency] = (2*i+5)*(n/(4*groups))
    for(let j=1;j<=4;j++) {
      const minor = i+j
      const paid = j===1 || j===4
      period += (format==='csv'?[currency,minor,paid].join(','):JSON.stringify({currency,minor,paid}))+'\n'
    }
  }
  const fd = fs.openSync(input,'w')
  if (format==='csv') fs.writeSync(fd,'currency,minor,paid\n')
  assert.equal(n%(groups*4),0)
  for(let i=0;i<n/(4*groups);i++) fs.writeSync(fd,period)
  fs.closeSync(fd)
  const start = performance.now()
  const out = spawnSync('/usr/bin/time',[mac?'-l':'-v',runner,'run','--scheduler-no-timeout',
    '--allow-fs-read','--allow-fs-write','examples/stream_orders.kujo','--',format,input,output,String(rows),String(groups)],
    {encoding:'utf8',timeout:1800000,env:{...process.env,TMPDIR:root}})
  const seconds = (performance.now()-start)/1000
  assert.ifError(out.error)
  assert.equal(out.status,0,out.stderr)
  const peak = Number(out.stderr.match(mac?/(\d+)\s+maximum resident set size/:/Maximum resident set size \(kbytes\): (\d+)/i)[1])*(mac?1:1024)
  assert.deepEqual(JSON.parse(out.stdout),expected)
  assert.deepEqual(JSON.parse(fs.readFileSync(output)),expected)
  assert.deepEqual(fs.readdirSync(root).sort(),['input','output'])
  console.log({format,n,groups,rows,seconds,peak,input:fs.statSync(input).size,atomicTemp:fs.statSync(output).size})
  fs.unlinkSync(output)
}
try {
  for (const [n,g,r] of [[10000,4,128],[10000,4,4096],[10000,100,128],[10000,100,4096],[1000000,100,4096]]) {
    if (process.argv.includes('--small') && n>10000) continue
    for (const f of ['csv','jsonl']) trial(n,g,r,f)
  }
} finally { fs.rmSync(root,{recursive:true,force:true}) }
