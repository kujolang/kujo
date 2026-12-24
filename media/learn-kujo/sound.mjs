import {writeFileSync,readFileSync} from 'node:fs';
const hz=48000,story=JSON.parse(readFileSync('story.json')),fx=new Float32Array(hz*story.seconds);
let seed=733,random=()=>((seed=seed*16807%2147483647)/2147483647-.5);
function sound(at,dur,fn){let start=Math.round(at*hz);for(let i=0;i<hz*dur;i++)fx[start+i]+=fn(i/hz)}
const sine=t=>Math.sin(2*Math.PI*t);
for(let at of [0,.24,.7,4,8.5,15,16.65,21,23.1,26,31.5,37,40.1,44]){
 sound(at,.55,t=>Math.min(1,t*250)*Math.exp(-11*t)*(.21*sine(62*t+2*(1-Math.exp(-36*t)))+.08*sine(117*t)+.08*random()*Math.exp(-70*t)))
}
for(let at of [4,8.5,15,21,26,31.5,37,44]){
 let low=0; sound(at-.22,.43,t=>{low=.85*low+.15*random();return .23*low*Math.exp(-((t-.21)**2)/.006)})
}
for(let at of [8.8,9.34,16.65,17.05,21.08,21.85,22.45,38,39,40.1]){
 for(let j=0;j<6;j++){let pitch=680+random()*310;sound(at+j*.073+.024*random(),.072,t=>.048*(random()+.15*sine(t*pitch)+.08*sine(t*pitch*2.23))*Math.exp(-102*t))}
}
for(let at of [18.05,19.13,26.65,27.23,27.81,31.85,33.45,41.1])sound(at,.3,t=>.046*(sine(330*t)+sine(495*t)*.55)*Math.exp(-25*t))
writeFileSync('effects.f32',Buffer.from(fx.buffer))
