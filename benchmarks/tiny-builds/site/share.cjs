// Render exact chart data and local brand assets with Chromium. No remote fonts.
const fs = require('node:fs')
const {chromium} = require('playwright')
const assert = require('node:assert/strict')
process.chdir(__dirname)
const read = name => JSON.parse(fs.readFileSync('../compat/verification/slim/'+name+'.json'))
const asset = (file,mime) => 'data:'+mime+';base64,'+fs.readFileSync('public/'+file).toString('base64')
const median = xs => {
  xs.sort((a,b)=>a-b)
  return (xs[(xs.length-1)>>1]+xs[xs.length>>1])/2
}
function row(label,items) {
  const [k,g] = [1,2].map(col=>median(items.flatMap(item=>item.samples.map(s=>s[col]))))
  const delta = (100*Math.abs(k-g)/Math.max(k,g)).toFixed(1)
  const bar = (value,id) => '<div class="bar '+id+'"><div><i style="width:'+100*value/Math.max(k,g)+'%"></i></div>'+(value/1e6).toFixed(3)+' ms</div>'
  return '<section><header>'+label+'<span class="'+(k<g?'mint':'blue')+'">'+(k<g?'Kujo':'GNU')+' −'+delta+'%</span></header>'+bar(k,'mint')+bar(g,'blue')+'</section>'
}
const logo = asset('k.svg','image/svg+xml')
const font = asset('DepartureMono-Regular.woff2','font/woff2')
const css = `
@font-face{font-family:Departure;src:url(${font}) format('woff2')}
*{box-sizing:border-box}
body{margin:0;background:#090b0d;color:#f6f7f8;font:28px Departure;letter-spacing:-.035em;padding:61px 68px}
header,.bar,footer,aside{display:flex;align-items:center;justify-content:space-between}
img{width:65px;height:65px;filter:invert(1);background:white;margin-right:18px}
b{font-weight:400;display:flex;align-items:center;font-size:47px}
aside{color:#a9b1bd;font-size:25px;letter-spacing:.01em}
aside span{border:2px solid #39414c;border-radius:50px;padding:10px 22px}
h1{font-size:98px;line-height:1;font-weight:400;margin:56px 0 22px;letter-spacing:-.07em}
p{color:#b0b8c3;margin:0;font-size:27px}
.legend{display:flex;gap:36px;margin:42px 0 24px;font-size:26px}
.legend span:before{content:'';display:inline-block;width:21px;height:21px;margin-right:12px;background:currentColor}
.legend em{font-style:normal;margin-left:auto;color:#adb6c1}
.mint{color:#70efbd}.blue{color:#91a7ff}
section{border-top:2px solid #2a3036;padding:20px 0 20px}
section header{font-size:34px;margin-bottom:14px}
.bar{margin-top:8px;font-size:26px;font-variant-numeric:tabular-nums}
.bar div{width:79%;background:#1c2127;height:24px}
.bar i{height:100%;display:block;background:currentColor}
article{position:absolute;bottom:54px;width:944px;border-top:2px solid #2a3036;padding-top:26px}
article p{font-size:23px;line-height:1.5}
footer{font-size:23px;margin-top:24px;color:#e5e9ee}
footer span{color:#70efbd}
`
async function overview(page){
  const refs=read('../references')
  const checks=fs.readFileSync('../compat/verification/slim/parity.jsonl','utf8').trim().split('\n').map(JSON.parse)
  const old=fs.readFileSync('../compat/verification/repeat/parity.jsonl','utf8').trim().split('\n').map(JSON.parse).find(t=>t.tool==='grep')
  const current=checks.find(t=>t.tool==='grep')
  const runs=[1,2,3].map(i=>read('hosted-'+i))
  for(const i of [1,2,3])for(const item of read('hosted-pre-'+i).rows)
    assert.deepEqual(item.hashes,[old.sha256,current.sha256,refs.grep.sha256])
  const sized=[['Previous Kujo',old.bytes,'#a9b1bd'],['GNU grep 3.11',refs.grep.bytes,'#91a7ff'],['Compact Kujo',current.bytes,'#70efbd']]
  const less=bytes=>(100*(1-current.bytes/bytes)).toFixed(1)+'%'
  const bars=sized.map(([name,n,color])=>`<section style="color:${color}"><header>${name}<span>${n.toLocaleString('en-US')} B</span></header><div class="bar"><div><i style="width:${100*n/old.bytes}%"></i></div></div></section>`).join('')
  await page.setContent(`<!doctype html><style>${css}
    h1{font-size:91px;margin-top:62px}main{margin-top:62px}
    .bar div{width:100%;height:40px}section{padding:29px 0 33px}
    section header{margin-bottom:23px}footer{font-size:22px}
    .stats{display:flex;margin-top:38px;gap:72px}.stats span{display:block;font-size:69px;margin-bottom:6px}
    </style><aside><b><img src="${logo}">Kujo</b><span>TINY BUILDS / 01</span></aside>
    <h1>Smaller grep<span class="mint">.</span></h1><p>Linux x86-64 · Executable bytes on disk</p>
    <main>${bars}<div class="stats"><p><span class="mint">${less(old.bytes)}</span>smaller than before</p><p><span class="mint">${less(refs.grep.bytes)}</span>smaller than GNU</p></div></main>
    <article><p>Kujo includes Unicode tables and ELF headers.<br>GNU size excludes shared libraries.</p>
    <footer><span>kujolang.ai</span>EXPERIMENTAL / 3c5417b7 → ${read('manifest').commit.slice(0,8)}</footer></article>`)
  await page.evaluate(()=>document.fonts.ready)
  assert(await page.evaluate(()=>document.fonts.check('28px Departure') && document.querySelector('img').naturalWidth>0 && document.documentElement.scrollWidth===1080 && document.querySelector('main').getBoundingClientRect().bottom<=document.querySelector('article').getBoundingClientRect().top))
  await page.screenshot({path:'public/share/grep-size.png'})
  const metrics=runs[0].rows.flatMap((r,i)=>{
    if(r.mode!=='file')return []
    const info=checks.find(c=>c.tool===r.tool)
    const ref=refs[r.tool]
    const samples=runs.flatMap(run=>{
      const item=run.rows[i]
      assert.deepEqual(item.args,r.args)
      assert.equal(item.mode,'file')
      assert.equal(item.tool,r.tool)
      assert.deepEqual(item.hashes.slice(1),[info.sha256,ref.sha256])
      return item.samples
    })
    assert.equal(samples.length,54)
    const command=[r.tool,...r.args.slice(0,-1)].join(' ')
    return [{command,size:[info.bytes,ref.bytes],speed:[1,2].map(k=>median(samples.map(s=>s[k])))}]
  })
  const selected=['cat','wc','grep -F ERROR'].map(name=>metrics.find(m=>m.command===name))
  const pair=(values,size)=>{
    const [k,g]=values
    const delta=(100*Math.abs(1-k/g)).toFixed(1)
    const bars=values.map((n,i)=>{
      const label=size?n.toLocaleString('en-US')+' B':(n/1e6).toFixed(3)+' ms'
      return '<div class="bar '+(i?'blue':'mint')+'"><div><i style="width:'+100*n/Math.max(k,g)+'%"></i></div>'+label+'</div>'
    }).join('')
    const diff=size?(k<g?'smaller':'larger'):(k<g?'less time':'more time')
    return '<div class="metric"><div class="change '+(k<g?'mint':'blue')+'">'+delta+'% '+diff+'</div>'+bars+'</div>'
  }
  for(const type of ['combined','size','speed']){
    const both=type==='combined'
    const size=type==='size'
    const items=type==='speed'?metrics:selected
    const title=both?'Speed + size':size?'Binary size':'Run time'
    const rows=items.map(m=>{
      const command=size?m.command.split(' ')[0]:m.command
      return '<section><header>'+command+'</header>'+(both?pair(m.speed,false)+pair(m.size,true):pair(m[type],size))+'</section>'
    }).join('')
    const html=`<!doctype html><style>${css}
      h1{font-size:89px;margin:42px 0 21px}
      .legend{margin:32px 0 25px}
      .labels,section{display:grid;grid-template-columns:1fr 1fr;column-gap:52px}
      .labels{color:#a9b1bd;font-size:25px;letter-spacing:.05em;padding-bottom:14px}
      section{padding:20px 0 26px}
      section header{grid-column:1/-1;font-size:39px;margin:0 0 6px}
      .metric{min-width:0}
      .change{font-size:30px;margin:0 0 13px}
      .bar{font-size:24px;margin-top:7px}
      .bar div{width:62%;height:23px}
      .single section{display:block;position:relative}
      .single .bar div{width:78%}
      .single .change{position:absolute;right:0;top:22px}
      .single section header{margin-bottom:14px}
      .speed section{padding:11px 0}
      .speed section header{font-size:33px;margin-bottom:10px}
      .speed .change{top:11px}
      .size section{padding:37px 0}
      .size .change{top:39px}
      .size .bar{margin-top:18px;font-size:29px}
      .size .bar div{height:34px}
      article p{font-size:22px}
      footer{font-size:21px}
    </style><body class="${both?'combined':'single '+type}">
    <aside><b><img src="${logo}">Kujo</b><span>TINY BUILDS / 01</span></aside>
    <h1>${title}<span class="mint">.</span></h1>
    <p>${size?'Linux x86-64 · Executable bytes on disk':'16 MiB log file · GitHub Actions · Linux x86-64'}</p>
    <div class="legend"><span class="mint">Kujo</span><span class="blue">GNU</span><em>Kujo relative to GNU</em></div>
    ${both?'<div class="labels"><div>MEDIAN TIME</div><div>BINARY SIZE</div></div>':''}
    <main>${rows}</main>
    <article><p>${size?'Includes ELF headers. GNU shared libraries excluded.<br>Kujo grep embeds Unicode tables.':both?'54 trials per command · Warm memory filesystem<br>Executable sizes exclude GNU shared libraries.':'Median of 54 trials per command · Warm memory filesystem<br>Elapsed time from process launch to exit.'}</p>
    <footer><span>kujolang.ai</span>GNU coreutils 9.4 / grep 3.11 · EXPERIMENTAL / ${read('manifest').commit.slice(0,8)}</footer></article>`
    await page.setContent(html)
    await page.evaluate(()=>document.fonts.ready)
    const gap=await page.evaluate(()=>document.querySelector('article').getBoundingClientRect().top-document.querySelector('main').getBoundingClientRect().bottom)
    assert(gap>=0,type+' chart overlaps the footer')
    assert(await page.evaluate(()=>document.fonts.check('28px Departure') && document.querySelector('img').naturalWidth>0 && document.documentElement.scrollWidth===1080))
    await page.screenshot({path:'public/share/'+type+'.png'})
  }
}
async function main(){
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN || undefined})
  try{
    const page=await browser.newPage({viewport:{width:1080,height:1350}})
    fs.mkdirSync('public/share',{recursive:true})
    if(process.argv.length===2 || process.argv.includes("overview"))await overview(page)
    if(process.argv[2]==="overview")return
    const sources=process.argv.length>2?process.argv.slice(2):['hosted','local']
    for(const source of sources){
      assert(['hosted','local'].includes(source))
      const hosts=[1,2,3].map(i=>read(source+'-'+i))
      const machine=source==='hosted'?'GitHub Actions':'Lima VM'
      const sizes=['4 KiB','64 KiB','1 MiB','16 MiB']
      for(const card of ['cat','flags','wc','grep']){
        const flags=card==='flags'
        const tool=flags?'cat':card
        const cat=tool==='cat'
        const series=cat?[1,2,3].map(i=>read(source+'-cat-'+i)):hosts
        const rows=[]
        for(const [i,r] of series[0].rows.entries()){
          if(cat ? (r.mode!=='file'||(flags?r.size!==1048576:r.flag)) : r.tool!==tool) continue
          const flag=cat?'':r.args.filter(a=>a!=='sample.txt').join(' ')
          const label=flags?('cat '+(r.flag||'· plain')):cat?'cat · '+sizes[rows.length]:tool+' '+flag+' · '+(r.mode==='file'?'file':'stdin')
          rows.push(row(label,series.map(s=>s.rows[i])))
        }
        assert.equal(rows.length,4)
        const scope=flags?'1 MiB files · sparse tabs and blank lines':cat?'Plain file copies · warm memory filesystem':'16 MiB log · file and redirected stdin'
        const html=`<!doctype html><style>${css}</style>
          <aside><b><img src="${logo}">Kujo</b><span>TINY BUILDS / 01</span></aside>
          <h1>${tool}<span class="mint">.</span> <span style="color:#a7b0bb;font-size:60px">vs GNU</span></h1>
          <p>${scope}</p>
          <div class="legend"><span class="mint">Kujo</span><span class="blue">GNU</span><em>Median elapsed time</em></div>
          <main>${rows.join('')}</main>
          <article><p>${machine} · Linux x86-64 · 3 runs × 18 trials<br>Each pair starts at zero. % less time vs slower median.</p>
          <footer><span>kujolang.ai</span>GNU ${tool==='grep'?'grep 3.11':'coreutils 9.4'} · EXPERIMENTAL / ${read('manifest').commit.slice(0,8)}</footer></article>`
        await page.setContent(html)
        await page.evaluate(()=>document.fonts.ready)
        assert(await page.evaluate(()=>document.documentElement.scrollWidth===1080 && document.documentElement.scrollHeight===1350 && document.fonts.check('28px Departure') && document.querySelector('img').naturalWidth>0 && document.querySelector('main').getBoundingClientRect().bottom<=document.querySelector('article').getBoundingClientRect().top))
        await page.screenshot({path:'public/share/'+card+'-'+source+'.png'})
      }
    }
  } finally {await browser.close()}
}
main().catch(err=>{console.error(err);process.exitCode=1})
