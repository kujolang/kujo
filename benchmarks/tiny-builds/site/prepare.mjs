import {readFileSync, copyFileSync, mkdirSync} from 'node:fs'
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

// Evidence from the new three-way runner must refer to the same binaries
// for every mode. Keep the historical comparison available independently.
const dir='../compat/verification/'
const parse=file=>readFileSync(dir+file,'utf8').trim().split('\n').map(line=>JSON.parse(line))
const latestRefs=JSON.parse(readFileSync(dir+'references.json','utf8'))
const current=parse('new.jsonl')
const upstream=parse('regex.jsonl')
assert.equal(current.length,6)
assert.equal(upstream.length,4)
assert.deepEqual(current.map(row=>row.tool+'/'+row.locale).sort(),cli.map(row=>row.tool+'/'+row.locale).sort())
assert.deepEqual(upstream.map(row=>row.locale+'/'+row.suite).sort(),regex.map(row=>row.locale+'/'+row.suite).sort())
for(const row of upstream) {
  assert.equal(row.binary,current.find(r=>r.tool==='grep').sha256)
  assert.equal(row.cases,row.passed+row.differences.length)
}
for(const row of current){
  assert.equal(row.sha256,current.find(r=>r.tool===row.tool).sha256)
  assert.equal(row.bytes,current.find(r=>r.tool===row.tool).bytes)
  assert.equal(row.cases,row.passed+row.failures.length)
  assert.deepEqual(row.identity.map(i=>i.arg).sort(),['--help','--version'])
}
for(const name of ['local','hosted','previous-hosted','previous-local','mapped-local','mapped-hosted','small-hosted','small-local']){
  const matched=name.includes('-') ? parse(name.split('-')[0]+'-new.jsonl') : current
  const data=JSON.parse(readFileSync(dir+name+'.json','utf8'))
  assert.equal(data.sha256,header.sha256)
  assert.equal(data.rows.length,10)
  for(const [i,r] of data.rows.entries()){
    const t=times[i]
    assert.equal(r.mode,t.mode)
    assert.deepEqual(['/usr/bin/'+r.tool,...r.args],t.commands[1])
    assert.equal(r.stdout_sha256,t.stdout_sha256)
    assert.equal(r.hashes[0],t.binaries[0])
    assert.equal(r.hashes[1],matched.find(c=>c.tool===r.tool).sha256)
    assert.equal(r.same_gnu,r.hashes[2]===t.binaries[1])
    if(name==='local') {
      assert.equal(r.hashes[2],latestRefs[r.tool].sha256)
      assert.equal(latestRefs[r.tool].version,refs[r.tool].version)
    } else if(name.endsWith('local')) assert(r.same_gnu)
    assert.equal(r.samples.length,18)
    assert.equal(r.order.length,18)
    for(const key of ['012','021','102','120','201','210'])
      assert.equal(r.order.filter(x=>x.join('')===key).length,3)
    for(let k=0;k<3;k++){
      const ns=r.samples.map(s=>s[k]).sort((a,b)=>a-b)
      assert(ns[0]>0)
      assert.equal(r.median_ns[k],(ns[8]+ns[9])/2)
      if(k<2)assert.equal(r.paired_wins[k],r.samples.filter(s=>s[k]<s[2]).length)
    }
  }
}
const suites=JSON.parse(readFileSync(dir+'suites.json','utf8'))
const previous=JSON.parse(readFileSync(dir+'previous-suites.json','utf8'))
for(const s of suites){
  const prior=previous.find(candidate=>candidate.name===s.name)
  assert.deepEqual(Object.keys(s.tests).sort(),Object.keys(prior.tests).sort())
  assert.deepEqual(Object.keys(s.hashes).sort(),s.name==='grep-3.11'?['grep']:['cat','wc'])
  assert.equal(Object.keys(s.tests).length,{'coreutils-9.4':1119,'grep-3.11':353}[s.name])
  for(const pair of Object.values(s.tests)){
    assert.equal(pair.length,2)
    assert(pair.every(x=>['PASS','FAIL','SKIP','XFAIL','XPASS','ERROR'].includes(x)))
  }
  for(const [tool,sha] of Object.entries(s.hashes))
    assert.equal(sha,current.find(c=>c.tool===tool).sha256)
}
assert.equal(suites.length,2)
mkdirSync('public/verification',{recursive:true})
for(const file of ['references.json','previous-hosted.json','previous-local.json','previous-suites.json','local.json','hosted.json','mapped-hosted.json','mapped-local.json','small-hosted.json','small-local.json','suites.json','new.jsonl','regex.jsonl'])
  copyFileSync(dir+file,'public/verification/'+file)
