import {logo} from './brand.mjs'
import {createCanvas,loadImage} from '@napi-rs/canvas'
import fs from 'node:fs'
import {once} from 'node:events'
const data=JSON.parse(fs.readFileSync('tour.json')),W=1920,H=1080,C=createCanvas(W,H),c=C.getContext('2d')
const art=await Promise.all(fs.readdirSync('art').sort().map(n=>loadImage('art/'+n)))
const clamp=x=>Math.max(0,Math.min(1,x)),E=x=>1-(1-clamp(x))**4, smooth=x=>clamp(x)**2*(3-2*clamp(x)),hash=x=>Math.abs(Math.sin(x*81.3)*3872)%1
let fg,bg,g,t,p,i,u
function r(x,y,w,h,f=fg){c.fillStyle=f;c.fillRect(x,y,w,h)}
function l(x,y,X,Y,w=2,f=fg){c.strokeStyle=f;c.lineWidth=w;c.beginPath();c.moveTo(x,y);c.lineTo(X,Y);c.stroke()}
function txt(s,x,y,n=42,f=fg,a='left',width=915){c.fillStyle=f;c.font='400 '+n+'px "Departure Mono"';c.textAlign=a;c.textBaseline='middle';c.fillText(s,x,y,width)}
function K(x,y,w){r(x-6,y-6,w+12,w+12,'white');logo(c,x,y,w)}
function poly(ps,f){c.beginPath();for(let a of ps)c.lineTo(...a);c.closePath();c.fillStyle=f;c.fill();c.strokeStyle=bg;c.lineWidth=3;c.stroke()}
function cube(x,y,w,h,f=fg){
 const a=w*.5,b=w*.25
 poly([[x-a,y],[x,y+b],[x,y+b+h],[x-a,y+h]],g)
 poly([[x+a,y],[x,y+b],[x,y+b+h],[x+a,y+h]],f)
 poly([[x-a,y],[x,y-b],[x+a,y],[x,y+b]],f)
}
function pad(n){return String(n).padStart(2,'0')}
function center(s,y,n=65,f=fg){txt(s,0,y,n,f,'center',770)}
function hero(n){
 let img=art[n],w=2020+160*p,h=w*img.height/img.width
 c.save();c.beginPath();c.rect(-480,-540,955,1080);c.clip()
 c.drawImage(img,-w*.746,-h*.5,w,h);c.restore()
}
function bargraph(vals){
 vals.forEach((v,k)=>{
 let x=(k-(vals.length-1)/2)*135,h=v*E((u-k*.065)/.85)
 cube(x,246-h,126,h);txt(String(v),x,183-h,36,fg,'center')
 })
}
function object(){
 c.save()
 c.translate(1455,525)
 if(i===0||i===7||i===10||i===16)hero(({0:1,7:0,10:4,16:5})[i])
 if(i===22){
 cube(-260,0,222,116)
 for(let j=0;j<3;j++){
 let y=(j-1)*232,q=E((u-.3*j)/.82)
 l(-145,47,165,y,4,g);cube(-145+310*q,47+(y-47)*q,69,44);txt(['a','b','c'][j],250,y,89)
 }
 }else if(i===23){
 for(let k=0;k<3;k++){
 let y=k*215-207;txt(['du','awk','jq'][k],-356,y,105)
 let n=[9,6,4][k];for(let j=0;j<n;j++)r(-100+j*50,y-37,37,76*E((u-k*.27-j*.055)/.5))
 }
 }else if(i===24){
 for(let j=0;j<30;j++){
 let y=-295+j*20,scan=-300+600*clamp(u/2)
 r(-290,y,170+410*hash(j),9,y<scan?g:fg)
 }
 r(-325,-300+600*clamp(u/2),650,7)
 if(u>1.35){r(-160,-169,320,343,bg);center('0',0,333)}
 }else if(i===11){
 for(let j=0;j<3;j++){
 let x=(j-1)*231
 for(let k=0;k<4;k++){let y=184-85*k-(k===3?220*(1-E((u-.42*j)/1.1)):0);cube(x,y,208,66)}
 }
 }else if(i===12){
 for(let j=0;j<6;j++){let y=-220+j*88;l(-351,y,351,y,2,g);for(let k=0;k<3;k++)r(-347+((u*260+243*k+81*j)%656),y-17,45,34)}
 center('HTTPS',-339,66)
 }else if(i===1){
 for(let k=0;k<4;k++){
 let y=k*142-213,q=E((u-.25*k)/.75)
 r(-340,y-58,119,116);txt(String(k+1),-280,y,72,bg,'center')
 l(-217,y,-217+q*432,y,3)
 r(215,y-58,128*q,116)
 if(q>.92)txt(String((k+1)**2),279,y,72,bg,'center')
 }
 }else if(i===2||i===6){
 for(let k=0;k<15;k++){
 let y=k*45-313,on=i===2?Math.floor(k/5)===Math.min(2,Math.floor(u*1.1)):k<3||k>=9
 let offset=on?E(u*2)*54:0
 r(-336+offset,y,22,24,on?fg:g)
 for(let j=0;j<4;j++)r(-280+j*144+offset,y,50+82*hash(k*9+j),24,on?fg:g)
 }
 }else if(i===3){
 let v=[140,380,215,470,310],end=[470,380,310,215,140]
 v.forEach((h,j)=>{let q=smooth((u-.65)/1.1),x=(j-2+(end.indexOf(h)-j)*q)*145,y=240-h*E(u/.5)-Math.sin(q*Math.PI)*j*27
 cube(x,y,126,240-y);txt('$'+h,x,y-73,38,fg,'center')})
 }else if(i===4){
 let a=[[-334,55],[-180,-214],[-104,112],[31,-38],[122,243],[248,-185],[334,32]]
 for(let [j,k] of [[0,1],[0,2],[1,3],[2,3],[2,4],[3,5],[4,6],[5,6]])l(...a[j],...a[k],5,g)
 let path=[0,2,4,6]
 for(let j=0;j<3;j++){let [x,y]=a[path[j]],[X,Y]=a[path[j+1]],q=E((u-.25-.49*j)/.6);l(x,y,x+(X-x)*q,y+(Y-y)*q,13)}
 a.forEach(([x,y],j)=>{let on=path.includes(j)&&u>path.indexOf(j)*.48;r(x-44,y-44,88,88,on?fg:g);txt(j,x,y,53,bg,'center')})
 }else if(i===5){
 center('3 x 2   +   4 x 5',-196,65)
 l(-340,-90,340,-90,4)
 center(u<.65?'06':u<1.2?'06 + 20':'26',95,u<1.2?125:284)
 }else if(i===8){
 for(let j=0;j<3;j++){
 let x=(j-1)*202,q=E((u-[.72,1.16,.14][j])/.92)
 l(x,-325,x,315,3,g);r(x-83,-312+455*q,166,166);txt(pad(j+1),x,-229+455*q,94,bg,'center')
 }
 }else if(i===9){
 for(let k=0;k<3;k++){
 let y=(k-1)*215
 l(-300,y,300,y,3,g);cube(-295,y-39,132,76);cube(295,y-39,132,76)
 for(let j=0;j<4;j++){let x=(((u*(.64+k*.12)+j*.25)%1)-.5)*425;if(k===1)x=-x;cube(x,y-13,44,26)}
 }
 }else if(i===13||i===14||i===15){
 let lines=i===13?['$ orders --help','  --store <name>','  --limit <int>']:i===14?['$ kujo api','  read_records','$ kujo check --strict']:['contains("abc", "b")','default          1','typed         true']
 for(let k=0;k<3;k++){
 let y=-168+k*163
 l(-377,y-73,377,y-73,2,g)
 txt(lines[k].slice(0,Math.ceil((k===0?1:clamp((u-k*.45)/.6))*lines[k].length)),-367,y,51,fg,'left',745)
 }
 l(-377,245,377,245,2,g)
 }else if(i===17||i===18){
 let before=i===17?538:777,after=i===17?19:81
 let q=E((u-.38)/1.47)
 for(let j=0;j<26;j++)for(let k=0;k<14;k++)r(-355+27*j,0-26*k,22,20,j+26*k<364*(1-q+q*after/before)?fg:g)
 center(Math.round(before+(after-before)*q)+(i===17?' MiB':' ms'),186,139)
 }else if(i===19){
 for(let k=0;k<6;k++)cube(0,238-k*(64+47*E(u*.7)),464,53)
 }else if(i===20){
 for(let k=0;k<5;k++){let y=k*139-278;txt(['linux/x64','linux/arm64','macos/x64','macos/arm64','windows/x64'][k],-330,y,58);r(187,y-29,145*E((u-k*.34)/.5),58)}
 }else if(i===21){let w=513+55*(1-E(u/.6));K(-w/2,-w/2,w)}
 c.restore()
}
function render(f){
 t=f/30;const idx=Math.floor(f/96);i=[0,1,22,2,3,4,5,6,7,8,9,10,11,12,13,23,14,15,16,24,17,18,19,20,21][idx];p=(f%96)/96;u=p*3.2
 let paper=[0,2,3,6,7,10,11,14,16,18,20].includes(i)
 fg=paper?'#090909':'#fafafa';bg=paper?'white':'#090909';g=paper?'#b7b7b7':'#494949'
 r(0,0,W,H,bg)
 const flip=[2,4,5,8,12,15,18,20,21].includes(i);c.save();if(flip)c.translate(-956,0);object();c.restore();c.save();if(flip)c.translate(913,0)
 let [a,b,d,e]=data[idx]
 K(95,82,75);txt('KUJO  /  1.12.0',208,121,40);txt(pad(idx+1)+'  /  25',946,121,33,fg,'right')
 l(90,198,945,198,2,g)
 for(let [j,s] of [a,b].entries()){
 let y=362+j*181
 c.save();c.beginPath();c.rect(70,y-97,905,194);c.clip()
 txt(s,81,y+169*(1-E((u-j*.07)/.4)),Math.min(204,1415/s.length),fg,'left',878);c.restore()
 }
 r(90,683,855*E(u/.59),5)
 txt(d,90,763,55,fg,'left',864);txt(e,90,855,40,fg,'left',860)
 for(let k=0;k<25;k++)r(90+k*34,972,28,9,k<=idx?fg:g)
 c.restore();if(p>.934&&idx<24){let x=(p-.934)/.066;for(let j=0;j<9;j++)r(0,j*120,W*clamp(x*1.5-j*.06),121,fg)}
}
if(process.argv.includes('--preview')){
 let sheet=createCanvas(1200,2025)
 for(let j=0;j<25;j++){render(j*96+68);sheet.getContext('2d').drawImage(C,j%3*400,Math.floor(j/3)*225,400,225)}
 fs.writeFileSync('proof.jpg',sheet.toBuffer('image/jpeg',94))
}else for(let j=0;j<2400;j++){render(j);if(!process.stdout.write(C.data()))await once(process.stdout,'drain')}
