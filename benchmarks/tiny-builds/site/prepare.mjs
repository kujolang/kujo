import {readFileSync, copyFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {fileURLToPath} from 'node:url'
process.chdir(fileURLToPath(new URL('.',import.meta.url)))
const root='../compat/results/'
const read=name=>readFileSync(root+name,'utf8').trim()
const rows=name=>read(name+'.jsonl').split('\n').map(s=>JSON.parse(s))
const refs=JSON.parse(read('references.json'))
const cli=rows('strict'), regex=rows('sp'), [header,...times]=rows('sample')
assert.equal(header.bytes,16777216)
assert.equal(times.length,10)
assert.equal(cli.length,6)
assert.deepEqual(regex.map(r=>[r.locale,r.suite].join('/')).sort(),
  ['C.utf8/bre','C.utf8/ere','C/bre','C/ere'])
assert.deepEqual(Object.keys(refs).sort(),['cat','grep','wc'])
assert.equal(header.locale,'C')
for(const record of [...cli,...regex]){
  assert.equal(record.cases-record.passed,(record.failures ?? record.differences).length)
}
for(const tool of ['cat','wc','grep']){
  const both=cli.filter(r=>r.tool===tool)
  assert.deepEqual(both.map(r=>r.locale).sort(),['C','C.utf8'])
  const info=both[0]
  for(const r of both){
    assert.equal(r.sha256,info.sha256)
    assert.equal(r.bytes,info.bytes)
    assert.deepEqual(r.identity.map(i=>i.arg).sort(),['--help','--version'])
  }
  if(tool==='grep') for(const r of regex) assert.equal(r.binary,info.sha256)
  for(const mode of ['file','stdin']){
    const selected=times.filter(r=>r.mode===mode && r.commands[0][0].endsWith('/'+tool))
    assert.equal(selected.length,tool==='cat'?1:2)
    const flags = {cat:[''],wc:['','-l'],grep:['-E ^ERROR','-F ERROR']}
    assert.deepEqual(selected.map(r=>r.commands[0].slice(1,mode==='file'?-1:undefined).join(' ')).sort(),flags[tool])
    for(const r of selected){
      assert.equal(r.commands[1][0],'/usr/bin/'+tool)
      if(mode==='file') assert.equal(r.commands[0].at(-1),'sample.txt')
      if(tool==='cat') assert.equal(r.stdout_sha256,header.sha256)
      assert.deepEqual(r.binaries,[info.sha256,refs[tool].sha256])
      assert.deepEqual(r.commands[0].slice(1),r.commands[1].slice(1))
      for(const [i,group] of [r.kujo,r.gnu].entries()){
        assert.equal(group.length,11)
        const sorted=group.slice(1).map(a=>a[0]).sort((a,b)=>a-b)
        assert.equal(r.median_ns[i],(sorted[4]+sorted[5])/2)
      }
    }
  }
}
for(const file of ['strict.jsonl','sample.jsonl','sp.jsonl','references.json'])
  copyFileSync(root+file,'public/'+file)
