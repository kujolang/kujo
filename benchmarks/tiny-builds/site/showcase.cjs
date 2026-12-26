const fs = require('node:fs')
const assert = require('node:assert/strict')
const {execFileSync} = require('node:child_process')
const {pathToFileURL} = require('node:url')
const {chromium} = require('playwright')
process.chdir(__dirname)
const {series,parityRows} = require('./public/verification/repeated.json')
const refs = require('./public/verification/references.json')
const median = (samples,n) => {
  assert.equal(samples.length,n)
  assert(samples.every(x=>x>0 && Number.isFinite(x)))
  const a = samples.slice().sort((x,y)=>x-y)
  return (a[Math.floor((n-1)/2)]+a[Math.floor(n/2)])/2
}
function collect(host) {
  const two = require('../batch2/results/'+host+'.json').tools
  const large = require('../batch2/results/'+host+'-resources.json')
  const three = require('../batch3/results/hardening/'+host+'.json').tools
  const all = {}
  for (const [i,r] of series[host+1].rows.entries()) {
    const tool = r.tool
    const info = parityRows.find(x=>x.tool===tool)
    const item = all[tool] ??= {batch:1,sizes:[info.bytes,refs[tool].bytes],runs:[]}
    const samples = [1,2,3].flatMap(k=>{
      const row=series[host+k].rows[i]
      assert.deepEqual([row.tool,row.mode,row.args],[tool,r.mode,r.args])
      assert.equal(row.hashes[1],info.sha256)
      return row.samples
    })
    const label = [...r.args.filter(a=>a!=='sample.txt'),r.mode].join(' ')
    item.runs.push([label,[1,2].map(k=>median(samples.map(s=>s[k]),54))])
  }
  for(const [name,t] of Object.entries(two)){
    const short=t.samples_ns.map(a=>median(a,30))
    assert.deepEqual(short,t.medians_ns)
    all[name]={batch:2,sizes:t.sizes,runs:[
      ['Short',short],['Supplementary',large[name].samples.map(a=>median(a.map(s=>s[0]),10))]
    ]}
  }
  for(const [name,t] of Object.entries(three)){
    all[name]={batch:3,sizes:t.sizes,runs:t.runs.map(r=>{
      const pair=r.samples_ns.map(a=>median(a,15))
      assert.deepEqual(pair,r.medians_ns)
      return [r.label,pair]
    })}
  }
  const runs=Object.values(all).flatMap(t=>t.runs)
  assert.equal(runs.length,38)
  assert.equal(runs.filter(([,p])=>p[0]<p[1]).length,38,'Review the win claims')
  return all
}
const hosted=collect('hosted'), local=collect('local')
const names=Object.keys(hosted)
assert.equal(names.length,17)
const saved=([a,b])=>100*(1-a/b)
const pct=n=>n.toFixed(n<1?2:1)+'%'
const num=n=>n.toLocaleString('en-US')
const ms=p=>p.map(v=>(v/1e6).toFixed(3)).join(' / ')
const range=t=>t.runs.map(([,p])=>saved(p)).sort((a,b)=>a-b)
const span=t=>pct(range(t)[0])+' – '+pct(range(t).at(-1))
const rows=names.map(name=>{
  const t=hosted[name],u=local[name]
  assert.equal(t.sizes[0],u.sizes[0])
  assert(saved(t.sizes)>0)
  assert.deepEqual(t.runs.map(r=>r[0]),u.runs.map(r=>r[0]))
  return `<details><summary><b>${name}</b><div class="track"><i style="width:${saved(t.sizes)}%"></i></div><strong>${pct(saved(t.sizes))}</strong><span>${span(t)}</span></summary>
  <div class="breakdown"><p>Batch 0${t.batch} · ${num(t.sizes[0])} / ${num(t.sizes[1])} bytes on GitHub Actions</p>
  <p>Kujo / original · median milliseconds</p>
  <div class="line"><b>Input</b><b>GitHub</b><b>Local VM</b></div>
  ${t.runs.map(([label,p],i)=>`<div class="line"><span>${label}</span><span>${ms(p)}</span><span>${ms(u.runs[i][1])}</span></div>`).join('')}</div></details>`
}).join('')
const archive='tiny-builds-17.zip'
const cards=['showcase-size','showcase-time']
fs.writeFileSync('public/showcase.html',`<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>17 native tools · Kujo Tiny Builds</title>
<meta property="og:title" content="Kujo Tiny Builds · 17 native tools">
<meta property="og:image" content="https://kujo-tiny-builds.devio-digital.workers.dev/share/showcase-size.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="k.svg"><link rel="stylesheet" href="style.css">
<style>
.intro{width:min(100%,690px)}.hero p{max-width:580px}
.download{display:inline-block;padding:14px 18px;background:var(--mint);color:#071410;border-radius:6px;font:15px var(--mono);margin-top:18px}
.download:hover{color:#111;background:white}
.panel{padding:0 3%;margin-bottom:42px}.panel summary,.head{display:grid;grid-template-columns:15% 39% 12% 29% 5%;align-items:center;text-align:right}
summary b,.head b{text-align:left}.head{padding:20px 0;color:var(--dim);font:14px var(--mono)}
.head span:first-of-type{grid-column:2/4}strong,summary b{color:var(--mint);font-weight:400}
.track{height:10px;background:#29323a}.track i{background:var(--mint);display:block;height:100%}
.breakdown{padding:0 0 12px;color:#c8d1d8}.line{display:grid;grid-template-columns:30% 35% 35%;font:14px/2 var(--mono);text-align:right}
.line>*:first-child{text-align:left}.preview{display:grid;grid-template-columns:1fr 1fr;gap:20px;margin:24px 0}
.preview img{width:100%;border:1px solid var(--line);border-radius:8px}.preview a{font:14px var(--mono);color:var(--mint)}
.notes{margin:40px 0 70px;max-width:850px;color:#c0cad3}.notes a{text-decoration:underline}
@media(max-width:740px){.preview{grid-template-columns:1fr}.track{display:none}.panel summary,.head{grid-template-columns:23% 22% 48% 7%;font-size:clamp(11px,3.1vw,15px)}.head span:first-of-type{grid-column:2}.line{font-size:clamp(10px,2.65vw,14px);grid-template-columns:24% 38% 38%}.line span:first-child{overflow-wrap:anywhere}.chip{display:none}}
</style>
<header><div class="wrap nav"><a class="brand" href="https://kujolang.ai"><img src="k.svg" width="34" alt="">Kujo</a> / Tiny Builds</div></header>
<main class="wrap"><div class="hero"><div class="intro"><div class="label"><i></i> Linux x86-64 · Experimental</div>
<h1>17 tools.<br><span>17 smaller files.</span></h1>
<p>Native Kujo recorded lower median times on 38 of 38 workloads on each runner. These tools implement selected options. GNU compatibility is incomplete.</p>
<a class="download" download href="share/${archive}">Download all 24 PNGs ↓</a></div><div class="chip"></div></div>
<div class="datasets"><a aria-current="page" href="/showcase">All 17 tools</a><a href="/">Batch 1</a><a href="/batch-2">Batch 2</a><a href="/batch-3">Batch 3</a><a href="/phase-5">Phase 5 · Native vs VM</a></div>
<h2>GitHub Actions · Ubuntu 24.04</h2>
<p>Each row shows the reduction in executable size and the range of time saved across that tool’s workloads. Expand for both runners.</p>
<section class="panel"><div class="head"><b>Tool</b><span>Smaller</span><span>Time saved</span></div>${rows}</section>
<h2>Share the results</h2><div class="preview">${cards.map((c,i)=>`<a download href="share/${c}.png"><img src="share/${c}.png" alt="17 tools by ${i?'time saved':'size reduction'}">Download ${i?'timing':'size'} chart ↓</a>`).join('')}</div>
<section class="notes"><h2>How to read the results</h2>
<p>Each percentage compares Kujo with the installed GNU command, except hexdump from util-linux. Sizes exclude shared libraries and child programs. Timing includes launch. Workloads differ by batch and were measured separately. Small differences such as the 0.36% hosted sort lead can reverse on another run.</p>
<p><a href="/">Batch 1</a> pools 54 trials per command and input. <a href="/batch-2">Batch 2</a> uses 30 short and 10 supplementary pairs. <a href="/batch-3">Batch 3</a> uses 15 pairs from the primary run at a6ffb0ed. Its diff timings compare identical files. See the batch pages for inputs, repeat runs and compatibility gaps.</p></section></main></html>`)
async function render(){
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  try {
    const page=await browser.newPage({viewport:{width:1200,height:1500}})
    const base=pathToFileURL(process.cwd()+'/public/showcase.html').href
    await page.goto(base)
    for(const [i,card] of cards.entries()){
      const value=name=>i?range(hosted[name]).at(-1):saved(hosted[name].sizes)
      const lines=names.slice().sort((a,b)=>value(b)-value(a)).map(name=>{
        const t=hosted[name],high=value(name),low=i?range(t)[0]:0
        return `<section><b>${name}</b><div><i style="left:${low}%;width:${high-low}%"></i></div><span>${i?span(t):pct(high)}</span></section>`
      }).join('')
      await page.setContent(`<!doctype html><style>
      @font-face{font-family:Departure;src:url(DepartureMono-Regular.woff2)}
      *{box-sizing:border-box}body{background:#090b0d;color:#f5f7fa;font:30px Departure;margin:56px 68px}
      header,section{display:flex;align-items:center}img{width:62px;margin-right:20px;background:white;filter:invert(1)}
      small{margin-left:auto;color:#70efbd;font-size:23px}h1{font:70px Departure;letter-spacing:-5px;margin:40px 0 6px}
      p,footer{color:#b8c2cb;font:23px/1.6 Departure;margin:0 0 30px}
      section{height:62px;border-top:1px solid #29323a}b{width:170px;font-weight:400}
      section div{flex:1;background:#232832;height:13px;position:relative}
      i{position:absolute;min-width:5px;height:100%;background:${i?'#91a7ff':'#70efbd'}}
      span{width:${i?315:170}px;text-align:right;color:${i?'#acbdff':'#70efbd'}}
      footer{border-top:1px solid #29323a;padding-top:24px}</style>
      <header><img src="k.svg">Kujo / Tiny Builds<small>LINUX x86-64 · EXPERIMENTAL</small></header>
      <h1>${i?'38 lower median times':'17 smaller binaries'}</h1>
      <p>${i?'Time saved across selected workloads · min to max':'Reduction in executable bytes · shared libraries excluded'} · 0–100%</p>
      ${lines}<footer>GitHub Actions · Ubuntu 24.04 · GNU and util-linux (hexdump)<br>Selected features only · Full compatibility remains open</footer>`)
      await page.evaluate(()=>document.fonts.ready)
      assert(await page.evaluate(()=>document.fonts.check('30px Departure') && document.images[0].naturalWidth>0 &&
        document.documentElement.scrollWidth<=innerWidth && document.querySelector('footer').getBoundingClientRect().bottom<innerHeight))
      await page.screenshot({path:'public/share/'+card+'.png'})
    }
    for(const width of [320,390,768,1280]){
      await page.setViewportSize({width,height:900})
      await page.goto(base)
      await page.evaluate(()=>document.fonts.ready)
      assert.equal(await page.locator('details').count(),17)
      await page.locator('summary').first().click()
      assert.equal(await page.locator('details[open]').count(),1)
      await page.locator('details').evaluateAll(items=>items.forEach(d=>d.open=true))
      assert.equal(await page.locator('.line:visible').count(),55)
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'overflow '+width)
    }
  } finally { await browser.close() }
  const cwd='public/share'
  const files=fs.readdirSync(cwd).filter(f=>f.endsWith('.png')&&!f.startsWith('phase5-')).sort()
  assert.equal(files.length,24)
  fs.rmSync(cwd+'/'+archive,{force:true})
  execFileSync('zip',['-Xq',archive,...files],{cwd})
  execFileSync('unzip',['-tq',archive],{cwd})
}
render().catch(e=>{console.error(e);process.exitCode=1})
