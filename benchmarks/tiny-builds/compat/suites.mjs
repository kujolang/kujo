// Convert the unmodified Automake test ledgers into a paired dashboard input.
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const read=path=>readFileSync(path,'utf8').trim().split('\n')
const outcomes=['PASS','FAIL','SKIP','ERROR','XPASS','XFAIL']
function load(prefix){
  const tests={}
  for(const line of read(prefix+'.results')){
    const [path,status]=line.split(' ')
    assert(outcomes.includes(status),line)
    assert(!(path in tests),'duplicate test: '+path)
    tests[path]=status
  }
  const hashes={}
  for(const line of read(prefix+'.hash')){
    const [sha,tool]=line.split('  src/')
    assert(/^[a-f0-9]{64}$/.test(sha) && tool)
    hashes[tool]=sha
  }
  return {tests,hashes}
}
const suites=['coreutils-9.4','grep-3.11'].map(name=>{
  const control=load(name+'.control')
  const kujo=load(name+'.kujo')
  const keys=[...new Set([...Object.keys(control.tests),...Object.keys(kujo.tests)])].sort()
  return {name,hashes:kujo.hashes,control:control.hashes,
    tests:Object.fromEntries(keys.map(k=>[k.replace(/^\.\//,'').replace(/\.trs$/,''),[control.tests[k]??'MISSING',kujo.tests[k]??'MISSING']]))}
})
console.log(JSON.stringify(suites))
