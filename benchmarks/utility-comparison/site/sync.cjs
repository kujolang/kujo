// Regenerate browser input only after verifying the timed rounds from Actions.
const fs = require('node:fs')
const assert = require('node:assert/strict')
process.chdir(__dirname)
const root = '../restricted-linux-x64'
const hosts = JSON.parse(fs.readFileSync(root+'/hosts.json'))
const snapshots = hosts.map(({cpu,job}, index)=>{
  const dir = root+'/run-'+(index+1)+'/'
  const csv = []
  const keys = new Set()
  for(const [name,summary,count] of [['runs','summary',36],['search-runs','search',24]]){
    const lines = file=>fs.readFileSync(dir+file+'.csv','utf8').trim().split('\n')
    const raw=lines(name).slice(1).map(line=>line.split(','))
    const [header,...rows]=lines(summary)
    if(!csv.length) csv.push(header)
    assert.equal(header,csv[0])
    assert.equal(rows.length,count)
    assert.equal(raw.length,count*24)
    rows.forEach((line,i)=>{
      const values=line.split(',')
      const key=values.slice(0,3).join(',')
      assert(!keys.has(key))
      keys.add(key)
      const batch=raw.slice(i*24,i*24+24)
      batch.forEach((r,j)=>{
        assert.equal(r.slice(1,4).join(','),key)
        assert.equal(+r[4],j)
      })
      for(let j=0;j<3;j++){
        const times=batch.map(r=>+r[5+j]).sort((a,b)=>a-b)
        assert(times[0]>0)
        assert.equal(+values[j+3],Math.round((times[11]+times[12])/2000))
        assert.equal(+values[j+6],Math.round(times[22]/1000))
      }
      csv.push(line)
    })
  }
  return {cpu,job,csv:csv.join('\n')+'\n'}
})
assert.equal(snapshots.length,3)
fs.writeFileSync('public/data.js','const snapshots = '+JSON.stringify(snapshots,null,2)+';\n')
