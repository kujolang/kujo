// Render exact chart data and local brand assets with Chromium. No remote fonts.
const fs = require('node:fs')
const {chromium} = require('playwright')
const assert = require('node:assert/strict')
process.chdir(__dirname)
const read = name => JSON.parse(fs.readFileSync('../compat/verification/repeat/'+name+'.json'))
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
async function main(){
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN || undefined})
  try{
    const page=await browser.newPage({viewport:{width:1080,height:1350}})
    fs.mkdirSync('public/share',{recursive:true})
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
