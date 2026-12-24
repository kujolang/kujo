import {createCanvas,loadImage} from '@napi-rs/canvas';
import {readFileSync,writeFileSync} from 'node:fs';
import {once} from 'node:events';
import {logo} from './brand.mjs';
import {plan} from './timeline.mjs';
const story=JSON.parse(readFileSync('story.json')), {starts,seconds,fps}=plan(story);
const W=1920,H=1080,B='#000',P='#fff',page=createCanvas(W,H),c=page.getContext('2d');
const [home,lesson,records]=await Promise.all(['homepage','lesson','records'].map(name=>loadImage(name+'.png')));
const clamp=t=>Math.min(1,Math.max(0,t)), ease=t=>1-(1-clamp(t))**4;
function box(x,y,w,h,color=B){c.fillStyle=color;c.fillRect(x,y,w,h)}
function txt(s,x,y,z,color=B,align='left',max=1740){
 c.font=z+"px 'Departure Mono'";
 if(c.measureText(s).width>max+1)throw Error(s+' too wide '+c.measureText(s).width)
 c.textAlign=align;c.textBaseline='middle';c.fillStyle=color;c.fillText(s,x,y)
}
function typed(s,t,d=1){return s.slice(0,Math.floor(s.length*clamp(t/d)))}
function chip(s,x,y,z=38){c.font=z+"px 'Departure Mono'";box(x,y-z*.8,c.measureText(s).width+44,z*1.6);txt(s,x+22,y,z,P)}
function header(s){logo(c,82,52,68);txt('KUJO  /  THE COURSE',176,88,36);txt(s,1834,88,32,B,'right');box(82,158,1752,3)}
const field=createCanvas(2250,570),d=field.getContext('2d');
for(let i=0;i<450;i++)for(let j=0;j<114;j++){
 let a=57+Math.sin(i*.014)*29,b=Math.exp(-(((j-a)/21)**2));
 if(((i*71+j*29+i*j*17)%103)<b*102)d.fillRect(i*5,j*5,4,4)
}
function row(s,y,q,delay,z=50){if(q>delay)txt(typed(s,q-delay,.44),152,y,z,P)}
function tiles(q,x,y){
 for(let j=0;j<2;j++){
  let a=ease((q-.23*j)*2.3);c.save();c.globalAlpha=a;let u=x+j*322,v=y+100*(1-a);
  box(u,v,294,298);box(u+4,v+4,286,290,P);box(u,v,294,68);
  txt('JOB',u+24,v+36,35,P);txt(['alpha','beta'][j],u+147,v+182,60,B,'center');c.restore()
 }
}
function draw(t){
 box(0,0,W,H,P);let i=starts.findLastIndex(v=>t>=v),q=t-starts[i];
 if(i===0){
  c.drawImage(field,-110+q*18,680);tiles(q,115,316);
  txt('Two jobs.',115,199,83);txt('Proposed count',964,199,72);
  if(q>.68){box(966,316,830,298);txt('3',1381,473,Math.floor(242*ease((q-.68)*3))+1,P,'center')}
  if(q>1.7){box(0,738,W,148,P);txt(typed('How do you catch that?',q-1.7,.85),960,812,85,B,'center')}
 }else if(i===1){
  const w=1890+q*23;
  c.drawImage(home,0,0,2160,1002,960-w/2,0,w,w*1002/2160);
  box(0,902,W,178);txt('kujo.robertdevore.com',960,990,68,P,'center')
 }else if(i===2){
  header('BUILD 1   /   LOCAL REPORTING UTILITY');txt('Count jobs from the command line.',85,276,75);
  box(84,390,1752,526);row('$ kujo run --untrusted projects/report/main.kujo \\',490,q,.3,49);
  row('  -- jobs alpha beta',560,q,.84,49);
  row('Accepted jobs: 2',694,q,1.6);row('- alpha',767,q,2.1);row('- beta',840,q,2.5);
  if(q>3.1)tiles(q-3.1,1100,589);
  txt('Kujo 1.11.0',84,987,38)
 }else if(i===3){
  header('LESSON 37   /   EVALUATION');
  if(q<1.65){c.drawImage(lesson,498,159,1250,535,80,194,1760,753)}
  else{
   txt('Check the count against the list.',84,282,74);
   box(84,392,1752,389);row('func evaluate(proposed, records) {',480,q,1.65,56);
   row('    return proposed["count"] == len(records)',587,q,2,56);row('}',696,q,2.45,56);
   if(q>3.05){txt('let records := ["a", "b"]',94,919,43);chip('count: 2  →  true',858,918,37);if(q>4.13)chip('count: 3  →  false',1350,918,37)}
  }
 }else if(i===4){
  header('LESSON 37   /   DELIBERATE FAILURE');txt('Run the broken example.',84,275,83);
  box(84,382,1752,414);row('$ kujo run --untrusted examples/37-break.kujo',486,q,.08,52);
  row('Assertion failed:',606,q,.85,56);row('expected Int(2), got Int(3)',706,q,1.45,56);
  if(q>2.1){chip('EXIT 4',84,912,47);txt('The list has two records.',423,914,55)}
 }else if(i===5){
  header('THE ECOSYSTEM   /   LESSON 37');txt('Kujo Eval',85,324,134);
  txt('Run a suite of checks before a release.',90,492,62);
  const words=['Pass','Assertion failure','Invalid or incomplete run'];
  words.forEach((s,j)=>{let a=ease((q-.65-.58*j)*1.5);if(a){c.save();c.globalAlpha=a;let y=645+j*140;box(90,y-61,1734*a,2);chip('EXIT '+j,90,y+4,40);txt(s,425+60*(1-a),y+4,56);c.restore()}})
 }else if(i===6){
  header('THE ECOSYSTEM   /   LESSON 38');
  c.drawImage(records,502,184,1240,268,82,210,1756,380);
  for(let j=0;j<2;j++){
    let a=ease((q-.35-1.6*j)*1.4);if(!a)continue;c.save();c.globalAlpha=a;let x=84+892*j,y=625+80*(1-a);
    box(x,y,858,346);txt(['RunLedger','Casefile'][j],x+46,y+108,75,P);
    txt(['Record each run.','Bundle failure evidence.'][j],x+46,y+238,46,P);c.restore()
  }
 }else if(i===7){
  header('CAPSTONE   /   LOCAL AI RUNNER');txt('Replay the AI response offline.',84,270,76);
  tiles(q,96,428);if(q>.85)chip('count_jobs  →  2',94,841,46);
  box(820,388,1004,529);rowAt('work/evidence.json',469,0);
  rowAt('"replay": "strict"',591,1);rowAt('"evaluated": true',681,2);rowAt('"verdict": "PASS"',771,3.1);
  function rowAt(s,y,a){if(q>a)txt(typed(s,q-a,.54),877,y,53,P)}
  if(q>4.1)txt('5 tests passed   /   0 failed',1824,995,41,B,'right')
 }else{
  c.drawImage(field,-160+q*21,68);box(0,477,W,380,P);logo(c,811,140,300);
  txt('Learn Kujo',960,583,110,B,'center');
  txt('40 lessons   /   6 builds   /   1 capstone',960,741,48,B,'center');
  box(0,861,W,219);txt('kujo.robertdevore.com',960,970,76,P,'center')
 }
 for(const cut of starts.slice(1))if(Math.abs(t-cut)<.18)for(let j=0;j<54;j++){
  let u=(t-cut)*4+.5-.08*Math.sin(j*.24);
  box(W*clamp(2*u-1),j*20,W*(clamp(2*u)-clamp(2*u-1)),21)
 }
}
if(process.argv.includes('--preview')){for(const [i,t] of [3.2,7,13,16,20.6,25,30.6,36,43,47].entries()){draw(t);writeFileSync('frame'+i+'.png',page.toBuffer('image/png'))}}
else for(let f=0;f<fps*seconds;f++){draw(f/fps);if(!process.stdout.write(Buffer.from(page.data())))await once(process.stdout,'drain')}
