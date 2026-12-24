import {createCanvas,loadImage} from '@napi-rs/canvas'
import {readFileSync,writeFileSync} from 'node:fs'
import {once} from 'node:events'
import {logo} from './brand.mjs'
const read=p=>readFileSync(p,'utf8'),runs=JSON.parse(read('runs.json')),cards=read('cards.txt').trim().split('\n').map(row=>row.split('|').map(t=>t.replace('¦','|')))
const builds=['Local reporting utility','Concurrent data processor','Reusable package','Native automation','Offline AI automation','Agent workflow']
const page=createCanvas(1920,1080),c=page.getContext('2d'),B='#000',W='#fff'
const home=await loadImage('homepage.png')
function box(x,y,w,h,k=B){c.fillStyle=k;c.fillRect(x,y,w,h)}
function text(s,x,y,z,w=1700,k=B,anchor='left'){
 c.font=z+"px 'Departure Mono'";z=Math.min(z,Math.floor(w*z/Math.max(1,c.measureText(s).width)))
 if(z<29)throw Error(s+' '+z)
 c.font=z+"px 'Departure Mono'";c.textAlign=anchor;c.textBaseline='middle';c.fillStyle=k;c.fillText(s,x,y)
}
const clamp=x=>Math.max(0,Math.min(1,x)),ease=x=>1-(1-clamp(x))**4
const skyline=createCanvas(2350,500),d=skyline.getContext('2d')
let seed=333,ran=()=>((seed=seed*16807%2147483647)/2147483647)
for(let i=0;i<588;i++)for(let j=0;j<125;j++)if(ran()<.75*(j/125)**2)d.fillRect(i*4,j*4,3,3)
for(let x=0;x<2350;){
 let w=48+Math.floor(ran()*7)*12,h=45+Math.floor(ran()*270),y=500-h
 d.fillStyle=B;d.fillRect(x,y,w,h)
 if(ran()>.55){d.fillRect(x+12,y-14,w-26,14);d.fillRect(x+19,y-47,3,37)}
 d.fillStyle=W;for(let i=x+7;i<x+w-5;i+=12)for(let j=y+9;j<493;j+=15)if(ran()>.42)d.fillRect(i,j,5,8)
 x+=w+3
}
const lp=createCanvas(900,900),p=lp.getContext('2d')
function circle(r,col){p.beginPath();p.arc(450,450,r,0,Math.PI*2);p.fillStyle=col;p.fill()}
circle(449,W);circle(434,B)
for(let r=177;r<429;r+=8){
 p.beginPath();p.arc(450,450,r,0,Math.PI*2);p.strokeStyle=r%40===1?W:'#444';p.lineWidth=2;p.stroke()
 for(let a of [.37,3.51]){p.beginPath();p.arc(450,450,r,a+ran()*.1,a+.35+ran()*.1);p.strokeStyle=W;p.lineWidth=3;p.stroke()}
}
circle(166,W);circle(18,B)
function disc(x,y,r,t){
 c.save();c.translate(x,y);c.rotate(t*1.28);c.drawImage(lp,-r,-r,2*r,2*r);c.restore()
 logo(c,x-r*.201,y-r*.202,r*.404)
}
function head(title){
 logo(c,74,48,76);text('KUJO   /   THE COURSE',179,88,38);text(title,1845,88,37,900,B,'right');box(74,164,1772,4)
}
function draw(t){
 box(0,0,1920,1080,W)
 if(t<5){
  c.drawImage(skyline,-t*38,580);disc(1470,509,420+15*Math.exp(-10*(t%.625)),t)
  text('Automate your',85,233,105,970);text('busywork.',85,388,143,959)
  if(t>2.05){box(82,520,945*ease((t-2.05)*3),122);if(t>2.28)text('Set the limits yourself.',114,582,56,880,W)}
 }else if(t<10){
  const a=ease((t-5)*1.9);c.drawImage(home,0,0,2160,980,60,38+(1-a)*160,1800,817)
  box(0,863,1920,217);text('40 lessons   /   6 builds   /   1 capstone',960,972,61,1750,W,'center')
 }else if(t<110){
  const idx=Math.floor((t-10)/2.5),q=t-10-idx*2.5,g=runs[idx].stage,first=runs.findIndex(x=>x.stage===g),[title,label,code,out]=cards[idx]
  head('BUILD   /   '+builds[g-1].toUpperCase())
  const dark=g%2===0,fg=dark?W:B,bg=dark?B:W
  box(74,213,1110,777,bg)
  c.save();c.beginPath();c.rect(74,213,1110,777);c.clip()
  const a=ease(q*3.6)
  c.translate(-255*(1-a),0)
  text(label.toUpperCase(),120,291,44,990,fg)
  let words=title.split(' '),split=1
  for(let j=1;j<words.length;j++)if(Math.abs(words.slice(0,j).join(' ').length-title.length*.52)<Math.abs(words.slice(0,split).join(' ').length-title.length*.52))split=j
  const lines=[words.slice(0,split).join(' '),words.slice(split).join(' ')],z=Math.min(118,Math.floor(1600/Math.max(...lines.map(x=>x.length))))
  lines.forEach((s,j)=>text(s,116,450+j*135,z,1022,fg))
  box(120,696,1018,3,fg)
  text(code,120,786,48,1020,fg)
  if(q>.24){box(120,858,1020*ease((q-.24)*4),88,fg);if(q>.38)text('OUT   '+out,146,905,42,959,bg)}
  c.restore()
  box(1225,215,3,775)
  for(let j=0;j<7;j++){
   const n=first+j,y=265+j*108
   if(runs[n]?.stage!==g)continue
   let on=n===idx
   if(on)box(1267,y-45,579,90)
   text(cards[n][1],1295,y,42,526,on?W:B)
  }
  if([4,6].includes(g))text('kujo.robertdevore.com',1294,916,32,512)
  else if(!dark){box(74,987,1110,3)}
 }else if(t<115){
  head('CAPSTONE   /   LOCAL AI RUNNER')
  text('Put it all together.',93,307,112,1733)
  for(let [j,s] of ['Validate the request.','Replay a tool call offline.','Check the answer.','Save the evidence.'].entries()){
   let a=ease((t-110-.43*j)*2.8)
   if(a){box(98,480+j*129,65*a,65);text(s,205+(1-a)*138,512+j*129,58,1100)}
  }
  disc(1550,682,298,t)
 }else{
  c.drawImage(skyline,-(t-115)*35,580)
  logo(c,859,77,202)
  text('40 / 40 examples passed',960,395,99,1700,B,'center')
  text('Kujo 1.11.0   /   Run the code yourself.',960,530,46,1700,B,'center')
  box(300,625,1320,152);text('kujo.robertdevore.com',960,702,80,1250,W,'center')
 }
 for(let cut of [5,10,27.5,45,62.5,77.5,95,110,115])if(Math.abs(t-cut)<.18)for(let i=0;i<60;i++){
  let s=(t-cut)*4+.5-i*.004+.11
  box(1920*clamp(2*s-1),18*i,1920*(clamp(2*s)-clamp(2*s-1)),19)
 }
}
if(process.argv.includes('--preview')){
 let j=0
 for(let t of [3,7,...cards.map((_,i)=>11.5+i*2.5),113,118]){draw(t);writeFileSync('card'+(j++)+'.png',page.toBuffer('image/png'))}
}else for(let f=0;f<2880;f++){draw(f/24);if(!process.stdout.write(Buffer.from(page.data())))await once(process.stdout,'drain')}
