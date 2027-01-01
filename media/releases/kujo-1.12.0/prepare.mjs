import fs from 'node:fs';import {execFileSync as run} from 'node:child_process';
const read=f=>JSON.parse(fs.readFileSync(f)),story=read('story.json'),fps=24;
const tc=t=>new Date(Math.round(t*1000)).toISOString().slice(11,23).replace('.',',');
let frame=0,sub=[],chapters=[],transcript='',timeline=[];
for(const [i,[id,copy,source]] of story.entries()){
 const {alignment:a,text}=read('takes/'+id+'.json'),s=a.character_start_times_seconds,e=a.character_end_times_seconds;
 let n=Number(run('ffprobe',['-v','error','-show_entries','format=duration','-of','csv=p=0','takes/'+id+'.mp3']));
 let lead=id=='open'?.58:.36,frames=Math.max(id=='count'?214:0,Math.ceil((lead+n+(id=='end'?2.45:.54))*fps)),start=frame/fps;
 const words=[...text.matchAll(/\S+/g)].map(m=>({word:m[0],start:s[m.index],end:e[m.index+m[0].length-1]}));
 const fix=t=>t.replaceAll('Koo-joh','Kujo').replaceAll('one point twelve','1.12').replaceAll('one point eleven','1.11').replaceAll('N P M','npm').replaceAll('Jason','JSON').replace('Sequel light','SQLite').replace('My sequel','MySQL').replace('dot exit','.exit');
 let j=0;
 while(j<words.length){
  let k=j+1;while(k<words.length&&words[k].end-words[j].start<4.4&&words.slice(j,k+1).map(w=>w.word).join(' ').length<=70){if(/[.?!]$/.test(words[k-1].word)&&k-j>=4)break;k++}
  if(k<words.length&&words.length-k<3&&k-j>5&&!/[.?!]$/.test(words[k-1].word))k-=2;
  let line=fix(words.slice(j,k).map(w=>w.word).join(' '));if(line.length>40){const mid=line.length/2,split=[...line.matchAll(/ /g)].sort((a,b)=>Math.abs(a.index-mid)-Math.abs(b.index-mid))[0].index;line=line.slice(0,split)+'\n'+line.slice(split+1)}
  sub.push([sub.length+1,tc(start+lead+words[j].start)+' --> '+tc(start+lead+(k==words.length?words[k-1].end+.2:words[k].start-.001)),line].join('\n'));j=k;
 }
 timeline.push({id,frame,frames,lead,seconds:n,source,words});transcript+=tc(start).slice(0,8)+'   '+fix(text)+'\n\n';frame+=frames;
}
fs.writeFileSync('captions.srt',sub.join('\n\n')+'\n');fs.writeFileSync('transcript.txt',transcript.trimEnd()+String.fromCharCode(10));fs.writeFileSync('timeline.json',JSON.stringify({fps,frame,timeline},null,1));console.log(frame,frame/fps,sub.length)
const names=['Kujo 1.12.0','Filter payments','Aggregate orders','New builtins','Offline tools','Rust source inventory','Checked VM plans','Sorting memory','JSON array length','Live AI replies','Promise ordering','File safety','Database pools','Deployment options','Fixture exit codes','Typed builtins','Input limits','Five platforms','Install and upgrade'];
fs.writeFileSync('chapters.ffmeta',';FFMETADATA1\n'+timeline.map(({frame,frames},i)=>'[CHAPTER]\nTIMEBASE=1/24\nSTART='+frame+'\nEND='+(frame+frames)+'\ntitle='+names[i]+'\n').join(''));
