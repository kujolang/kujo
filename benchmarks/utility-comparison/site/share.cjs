// Render the measured snapshot in the same format as Tiny Builds.
const fs = require('node:fs')
const {chromium} = require('playwright-core')
const assert = require('node:assert/strict')
const {execFileSync} = require('node:child_process')
process.chdir(__dirname)
const asset = (file,mime) => 'data:'+mime+';base64,'+fs.readFileSync('public/'+file).toString('base64')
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
const titles = {summary:'Total usage',directories:'Directory totals',filter:'Filter rows',group:'Group + sum',extract:'Extract IDs',construct:'Build objects'}
const tools = {
  du:['GNU du 9.7','bdu 0.1.3','files'],
  awk:['GNU Awk 5.3.2','bawk 0.1.3','rows'],
  jq:['jq 1.8.1','bjq 0.1.2','rows']
}
function read(file) {
  const csv = fs.readFileSync('public/'+file+'.js','utf8').split('`')[1]
  const rows = csv.trim().split('\n').slice(1).map(line=>{
    const [name,n,sink,original,blood,kujo] = line.split(',')
    const tool = Object.keys(tools)[Math.floor(Object.keys(titles).indexOf(name)/2)]
    assert(tool && +original>0 && +blood>0 && +kujo>0)
    return {name,tool,n:+n,sink,original:+original,blood:+blood,kujo:+kujo}
  })
  assert.equal(rows.length,36)
  return rows
}
const rows = read('data')
const before = read('baseline')
const wins = group => group.filter(r=>r.kujo<Math.min(r.original,r.blood)).length
const speed = (group,ref) => Math.exp(group.reduce((sum,r)=>sum+Math.log(r[ref]/r.kujo),0)/group.length)
const ratio = n => n.toFixed(2)+'×'
const ms = n => (n/1000).toFixed(3)+' ms'
const styles = css+`
.coral{color:#ff8189} .dim{color:#acb5bf}
h1{font-size:87px;margin:42px 0 20px}
.legend{margin:36px 0 22px;gap:27px;font-size:25px}
section{padding:14px 0 15px}
section header{font-size:29px;margin-bottom:11px}
.bar{font-size:24px;margin-top:5px}
.bar div{height:20px;width:78%}
article p{font-size:22px}
.overview section{padding:24px 0}
.overview section header{font-size:37px}
.overview .bar{font-size:28px;margin-top:13px}
.overview .bar div{width:61%;height:27px}
.overview .bar span{width:210px}
.compare header{display:grid;grid-template-columns:1fr 160px 160px;text-align:right;padding:23px 0;border-bottom:2px solid #2a3036}
.compare header span:first-child{text-align:left}
.compare header:first-child{font-size:24px;color:#adb6c1}
`
const top = '<aside><b><img src="'+logo+'">Kujo</b><span>CLI BENCHMARKS / 02</span></aside>'
const title = text => '<h1>'+text+'<span class="mint">.</span></h1>'
const foot = text => '<article><p>'+text+'</p><footer><span>kujolang.ai</span>OPTIMIZED LINUX X64 / 304463bb</footer></article>'
const label = r => titles[r.name]+' · '+(r.sink==='null'?'/dev/null':'file')
function bar(color,value,max,caption,lead='') {
  return '<div class="bar '+color+'">'+lead+'<div><i style="width:'+100*value/max+'%"></i></div>'+caption+'</div>'
}
function overview() {
  const groups = Object.keys(tools).map(tool=>{
    const group=rows.filter(r=>r.tool===tool)
    const b=speed(group,'blood'),o=speed(group,'original'),max=Math.max(b,o)
    return '<section><header>'+tool+'<span class="mint">'+wins(group)+' / '+group.length+' wins</span></header>'+
      bar('coral',b,max,ratio(b),'<span>vs Blood</span>')+
      bar('blue',o,max,ratio(o),'<span>vs original</span>')+'</section>'
  })
  return top+title(wins(rows)+' / 36 wins')+'<p>Kujo vs Blood and the originals · 2,592 timed runs</p>'+
    '<div class="legend mint">Kujo speedup by tool<em>Higher is faster ↑</em></div>'+
    '<main class="overview">'+groups.join('')+'<header style="border-top:2px solid #2a3036;padding-top:34px">Overall<span class="mint">'+ratio(speed(rows,'blood'))+' vs Blood · '+ratio(speed(rows,'original'))+' vs originals</span></header></main>'+
    foot('Geometric mean of median speedups · scale per tool<br>24 warm trials per case · GNU du, GNU Awk and jq')
}
function detail(tool,n) {
  const group = rows.filter(r=>r.tool===tool && r.n===n)
  assert.equal(group.length,4)
  const [ref,blood,unit] = tools[tool]
  return top+title('Kujo '+tool+' <span class="dim" style="font-size:44px">vs '+blood.split(' ')[0]+' &amp; '+ref.split(' ').slice(0,-1).join(' ')+'</span>')+
    '<p>'+n.toLocaleString('en-US')+' '+(n===1?unit.slice(0,-1):unit)+' · 24 warm trials per command</p>'+
    '<div class="legend"><span class="mint">Kujo</span><span class="coral">Blood</span><span class="blue">Original</span><em>Median time ↓</em></div>'+
    '<main>'+group.map(r=>{
      const max=Math.max(r.original,r.kujo,r.blood)
      return '<section><header>'+label(r)+'<span class="mint">'+ratio(r.blood/r.kujo)+' vs Blood</span></header>'+
        bar('mint',r.kujo,max,ms(r.kujo))+bar('coral',r.blood,max,ms(r.blood))+bar('blue',r.original,max,ms(r.original))+'</section>'
    }).join('')+'</main>'+foot(ref+' · '+blood+' · Rig · Intel Xeon<br>Lower time wins. Each group starts at zero.')
}
function changes(){
  const losses=before.filter(r=>r.kujo>r.blood)
  assert.equal(losses.length,7)
  return top+title(wins(before)+' → '+wins(rows)+' wins')+'<p>Kujo speed relative to Blood · 100,000 inputs</p>'+
    '<main class="compare"><header><span>PREVIOUS LOSSES</span><span>BATCH 01</span><span>BATCH 02</span></header>'+
    losses.map(r=>{
      const now=rows.find(x=>x.name===r.name && x.n===r.n && x.sink===r.sink)
      return '<header><span>'+r.tool+' / '+label(r)+'</span><span class="coral">'+ratio(r.blood/r.kujo)+'</span><span class="mint">'+ratio(now.blood/now.kujo)+'</span></header>'
    }).join('')+'</main>'+foot('Blood median ÷ Kujo median · above 1× favors Kujo<br>24 warm trials per command in each batch')
}
async function render(){
  assert.equal(wins(rows),36)
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  const files=[]
  fs.mkdirSync('public/share',{recursive:true})
  try {
    const page=await browser.newPage()
    async function card(name,html,width=1080,height=1350){
      await page.setViewportSize({width,height})
      await page.setContent('<!doctype html><meta charset="utf-8"><style>'+styles+'</style>'+html)
      await page.evaluate(()=>document.fonts.ready)
      const fit=await page.evaluate(()=>({
        font:document.fonts.check('28px Departure') && document.querySelector('img').naturalWidth>0,
        width:document.documentElement.scrollWidth,height:document.documentElement.scrollHeight,
        gap:document.querySelector('article').getBoundingClientRect().top-document.querySelector('main').getBoundingClientRect().bottom
      }))
      console.log(name,fit)
      assert(fit.font && fit.width===width && fit.height===height && fit.gap>=0)
      await page.screenshot({path:'public/share/'+name+'.png'})
      files.push(name+'.png')
    }
    await card('overview',overview())
    await card('progress',changes())
    for (const tool of Object.keys(tools)) for(const n of [100000,1000,1]) await card(tool+'-'+n,detail(tool,n))
    await card('preview',`<style>article{width:1064px}h1{font-size:106px;margin:54px 0 24px}p{font-size:34px}</style>`+
      top+'<main>'+title('36 / 36 wins')+'<p>du · awk · jq &nbsp; <span class="mint">'+ratio(speed(rows,'blood'))+' vs Blood</span></p></main>'+
      foot(ratio(speed(rows,'original'))+' vs the originals · Geometric mean of median speedups'),1200,630)
    fs.rmSync('public/share/kujo-utilities.zip',{force:true})
    execFileSync('zip',['-qX','kujo-utilities.zip',...files],{cwd:'public/share'})
  } finally {await browser.close()}
}
render().catch(err=>{console.error(err);process.exitCode=1})
