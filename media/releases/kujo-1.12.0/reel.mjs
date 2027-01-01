import {logo} from './brand.mjs'
import {createCanvas,loadImage} from '@napi-rs/canvas'
import {once} from 'node:events'
import fs from 'node:fs'
const W=1080,H=1920,C=createCanvas(W,H),c=C.getContext('2d'),pi=Math.PI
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
 ;[...s].forEach((ch,j)=>{let q=ease((u-.009*j)/.24);c.globalAlpha=.35+.65*q;label(ch,y+90*(1-q),size,510+(j-(s.length-1)/2)*dx,fg,dx+1)})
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
function band(s,y=1420){rect(65,y-56,890,112);label(s,y,50,510,bg,850)}
function disc(x,y,r,f){c.fillStyle=f;c.beginPath();c.arc(x,y,r,0,2*pi);c.fill()}
const cuts=[0,2.4,4.8,7.2,9.6,12,14.4,16.8,19.2,21.6,23.2,25.6]
async function render(frame){
 t=frame/30;i=cuts.findLastIndex(x=>t>=x);u=t-cuts[i];p=u/(cuts[i+1]-cuts[i]);b=Math.exp(-10*(u%.4))
 const white=[2,4,6,7,8,9].includes(i)
 fg=white?'#070707':'#ffffff';bg=white?'#ffffff':'#070707'
 rect(0,0,W,H,bg)
 if(i===0){
  for(let j=0;j<1000;j++){
   let x=j%40,y=Math.floor(j/40),q=j<35?0:ease((u-.12-.75*hash(j+7))/.94)
   let a=hash(j+4)*pi*2
   rect(92+x*21+q*Math.cos(a)*1800,1250-y*23+q*Math.sin(a)*1800,17,19,j<35?fg:'#999')
  }
  rect(0,270,W,370,bg);title('96.5%',435,274);title('LESS MEMORY',602,117)
  if(u>.88){
   let q=ease((u-.88)/.6)
   rect(0,755,W,411,bg)
   label(Math.round(538-519*q)+' MiB',952,175+24*b)
  }
  rect(0,1330,W,200,bg);band('SORT BENCHMARK',1400);label('Peak memory: 538 to 19 MiB',1530,49)
 }else if(i===1){
  warp(832);rect(0,350,W,130,bg);title('COUNT A JSON ARRAY',421,76)
  label('9.62x',840,268+45*b);title('FASTER',1090,170)
  band('777 ms  to  81 ms');label('Same Mac. Median of 3 runs.',1540,44)
 }else if(i===2){
  const plate=await loadImage('frames/'+Math.min(143,Math.floor(u*66))+'.png')
  c.drawImage(plate,27,492,966,870)
  title('FILTER IN',360,141);title('ONE LINE',508,148)
  band('[x for x in a if x > 0]');label('Array + dict comprehensions',1536,46)
 }else if(i===3){
  title('FIND THE',360,134);title('SHORTEST PATH',518,105)
  const pts=[[0,1],[1,0],[1,2],[2,1],[2,3],[3,0],[3,2],[4,1]].map(([x,y],j)=>[129+x*192+16*Math.sin(t*3+j),768+y*148+20*Math.cos(j+t*3)])
  const edges=[[0,1],[0,2],[1,3],[2,4],[3,5],[4,6],[5,7],[6,7],[2,3],[1,5],[3,6]]
  for(let [a,d] of edges)line(...pts[a],...pts[d],5,'#555')
  let path=[0,1,5,7]
  for(let k=0;k<3;k++){
   let [x,y]=pts[path[k]],[X,Y]=pts[path[k+1]],q=clamp((u-.24-k*.4)/.4)
   line(x,y,x+(X-x)*q,y+(Y-y)*q,15)
  }
  pts.forEach(([x,y],j)=>{let h=path.indexOf(j),on=h>=0&&u>h*.4+.19;disc(x,y,on?39+b*7:31,fg);if(!on)disc(x,y,25,bg)})
  band('NEW GRAPH TOOLS');label('Traverse. Search. Route.',1540,50)
 }else if(i===4){
  print(0,1000,1470);rect(0,255,W,394,bg);title('STREAM AI',380,145);title('LIVE',550,176)
  band('Live callbacks  /  opt in')
  label('Tokens arrive as you read.'.slice(0,Math.floor(u*17))+'_',1542,48)
 }else if(i===5){
  title('FINISH',353,137);title('OUT OF ORDER',517,106)
  for(let j=0;j<3;j++){
   let x=247+j*264,y=720+410*ease((u-[.45,.79,.04][j])/.7)
   line(x,680,x,1230,4,'#555')
   for(let k=0;k<7;k++)rect(x-94,y-107-k*16,188,6,'#666')
   rect(x-94,y-94,188,188);label('0'+(j+1),y,95,x,bg)
  }
  band('GET RESULTS IN ORDER');label('Async promises',1530,55)
 }else if(i===6){
  print(3,978,1540);rect(0,255,W,352,bg);title('LOOK IT UP',368,119);title('OFFLINE',526,157)
  band('$ kujo api');label('$ kujo reference',1530,58)
 }else if(i===7){
  print(4,996,1460);rect(0,255,W,410,bg);title('UNSAFE RUST',365,123);title('DOWN TO ZERO',540,112)
  band('Executable unsafe blocks');label('In inventoried Kujo source',1540,46)
 }else if(i===8){
  print(5,958,1530);title('TEST THE',350,148);title('EXIT CODE',513,139)
  band('Expect a failure?');label('Add a matching .exit file.',1540,48)
 }else if(i===9){
  const plate=await loadImage('frames/'+Math.min(575,432+Math.floor(u*110))+'.png')
  c.drawImage(plate,50,524,920,828)
  title('5 TARGETS',375,143);band('Linux / macOS / Windows');label('Native + npm',1535,61)
 }else{
  warp(855);let w=368+250*(1-ease(u/.4));mark(510-w/2,700-w/2,w)
  rect(0,950,W,410,bg);title('KUJO',1060,173);title('1.12.0',1245,150)
  band('kujolang.ai',1470)
 }
 if(i!==10){rect(0,0,W,254,bg);mark(75,153,75);label('KUJO 1.12.0',193,46,350);label(String(i+1).padStart(2,'0')+' / 10',193,38,832)}
 rect(70,1635,880,5,'#777');rect(70,1632,880*(t/25.6),11)
 if(p>.93 && i<10 && ![0,6,7,8].includes(i)){let q=(p-.93)/.07;for(let j=0;j<48;j++)rect(0,j*40,1080*clamp(q*1.65-hash(j)*.6),41,fg)}
}
if(process.argv.includes('--preview')){
 let s=createCanvas(1080,1440)
 for(let j=0;j<11;j++){await render(Math.floor(30*(cuts[j]+1.47)));s.getContext('2d').drawImage(C,j%4*270,Math.floor(j/4)*480,270,480)}
 fs.writeFileSync('proof.jpg',s.toBuffer('image/jpeg',95))
}else for(let j=0;j<768;j++){await render(j);if(!process.stdout.write(C.data()))await once(process.stdout,'drain')}
