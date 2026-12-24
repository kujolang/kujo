const fs=require('fs')
const stamp=n=>new Date(Math.round(n*1000)).toISOString().slice(11,23).replace('.',',')
const time=s=>Date.parse('1970-01-01T'+s.replace(',','.')+'Z')/1000
let out=[]
for(const cue of fs.readFileSync('captions.srt','utf8').trim().split('\n\n')){
 const [id,range,...rows]=cue.split('\n'),[start,end]=range.split(' --> ').map(time)
 const words=rows.join(' ').split(' ')
 let chunks=[],part=''
 for(let word of words){
  if(part.length+word.length>65){chunks.push(part);part=''}
  part=(part+' '+word).trim()
  if(/[?.]$/.test(word)&&part.length>=26){chunks.push(part);part=''}
 }
 if(part){if(chunks.length&&part.length<18)chunks[chunks.length-1]+=' '+part;else chunks.push(part)}
 const n=chunks.join('').length
 let a=start
 for(let s of chunks){
  let b=a+(end-start)*s.length/n
  if(s.length>40){let h=s.length/2,ix=[...s.matchAll(/ /g)].map(m=>m.index).sort((a,b)=>Math.abs(a-h)-Math.abs(b-h))[0];s=s.slice(0,ix)+'\n'+s.slice(ix+1)}
  out.push([out.length+1,stamp(a)+' --> '+stamp(b),s].join('\n'));a=b
 }
}
fs.writeFileSync('Kujo-40.srt',out.join('\n\n')+'\n')
