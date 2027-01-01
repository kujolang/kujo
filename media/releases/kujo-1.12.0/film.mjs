import {createCanvas,loadImage} from '@napi-rs/canvas';
import {once} from 'node:events';
import {logo} from './brand.mjs';
import fs from 'node:fs';
const {timeline:T,frame:N}=JSON.parse(fs.readFileSync('timeline.json'));
const W=1920,H=1080,canvas=createCanvas(W,H),c=canvas.getContext('2d'),black='#080808',white='#ffffff';
const art={};
for(let [i,n] of Object.entries({open:'kujo-language-runtime',safe:'skill-kujo-security-hardening',stream:'ai-sdk-provider-network',build:'shipcheck-release-containers',test:'skill-kujo-testing-release-gates',end:'skill-kujo-language-implementation'})){
 const im=await loadImage('art/'+n+'.webp'),a=createCanvas(W,H),ct=a.getContext('2d');
 ct.fillStyle=white;ct.fillRect(0,0,W,H);
 let h=W*im.height/im.width;ct.drawImage(im,0,(H-h)/2,W,h);
 art[i]=a;
}
let t,L,fg,bg,light,mid,low,id,idx,frame,st,plate,last=-1;
const sat=x=>Math.min(1,Math.max(0,x)),E=x=>1-(1-sat(x))**4,r=(s,d=.6)=>sat((t-s)/d),e=(s,d=.6)=>E((t-s)/d),smooth=x=>sat(x)**2*(3-2*sat(x)),pad=n=>String(n).padStart(2,'0');
function box(x,y,w,h,color=fg){if(w<=0||h<=0)return;c.fillStyle=color;c.fillRect(Math.round(x),Math.round(y),Math.round(w),Math.round(h))}
function stroke(x,y,w,h,color=fg,k=2){box(x,y,w,k,color);box(x,y+h-k,w,k,color);box(x,y,k,h,color);box(x+w-k,y,k,h,color)}
function fade(a,f){if(a<=0)return;c.save();c.globalAlpha*=sat(a);f();c.restore()}
function txt(str,x,y,size,color=fg,align='left',max=1800){
 c.font='400 '+size+'px "Departure Mono"';c.textAlign=align;c.textBaseline='alphabetic';c.fillStyle=color;
 const width=c.measureText(str).width;
 if(width>max+1)throw Error([id,str,width,max]);
 if((align=='left'&&x+width>1900)||(align=='right'&&x-width<20))throw Error('edge '+str);
 c.fillText(str,x,y)
}
function enter(s,str,x,y,size,color=fg,max=1750){const a=e(s,.68);fade(a,()=>{c.save();c.beginPath();c.rect(x-4,y-size*1.1,max+8,size*1.39);c.clip();txt(str,x,y+(1-a)*size*1.2,size,color,'left',max);c.restore()})}
function type(s,d,str,x,y,size,color=fg,max=1700){if(t<s)return;let a=r(s,d),k=Math.floor(str.length*a);txt(str.slice(0,k),x,y,size,color,'left',max);if(a<1)box(x+c.measureText(str.slice(0,k)).width+5,y-size*.79,4,size*.86,color)}
function tick(x,y,l=10,color=mid){box(x-l,y,l*2,2,color);box(x,y-l,2,l*2,color)}
function badge(str,x,y,size=28,s=0){const a=e(s,.42);if(!a)return;c.font='400 '+size+'px "Departure Mono"';let w=c.measureText(str).width+38;box(x,y,w*a,size+24);fade(r(s+.13,.2),()=>txt(str,x+19,y+size+5,size,bg))}
function mark(x,y,h){box(x-5,y-5,h+10,h+10,white);logo(c,x,y,h)}
function chrome(label){
 mark(96,56,60);txt('Kujo  /  1.12.0',183,99,34);
 txt(label,1824,98,29,fg,'right');box(96,145,1728,2,fg);
 const n=T.length;for(let k=0;k<n;k++){let x=96+91*k;box(x,1000,83,5,low);if(k<=idx)box(x,1000,83*(k===idx?t/L:1),5,fg)}
}
function title(str){enter(.04,str,96,288,83,fg,1730)}
function note(str,s=.25){
 if(art[id]){c.font='400 32px "Departure Mono"';let ln=c.measureText(str).width;fade(e(s),()=>box(91,888,ln+36,67,bg))}
 enter(s,str,100,932,32,mid,1710)
}
function artReveal(x=850){
 let a=e(.04,1.28);c.save();c.beginPath();
 for(let j=0;j<96;j++){let f=E((t-.04-((j*37)%17)*.019)/1.21),left=W-(W-x)*f;c.rect(left,156+j*8.42,W-left,8.8)}
 c.clip();c.drawImage(art[id],0,0);c.restore()
}
function wipe(){
 let k=sat((t-L+.22)/.22),u=idx===0?1:sat(t/.24);
 if(k>0||u<1)for(let j=0;j<24;j++){let w=82,x=j*80,p=(j%4)*.07;
 if(k>0)box(x,H*(1-smooth(k*(1+p))),w,H,light?black:white);
 if(u<1)box(x,0,w,H*(1-smooth(u/(1-p))),dark.includes(idx-1)?white:black)}
}
function trace(){
 if(plate)fade(e(.25,.42),()=>{let add=id==='filter'?smooth((t-6.4)/.64):0;
 c.drawImage(plate,1024-90*add,233,800,720);
 if(id==='filter')fade(add,()=>{box(1634,627,108,108);box(1658,673,60,16,bg);box(1680,651,16,60,bg)});
 if(id!=='ship'){
 for(let x of [1054,1790])for(let y of [371,827])tick(x,y,10);

 if(id==='order')fade(e(7),()=>['A','B','C'].forEach((v,j)=>txt(v,1242+j*180,704,40,fg,'center')))
 }})
}
function graph(label,x,y,pct,T0,T1,num,color=fg){txt(label,x,y,31,mid);let q=e(T0,T1);box(x,y+36,1060,58,low);box(x,y+36,1060*pct*q,58,color);fade(q,()=>txt(num,1790,y+90,60,fg,'right'))}
function render(){
 const data=[
 'RELEASE FILM     /     01','LANGUAGE     /     02','RECORDS     /     03','STANDARD LIBRARY     /     04','DEVELOPER TOOLS     /     05','RUST SOURCE     /     06','EXECUTION     /     07','PERFORMANCE     /     08','PERFORMANCE     /     09','AI + NETWORKING     /     10','ASYNC     /     11','FILE INTEGRITY     /     12','DATABASES     /     13','DEPLOYMENT     /     14','UPGRADE GUIDE     /     15','UPGRADE GUIDE     /     16','UPGRADE GUIDE     /     17','DISTRIBUTION     /     18','GET STARTED     /     19'];
 box(0,0,W,H,bg);
 if(art[id])artReveal(({open:754,safe:1010,stream:951,build:1030,test:1080,end:1145})[id]);
 chrome(data[idx]);
 switch(id){
 case 'open':
  enter(.06,'Kujo',86,466,208);enter(.32,'1.12.0',90,646,149);
  box(100,715,595*e(.7,.9),4);enter(1.15,'750 commits in ten days',100,804,41);
  for(let j=0;j<5;j++)enter(3.4+j*.18,['−2','+8','−3','+5','+9'][j],102+j*120,921,56);
  break;
 case 'filter':
  trace();title('Keep the payments');
  type(.38,.9,'let amounts := [-2, 8, -3, 5, 9]',100,427,40,mid);
  type(1.65,1.65,'mut paid := [x for x in amounts',100,534,42);
  enter(2.82,'             if x > 0]',100,594,42);
  enter(4.14,'[8, 5, 9]',100,683,56);type(5.35,1,'paid.append(7)',100,797,44);enter(6.48,'[8, 5, 9, 7]',100,892,56);break;
 case 'totals':{
  title('Three orders. Two stores.');
  const z=smooth((t-4.55)/.48);
  for(let j=0;j<3;j++){let y=442+j*131;enter(.24+j*.23,['A    NY    8','B    LA    5','C    NY    9'][j],125,y,57);box(106,y+40,560*e(.38+j*.23),2,mid)}
  box(764,378,2,408*e(.4),mid);
  fade(1-z,()=>{type(.88,1.25,'sum_by(orders, "shop", "total")',853,434,44);['NY','LA'].forEach((n,j)=>{let y=563+j*120,q=e(2.24+j*.3,1.2);fade(q,()=>{txt(n,855,y,51);box(974,y-45,[610,180][j]*q,49);txt([17,5][j]+'',1732,y,57,fg,'right')})})});
  fade(z,()=>{txt('top_k(orders, "total", 2)',853,434,46);['C','A'].forEach((n,j)=>{let y=563+j*120;txt(n,855,y,51);box(974,y-45,[610,542][j]*e(4.6+j*.26,.92),49);txt([9,8][j]+'',1732,y,57,fg,'right')})});note('Verified output from orders.kujo',.8);break}
 case 'library':
  title('Index each order by ID');
  type(.36,1.75,'let by_id := {r["id"]: r for r in orders}',101,426,58);
  for(let j=0;j<3;j++){let x=100+j*585;fade(e(1.55+j*.24),()=>{box(x,492,544,91);txt(['A  →  NY / 8','B  →  LA / 5','C  →  NY / 9'][j],x+25,553,42,bg)})}
  ;['graph_bfs()','shortest_path()','text_chunks()','vec_dot_int()'].forEach((s,j)=>{let x=102+j%2*872,y=742+Math.floor(j/2)*135;enter([3.7,4.95,6.2,7.7][j],s,x,y,50);enter([4,5.2,6.5,8][j],['Breadth-first traversal','Route between nodes','Overlapping word groups','Exact integer result'][j],x,y+49,31,mid)});break;
 case 'tools':
  title('Look it up offline');
  [['kujo reference','sum_by(rows,field,amountField) -> dict of sums'],['kujo api --exact read_records','read_records  ["--allow-fs-read"]'],['kujo check --strict orders.kujo','check passed: orders.kujo']].forEach(([q,out],j)=>{let s=[.65,3.36,6.45][j],y=410+j*194;type(s,1.06,'$ '+q,102,y,53);enter(s+1.1,out,169,y+72,40,mid);box(104,y+113,1716*e(s),1,low)});break;
 case 'safe':
  enter(.1,'Unsafe Rust sites',100,285,72);
  fade(e(.4),()=>{txt('0',77,729,442);box(428,411,4,310*e(.5));enter(1,'executable',469,588,65);enter(1.5,'in project source',477,658,39,mid)});
  badge('CI CHECK ENFORCED',104,802,30,4.87);note('Inventory excludes external dependency code.',2.65);break;
 case 'vm':
  trace();title('Inside the VM');
  badge('DEFAULT',101,373,30,.44);enter(.88,'Checked Rust plans',100,535,64);
  enter(3.7,'If a check fails',103,648,39,mid);enter(4.5,'→ ordinary bytecode',100,738,60);
  fade(e(7.63),()=>{box(99,805,875,2);txt('--jit  /  --auto-jit',100,862,43);txt('Compatibility flags only. No native JIT.',100,928,35)});break;
 case 'speed':
  title('Sorting with less memory');
  graph('BEFORE    078b839c',105,423,1,.68,1.5,'537.82 MiB');
  graph('AFTER     6639896f',105,617,18.93/537.82,3.24,1.1,'18.93 MiB');
  enter(4.65,'96.5% lower peak memory',100,839,64);note('Sorting benchmark  /  Intel Mac  /  median of 3 runs  /  development builds',.25);break;
 case 'count':
  title('Count items without storing them');
  type(.2,1,'len(parse_json(text))',105,409,57);
  for(let j=0;j<32;j++){let x=108+j*53,y=473;let u=smooth((t-1.4-j*.055)/.52);box(x,y+u*35,37,89-76*u,u>.9?fg:mid)}
  enter(2.8,'776.61 ms  →  80.69 ms',100,705,78);enter(4.73,'9.62× faster',96,849,112);
  note('JSON array length  /  same Mac and revisions  /  median of 3 runs');break;
 case 'stream':
  title('Live AI replies');
  enter(.42,'ai_stream_chat',102,427,67);type(1.22,1.14,'{"live_sse": true}',104,512,48);
  fade(e(2.52),()=>{box(100,580,793,173);let text='NY leads with 17.';let k=Math.floor(r(2.9,2.56)*text.length);txt(text.slice(0,k),136,690,55,bg);if(k<text.length)box(136+c.measureText(text.slice(0,k)).width+4,640,5,56,bg)});
  enter(5.46,'Return false to stop delivery.',105,844,37);note('Buffered by default   /   HTTP/2 build flag: runtime-http2',6.74);break;
 case 'order':
  trace();title('Finish in any order');
  enter(.42,'REQUESTS',104,423,32,mid);enter(.67,'A    B    C',98,536,88);
  enter(2.1,'FINISHED',104,628,32,mid);enter(2.51,'B    C    A',98,726,75);
  enter(5.93,'await_all()',104,823,41,mid);enter(6.55,'A    B    C',98,925,84);break;
 case 'io':{
  title('Protect the report');
  enter(.25,'async_write_files',101,406,47,mid);
  for(let j=0;j<3;j++){const x=105+j*215;fade(e(.62+.45*j),()=>{box(x,470,175,94);txt('0'+(j+1),x+47,537,56,bg)})}
  let p=e(1.82,1.3);box(734,517,341*p,3);box(734+318*p,506,23,23);
  enter(2.06,'orders.jsonl',1120,543,62);
  box(98,639,1719*e(3.26),2,mid);enter(3.72,'copy_file',98,749,59);
  enter(4.4,'Same file through a link?',100,839,44,mid);badge('STOP BEFORE TRUNCATION',1072,771,39,5.7);
  note('Also checked for hard links and symbolic links.',6.24);break}
 case 'db':
  title('Clean connections on return');
  ;[['POOL','Recover abandoned leases'],['SQLite','Roll back open transactions'],['MySQL','Reset the session']].forEach(([name,what],j)=>{
    let s=[.5,2.93,5.6][j],y=427+160*j;
    let a=e(s);box(100,y+60,1720*a,2,low);enter(s,name,100,y,59);
    box(565,y-36,94*e(s+.22),4);enter(s+.28,what,749,y,50);
    fade(e(s+1.18),()=>{box(1715,y-44,42,42);box(1726,y-33,20,20,bg)})});
  note('Verified PostgreSQL pools use the supplied trust roots.',6.7);break;
 case 'build':
  title('Choose how it runs');
  ;[['DEFAULT','Bytecode VM'],['OPT IN','Precompiled .kujobc'],['SOURCE PREVIEW','Linux x86-64 native']].forEach(([lab,val],j)=>{
   let s=[.23,2.86,5.99][j],y=361+j*183;
   badge(lab,105,y,26,s);enter(s+.35,val,99,y+133,62,fg,918)});
  note('Standalone compilation supports a language subset.',7.45);break;
 case 'test':
  title('Check test exits');
  type(.55,1.2,'$ kujo test',104,419,48);enter(1.87,'reject.kujo',104,541,69);
  enter(3.42,'Expected output   +   exit status',106,623,39);
  fade(e(5.83),()=>{box(103,687,885,132);txt('reject.exit',138,775,57,bg);txt('→',658,776,64,bg);type(7.23,.14,'4',838,780,75,bg)});
  note('Expected exit defaults to 0. Use a sibling .exit file for other codes.',6.5);break;
 case 'types':
  title('Opt into precise return types');
  type(.27,1.21,'$ kujo run --typed-builtins orders.kujo',104,407,49);
  ;['EXPRESSION','DEFAULT','TYPED'].forEach((v,j)=>enter(1.5,v,[102,1000,1490][j],530,32,mid));
  ;[['min(2, 5)','2.0','2'],['max(2, 5)','5.0','5'],['has_key({"a": 1}, "a")','1','true']].forEach(([expr,d,v],j)=>{let s=2+j*1.35,y=625+j*102;box(104,y+33,1704*e(s),2,low);enter(s,expr,102,y,47);enter(s+.28,d,999,y,49,mid);enter(s+.66,v,1490,y,49)});
  note('Review comparisons against 0 or 1, including in imported modules.',6.93);break;
 case 'limits':
  title('Before you update');
  ;[['AGENT PROJECT','6,000','Unicode scalar values'],['LINT INPUT','8 MiB','per input'],['TLS / PEM','4 MiB','per file']].forEach(([label,val,unit],j)=>{
    let s=.35+j*.69,x=103+j*585;box(x,385,521*e(s),3);enter(s,label,x,463,36,mid);enter(s+.17,val,x-6,635,108);enter(s+.34,unit,x,710,32,mid)});
  fade(e(3.85),()=>{box(99,800,1725,121);txt('WINDOWS SOURCE BUILD     Rust 1.100.1 or newer',142,880,47,bg)});
  break;
 case 'ship':
  trace();enter(.04,'Five targets verified',96,254,72);
  ;['Linux       x64','Linux       ARM64','macOS       x64','macOS       ARM64','Windows     x64'].forEach((v,j)=>{let y=356+j*124;enter(.32+j*.24,v,111,y,52);fade(e(2.53+j*.75),()=>{box(821,y-41,81,52);txt('OK',840,y-3,32,bg)})});
  note('Clean installs  /  upgrades from 1.11  /  GitHub and npm binary parity',5.36);break;
 case 'end':
  enter(.12,'Get Kujo 1.12.0',95,328,91);
  enter(.43,'STANDALONE',103,451,29,mid);
  type(.75,.96,'kujo upgrade',99,534,60);
  enter(2.52,'NPM',103,631,29,mid);type(2.87,1.83,'npm i -g @kujolang/kujo-runtime@1.12.0',100,704,39);
  fade(e(4.87),()=>{mark(105,809,114);txt('kujolang.ai',259,899,78)});
  if(t>L-1.72){let u=smooth((t-L+1.72)/.62);box(0,0,W,Math.ceil(540*u),white);box(0,1080-Math.ceil(540*u),W,Math.ceil(540*u),white);fade(u,()=>{box(480,380,960,320,white);mark(545,422,235);txt('Kujo',833,565,131,black);txt('1.12.0   /   kujolang.ai',844,641,38,black)})}
  break;
 }
 if(id!=='end'||t<L-1.8)wipe()
}
const dark=[2,4,7,12,15];
async function draw(i,f){
 st=T[i];idx=i;id=st.id;t=f/24;L=st.frames/24;frame=f;
 light=!dark.includes(i);fg=light?black:white;bg=light?white:black;mid=light?'#494949':'#cbcbcb';low=light?'#cecece':'#414141';
 let pi={filter:0,vm:1,order:2,ship:3}[id];
 if(pi!==undefined){let num=144*pi+Math.floor(143*sat((t-.28)/({filter:6.85,vm:7.1,order:7.3,ship:6.45}[id])));if(num!==last||!plate){plate=await loadImage('work/frames/'+num+'.png');last=num}}
 else plate=null;
 render()
}
if(process.argv.includes('--preview')){
 let a=createCanvas(1440,1890),m=a.getContext('2d');
 for(let [i,s] of T.entries()){
  await draw(i,Math.floor(s.frames*.82));
  m.drawImage(canvas,i%3*480,Math.floor(i/3)*270,480,270);
  if([0,1,4,6,8,13,17,18].includes(i))fs.writeFileSync('work/still'+i+'.png',canvas.toBuffer('image/png'));
 }
 await draw(18,T[18].frames-1);m.drawImage(canvas,480,1620,480,270);fs.writeFileSync('work/board.jpg',a.toBuffer('image/jpeg',92))
}else{
 for(let [i,s] of T.entries()){
  console.error(i,s.id,s.frames);
  for(let f=0;f<s.frames;f++){await draw(i,f);if(!process.stdout.write(Buffer.from(canvas.data())))await once(process.stdout,'drain')}
 }
}
