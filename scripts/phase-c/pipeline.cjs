// Portable child fixtures and an independent byte oracle. Run with Node 20+.
const fs = require('node:fs')
const path = require('node:path')
const {spawnSync} = require('node:child_process')
const assert = require('node:assert/strict')
const {once} = require('node:events')
const {setTimeout: sleep} = require('node:timers/promises')
const [mode, dir, size] = process.argv.slice(2)
const block = Buffer.alloc(65536)
for (let i = 0; i < block.length; i++) block[i] = i % 256
const marker = name => path.join(dir, name)
async function send(data) {
  if (!process.stdout.write(data)) await once(process.stdout, 'drain')
}
async function fixture() {
  fs.writeFileSync(marker(mode), String(process.pid))
  if (mode === 'cancel') fs.writeFileSync(marker('stop'), '')
  if (mode === 'hang' || mode === 'cancel') return sleep(30000)
  if (mode === 'fail') process.exit(17)
  if (mode === 'early') return
  if (mode === 'producer' || mode === 'slow') process.stderr.write(Buffer.alloc(262144, 65))
  if (mode === 'producer') {
    await send(block)
    for (let i = 0; !fs.existsSync(marker('ack')); i++) {
      if (i > 1000) throw Error('no downstream acknowledgement')
      await sleep(5)
    }
    for (let i = 1; i < Number(size)*16; i++) await send(block)
  } else if (mode === 'endless') {
    process.stdout.on('error', () => process.exit(23))
    while (true) await send(block)
  } else {
    for await (const chunk of process.stdin) {
      if (mode === 'slow') {
        if (!fs.existsSync(marker('ack'))) fs.writeFileSync(marker('ack'), 'ok')
        await sleep(1)
      }
      await send(chunk)
    }
  }
}
if (dir) fixture().catch(e => { console.error(e); process.exit(1) })
else {
  const root = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'kujo-pipe-'))
  const file = name => path.join(root,name)
  const kujo = process.env.KUJO || 'target/debug/kujo'
  const sink = file('result')
  const run = (names, opts, mb=0, failure=null, flags=[]) => {
    const commands = names.map(n => n === 'missing' ? [file('absent')] : [process.execPath,__filename,n,root,String(mb)])
    const src = 'let p := pipe_bytes('+JSON.stringify(commands)+','+JSON.stringify(opts)+')\n'+
      'mut stages := []\nfor s in p["stages"] { stages = push(stages, [s["exitcode"],byte_length(s["stderr"]),s["stderr_truncated"]]) }\n'+
      'print(to_json([p["success"],p["timed_out"],p["cancelled"],byte_length(p["stdout"]),p["stdout_truncated"],stages,process_usage()["peak_rss_bytes"]]))\n'
    fs.writeFileSync(file('case.kujo'),src)
    // Windows exposes the process high-water mark via a retained process handle.
    let result
    if (process.platform === 'win32' && mb) {
      const ps = '$p=Start-Process -FilePath $env:RUNNER_PATH -ArgumentList @("run", "case.kujo") -NoNewWindow -PassThru; $peak=0; while (!$p.HasExited) { $p.Refresh(); $peak=[Math]::Max([long]$peak,[long]$p.PeakWorkingSet64); Start-Sleep -Milliseconds 10 }; $peak | Out-File peak -Encoding ascii; exit $p.ExitCode'
      result = spawnSync('powershell.exe',['-NoProfile','-Command',ps],{cwd:root,encoding:'utf8',timeout:100000,env:{...process.env,RUNNER_PATH:path.resolve(kujo+'.exe')}})
    } else result = spawnSync(kujo,['run',...flags,file('case.kujo')],{encoding:'utf8',timeout:mb?100000:15000})
    assert.ifError(result.error)
    if (failure) {
      assert.ok(result.status > 0)
      assert.match(result.stderr+result.stdout,failure)
      return
    }
    assert.equal(result.status,0,result.stderr)
    const [ok,timeout,cancelled,bytes,cut,stages,rss] = JSON.parse(result.stdout)
    for (const name of names) if (fs.existsSync(file(name))) {
      const pid = Number(fs.readFileSync(file(name)))
      assert.throws(()=>process.kill(pid,0), 'unreaped '+name)
      fs.unlinkSync(file(name))
    }
    return {ok,timeout,cancelled,bytes,cut,stages,rss:rss ?? (mb?Number(fs.readFileSync(file('peak'))):0)}
  }
  try {
    const stream = {stream_stdout_path:sink,max_output_bytes:4096,timeout_ms:90000}
    const peaks = []
    for (const mb of mode === '--large' ? [4,40,256] : [4,40]) {
      const p = run(['producer','slow'],stream,mb)
      console.log(process.platform,process.arch,mb,'MiB',p)
      assert.ok(p.ok && p.cut && p.bytes===4096 && p.rss>0 && p.rss<=256*1024**2)
      assert.deepEqual(p.stages,[[0,4096,true],[0,4096,true]])
      peaks.push(p.rss)
      assert.equal(fs.statSync(sink).size,mb*1024**2)
      const fd = fs.openSync(sink,'r')
      const buf = Buffer.alloc(block.length)
      for (let i=0;i<mb*16;i++) {
        assert.equal(fs.readSync(fd,buf),buf.length)
        assert.ok(buf.equals(block))
      }
      fs.closeSync(fd)
      fs.unlinkSync(sink)
      fs.unlinkSync(file('ack'))
    }
    assert.ok(peaks[1]-peaks[0]<=32*1024**2)
    run(['hang','missing','echo'],stream,0,/stage 1/)
    assert.ok(!fs.existsSync(file('echo')))
    assert.equal(run(['echo','fail','echo2'],stream).stages[1][0],17)
    assert.equal(run(['endless','early'],stream).stages[0][0],23)
    assert.ok(run(['hang','echo'],{...stream,timeout_ms:1200}).timeout)
    assert.ok(run(['hang','cancel'],{...stream,cancel_file:file('stop')}).cancelled)
    assert.ok(!fs.existsSync(sink))
    run(['echo'],{},0,/process-exec|allow-process-exec/,['--untrusted'])
    run(['echo'],stream,0,/filesystem-write|allow-fs-write/,['--allow-process-exec'])
    assert.ok(run(['echo'],{...stream,stdin:'ok-secret',redact_values:['secret']}).ok)
    assert.ok(!fs.readFileSync(sink,'utf8').includes('secret'))
    console.log('pipeline checks passed')
  } finally { fs.rmSync(root,{recursive:true,force:true}) }
}
