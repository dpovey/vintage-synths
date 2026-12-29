# /// script
# dependencies = ["numpy", "scipy", "soundfile"]
# ///
"""Drum-K79's drums against the KR-55's circuits, calculated by themselves with the plug-in's values, by the measures of notes/drumk79.md.
What this calls drawn has the values that are set to the recording; PRINTED=1 for PLUGIN=1 leaves all as printed.

  PLUGIN=1 STROKES=16 uv run scripts/drumk79_circuits.py target/drumk79/drawn     (minutes)
  cargo run -p drumk79 --example strokes -- target/drumk79/ours
  uv run scripts/drumk79_compare.py target/drumk79/drawn target/drumk79/ours [drum ...]

Every file has sixteen strokes, 0.7 s apart, or one. Prints each figure and ends with what misses its mark.
"""
import os, sys
import numpy as np, soundfile as sf
from scipy.signal import butter, sosfiltfilt, hilbert, resample_poly

SR=48000; EACH=int(.7*SR); BEFORE=SR//50; START=BEFORE//2
def db(x): return 10*np.log10(np.maximum(x,1e-20))
def strokes(path):
    x,r=sf.read(path)
    if r!=SR: x=resample_poly(x,SR//1200,r//1200)
    # silence before each, as there was
    return [np.r_[np.zeros(BEFORE),x[i:i+EACH-BEFORE]] for i in range(0,len(x)-EACH+1,EACH)]
def onset(rows):
    top=np.mean([np.abs(x).max() for x in rows]); return int(np.median([np.argmax(np.abs(x)>.03*top) for x in rows]))
def band(x,a,b): return sosfiltfilt(butter(3,[a,min(b,.49*SR)],'band',fs=SR,output='sos'),x)
def high(x): return sosfiltfilt(butter(4,90,'high',fs=SR,output='sos'),x)
def power(rows,at,n):
    """Mean power of `n` samples from every one in `at`, over the strokes."""
    c=np.mean([np.r_[0,np.cumsum(x**2)] for x in rows],0); return (c[at+n]-c[at])/n
def falls(rows):
    n=SR//200; at=np.arange(0,EACH-n-2000,n//10); e=db(power(rows,at,n)); t=(at+n/2-START)/SR*1e3
    return [t[np.nonzero(e>e.max()-d)[0][-1]] for d in (10,20,30,40)]
def pitch(rows,a,b,times):
    w=int(.006*SR); out=[]
    z=[hilbert(band(x,a,b)) for x in rows]; f=[np.diff(np.unwrap(np.angle(a)))*SR/2/np.pi for a in z]
    for t in times:
        s=slice(START+int(t*SR)-w,START+int(t*SR)+w); out.append(np.average(np.concatenate([q[s] for q in f]),weights=np.concatenate([abs(a[s])**2 for a in z])))
    return out
def lines(x,n=8):
    y=x[:int(.12*SR)]; s=np.abs(np.fft.rfft(y*np.hanning(len(y)),1<<18)); f=np.fft.rfftfreq(1<<18,1/SR); out=[]
    for _ in range(n): i=s.argmax(); out.append((f[i],20*np.log10(s[i]))); s[abs(f-f[i])<60]=0
    return out
PITCH={'bass':(30,110,(.01,.05,.1)),'snare':(150,350,(.01,.05,.1)),'tom_low':(90,220,(.01,.05,.1,.2)),'tom_high':(120,300,(.01,.05,.1,.2)),
    'conga_low':(90,220,(.01,.05)),'conga_high':(150,350,(.01,.05)),'rim':(300,700,(.005,)),'claves':(1500,3200,(.004,.008))}
OCTAVES=[(90*2**i,90*2**(i+1)) for i in range(8)]
FIRST=np.array([START-10]); bad=[]
def check(name,what,got,want,limit,text):
    miss=not abs(got-want)<=limit
    if miss: bad.append(f'{name}: {what} {text(got)}, drawn {text(want)}')
    return text(got)+('*' if miss else '')
def compare(name,drawn,ours):
    a,b=strokes(f'{drawn}/{name}.wav'),strokes(f'{ours}/{name}.wav')
    oa,ob=onset(a),onset(b); a=[np.r_[x[oa-BEFORE//2:],np.zeros(oa-BEFORE//2)] for x in a]; b=[np.r_[x[ob-BEFORE//2:],np.zeros(ob-BEFORE//2)] for x in b]
    pa,pb=[np.mean([np.abs(x).max() for x in r]) for r in (a,b)]
    print(f'{name}: peak {pb:.2f} V, drawn {pa:.2f},',check(name,'peak',20*np.log10(pb/pa),0,2,lambda v:f'{v:+.1f} dB'))
    if name!='bass': a,b=[high(x) for x in a],[high(x) for x in b]
    fa,fb=falls(a),falls(b)
    print('   falls, ms:',' '.join(check(name,f'fall to -{d} dB at',g,w,max(.1*w,1 if w<30 else 5),lambda v:f'{v:.0f}') for d,g,w in zip((10,20,30,40),fb,fa)),'  drawn',' '.join(f'{w:.0f}' for w in fa))
    if name in PITCH:
        lo,hi,times=PITCH[name]; qa,qb=pitch(a,lo,hi,times),pitch(b,lo,hi,times)
        print('   pitch, Hz:',' '.join(check(name,f'pitch at {t*1e3:.0f} ms',g,w,.01*w,lambda v:f'{v:.1f}') for t,g,w in zip(times,qb,qa)),'  drawn',' '.join(f'{w:.1f}' for w in qa))
    la,lb=[power([band(x,*o) for x in r],FIRST,SR//100)[0] for r in (a,) for o in OCTAVES],[power([band(x,*o) for x in b],FIRST,SR//100)[0] for o in OCTAVES]
    row=[]
    for o,w,g in zip(OCTAVES,la,lb):
        rel=db(w)-db(max(la)); row.append('  .  ' if rel<-30 else check(name,f'first 10 ms from {o[0]} Hz, {rel:.0f} dB,',db(g)-db(w),0,3,lambda v:f'{v:+.1f}'))
    print('   octaves from 90 Hz, first 10 ms:',' '.join(row))
    at=np.arange(480,EACH-3000,960); ea=np.array([power([band(x,*o) for x in a],at+START,960) for o in OCTAVES]); eb=np.array([power([band(x,*o) for x in b],at+START,960) for o in OCTAVES])
    top=max(ea.max(),max(la))
    for i,t in enumerate(at):
        if db(ea[:,i].max())-db(top)<-30: break
        print(f'   {t/48:5.0f} ms',' '.join('  .  ' if db(w)-db(top)<-30 else check(name,f'{t/48:.0f} ms from {o[0]} Hz, {db(w)-db(top):.0f} dB,',db(g)-db(w),0,3,lambda v:f'{v:+.1f}') for o,w,g in zip(OCTAVES,ea[:,i],eb[:,i])))
if __name__=='__main__':
    if len(sys.argv)<3: sys.exit(__doc__)
    names=sys.argv[3:] or ['bass','snare','tom_low','tom_high','conga_low','conga_high','rim','claves','bell','hat','hat_open','cymbal']
    for n in names:
        if os.path.exists(f'{sys.argv[1]}/{n}.wav'): compare(n,*sys.argv[1:3])
    print('misses:' if bad else 'every drum is within its marks')
    for m in bad: print('  ',m)
