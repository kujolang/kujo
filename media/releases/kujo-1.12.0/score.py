"""Original 96 BPM release score and foley. Run from the production folder."""
import numpy as np, json, subprocess as sp, wave, os
from scipy.signal import butter,sosfilt
os.makedirs('work',exist_ok=True)
plan=json.load(open('timeline.json'))
rate=48000
N=plan['frame']*2000
rng=np.random.default_rng(112)
def secs(s):return int(s*rate)
def hz(n):return 440*2**((n-69)/12)
def write(name,a):
 with wave.open(name,'w') as f:
  f.setnchannels(2);f.setsampwidth(2);f.setframerate(rate)
  for j in range(0,N,rate):
   z=a[j:j+rate]
   if z.ndim==1:z=np.column_stack([z,z])
   f.writeframes((np.clip(z,-.998,.998)*32767).astype('<i2').tobytes())
def lay(buf,signal,at,gain,pan=0):
 i=secs(at);signal=signal[:max(0,N-i)]
 for j in range(2):buf[i:i+len(signal),j]+=signal*gain*(1+(2*j-1)*pan)**.5
def tone(buf,at,n,dur,vol,pan,attack,dec,kind='pluck'):
 t=np.arange(secs(dur))/rate
 f=hz(n)
 phase=2*np.pi*f*t
 env=np.minimum(t/attack,1)*np.minimum((dur-t)/min(dur*.35,.5),1)*np.exp(-t*dec)
 x=np.sin(phase)+.16*np.sin(phase*2.001)
 if kind=='pad':x=.64*x+.36*np.sin(phase*.997)
 if kind=='pluck':x+=.19*np.sin(3.01*phase)*np.exp(-t*22)
 lay(buf,x*env,at,vol,pan)
def noise(buf,at,length,vol,lo,hi,pan,shape=0):
 t=np.arange(secs(length))/rate
 x=sosfilt(butter(2,[lo,hi],fs=rate,btype='bandpass',output='sos'),rng.standard_normal(len(t)))
 e=np.sin(np.pi*t/length)**2 if shape else np.exp(-t*120)
 lay(buf,x*e,at,vol,pan)
voice=np.zeros(N,np.float32)
duck=np.ones(N,np.float32)
fx=np.zeros((N,2),np.float32)
for k,item in enumerate(plan['timeline']):
 start=item['frame']/24
 samples=np.frombuffer(sp.check_output(['ffmpeg','-v','error','-i','takes/'+item['id']+'.mp3','-ar',str(rate),'-ac','1','-f','f32le','-']),dtype='<f4')
 samples=sosfilt(butter(2,66,fs=rate,btype='highpass',output='sos'),samples)
 a=secs(start+item['lead'])
 rms=np.mean(samples**2)**.5
 samples=np.tanh(samples*.153/rms)
 voice[a:a+len(samples)]=samples
 b=a+len(samples)
 duck[a:b]=.48
 for i,j,startgain,endgain in [(a-secs(.25),a,1,.48),(b,min(b+secs(.54),N),.48,1)]:
  duck[i:j]=np.minimum(duck[i:j],np.linspace(startgain,endgain,j-i))
 if k:noise(fx,start-.19,.44,.026,350,3800,(-1)**k*.25,1)
 noise(fx,start+.088,.11,.105,550,5600,.12)
 tone(fx,start+.09,[64,59,66,57][k%4],.48,.041,0,.003,10)
 marks={'filter':[2.75,4.15,6.32],'totals':[1.4,2.2,3.4,5.1],'tools':[1,3.45,6.8],'safe':[2.5],'speed':[3.2,5.5],'count':[2.5,4.6],'order':[1.5,3.1,5.4],'test':[3.4,7.4,9.7],'ship':[2.1,3.25,4.4,5.55,6.7],'end':[1.7,4.4,7.5]}
 for j,m in enumerate(marks.get(item['id'],[])):
  noise(fx,start+m,.07,.067,900,6400,.23)
  tone(fx,start+m,[71,74,76,78,83][j],.53,.023,.22,.002,8)
# Place the native Bloodshot sync marks on the cuts used for the four animations.
trace=np.frombuffer(sp.check_output(['ffmpeg','-v','error','-i','Trace.flac','-ar',str(rate),'-ac','2','-f','f32le','-']),dtype='<f4').reshape(-1,2)
for shot,cue,src,stretch in [('filter',2.45,0,6.85),('vm',6.4,6,7.1),('order',16.1,12,7.3),('ship',22.8,18,6.45)]:
 anchor=next(v for v in plan['timeline'] if v['id']==shot)['frame']/24
 a=secs(anchor+.28+(cue-src)*stretch/6)
 piece=trace[secs(cue):secs(cue+.7)]
 fx[a:a+len(piece)] += .055*piece
write('Narration.wav',voice)
write('Effects.wav',fx)
music=np.zeros_like(fx);beat=.625
chords=[[38,50,57,61,64,66],[35,47,54,57,62,66],[31,43,54,57,59,62],[33,45,52,59,62,64],[38,50,57,61,64,69],[30,42,52,54,57,61],[31,43,50,57,59,66],[33,45,52,57,59,64]]
for bar in range(int(N/rate/5)+1):
 at=bar*5
 chord=chords[bar%8] if at<180 else chords[0]
 for j,n in enumerate(chord):
  tone(music,at+.025*j,n,6.6,.043 if j else .068,[-.03,.35,-.43,.18,.52,-.3][j],.52,.18,'pad')
 if bar>=36:continue
 for j,m in enumerate([0,1.5,2.5,4,5.5,6.75]):
  u=at+m*beat
  n=chord[[2,4,3,5,4,2][(j+bar)%6]]+12
  if bar%4==3 and j in (1,3,5):continue
  tone(music,u,n,1.8,.032 if j%2 else .043,(-1)**j*.4,.012,3.85)
  tone(music,u+.469,n,1.4,.010,(-1)**(j+1)*.53,.018,4.1)
 if bar in [0,8,16,27,30,35]:continue
 for j in range(8):
  u=at+j*beat
  if j in [0,4] or (j==3 and bar%2):
   t=np.arange(secs(.38))/rate
   lay(music,np.sin(2*np.pi*(53*t+1.8*(1-np.exp(-42*t))))*np.exp(-t*14),u,.092)
  if j in [2,6]:noise(music,u,.16,.075,700,3900,-.2)
  noise(music,u+.315,.085,.03,5100,9300,.38)
for j,n in enumerate([62,69,76,78]):tone(music,183.1+.19*j,n,4,.045,.18*(-1)**j,.017,.92)
music[-secs(2):]*=np.linspace(1,0,secs(2))[:,None]
write('Score.wav',music)
music*=duck[:,None];music+=fx;music+=voice[:,None];write('work/mix.wav',music)
