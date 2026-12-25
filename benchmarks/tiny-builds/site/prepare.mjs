import {writeFileSync,readFileSync, copyFileSync, mkdirSync} from 'node:fs'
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

const replay = JSON.parse(readFileSync(dir+'coverage.json','utf8'))
const skipped = suites.flatMap(s=>Object.entries(s.tests)
  .filter(([,p])=>p[0]==='SKIP' && p[1]==='SKIP').map(([name])=>s.name+'/'+name))
assert.deepEqual(replay.tests.map(t=>t.pkg+'/'+t.name).sort(),skipped.sort())
for(const {pair} of replay.tests){
  assert.equal(pair.length,2)
  assert(pair.every(x=>['PASS','FAIL','SKIP','TIMEOUT','DEFERRED'].includes(x)))
}
copyFileSync(dir+'coverage.json','public/verification/coverage.json')
mkdirSync('public/verification/cat',{recursive:true})
const parity=parse('cat/parity.jsonl')
for(const host of ['hosted','local']){
  const checks=parse(host==='hosted'?'cat/hosted-parity.jsonl':'cat/parity.jsonl')
  assert.equal(checks.length,2)
  for(const c of checks){
    assert.equal(c.sha256,parity[0].sha256)
    assert.equal(c.passed,c.cases)
    assert(c.identity.every(i=>i.passed))
  }
  for(const lab of [true,false]){
    const file='cat/'+(lab?'':'original-')+host+'.json'
    const data=JSON.parse(readFileSync(dir+file))
    assert.equal(data.rows.length,lab?14:10)
    if(lab)assert.equal(data.hashes[0],current.find(c=>c.tool==='cat').sha256)
    for(const r of data.rows){
      const tool=lab?'cat':r.tool
      const expected=tool==='cat'?parity[0].sha256:current.find(c=>c.tool===tool).sha256
      assert.equal((lab?data:r).hashes[1],expected)
      assert.equal(r.samples.length,18)
      for(const key of ['012','021','102','120','201','210'])
        assert.equal(r.order.filter(x=>x.join('')===key).length,3)
      for(let i=0;i<3;i++){
        const ns=r.samples.map(s=>s[i]).sort((a,b)=>a-b)
        assert(ns[0]>0)
        assert.equal(r.median_ns[i],(ns[8]+ns[9])/2)
      }
      for(const [j,k] of (lab?[0,2]:[0,1]).entries()){
        const wins=r.samples.filter(s=>lab?s[1]<s[k]:s[k]<s[2]).length
        assert.equal(r.paired_wins[j],wins)
      }
    }
    copyFileSync(dir+file,'public/verification/'+file)
  }
}

// Latest repeated trials and full GNU check. Keep earlier ledgers immutable.
const latest = dir+'slim/'
const verified = name => JSON.parse(readFileSync(latest+name+'.json'))
const manifest = verified('manifest')
const parityRows = parse('slim/parity.jsonl')
const regexRows = parse('slim/regex.jsonl')
const full = verified('suites')
const fullHosted = verified('suites-hosted')
const priorGrep = parse('repeat/parity.jsonl').find(r=>r.tool==='grep')
assert.equal(parityRows.length,6)
assert.equal(regexRows.length,4)
const digest = Object.fromEntries(parityRows.map(r=>[r.tool,r.sha256]))
for(const row of parityRows){
  assert.equal(row.sha256,digest[row.tool])
  assert.equal(row.cases,row.passed)
  assert(row.identity.every(x=>x.passed))
}
for(const row of regexRows){
  assert.equal(row.binary,digest.grep)
  assert.equal(row.cases,row.passed)
}
assert.equal(full.length,2)
assert.equal(fullHosted.length,2)
for(const s of [...full,...fullHosted]){
  assert.deepEqual(Object.keys(s.tests).sort(),Object.keys(suites.find(p=>p.name===s.name).tests).sort())
  for(const [key,hash] of Object.entries(s.hashes))assert.equal(hash,digest[key])
  for(const p of Object.values(s.tests))assert(!p.includes('MISSING'))
}
for(const mode of ['control','kujo','hosted-control','hosted-kujo']){
  const passed=readFileSync(latest+mode+'.final','utf8').match(/^PASS: .+$/gm)
  assert.deepEqual(passed.sort(),['big-hole','false-match-mb-non-utf8','many-regex-performance','sjis-mb'].map(n=>'PASS: '+n))
}
const series={}
for(const host of ['hosted','local']){
  for(let i=1;i<=3;i++){
    const run=verified(host+'-'+i)
    assert.equal(run.rows.length,10)
    assert.equal(run.sha256,header.sha256)
    for(const [index,r] of run.rows.entries()){
      assert.equal(r.hashes[1],digest[r.tool])
      assert.equal(r.hashes[0],times[index].binaries[0])
      assert.equal(r.mode,times[index].mode)
      assert.deepEqual(['/usr/bin/'+r.tool,...r.args],times[index].commands[1])
      assert.equal(r.stdout_sha256,times[index].stdout_sha256)
    }
    const pre=verified(host+'-pre-'+i)
    assert.equal(pre.sha256,header.sha256)
    assert.equal(pre.rows.length,4)
    for(const [index,r] of pre.rows.entries()){
      const trial=run.rows[6+index]
      assert.equal(r.tool,'grep')
      assert.equal(r.mode,trial.mode)
      assert.deepEqual(r.args,trial.args)
      assert.equal(r.stdout_sha256,trial.stdout_sha256)
      assert.deepEqual(r.hashes,[priorGrep.sha256,digest.grep,trial.hashes[2]])
    }
    series['pre'+host+i]=pre
    const lab=verified(host+'-cat-'+i)
    const io=verified(host+'-io-'+i)
    assert.equal(lab.hashes[1],digest.cat)
    assert.equal(lab.rows.length,14)
    assert.equal(io.rows.length,4)
    for(const [index,r] of io.rows.entries()){
      assert.equal(r.stdout_sha256,run.rows[6+index].stdout_sha256)
      assert.equal(r.hashes[2],run.rows[6+index].hashes[2])
    }
    for(const [index,r] of lab.rows.entries()){
      const prior=JSON.parse(readFileSync(dir+'cat/local.json')).rows[index]
      for(const k of ['size','flag','mode','sha256','stdout_sha256'])assert.equal(r[k],prior[k])
    }
    for(const r of [...run.rows,...lab.rows,...io.rows,...pre.rows]){
      assert.equal(r.samples.length,18)
      for(const key of ['012','021','102','120','201','210'])
        assert.equal(r.order.filter(x=>x.join('')===key).length,3)
      for(let k=0;k<3;k++){
        const sorted=r.samples.map(s=>s[k]).sort((a,b)=>a-b)
        assert(sorted[0]>0)
        assert.equal(r.median_ns[k],(sorted[8]+sorted[9])/2)
      }
    }
    series[host+i]=run
    series['cat'+host+i]=lab
    series['io'+host+i]=io
  }
}
const pack={manifest,series,full,fullHosted,priorGrepBytes:priorGrep.bytes,parityRows,regexRows}
writeFileSync('public/verification/repeated.json',JSON.stringify(pack))
