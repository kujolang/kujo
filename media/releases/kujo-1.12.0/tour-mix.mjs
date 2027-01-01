import {readFileSync,writeFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
const read=p=>JSON.parse(readFileSync(p)),cuts=Array.from({length:26},(_,j)=>3.2*j),lines=read('tour-voice.json')
const stamp=t=>new Date(Math.round(t*1000)).toISOString().slice(11,23)
let filters=[],inputs=[],vtt='WEBVTT\n\n'
for(let [i,[name,line]] of lines.entries()){
 const start=cuts[i],end=cuts[i+1],duration=read('tour-takes/'+name+'.json').alignment.character_end_times_seconds.at(-1)
 const speed=Math.max(1,duration/(end-start-.07))
 inputs.push('-i','tour-takes/'+name+'.mp3')
 filters.push('['+i+':a]atempo='+speed+',highpass=f=75,loudnorm=I=-16:TP=-2:LRA=7,aresample=48000,adelay='+Math.round(start*1000+25)+':all=1[v'+i+']')
 vtt+=stamp(start)+' --> '+stamp(end-.03)+'\n'+line+'\n\n'
}
writeFileSync('tour.vtt',vtt)
filters.push(lines.map((_,i)=>'[v'+i+']').join('')+'amix=inputs='+lines.length+':normalize=0,apad=whole_len=3840000,atrim=end_sample=3840000,asetpts=N/SR/TB[vo]')
function run(args){execFileSync('ffmpeg',['-y','-v','error',...args])}
run([...inputs,'-filter_complex',filters.join(';'),'-map','[vo]','Voice.wav'])
run(['-i','Voice.wav','-i','Tour-bed.flac','-filter_complex','[1:a]volume=-11dB[bed];[0:a]pan=stereo|c0=c0|c1=c0[s];[s][bed]amix=inputs=2:normalize=0,alimiter=limit=0.73:level=false:latency=true','Mix.wav'])
