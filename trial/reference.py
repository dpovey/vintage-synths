"""The reference of F-2065: another program's way through the same cable, PortAudio in blocks of 480, judged as cable.rs does."""
import sys, time, numpy as np, sounddevice as sd
R=48000; S=20; alone=sys.argv[1]=='alone'
api=[i for i,a in enumerate(sd.query_hostapis()) if 'WASAPI' in a['name']][0]
find=lambda n,k:[i for i,d in enumerate(sd.query_devices()) if d['hostapi']==api and n in d['name'] and d[k]>0][0]
I,O=find('CABLE Output','max_input_channels'),find('CABLE Input','max_output_channels')
t=np.arange(S*R); x=np.where(t<4.5*R,0,0.25*np.sin(2*np.pi*((t*997/R)%1))); x[int(1.5*R):int(4.5*R):R//4]=0.5
x=np.repeat(x[:,None],2,1).astype('float32'); y=np.zeros_like(x); at=[0]; flags=[0]
def cb(i,o,n,tm,st):
    k=at[0]; m=max(0,min(n,len(x)-k)); o.fill(0); o[:m]=x[k:k+m]; y[k:k+m]=i[:m]; at[0]+=n; flags[0]+=bool(st)
with sd.Stream(samplerate=R,blocksize=480,device=(I,O),channels=2,dtype='float32',latency=0.02,callback=cb,extra_settings=sd.WasapiSettings(exclusive=alone)) as s:
    time.sleep(S+.2); L=s.latency
h=y[:min(at[0],len(x)),0]; c=[int(np.argmax(abs(h[k:k+R//4]))) for k in range(int(1.5*R),int(4.25*R),R//4)]
z=h[int(5.5*R):]; e=abs(z[2:]-2*np.cos(2*np.pi*997/R)*z[1:-1]+z[:-2])>0.02*abs(z).max()
w=np.flatnonzero(e); b=w[np.r_[True,np.diff(w)>R//100]] if len(w) else w
print(f"says {1000*sum(L):.1f} ms; {len(c)} clicks took {min(c)*1000/R:.1f} to {max(c)*1000/R:.1f} ms; the tone came back at {400*abs(z).max():.0f} % with {len(b)} breaks; {flags[0]} blocks late"+("; breaks at "+' '.join(f'{5.5+k/R:.2f}' for k in b) if len(b) else ''),flush=True)
