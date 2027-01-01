import fs from 'node:fs'
import {execFileSync as run} from 'node:child_process'
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import './brand.mjs'
let p=JSON.parse(fs.readFileSync('timeline.json'))
const read=f=>JSON.parse(run('ffprobe',['-v','error','-show_streams','-show_chapters','-show_format','-of','json',f]))
let report={},name='Kujo-1.12.0.mp4'
for(let movie of [name,'Kujo-1.12.0-silent.mp4','plates.mp4']){
 const {streams,chapters}=read(movie),[v]=streams
 assert.equal(v.width,1920);assert.equal(v.height,1080);assert.equal(v.r_frame_rate,'24/1')
 assert.equal(Number(v.nb_frames),movie==='plates.mp4'?576:p.frame)
 const a=streams.find(s=>s.codec_type==='audio'),s=streams.find(s=>s.codec_type==='subtitle')
 if(movie===name){
  assert.equal(chapters.length,p.timeline.length);assert.equal(a.channels,2)
  assert.ok(Math.abs(+a.duration- +v.duration)<.05)
  assert.equal(s.tags.language,'eng')
 }else assert(!a)
 report[movie]={frames:+v.nb_frames,seconds:+v.duration,chapters:chapters.length,sha256:createHash('sha256').update(fs.readFileSync(movie)).digest('hex')}
}
let subs=fs.readFileSync('captions.srt','utf8').trim().split('\n\n')
let end=0;const time=s=>s.split(/[:,]/).map(Number).reduce((v,n,i)=>v*[0,60,60,1000][i]+n,0)
for(let group of subs){
 let [num,t,...lines]=group.split('\n'),[a,b]=t.split(' --> ').map(time)
 assert(a>=end&&a<b&&lines.length<=2&&b<=p.frame/24*1000,group);end=b
}
report.captions=subs.length
let result=run('ffmpeg',['-v','error','-xerror','-i',name,'-map','0:v:0','-map','0:a:0','-vf','signalstats,metadata=mode=print:key=lavfi.signalstats.SATMAX:file=-','-f','null','-'],{maxBuffer:5000000}).toString()
let v=[...result.matchAll(/SATMAX=(\d+)/g)].map(m=>+m[1]);assert.equal(v.length,p.frame)
report.maxSaturation=Math.max(...v);assert.equal(report.maxSaturation,0)
report.completeDecode=true
fs.writeFileSync('checks.json',JSON.stringify(report,null,2)+'\n')
console.log(report)
