const fs=require('node:fs')
const assert=require('node:assert/strict')
const {chromium}=require('playwright')
const {parse,fmt}=require('./public/phase5.js')
process.chdir(__dirname)
const data=parse(fs.readFileSync('public/phase5.tsv','utf8'))
const [q]=data
const asset=(name,type='image/svg+xml')=>'data:'+type+';base64,'+fs.readFileSync('public/'+name).toString('base64')
const css=`
@font-face{font-family:Departure;src:url(${asset('DepartureMono-Regular.woff2','font/woff2')})}
*{box-sizing:border-box;font-weight:400}
body{margin:0;padding:56px 80px 0;background:#090b0d;color:#f4f7f8;font:32px Departure;letter-spacing:-.03em}
header,footer,.row,.stats,section,aside{display:flex;align-items:center;justify-content:space-between}
header{font-size:52px;letter-spacing:-.055em}
header img{width:70px;filter:invert(1);background:white;margin-right:20px}
header small,footer,aside{font-size:26px;color:#aeb7c2;letter-spacing:.01em}
header small{margin-left:auto}span,.native{color:#70efbd}
footer{position:absolute;bottom:46px;left:80px;right:80px;border-top:2px solid #333c42;padding-top:28px}
h1{font-size:80px;letter-spacing:-.065em;margin:38px 0 12px}
p{color:#bfc8d1;margin:0;font-size:32px}
.hero{position:relative;margin-top:76px}
.hero img{position:absolute;right:-42px;top:-54px;width:685px;mask-image:linear-gradient(to right,transparent 18%,black 33%);z-index:-1}
strong{display:block;font-size:168px;color:#70efbd;letter-spacing:-.085em;margin:12px 0 18px -8px}
.stats{border-top:2px solid #333c42;margin-top:65px;padding-top:36px}
.stats b{font-size:46px;display:block;margin-bottom:12px}
.stats small{font-size:28px;color:#bfc8d1}
main{margin-top:30px}
section{height:117px;border-top:1px solid #353b41}
.name{width:385px;font-size:34px}
.name small{display:block;color:#aeb7c2;font-size:24px;margin-top:8px}
.bars{flex:1}
.row{height:48px;gap:24px;font-size:29px}
.row+.row{color:#91a7ff}
.track{flex:1;background:#1b2229}
i{display:block;height:22px;background:currentColor}
.row b{width:168px;text-align:right}
.ratio{font-size:50px;color:#70efbd;width:205px;text-align:right}
aside{margin-top:20px}
`
function chart(speed){
  const key=speed?'elf_per_s':'elf_B', max=Math.max(...data.map(r=>r[key]))
  const bar=(v,vm=false)=>`<div class="row ${vm?'':'native'}"><div class="track"><i style="width:${v/max*100}%"></i></div><b>${speed?v.toFixed(2):fmt(v)+' B'}</b></div>`
  return `<h1>${speed?'Native vs VM':'Executable size'}<span>.</span></h1>
  <p>${speed?'Warm launches per second · 31 fresh processes per engine':'Complete Linux x86-64 files · No Kujo runtime or libc'}</p>
  <main>${data.map(r=>`<section><div class="name">${r.name}${speed?'':'<small>'+fmt(r.code_B)+' B code + '+r.literal_B+' B data</small>'}</div>
    <div class="bars">${bar(r[key])}${speed?bar(r.vm_per_s,true):''}</div>
    ${speed?'<div class="ratio">'+r.ratio.toFixed(1)+'×</div>':''}</section>`).join('')}</main>
  <aside>${speed?'<div><span>■ Native</span> &nbsp; <b style="color:#91a7ff">■ Kujo VM</b></div>Includes startup, execution and I/O':'Each file includes 176 B of ELF headers.<span>3/3 matched VM output</span>'}</aside>`
}
const overview=`<div class="hero"><img src="${asset('chip.svg')}">Message pricing in Kujo
  <strong>${q.elf_B} bytes<span>.</span></strong><p>Standalone Linux executable · No libc</p></div>
  <div class="stats">${[[q.header_B,'ELF headers'],[q.code_B,'Machine code'],[q.literal_B,'Literal data']].map(([v,label])=>`<div><b>${v} B</b><small>${label}</small></div>`).join('')}</div>`
async function render(){
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  try{
    const page=await browser.newPage({viewport:{width:1600,height:900}})
    for(const [name,content] of Object.entries({overview,size:chart(false),speed:chart(true)})){
      await page.setContent(`<!doctype html><style>${css}</style><header><img src="${asset('k.svg')}">Kujo<small>TINY BUILDS &nbsp; / &nbsp; <span>PHASE 05</span></small></header>
      <div id="content">${content}</div><footer><span>kujolang.ai</span>EXPERIMENTAL · LINUX X86-64 · 65e6c51e</footer>`)
      await page.evaluate(()=>document.fonts.ready)
      assert(await page.evaluate(()=>document.fonts.check('32px Departure') && [...document.images].every(i=>i.naturalWidth>0) && document.documentElement.scrollWidth===1600 && document.querySelector('#content').getBoundingClientRect().bottom<document.querySelector('footer').getBoundingClientRect().top))
      await page.screenshot({path:'public/share/phase5-'+name+'.png'})
    }
  }finally{await browser.close()}
}
render().catch(err=>{console.error(err);process.exitCode=1})
