import {createCanvas,loadImage} from '@napi-rs/canvas'
import {readFileSync,writeFileSync} from 'node:fs'
import {once} from 'node:events'
import {logo} from './brand.mjs'
const canvas=createCanvas(1920,1080),c=canvas.getContext('2d')
const ui={}
for(const n of [9,12,14,36,38,40,42,44])ui[n]=await loadImage('ui'+n+'.png')
const art=await Promise.all(['dispatch-workflow-orchestration','workcell-contained-execution'].map(f=>loadImage(f+'.webp')))
const source=readFileSync('dispatch.txt','utf8').trimEnd().split('\n')
const lines=[2,4,5,6,7,9,10,13,14,16,17].map(i=>source[i])
const clamp=x=>Math.max(0,Math.min(1,x)),ease=x=>clamp(x)**2*(3-2*clamp(x)),out=x=>1-(1-clamp(x))**4
function box(x,y,w,h,color='#000'){c.fillStyle=color;c.fillRect(x,y,w,h)}
function txt(s,x,y,size,align='left',color='#000'){
 c.font=size+"px 'Departure Mono'";c.textBaseline='middle';c.textAlign=align;c.fillStyle=color;c.fillText(s,x,y)
 return c.measureText(s).width
}
function label(s,x,y,size){
 const w=txt(s,x,y,size,'center')
 box(x-w/2-18,y-.74*size,w+36,1.48*size)
 txt(s,x,y,size,'center','#fff')
}
function dot(x,y,r=15){c.beginPath();c.arc(x,y,r,0,2*Math.PI);c.fillStyle='#000';c.fill()}
function stroke(points,f=1,width=7,head=true){
 if(f<=0)return
 let k=clamp(f)*(points.length-1),i=Math.floor(k),a=points[i],b=points[i+1]??a
 const x=a[0]+(b[0]-a[0])*(k-i),y=a[1]+(b[1]-a[1])*(k-i)
 c.beginPath();c.moveTo(...points[0]);for(let j=1;j<=i;j++)c.lineTo(...points[j]);c.lineTo(x,y)
 c.strokeStyle='#000';c.lineWidth=width;c.lineJoin=c.lineCap='round';c.stroke()
 if(head)dot(x,y,width*1.9)
}
function curve(x,y,X,Y,f,w=7,head=true){
 stroke(Array.from({length:51},(_,i)=>[x+(X-x)*ease(i/50),y+(Y-y)*i/50]),f,w,head)
}
function alpha(f,fn){c.save();c.globalAlpha*=clamp(f);fn();c.restore()}
function draw(t){
 box(0,0,1920,1080,'white')
 if(t<3.04){
  c.save();c.translate(0,-1080*ease((t-2.33)/.7))
  txt("software factory",960,445,158,'center')
  txt("noun",164,642,49,'left','#666')
  txt("agents build. tests decide.",420,642,52)
  stroke([[420,706],[1424,706]],out((t-.29)/1.25),9)
  if(t>1.4)curve(1424,706,136,1250,ease((t-1.4)/1.51),9)
  c.restore()
 }
 if(t>=2.33&&t<8.25){
  const q=t-2.33, slide=1080*(1-ease(q/.7))-1140*ease((t-7.52)/.73)
  c.save();c.translate(0,slide)
  txt("Build an issue tracker.",184,158,84)
  txt("factory/dispatch.kujo",187,270,39,'left','#666')
  const k=clamp((q-.62)/4.28)*lines.length
  let y=397-380*ease((q-2.16)/2.74)
  c.save();c.beginPath();c.rect(0,332,1920,748);c.clip()
  for(let i=0;i<lines.length;i++){
   const Y=y+i*86, a=clamp((Y-335)/80)*clamp((1080-Y)/120)
   alpha(a,()=>{
    const w=txt(lines[i],190,Y,40,'left',i<=k?'#111':'#ccc')
    stroke([[136,Y],[172,Y]],out((k-i)*2),5,false)
    if(i<=k&&k<i+1)box(191+w*ease(k-i),Y+28,17,5)
   })
  }
  c.restore()
  stroke([[136,0],[136,Math.max(335,y+86*k)]],1,8)
  if(t>7.22)curve(136,y+86*k,960,1140,ease((t-7.22)/.98),8)
  c.restore()
 }
 if(t>=7.52&&t<12.7){
  const q=t-7.52,s=1080*(1-ease(q/.73))-1110*ease((t-12)/.7)
  c.save();c.translate(0,s)
  txt("One mission.",960,127,81,'center')
  for(let j=0;j<2;j++){
   const x=511+j*898
   curve(960,211,x,336,out((q-.52)/.95))
   const im=art[j],p=out((q-.84-j*.23)/1.05)
   c.save();c.beginPath();c.rect(x-375,348,750,387*p);c.clip()
   c.drawImage(im,im.width*.42,0,im.width*.58,im.height,x-355,348,710,386)
   c.restore()
   alpha(p,()=>{label(j?'Workcell':'Dispatch',x,789,67);txt(j?'Runs isolated tests.':'Routes agent tasks.',x,902,46,'center')})
   curve(x,967,960,1140,ease((q-3.5)/1.3))
  }c.restore()
 }
 if(t>=12&&t<19.55){
  const q=t-12, pan=ease((q-3.22)/.67), end=ease((q-6.91)/.64)
  c.save();c.translate(-1920*pan,1080*(1-ease(q/.7))-1100*end)
  for(let j=0;j<2;j++){
   c.save();c.translate(1920*j,0)
   const u=q-j*3.62
   const n=(j?[38,40,42,44]:[9,12,14,36])[Math.min(3,Math.floor(Math.max(0,u-.49)/.68))]
   label(j?'Issue Tracker':'Factory Floor',960,102,59)
   const z=j?1+.24*ease((u-1.98)/1.36):1+1.07*ease((u-.73)/1.79)
   c.save();c.beginPath();c.rect(185,202,1550,737);c.clip()
   c.translate(960,566);c.scale(z,z);c.drawImage(ui[n],-791,j?-448:-432,1592,864);c.restore()
   c.strokeStyle='black';c.lineWidth=4;c.strokeRect(185,202,1550,737)
   txt(j?'The app the agents built.':'Replay each handoff.',960,1012,48,'center')
   c.restore()
  }c.restore()
 }
 if(t>=18.91&&t<22.45){
  const q=t-18.91
  c.save();c.translate(960,875+480*(1-ease(q/.65)))
  const zoom=1-.89*ease((q-2.57)/1.08);c.scale(zoom,zoom)
  const words=['CLI','React','SQLite','Node APIs','Browser tests','Migrations','Benchmarks','Code review']
  const targets=[[-755,-230],[-655,-490],[-438,-672],[-160,-764],[258,-743],[536,-611],[744,-395],[731,-150]]
  targets.forEach(([x,y],i)=>{
   const a=clamp((q-.18-i*.077)/1.11)
   const m=x*.48,h=y*.61
   curve(0,0,m,h,a*1.7,7,false)
   curve(m,h,x,y+40,(a-.56)*2.3,5)
   for(let j=1;j<=7;j++){
    let v=j/9,X=m*ease(v),Y=h*v
    curve(X,Y,X+x*.47+(j%3-1)*113,Y-48-j*18,(a-v*.56)*2.5,1.6,false)
   }
   alpha((a-.79)*5,()=>{const w=txt(words[i],x,y,40,'center');box(x-w/2-6,y-24,w+12,49,'white');txt(words[i],x,y,40,'center')})
  })
  c.restore()
  alpha(1-ease((q-2.54)/.4),()=>label("One factory.",960,970,68))
 }
 if(t>=21.57){
  const q=t-21.57,g=ease(q/1.05)
  const x=960-803*g,y=875-426*g,size=22+209*g
  if(g>.81)box(0,0,1920,1080,'white')
  logo(c,x-size/2,y-size/2,size)
  alpha((q-.79)*2.3,()=>txt("Software Factory",320+85*(1-out(q-.78)),449,132))
  alpha((q-1.25)*2.5,()=>txt("Built with Kujo.",960,676,56,'center'))
  if(q>1.67)label("github.com/kujolang/software-factory".slice(0,Math.ceil((q-1.67)*38)),960,831,46)
 }
}
if(process.argv[2]==='preview'){
 for(const [i,t] of [1.35,3.8,6.77,10.9,14.99,18.62,21.36,24.8].entries()){
  draw(t);writeFileSync('frame'+i+'.png',canvas.toBuffer('image/png'))
 }
}else for(let i=0;i<1530;i++){
 draw(i/60);if(!process.stdout.write(Buffer.from(canvas.data())))await once(process.stdout,'drain')
}
