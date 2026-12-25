const fs = require('node:fs')
const assert = require('node:assert/strict')
const {pathToFileURL} = require('node:url')
const {chromium} = require('playwright')
process.chdir(__dirname)
const root='../batch3/results/hardening/'
const link='https://github.com/kujolang/kujo/tree/bench/tiny-builds-batch-3/benchmarks/tiny-builds/batch3'
const hosts={hosted:'GitHub Actions · Ubuntu 24.04',local:'Local VM · Ubuntu 26.04'}
const views={size:'Executable bytes',short:'Short runs · ms',large:'Larger runs · ms'}
const names=['cut','tr','tail','diff','find','du','xargs']
const labels=['Columns','Byte maps','Last records','Line changes','File search','Disk usage','Arguments']
const charts=[]
const evidence=[]
const data={}
const upstream=[]
const scriptCounts={cut:2,tr:2,tail:33,diff:23,find:14,du:30,xargs:2}
function suite(host,title){
  const ledger=fs.readFileSync((host==='baseline'?'../batch3/results/':root)+host+'-gnu.txt','utf8').trim().split('\n').map(line=>{
    const match=line.match(/^GNU (kujo|control) (\w+) (.+) (PASS|FAIL|SKIP|ERROR|XFAIL|XPASS|UNRESOLVED|TIMEOUT|UNSUPPORTED|UNTESTED)$/)
    assert(match,'Malformed result '+line)
    const [,mode,tool,id,result]=match
    assert(names.includes(tool))
    return {mode,tool,id,result,deja:id.startsWith('dejagnu')}
  })
  const counts=entries=>{
    const grouped={}
    for(const {result} of entries) grouped[result]=(grouped[result]||0)+1
    return Object.entries(grouped).sort(([a],[b])=>a==='PASS'?-1:b==='PASS'?1:a.localeCompare(b))
      .map(([key,n])=>'<span class="r-'+key+'">'+n+' '+key+'</span>').join(' ')
  }
  const rows=deja=>names.filter(t=>!deja||['find','xargs'].includes(t)).map(t=>{
    const [kujo,gnu]=['kujo','control'].map(m=>ledger.filter(e=>e.tool===t && e.mode===m && e.deja===deja))
    if (!deja) {
      assert.equal(new Set(gnu.map(e=>e.id)).size,scriptCounts[t])
      assert.deepEqual(kujo.map(e=>e.id),gnu.map(e=>e.id))
      assert.equal(kujo.length,scriptCounts[t])
    } else {
      assert(gnu.length>0 && kujo.length>0)
    }
    return '<tr><th scope="row">'+t+'</th><td>'+counts(kujo)+'</td><td>'+counts(gnu)+'</td></tr>'
  }).join('')
  const table=(name,deja)=>'<table><thead><tr><th>'+name+'</th><th>Kujo</th><th>GNU</th></tr></thead><tbody>'+rows(deja)+'</tbody></table>'
  const tests=ledger.filter(e=>!e.deja&&e.mode==='kujo')
  const n=tests.filter(e=>e.result==='PASS').length
  assert.equal(tests.length,106)
  return '<article><h3>'+title+'</h3><p>'+n+' of '+tests.length+' scripts passed on Kujo</p>'+
    table('Scripts',false)+table('DejaGNU',true)+
    '<div class="links"><a href="'+link+'/results/'+(host==='baseline'?'':'hardening/')+host+'-gnu.txt">All '+host+' outcomes ↗</a></div></article>'
}

for (const [host,title] of Object.entries(hosts)) {
  upstream.push(suite(host,title))
  const report=JSON.parse(fs.readFileSync(root+host+'.json')).tools
  const repeat=JSON.parse(fs.readFileSync(root+host+'-repeat.json')).tools
  const stress=fs.readFileSync(root+host+'-stress.txt','utf8').trim().split('\n')
  assert.deepEqual(stress.map(line=>line.split(' ')[0]),names)
  const extra=stress.reduce((n,line)=>{
    assert.match(line,/^\w+ \d+ passed$/)
    return n+Number(line.split(' ')[1])
  },0)
  assert.equal(extra,280)
  assert.deepEqual(Object.keys(report),names)
  assert.deepEqual(Object.keys(repeat),names)
  data[host]=report
  let passed=0
  for (const name of names) {
    const item=report[name]
    assert.equal(item.failed,0)
    assert.equal(repeat[name].failed,0)
    assert.equal(repeat[name].passed,item.passed)
    assert.deepEqual(repeat[name].sha256,item.sha256)
    assert.deepEqual(repeat[name].sizes,item.sizes)
    assert.equal(repeat[name].runs.length,2)
    for (const [i,run] of repeat[name].runs.entries()) {
      assert.deepEqual(run.argv,item.runs[i].argv)
      assert.equal(run.label,item.runs[i].label)
      assert.equal(run.stdin,item.runs[i].stdin)
      assert.equal(run.stdout_sha256,item.runs[i].stdout_sha256)
      assert.deepEqual(run.medians_ns,run.samples_ns.map(samples=>{
        assert.equal(samples.length,15)
        return [...samples].sort((a,b)=>a-b)[7]
      }))
    }
    assert.equal(item.sha256[0],data.hosted[name].sha256[0])
    assert.equal(item.sizes[0],data.hosted[name].sizes[0])
    assert.equal(item.runs.length,2)
    passed+=item.passed
    for (const [i,run] of item.runs.entries()) {
      assert.deepEqual(run.argv,data.hosted[name].runs[i].argv)
      if (name!=='du' && name!=='find') assert.equal(run.stdout_sha256,data.hosted[name].runs[i].stdout_sha256)
      assert.deepEqual(run.medians_ns,run.samples_ns.map(samples=>{
        assert.equal(samples.length,15)
        return [...samples].sort((a,b)=>a-b)[7]
      }))
    }
  }
  assert.equal(passed,524)
  const lines=fs.readFileSync(root+host+'-suites.txt','utf8').trim().split('\n')
  const stats=['kujo','control'].map(mode=>{
    const tests=lines.filter(l=>l.startsWith('SCRIPT '+mode+' '))
    assert.equal(new Set(tests.map(t=>t.split(' ')[2])).size,11)
    assert.equal(tests.length,11)
    assert(tests.every(l=>l.endsWith(' 0')))
    const retries=lines.filter(l=>l.startsWith('PROBE '+mode+' ')).length
    return (tests.length-retries)+' stock + '+retries+' adjusted passes'
  })
  const versions=['cut','diff','find'].map(t=>report[t].banners['--version'][1].split('\n')[0].split('GNU ')[1].replace(')',''))
  evidence.push('<div><h2>'+title+'</h2><p>'+versions.join(' · ')+'</p><p>'+passed+' exact comparisons + '+extra+' boundary checks passed</p><p>Kujo sample · '+stats[0]+'<br>GNU sample · '+stats[1]+'</p></div>')
  for (const [view,heading] of Object.entries(views)) {
    const rows=names.map((t,i)=>{
      const r=report[t]
      const run=r.runs[view==='short'?0:1]
      const values=view==='size'?r.sizes:run.medians_ns
      const label=view==='size'?labels[i]:run.label
      const display=values.map(v=>view==='size'?v.toLocaleString('en-US'):(v/1e6).toFixed(3))
      const delta=100*(values[0]/values[1]-1)
      const change=(delta>0?'+':'')+delta.toFixed(1)+'%'
      const bars=values.map((v,j)=>'<div class="bar"><div class="rail"><div class="fill" style="width:'+100*v/Math.max(...values)+'%"></div></div>'+display[j]+'</div>').join('')
      return {t,label,values,display,change,html:'<div class="row"><div class="command">'+t+'<small>'+label+'</small></div><div class="bars">'+bars+'</div><div class="delta">'+change+'<small>'+(view==='size'?'bytes':'time')+'</small></div></div>'}
    })
    const wins=rows.filter(r=>r.values[0]<r.values[1]).length
    console.log(host,view,wins,rows.map(r=>r.change).join(' '))
    const repeated=names.filter(t=>{
      const [k,g]=repeat[t].runs[view==='short'?0:1].medians_ns
      return k<g
    }).length
    const note=view==='size'?'':(' · Repeat run '+repeated+' of 7')
    charts.push({key:host+'-'+view,title,heading,rows,view,html:'<div data-chart="'+host+'-'+view+'" '+(charts.length?'hidden':'')+'><h2>'+heading+'</h2><p class="note">'+title+' · Kujo lower on '+wins+' of 7'+note+'</p>'+rows.map(r=>r.html).join('')+'</div>'})
  }
}
const baseline=suite('baseline','Pre-fix baseline · GitHub Actions')
const page=`<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Kujo Tiny Builds · Batch 3</title><link rel="stylesheet" href="style.css"><link rel="icon" href="k.svg">
<meta name="twitter:card" content="summary_large_image"><meta property="og:title" content="Kujo Tiny Builds · Seven developer tools">
<meta property="og:image" content="https://kujo-tiny-builds.devio-digital.workers.dev/share/batch3-hosted-large.png">
<style>.evidence{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(360px,100%),1fr));gap:24px;margin:40px 0}.evidence p,section p{margin:9px 0 15px}.links{flex-wrap:wrap;margin:20px 0 36px}.links a{font:14px var(--mono)}.command small{line-height:1.35}.row .bars{min-width:0}#controls{flex-wrap:wrap}.spec{flex-wrap:wrap}.gnu{padding-top:18px;border-top:1px solid var(--line)}.gnu article{min-width:0}.gnu h3,summary{font:16px var(--mono)}.gnu .evidence{margin:20px 0 0}.gnu table{width:100%;font:12px/1.7 var(--mono);border-collapse:collapse;margin:16px 0;text-align:left}.gnu td,.gnu th{padding:9px 4px;vertical-align:top;border-bottom:1px solid var(--line)}.gnu th{font-weight:400}.gnu th:first-child{width:20%}.gnu td{width:40%}.gnu td span{display:inline-block;white-space:nowrap;color:#f6b089}.gnu td .r-PASS{color:var(--mint)}.gnu td :is(.r-SKIP,.r-XFAIL){color:var(--dim)}.gnu details{margin:0 0 32px}.gnu summary{color:var(--blue);cursor:pointer}.gnu details article{max-width:650px}@media(max-width:450px){.gnu table{font-size:11px}.gnu td,.gnu th{padding:7px 1px}}
</style>
<header><div class="wrap nav"><a class="brand" href="https://kujolang.ai"><img src="k.svg" alt="" width="34">Kujo</a> / Tiny Builds</div></header>
<main class="wrap"><div class="hero"><div class="intro"><div class="label"><i></i> Batch 03 · a6ffb0ed · Experimental</div>
<h1>Seven <span>dev tools</span></h1><p>Native Kujo vs GNU on selected workloads. <a href="#suites">GNU compatibility is incomplete ↓</a></p>
<div class="spec"><span>Linux x86-64</span><span>No libc</span><span>No runtime</span></div></div><div class="chip"></div></div>
<div class="datasets"><a href="/showcase">All 17 tools</a><a href="/">GNU tools</a><a href="/phase-5">Phase 5 · Native vs VM</a><a href="/batch-2">Batch 2</a><a aria-current="page" href="/batch-3">Batch 3</a></div>
<section class="panel"><div class="switch"><button data-view="size" aria-pressed="true">Binary size</button><button data-view="short" aria-pressed="false">Short runs</button><button data-view="large" aria-pressed="false">Larger runs</button></div>
<div class="inside"><div class="title"><div class="legend"><span>Kujo</span><span>GNU</span></div><div id="controls"><button data-host="hosted" aria-pressed="true">Hosted</button><button data-host="local" aria-pressed="false">Local VM</button></div></div>
<div aria-live="polite">${charts.map(c=>c.html).join('')}</div>
<p>Each row has its own scale. Negative percentages mean fewer bytes or less time.</p>
<div class="links"><a id="download" download href="share/batch3-hosted-size.png">Download chart ↓</a><a href="${link}/results/hardening">Samples and script results ↗</a></div></div></section>
<div class="evidence">${evidence.join('')}</div>
<section class="gnu" id="suites"><h2>GNU compatibility</h2>
<p>Both runners tested one replacement at a time against coreutils 9.4, diffutils 3.10 and findutils 4.9.0. These are experimental tools. Keep the GNU originals installed.</p>
<p>The 106 command scripts include skips and expected failures (XFAIL). An unexpected pass (XPASS) is shown separately. The large-subopt XPASS is checked separately. Both forward and reverse patches reconstructed the target under a 64 MiB limit. Both walkers also matched GNU across 96 roots under that limit. DejaGNU reports individual outcomes for find and xargs. One case can produce multiple errors or failures, so those counts are not test totals.</p>
<div class="evidence">${upstream.join('')}</div>
<details><summary>Compare the original hosted run</summary>${baseline}</details></section>
<section><h2>What the numbers cover</h2><p>Each timing is the median of 15 alternating pairs after three warmups. Launch and exit are included. Output goes to /dev/null after a separate byte comparison. The diff cases compare identical files. Both xargs programs launch /bin/echo. Executable sizes exclude shared libraries and child programs.</p>
<p>These experimental tools implement selected options. The checks compare output, diagnostics and status under C and C.utf8. Branded help and version are separate. The separate eleven-script sample includes two conditional retries. The full suite tables above use unmodified scripts. The cut check extends the memory search below 1,000 KiB after the stock probe skips. The diff script uses /proc/version when the kernel reports a nonzero size for /proc/cmdline. Both adjustments preserve the original assertions. The raw skips and repeat timings are linked below.</p>
<div class="links"><a href="${link}">Source, limits and reproduction ↗</a></div></section></main><script src="batch3.js"></script></html>\n`
fs.writeFileSync('public/batch-3.html',page)
async function render(){
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  try {
    const tab=await browser.newPage()
    for(const width of [320,390,1280]){
      await tab.setViewportSize({width,height:920})
      await tab.goto(pathToFileURL(process.cwd()+'/public/batch-3.html').href)
      await tab.evaluate(()=>document.fonts.ready)
      assert.equal(await tab.locator('#suites table:visible').count(),4)
      await tab.locator('#suites summary').click()
      assert.equal(await tab.locator('#suites table:visible').count(),6)
      assert(await tab.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'suite overflow '+width)
      for (const chart of charts) {
        await tab.locator('[data-host="'+chart.key.split('-')[0]+'"]').click()
        await tab.locator('[data-view="'+chart.view+'"]').click()
        assert.equal(await tab.locator('[data-chart]:visible .row').count(),7)
        assert.equal(await tab.locator('#download').getAttribute('href'),'share/batch3-'+chart.key+'.png')
        assert(await tab.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'overflow '+width)
      }
    }
    await tab.setViewportSize({width:1600,height:900})
    for (const chart of charts) {
      const rows=chart.rows.map(r=>'<section><div>'+r.t+'</div><small>'+r.label+'</small><aside>'+r.values.map((v,i)=>'<div style="background:'+(i?'#91a7ff':'#70efbd')+';width:'+100*v/Math.max(...r.values)+'%"></div>').join('')+'</aside><div>'+r.display[0]+'</div><div>'+r.display[1]+'</div><div>'+r.change+'</div></section>').join('')
      await tab.setContent(`<style>
      @font-face{font-family:Departure;src:url(DepartureMono-Regular.woff2)}
      body{background:#090b0d;color:#f4f7f8;font:30px Departure;margin:46px 72px}
      header{display:flex;align-items:center;font-size:40px}img{width:62px;background:white;margin-right:18px}
      small,footer{font-size:23px;color:#b9c3ce}header small{margin-left:auto}
      h1{font:60px Departure;letter-spacing:-3px;margin:26px 0 22px}
      section{display:grid;grid-template-columns:154px 310px auto 190px 190px 165px;align-items:center;border-bottom:1px solid #30373e;height:69px}
      section div{text-align:right}section div:first-child{text-align:left}section div:nth-child(4){color:#70efbd}section div:nth-child(5){color:#91a7ff}
      aside div{height:12px;margin:5px 0}section:first-of-type{font-size:24px;height:48px;color:#bec8d2}
      footer{margin-top:24px;line-height:1.5}</style>
      <header><img src="k.svg">Kujo / Tiny Builds<small>BATCH 03 · LINUX x86-64 · EXPERIMENTAL</small></header>
      <h1>${chart.heading}</h1><section><div>Tool</div><small>Workload</small><small>Relative per row</small><div>Kujo</div><div>GNU</div><div>Change</div></section>
      ${rows}<footer>${chart.title} · ${chart.view==='size'?'On disk · excludes shared libraries and child programs':'Median of 15 pairs after warmup · launch included'}<br>Selected workloads · GNU suite failures remain · Lower is better</footer>`)
      await tab.evaluate(()=>document.fonts.ready)
      assert(await tab.evaluate(()=>document.fonts.check('30px Departure') && document.querySelector('img').naturalWidth>0 && document.querySelector('footer').getBoundingClientRect().bottom<=900 && document.documentElement.scrollWidth<=1600))
      await tab.screenshot({path:'public/share/batch3-'+chart.key+'.png'})
    }
  }finally{await browser.close()}
}
render().catch(e=>{console.error(e);process.exitCode=1})
