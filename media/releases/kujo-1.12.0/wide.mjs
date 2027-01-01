import {logo} from './brand.mjs'
import {createCanvas,loadImage} from '@napi-rs/canvas'
import {once} from 'node:events'
import fs from 'node:fs'
const W=1920,H=1080,C=createCanvas(W,H),c=C.getContext('2d'),pi=Math.PI
const art=await Promise.all(fs.readdirSync('art').sort().map(n=>loadImage('art/'+n)))
const clamp=x=>Math.min(1,Math.max(x,0)),ease=x=>1-(1-clamp(x))**4,hash=i=>Math.abs(Math.sin(i*77.21)*6655)%1
let fg,bg,t,u,p,b,i
function rect(x,y,w,h,f=fg){c.fillStyle=f;c.fillRect(x,y,w,h)}
function line(x,y,X,Y,w=2,f=fg){c.strokeStyle=f;c.lineWidth=w;c.beginPath();c.moveTo(x,y);c.lineTo(X,Y);c.stroke()}
function label(s,y,size=70,x=510,f=fg,max=900){
 c.font='400 '+size+'px "Departure Mono"';c.textAlign='center';c.textBaseline='middle';c.fillStyle=f;c.fillText(s,x,y,max)
}
function mark(x,y,w){rect(x-5,y-5,w+10,w+10,'white');logo(c,x,y,w)}
function title(s,y,size=116){
 c.font='400 '+size+'px "Departure Mono"'
 let dx=c.measureText('M').width
 dx=Math.min(dx,872/s.length)
 ;[...s].forEach((ch,j)=>{let q=ease((u-.009*j)/.24);c.globalAlpha=.35+.65*q;label(ch,y+70*(1-q),size,510+(j-(s.length-1)/2)*dx,fg,dx+1)})
 c.globalAlpha=1
}
function print(n,y,w){
 const im=art[n],scale=w/im.width*(1+.08*p+.13*(1-ease(u/.36))+.015*b)
 let h=im.height*scale
 c.save();c.beginPath();c.rect(0,y-480,W,960);c.clip()
 for(let k=0;k<80;k++){
 let jitter=(hash(k)-.5)*600*(1-ease(u/.32))
 c.save();c.beginPath();c.rect(0,y-480+k*12,W,12);c.clip()
 c.drawImage(im,520-w*.75*(scale*im.width/w)+jitter,y-h/2,w*(scale*im.width/w),h);c.restore()
 }
 c.restore()
}
function warp(y){
 for(let j=0;j<950;j++){
 let a=hash(j+10)*2*pi+t*.29,z=.035+(hash(j+99)+2-(u*.82)%1)%1,r=(70+hash(j+6)*120)/z
 let x=Math.cos(a),v=Math.sin(a),d=1+.19*b+.045/z
 line(520+x*r,y+v*r,520+x*r*d,y+v*r*d,1/z,'#'+(Math.floor(42+120*(1-z))).toString(16).padStart(2,'0').repeat(3))
 }
}
function band(s){rect(65,695,890,112);label(s,751,49,510,bg,850)}
function disc(x,y,r,f){c.fillStyle=f;c.beginPath();c.arc(x,y,r,0,2*pi);c.fill()}
const cuts=JSON.parse(fs.readFileSync("cuts.json"))
async function render(frame){
 t=frame/30;i=cuts.findLastIndex(x=>t>=x);u=t-cuts[i];p=u/(cuts[i+1]-cuts[i]);b=Math.exp(-10*(u%.4))
 const white=[2,4,6,7,8,9].includes(i)
 fg=white?'#070707':'#ffffff';bg=white?'#ffffff':'#070707'
 rect(0,0,W,H,bg)
 c.save()
 c.beginPath();c.rect(975,0,945,H);c.clip();c.translate(928,-420)
 if(i===0){
  for(let j=0;j<1000;j++){
   let x=j%40,y=Math.floor(j/40),q=j<35?0:ease((u-.12-.75*hash(j+7))/.94)
   let a=hash(j+4)*pi*2
   rect(92+x*21+q*Math.cos(a)*1800,1250-y*23+q*Math.sin(a)*1800,17,19,j<35?fg:'#999')
  }

  if(u>.88){
   let q=ease((u-.88)/.6)
   rect(0,755,W,411,bg)
   label(Math.round(538-519*q)+' MiB',952,175+24*b)
  }
  c.restore();title('96.5%',360,256);title('LESS MEMORY',555,115);band('SORT BENCHMARK',1400);label('Peak memory: 538 to 19 MiB',883,49)
 }else if(i===1){
  c.translate(0,130);warp(832);
  label('9.62x',840,268+45*b);title('FASTER',1090,170);c.restore();title('COUNT A',330,158);title('JSON ARRAY',526,129)
  band('777 ms  to  81 ms');label('Same Mac. Median of 3 runs.',883,44)
 }else if(i===2){
  const plate=await loadImage('frames/'+Math.min(143,Math.floor(p*150))+'.png')
  c.drawImage(plate,27,492,966,870)
  c.restore();title('FILTER IN',360,141);title('ONE LINE',508,148)
  band('[x for x in a if x > 0]');label('Array + dict comprehensions',883,46)
 }else if(i===3){

  const pts=[[0,1],[1,0],[1,2],[2,1],[2,3],[3,0],[3,2],[4,1]].map(([x,y],j)=>[129+x*192+16*Math.sin(t*3+j),768+y*148+20*Math.cos(j+t*3)])
  const edges=[[0,1],[0,2],[1,3],[2,4],[3,5],[4,6],[5,7],[6,7],[2,3],[1,5],[3,6]]
  for(let [a,d] of edges)line(...pts[a],...pts[d],5,'#555')
  let path=[0,1,5,7]
  for(let k=0;k<3;k++){
   let [x,y]=pts[path[k]],[X,Y]=pts[path[k+1]],q=clamp((u-.24-k*.4)/.4)
   line(x,y,x+(X-x)*q,y+(Y-y)*q,15)
  }
  pts.forEach(([x,y],j)=>{let h=path.indexOf(j),on=h>=0&&u>h*.4+.19;disc(x,y,on?39+b*7:31,fg);if(!on)disc(x,y,25,bg)})
  c.restore();title('FIND THE',360,134);title('SHORTEST PATH',518,105);band('NEW GRAPH TOOLS');label('Traverse. Search. Route.',883,50)
 }else if(i===4){
  print(0,960,1620);c.restore();title('STREAM AI',380,145);title('LIVE',550,176)
  band('Live callbacks  /  opt in')
  label('Tokens arrive as you read.'.slice(0,Math.floor(u*17))+'_',883,48)
 }else if(i===5){

  for(let j=0;j<3;j++){
   let x=247+j*264,y=720+410*ease((u-[.45,.79,.04][j])/.7)
   line(x,680,x,1230,4,'#555')
   for(let k=0;k<7;k++)rect(x-94,y-107-k*16,188,6,'#666')
   rect(x-94,y-94,188,188);label('0'+(j+1),y,95,x,bg)
  }
  c.restore();title('FINISH',353,137);title('OUT OF ORDER',517,106);band('GET RESULTS IN ORDER');label('Async promises',883,55)
 }else if(i===6){
  print(3,960,1620);c.restore();title('LOOK IT UP',368,119);title('OFFLINE',526,157)
  band('$ kujo api');label('$ kujo reference',883,58)
 }else if(i===7){
  print(4,960,1620);c.restore();title('UNSAFE RUST',365,123);title('DOWN TO ZERO',540,112)
  band('Executable unsafe blocks');label('In inventoried Kujo source',883,46)
 }else if(i===8){
  print(5,960,1620);c.restore();title('TEST THE',350,148);title('EXIT CODE',513,139)
  band('Expect a failure?');label('Add a matching .exit file.',883,48)
 }else if(i===9){
  const plate=await loadImage('frames/'+Math.min(575,432+Math.floor(p*160))+'.png')
  c.drawImage(plate,50,524,920,828)
  c.restore();title('5 TARGETS',410,149);band('Linux / macOS / Windows');label('Native + npm',883,61)
 }else{
  c.restore();c.save();c.translate(920,-320);warp(855);let w=368+250*(1-ease(u/.4));mark(510-w/2,860-w/2,w)
  c.restore();rect(0,0,966,H,bg);title('KUJO',315,202);title('1.12.0',530,174)
  band('kujolang.ai',1470)
 }
 if(i!==10){mark(75,72,75);label('KUJO 1.12.0',112,46,350);label(String(i+1).padStart(2,'0')+' / 10',112,38,832)}
 rect(70,998,880,5,'#777');rect(70,995,880*(t/25.6),11)
 if(p>.93 && i<10 && ![0,6,7,8].includes(i)){let q=(p-.93)/.07;for(let j=0;j<48;j++)rect(0,j*40,1920*clamp(q*1.65-hash(j)*.6),41,fg)}
}
if(process.argv.includes('--preview')){
 let s=createCanvas(1152,864)
 for(let j=0;j<11;j++){await render(Math.floor(30*(cuts[j]+(cuts[j+1]-cuts[j])*.72)));s.getContext('2d').drawImage(C,j%3*384,Math.floor(j/3)*216,384,216)}
 fs.writeFileSync('proof.jpg',s.toBuffer('image/jpeg',95))
}else for(let j=0;j<768;j++){await render(j);if(!process.stdout.write(C.data()))await once(process.stdout,'drain')}
