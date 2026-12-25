const fs = require('node:fs')
const assert = require('node:assert/strict')
const {pathToFileURL} = require('node:url')
const {chromium} = require('playwright')
process.chdir(__dirname)
const data = key => require('../batch2/results/'+key+'.json').tools
const hosted = data('hosted'), local = data('local')
const names = ['echo','yes','head','base64','hexdump','sort','uniq']
const labels = ['2 arguments','1 MiB pipe','First 10 lines','64 KiB · -w0','64 KiB · -C','4,096 lines','12,288 lines']
const link = 'https://github.com/kujolang/kujo/tree/bench/tiny-builds-batch-2/benchmarks/tiny-builds/batch2'
const format = (n,time) => time ? (n/1e6).toFixed(3) : n.toLocaleString('en-US')
const delta = ([a,b]) => (a>b?'+':'')+((a/b-1)*100).toFixed(1)+'%'
for(const t of names) {
  assert.equal(hosted[t].sha256[0],local[t].sha256[0])
  assert.deepEqual(hosted[t].argv,local[t].argv)
  assert.equal(hosted[t].bytes,local[t].bytes)
}
const extraLabels = ['One word','16 MiB pipe','16 MiB output','16 MiB input','1 MiB input','65,537 distinct','196,608 lines']
const median = a => {
  const ns=a.map(v=>v[0]).sort((a,b)=>a-b)
  assert.equal(ns.length,10)
  return (ns[4]+ns[5])/2
}
function longer(key) {
  const input = require('../batch2/results/'+key+'-resources.json')
  return '<details><summary>Supplementary workloads · 10 pairs</summary><article><div>Command</div><div>Time (ms)</div><div>Change</div></article>'+names.map((t,i)=>{
    const pair=input[t].samples.map(median)
    return '<article><div>'+t+'<small>'+extraLabels[i]+'</small></div><div>'+pair.map(x=>format(x,true)).join(' / ')+'</div><div>'+delta(pair)+'</div></article>'
  }).join('')+'</details>'
}
function panel(key) {
  const report = key==='local'?local:hosted
  let passed=0, failed=0
  const rows = names.map((t,i)=>{
    const r=report[t]
    passed+=r.passed
    failed+=r.failures.length
    const cell = (values,time=false) => {
      const [a,b]=values
      return '<div>'+format(a,time)+' / '+format(b,time)+'<br><em style="color:var(--'+(a<b?'mint':'blue')+')">'+delta(values)+'</em></div>'
    }
    return '<article><div>'+t+'<small>'+labels[i]+'</small></div>'+cell(r.sizes)+cell(r.medians_ns,true)+'</article>'
  }).join('')
  const lines=fs.readFileSync('../batch2/results/'+key+'-suites.txt','utf8').trim().split('\n')
  const counts=mode=>{
    const list=lines.filter(l=>l.startsWith(mode+' '))
    assert.equal(list.length,35)
    return ['PASS','FAIL','SKIP','ERROR','TIMEOUT'].map(k=>list.filter(l=>l.endsWith(' '+k)).length+' '+k.toLowerCase()).join(' · ')
  }
  return '<section><h2>'+(key==='local'?'Local Linux VM':'GitHub Actions · Ubuntu 24.04')+'</h2><p>'+report.echo.version+' · '+report.hexdump.version+'</p><article><div>Command</div><div>Bytes</div><div>Time (ms)</div></article>'+rows+'<p>Exact checks · '+passed+' passed · '+failed+' failed</p><p>Kujo · extended head probe · '+counts('kujo')+'<br>GNU control · '+counts('control')+'</p>'+longer(key)+'</section>'
}
// Never regenerate claims from a changed suite outcome.
for (const key of ['local','hosted']) {
  const lines = fs.readFileSync('../batch2/results/'+key+'-suites.txt','utf8').trim().split('\n')
  for (const mode of ['control','kujo']) {
    const tests = lines.filter(l=>l.startsWith(mode+' '))
    assert.equal(new Set(tests).size,35)
    assert(tests.every(l=>l.endsWith(' PASS')))
  }
  const probe = fs.readFileSync('../batch2/results/'+key+'-probe.txt','utf8')
  assert.match(probe,/PROBE kujo tests\/head\/head-c.sh SKIP/)
  const report = key==='local'?local:hosted
  for (const row of Object.values(report)) {
    assert.equal(row.failures.length,0)
    assert.equal(row.identity.length,4)
  }
}
const paired = require('../batch2/results/paired.json')
const gains = Object.entries(paired.tools).map(([tool, record])=>{
  assert.deepEqual(record.sha256.slice(1),local[tool].sha256)
  const workload=require('../batch2/results/local-resources.json')[tool]
  assert.equal(record.input_sha256,workload.input_sha256)
  assert.equal(record.output_sha256,workload.output_sha256)
  assert.deepEqual(record.medians_ns,record.samples_ns.map(samples=>{
    assert.equal(samples.length,18)
    const sorted = [...samples].sort((a,b)=>a-b)
    return (sorted[8]+sorted[9])/2
  }))
  const [old,now]=record.medians_ns
  assert.equal(record.speedup,old/now)
  return '<article><div>'+tool+'</div><div>'+format(old,true)+' / '+format(now,true)+'</div><div>'+record.speedup.toFixed(2)+'×</div></article>'
}).join('')
fs.writeFileSync('public/batch-2.html',`<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Kujo Tiny Builds · Batch 2</title>
<meta name="description" content="Compare seven experimental Kujo executables with GNU and util-linux across two Linux runners.">
<meta name="twitter:card" content="summary_large_image">
<meta property="og:title" content="Kujo Tiny Builds · Seven native tools">
<meta property="og:image" content="https://kujo-tiny-builds.devio-digital.workers.dev/share/batch2-yes.png">
<meta property="og:image:alt" content="Median times for Kujo and GNU yes with 1 MiB and 16 MiB pipe readers on two runners.">
<link rel="icon" href="k.svg"><link rel="stylesheet" href="style.css">
<style>
main{padding:40px 0 90px}article{display:grid;grid-template-columns:1fr 1.35fr 1.25fr;gap:4px;border-bottom:1px solid var(--line);padding:16px 0;font:clamp(11px,2.8vw,19px)/1.6 var(--mono)}
article div+div{text-align:right}em{font-style:normal}small{display:block;color:var(--dim)}
summary{cursor:pointer;color:var(--mint)}main p{max-width:80ch;color:#bfccd6}section{margin:44px 0}main p a{color:var(--mint)}
</style><body>
<header><div class="wrap nav"><a class="brand" href="https://kujolang.ai"><img src="k.svg" alt="" width="34">Kujo</a> / Tiny Builds</div></header>
<main class="wrap"><div class="datasets"><a href="/showcase">All 17 tools</a><a href="/">GNU tools</a><a href="/phase-5">Phase 5 · Native vs VM</a><a aria-current="page" href="/batch-2">Batch 2</a><a href="/batch-3">Batch 3</a></div>
<h1>Seven <span>native tools</span></h1>
<p>Experimental Linux x86-64 builds. Both runners passed all 35 selected GNU scripts after one probe adjustment. The stock head test skipped because Kujo ran below its 1,000 KiB minimum. We extended the memory search downward and kept every assertion unchanged. Hexdump covers selected util-linux layouts. Full drop-in compatibility is unverified.</p>
<p>Each pair shows Kujo / reference. Negative percentages mean fewer bytes or less elapsed time. Sizes count executable files only. The local GNU build uses different compiler settings from Ubuntu’s packages.</p>
${panel('hosted')}${panel('local')}
<h2>Previous vs current Kujo</h2>
<p>Same Linux VM, same inputs. Median wall time over 18 runs per binary with GNU as a third control. These ratios compare two Kujo builds. The reader consumes 16 MiB from yes and closes the pipe. Kujo shares pipe pages with Linux tee(2) and requests a 1 MiB buffer on a default 64 KiB pipe. Both programs start with the same pipe settings. Larger buffers can reduce wakeups at the cost of kernel memory.</p>
<article><div>Tool</div><div>Old / new (ms)</div><div>Speedup</div></article>${gains}
<h2>What we measured</h2>
<p>Each row uses one warm workload in the C locale, including process launch. We alternated order for 30 pairs after four warmups. Times include the Python harness and output goes to /dev/null except for yes. The sort file repeats four words. Expand each supplementary table for a second workload, including a sort of distinct records. The larger hosted sort medians differ by less than 0.4%, too close to establish a reliable advantage. These runs do not establish general throughput.</p>
<p>Checks compare output, diagnostics and exit status in C and C.utf8. Help and version are recorded separately. GNU scripts cover six command families. We enabled the expensive scripts and Valgrind and provisioned a Swedish locale with a space thousands separator. The raw stock skip is preserved in each runner’s probe record. Kujo sort is single-threaded, including when tested with --parallel. Passing those scripts does not establish parallel execution.</p>
<p><a href="${link}">Source, limits and reproduction guide ↗</a> · <a href="${link}/results">Raw samples and scripts’ results ↗</a></p>
<p><a href="share/batch2-size.png">Size chart ↓</a> · <a href="share/batch2-time.png">Short runs ↓</a> · <a href="share/batch2-large.png">Larger workloads ↓</a> · <a href="share/batch2-yes.png">Pipe comparison ↓</a></p>
</main></body></html>\n`)
const file = name=>fs.readFileSync('public/'+name).toString('base64')
async function render() {
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  try {
    const page=await browser.newPage()
    for (const width of [360,1280]) {
      await page.setViewportSize({width,height:900})
      await page.goto(pathToFileURL(process.cwd()+'/public/batch-2.html').href)
      await page.evaluate(()=>document.fonts.ready)
      assert.equal(await page.locator('article').count(),34)
      await page.locator('details').evaluateAll(rows=>rows.forEach(r=>r.open=true))
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
    }
    await page.setViewportSize({width:1600,height:900})
    const extras = require('../batch2/results/hosted-resources.json')
    const vm = require('../batch2/results/local-resources.json')
    const pipe = [
      ['Hosted', '1 MiB', hosted.yes.medians_ns],
      ['Hosted', '16 MiB', extras.yes.samples.map(median)],
      ['Local VM', '1 MiB', local.yes.medians_ns],
      ['Local VM', '16 MiB', vm.yes.samples.map(median)]
    ]
    for(const kind of ['size','time','large','yes']) {
      const focus=kind==='yes'
      const time=kind!=='size'
      const large=kind==='large'
      const rows=(focus?pipe:names).map((t,i)=>{
        const values=focus?t[2]:large?extras[t].samples.map(median):time?hosted[t].medians_ns:hosted[t].sizes
        const bars=values.map((v,j)=>'<div style="width:'+100*v/Math.max(...values)+'%;background:'+(j?'#91a7ff':'#70efbd')+'"></div>').join('')
        return '<section><div>'+(focus?t[0]:t)+'</div><small>'+(focus?t[1]:(large?extraLabels:labels)[i])+'</small><aside>'+bars+'</aside><div>'+format(values[0],time)+'</div><div>'+format(values[1],time)+'</div><div>'+delta(values)+'</div></section>'
      }).join('')
      await page.setContent(`<style>
      @font-face{font-family:Departure;src:url(data:font/woff2;base64,${file('DepartureMono-Regular.woff2')})}
      body{background:#090b0d;color:#f4f7f8;font:30px Departure;margin:46px 72px}
      header,footer{display:flex;justify-content:space-between;align-items:center}
      header{font-size:40px}img{width:62px;background:white;margin-right:18px}
      small,footer{font-size:24px;color:#b9c3ce}header small{margin-left:auto}
      h1{font:62px Departure;letter-spacing:-3px;margin:26px 0 22px}
      section{display:grid;grid-template-columns:170px 270px auto 190px 190px 170px;align-items:center;border-bottom:1px solid #30373e;height:${focus?119:69}px}
      section div{text-align:right}section div:first-child{text-align:left}section div:nth-child(4){color:#70efbd}section div:nth-child(5){color:#91a7ff}
      aside div{height:12px;margin:5px 0}section:first-of-type{font-size:24px;height:48px;color:#bec8d2}
      footer{margin-top:24px;line-height:1.5}
      </style><header><img src="data:image/svg+xml;base64,${file('k.svg')}">Kujo / Tiny Builds<small>BATCH 02 · LINUX x86-64 · EXPERIMENTAL</small></header>
      <h1>${focus?'yes / pipe read · median ms':large?'Larger workloads · median ms':time?'Warm process time · median ms':'Executable size · bytes on disk'}</h1>
      <section><div>${focus?'Runner':'Tool'}</div><div style="text-align:left">Workload</div><div style="text-align:left">Relative per row</div><div>Kujo</div><div>Reference</div><div>Change</div></section>
      ${rows}<footer>${focus?'GNU yes 9.4 · 1 MiB / 30 pairs · 16 MiB / 10 pairs · launch included':'Ubuntu 24.04 · GNU 9.4 + util-linux hexdump · '+(large?'10 pairs, launch included':time?'30 pairs, launch included':'shared libraries excluded')}<br>${focus?'Same reader · Kujo requests a larger kernel pipe buffer where available':'Selected workloads · 35 GNU passes with extended head probe · experimental'}</footer>`)
      await page.evaluate(()=>document.fonts.ready)
      assert(await page.evaluate(()=>document.querySelector('footer').getBoundingClientRect().bottom<=900 && document.documentElement.scrollWidth<=1600))
      await page.screenshot({path:'public/share/batch2-'+kind+'.png'})
    }
  } finally { await browser.close() }
}
render().catch(e=>{console.error(e);process.exitCode=1})
