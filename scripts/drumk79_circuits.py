# /// script
# dependencies = ["numpy", "scipy", "numba", "soundfile"]
# ///
"""What the Korg KR-55's drawn circuits do, to measure Drum-K79 against (notes/drumk79.md).

A small transient solver: resistors, capacitors, voltage sources, diodes, bipolar transistors (Ebers-Moll) and op-amps with one pole that stop at
their supplies. Second-order backward differences at 1 us, Newton at every step. It shares no code with the plug-in.

  uv run scripts/drumk79_circuits.py target/drumk79 [drum ...]    writes each drum's stroke as a wav in volts at the mixer, and prints its figures

PRINTED=1 takes the oscillators' pitches from the drawing instead of from the recorded unit; PLUGIN=1 takes those of the plug-in, and with them the
values it doesn't have from the drawing, as they are set to the recording (notes/drumk79.md). STROKES=16 writes that many strokes one after the other,
0.7 s apart, as scripts/drumk79_compare.py reads them. STEP=0.25 solves in steps of 0.25 us, or of another whole part of 1.

SPICE=1 has ngspice solve the hi-hats and the cymbal, whose transistors switch too fast for 1 us: there the hi-hats are 3 dB too quiet above 6 kHz in
their first 10 ms, at 1/16 us within 0.3 dB of ngspice. About a minute for each 0.15 s of a stroke; AT=5 with STROKES=16 calculates the sixth stroke
only and keeps it beside the wav, so that several can run at once, and once all are there the same without AT puts them together.
"""
import os, sys
import numpy as np, numba as nb, soundfile as sf
from scipy.signal import decimate, resample_poly, find_peaks, lfilter

import numpy as np, numba as nb
VT = 0.02585
class Net:
    def __init__(s): s.names={'0':-1}; s.R=[]; s.C=[]; s.V=[]; s.D=[]; s.Q=[]; s.A=[]
    def n(s,a):
        a=str(a)
        if a not in s.names: s.names[a]=len(s.names)-1
        return s.names[a]
    def r(s,a,b,x): s.R.append((s.n(a),s.n(b),1.0/x))
    def c(s,a,b,x,v0=0.0): s.C.append((s.n(a),s.n(b),x))
    def v(s,a,w): s.V.append((s.n(a),w))
    def d(s,a,k,i=2.5e-9,n=1.75): s.D.append((s.n(a),s.n(k),i,n))
    def q(s,c,b,e,pnp=True,beta=400.0,br=4.0,i=1e-14,early=np.inf): s.Q.append((s.n(c),s.n(b),s.n(e),-1.0 if pnp else 1.0,beta,br,i,1/early))
    GBW=1e6
    def amp(s,p,m,o,lo=1.3,hi=13.7): s.A.append((s.n(p),s.n(m),s.n(o),lo,hi,2*np.pi*s.GBW))
    def pot(s,top,wiper,bottom,ohms,at): s.r(top,wiper,ohms*(1-at)+1); s.r(wiper,bottom,ohms*at+1)
    def spice(s, seconds, probes, h):
        """The same by ngspice. A source is a line from each of its steps of `h` to the next, where it changes."""
        import spice
        node=lambda i: '0' if i<0 else f'n{int(i)}'; t=np.arange(int(seconds/h))*h; L=['drum','.options temp=26.85 tnom=26.85 reltol=1e-5 abstol=1e-14 vntol=1e-8 method=gear']
        for i,(a,b,g) in enumerate(s.R): L.append(f'R{i} {node(a)} {node(b)} {1/g:.9g}')
        for i,(a,b,c) in enumerate(s.C): L.append(f'C{i} {node(a)} {node(b)} {c:.9g}')
        for i,(a,k,sat,n) in enumerate(s.D): L+=[f'D{i} {node(a)} {node(k)} D{i}M',f'.model D{i}M D(IS={sat} N={n})']
        for i,(c,b,e,sign,bf,br,sat,_) in enumerate(s.Q): L+=[f'Q{i} {node(c)} {node(b)} {node(e)} Q{i}M',f".model Q{i}M {'NPN' if sign>0 else 'PNP'}(IS={sat} BF={bf} BR={br})"]
        # one pole and no supply to stop at, which no metal drum gets near
        for i,(p,m,o,_,_,w) in enumerate(s.A): L+=[f'B{i} 0 x{i} I={w*1e-9:.9g}*(V({node(p)})-V({node(m)}))',f'CX{i} x{i} 0 1e-9',f'RX{i} x{i} 0 {1e14/w:.9g}',f'E{i} {node(o)} 0 x{i} 0 1']
        for i,(a,w) in enumerate(s.V):
            y=w(t) if callable(w) else np.array(w[:len(t)]) if hasattr(w,'__len__') else np.full(len(t),w)
            if hasattr(w,'__len__'): y[0]=y.mean()
            k=np.nonzero(np.diff(y))[0]; k=np.unique(np.r_[0,k,k+1])
            L.append(f'V{i} {node(a)} 0 PWL('+'\n+ '.join(f'{t[j]:.10g} {y[j]:.8g}' for j in k)+')')
        z=spice.run('\n'.join(L),f'tran 2.5e-7 {seconds} 0 1e-7\nlinearize '+(v:=' '.join(f'v({node(s.n(p))})' for p in probes)),v)
        if z[-1,0]<.999*seconds: sys.exit(f'ngspice stopped at {z[-1,0]} s')
        return resample_poly(z[:,1:].T-(rest:=z[:1,1:].T),1,4,axis=1)+rest
    def run(s, seconds, probes, h=1e-6, settle=5.0):
        if SPICE: return s.spice(seconds,probes,h)
        N=len(s.names)-1; steps=int(seconds/h); f=lambda x,w: np.array(x,dtype=np.float64).reshape(-1,w)
        W=np.zeros((len(s.V),steps)); W0=np.zeros(len(s.V))
        for i,(a,w) in enumerate(s.V): W[i]=w(np.arange(steps)*h) if callable(w) else (w[:steps] if hasattr(w,'__len__') else w); W0[i]=W[i].mean() if hasattr(w,'__len__') else W[i,0]
        va=np.array([a for a,_ in s.V],dtype=np.int64)
        pr=np.array([s.n(p) for p in probes])
        y,bad=solve(N,f(s.R,3),f(s.C,3),va,W,W0,f(s.D,4),f(s.Q,8),f(s.A,6),pr,h,int(settle/400e-6))
        if bad[0]: print('   newton failed at',int(bad[0]),'steps; first t=%d worst node %s by %.2g'%(bad[1],[k for k,v in s.names.items() if v==int(bad[2])],bad[3]))
        return y
@nb.njit(cache=True,fastmath=False)
def lu(A,b):
    n=len(b)
    for i in range(n):
        p=i; m=abs(A[i,i])
        for k in range(i+1,n):
            if abs(A[k,i])>m: m=abs(A[k,i]); p=k
        if p!=i:
            for j in range(i,n): t=A[i,j]; A[i,j]=A[p,j]; A[p,j]=t
            t=b[i]; b[i]=b[p]; b[p]=t
        d=1.0/A[i,i]
        for k in range(i+1,n):
            f=A[k,i]*d
            if f!=0.0:
                for j in range(i+1,n): A[k,j]-=f*A[i,j]
                b[k]-=f*b[i]
    for i in range(n-1,-1,-1):
        t=b[i]
        for j in range(i+1,n): t-=A[i,j]*b[j]
        b[i]=t/A[i,i]
@nb.njit(cache=True)
def ex(x):
    return np.exp(x) if x<40 else np.exp(40.0)*(1+x-40)
@nb.njit(cache=True)
def dex(x):
    return np.exp(x) if x<40 else np.exp(40.0)
@nb.njit(cache=True)
def lim(new,old,vt,vc):
    if new>vc and abs(new-old)>2*vt:
        if old>0:
            a=1+(new-old)/vt
            return old+vt*np.log(a) if a>0 else vc
        return vt*np.log(new/vt)
    return new
@nb.njit(cache=True)
def solve(N,R,C,va,W,W0,D,Q,A,pr,h,settle):
    M=N+len(va)+len(A); x=np.zeros(M); steps=W.shape[1]; Y=np.zeros((len(pr),steps),dtype=np.float32)
    nc=len(C); q1=np.zeros(nc); q2=np.zeros(nc); bad=0
    def_v=np.zeros(len(D)); qv=np.zeros((len(Q),2)); au=np.zeros(len(A)); o1=np.zeros(len(A)); o2=np.zeros(len(A)); info=np.zeros(4)
    S0=np.zeros((M,M))
    for H_i in range(2):
        H=400e-6 if H_i==0 else h
        S0[:]=0
        for a,b,g in R:
            a=int(a);b=int(b)
            if a>=0: S0[a,a]+=g
            if b>=0: S0[b,b]+=g
            if a>=0 and b>=0: S0[a,b]-=g; S0[b,a]-=g
        for i in range(N): S0[i,i]+=1e-12
        k=1.5/H if H_i==1 else 1.0/H
        for a,b,c in C:
            a=int(a);b=int(b);g=c*k
            if a>=0: S0[a,a]+=g
            if b>=0: S0[b,b]+=g
            if a>=0 and b>=0: S0[a,b]-=g; S0[b,a]-=g
        for i in range(len(va)):
            S0[va[i],N+i]+=1; S0[N+i,va[i]]+=1
        for i in range(len(A)): S0[int(A[i,2]),N+len(va)+i]+=1
        n=settle if H_i==0 else steps
        for t in range(-1 if H_i==1 else 0,n):
            tt=0 if (H_i==0 or t<0) else t
            for it in range(80):
                J=S0.copy(); r=np.zeros(M)
                for i in range(len(va)): r[N+i]=W[i,tt] if (H_i==1 and t>=0) else W0[i]
                for i in range(nc):
                    a=int(C[i,0]);b=int(C[i,1])
                    if H_i==1: I=C[i,2]*(2*q1[i]-0.5*q2[i])/H
                    else: I=C[i,2]*q1[i]/H
                    if a>=0: r[a]+=I
                    if b>=0: r[b]-=I
                for i in range(len(D)):
                    a=int(D[i,0]);b=int(D[i,1]);vt=D[i,3]*VT; v=def_v[i]
                    g=D[i,2]*dex(v/vt)/vt+1e-12; I=D[i,2]*(ex(v/vt)-1)-g*v
                    if a>=0: J[a,a]+=g; r[a]-=I
                    if b>=0: J[b,b]+=g; r[b]+=I
                    if a>=0 and b>=0: J[a,b]-=g; J[b,a]-=g
                for i in range(len(Q)):
                    c=int(Q[i,0]);b=int(Q[i,1]);e=int(Q[i,2]);s=Q[i,3]; vbe=qv[i,0]; vbc=qv[i,1]
                    ief=Q[i,6]*(ex(vbe/VT)-1); gif=Q[i,6]*dex(vbe/VT)/VT+1e-12; icr=Q[i,6]*(ex(vbc/VT)-1); gir=Q[i,6]*dex(vbc/VT)/VT+1e-12
                    # transport model: ic = (if - ir) (1 + vcb / early) - ir/br, ib = if/bf + ir/br
                    ea=1-vbc*Q[i,7]; ic=(ief-icr)*ea-icr/Q[i,5]; ib=ief/Q[i,4]+icr/Q[i,5]
                    a1=gif*ea; a2=-gir*(ea+1/Q[i,5])-(ief-icr)*Q[i,7]; b1=gif/Q[i,4]; b2=gir/Q[i,5]
                    Ic=s*(ic-a1*vbe-a2*vbc); Ib=s*(ib-b1*vbe-b2*vbc)
                    # d/dv: polarity squares away
                    for (row,g1,g2,I) in ((c,a1,a2,Ic),(b,b1,b2,Ib),(e,-a1-b1,-a2-b2,-Ic-Ib)):
                        if row<0: continue
                        if b>=0: J[row,b]+=g1+g2
                        if e>=0: J[row,e]-=g1
                        if c>=0: J[row,c]-=g2
                        r[row]-=I
                for i in range(len(A)):
                    p=int(A[i,0]);m=int(A[i,1]);o=int(A[i,2]);lo=A[i,3];hi=A[i,4]; mid=(lo+hi)/2; half=(hi-lo)/2
                    # the other way round: the difference at the inputs that this output needs, which grows without end at the rails
                    G=1e4; z=au[i]; row=N+len(va)+i; w=1-z**8
                    g=z/w**0.125; dg=1/w**1.125
                    J[row,p]+=G; J[row,m]-=G; J[row,o]-=dg; r[row]=half*(g-dg*z)-dg*mid; kk=G/A[i,5]/H
                    if H_i==1: J[row,o]-=1.5*kk; r[row]-=kk*(2*o1[i]-0.5*o2[i])
                    else: J[row,o]-=kk; r[row]-=kk*o1[i]
                new=r; lu(J,new)
                big=0.0; wn=0
                for i in range(N):
                    dlt=new[i]-x[i]
                    if abs(dlt)>big: big=abs(dlt); wn=i
                damp=1.0 if big<3 or it<3 else 3/big
                conv=big<1e-6
                for i in range(M): x[i]+=damp*(new[i]-x[i])
                for i in range(len(D)):
                    a=int(D[i,0]);b=int(D[i,1]); v=(x[a] if a>=0 else 0.0)-(x[b] if b>=0 else 0.0); vt=D[i,3]*VT
                    w=lim(v,def_v[i],vt,vt*np.log(vt/(D[i,2]*1.414)))
                    if abs(w-v)>1e-6: conv=False
                    def_v[i]=w
                for i in range(len(Q)):
                    c=int(Q[i,0]);b=int(Q[i,1]);e=int(Q[i,2]);s=Q[i,3]
                    B=x[b] if b>=0 else 0.0; E_=x[e] if e>=0 else 0.0; C_=x[c] if c>=0 else 0.0; vc=VT*np.log(VT/(Q[i,6]*1.414))
                    v=s*(B-E_); w=lim(v,qv[i,0],VT,vc)
                    if abs(w-v)>1e-6: conv=False
                    qv[i,0]=w
                    v=s*(B-C_); w=lim(v,qv[i,1],VT,vc)
                    if abs(w-v)>1e-6: conv=False
                    qv[i,1]=w
                for i in range(len(A)):
                    mid=(A[i,3]+A[i,4])/2; half=(A[i,4]-A[i,3])/2; v=(x[int(A[i,2])]-mid)/half; o=au[i]; w=v
                    hi=1-(1-o)*0.15; lo=-1+(1+o)*0.15
                    if w>hi: w=hi
                    if w<lo: w=lo
                    if (abs(w-v)>1e-6 or abs(w-o)>1e-6) and not (abs(o)>0.999999 and v*np.sign(o)>=abs(o)-1e-9): conv=False
                    au[i]=max(-0.9999999,min(0.9999999,w))
                if conv: break
            else:
                bad+=1
                if bad==1: info[1]=t+1e7*(1-H_i); info[2]=wn; info[3]=big
            for i in range(nc):
                a=int(C[i,0]);b=int(C[i,1]); v=(x[a] if a>=0 else 0.0)-(x[b] if b>=0 else 0.0)
                q2[i]=q1[i] if (H_i==1 and t>=0) else v
                q1[i]=v
            for i in range(len(A)):
                v=x[int(A[i,2])]; o2[i]=o1[i] if (H_i==1 and t>=0) else v; o1[i]=v
            if H_i==1 and t>=0:
                for i in range(len(pr)): Y[i,t]=x[pr[i]]
    info[0]=bad
    return Y,info

SPICE=bool(os.environ.get('SPICE')); PARTS=16 if SPICE else round(1/float(os.environ.get('STEP',1))); H=1e-6/PARTS
AGAIN,BACK=None,1.5e-3
def step(low=0.06,at=0.001):
    """A ROM output: 5 V, low for a while. With AGAIN it falls a second time that much later, and has risen until then in the time BACK."""
    if AGAIN is None: return lambda t: np.where((t>=at)&(t<at+low),0.15,5.0)
    def volts(t):
        u=np.where(t>=at+AGAIN,t-at-AGAIN,t-at); return np.where(u<0,5.0,np.where(u<low,0.15,5.0-4.85*np.exp(-np.maximum(u-low,0)/BACK)))
    return volts
def rom(n,node,low=0.06,at=0.001):
    # low through the output's transistor
    n.v('rom_'+node, step(low,at)); n.r('rom_'+node,node,300.0)
# What each channel's knob leads through to the mixer, and what is above the knob: an amplifier's 1k, or only small capacitors.
LEGS={'bass':(56e3,1e3),'snare':(33e3,1e3),'cymbal':(2.2e3,1e9),'hat':(22e3,1e9),'toms':(39e3,1e3),'rim':(22e3,1e3)}
def mixer(n,wiper,which,others=1.0):
    """All channels meet before the capacitor, so the others, with their knobs here, load this one."""
    for name,(leg,above) in LEGS.items():
        if name==which: n.r(wiper,'sum',leg)
        else: n.r('sum','0',leg+1/(1/(above+10e3*(1-others)+1)+1/(10e3*others+1)))
    n.c('sum','m-',1e-6); n.v('half',7.5); n.amp('half','m-','mix'); n.r('m-','mix',33e3)
def tee(n,p,out,r,c,leg,**k):
    m,mid=out+'-',out+'t'
    n.amp(p,m,out,**k); n.r(m,out,r); n.c(m,mid,c); n.c(mid,out,c); n.r(mid,'0',leg); return m
def bias(n): 
    n.v('v15',15.0); n.r('v15','v3',10e3); n.c('v3','0',47e-6)
    n.r('v3','b+',22e3); n.r('b+','0',47e3); n.r('v3','s+',22e3); n.r('s+','0',47e3)
def bass(secs=0.4,level=1.0,low=0.06,**k):
    n=Net(); bias(n); rom(n,'in',low)
    n.c('in','a',.068e-6); n.r('a','0',47e3); n.d('b','a'); n.r('b','0',47e3); n.c('b','c',1e-6); n.r('c','b+',10e3)
    tee(n,'b+','o',470e3,.1e-6,1.6e3,**k); n.c('o','d',1e-6); n.r('d','e',1e3); n.pot('e','w','0',10e3,level); mixer(n,'w','bass')
    return n.run(secs,['o','mix'],H)
def noise(secs,volts,seed=1,hz=48000*2):
    r=np.random.default_rng(seed); m=int(secs/H)+2; k=int(1/(H*hz)); x=np.repeat(r.normal(0,1,m//k+2),k)[:m]
    return 7.5+volts*x
def pink(secs,volts,seed=1):
    """IC-2's second half: two 100k, .0047 to ground and .0068 back from the output, gain 1.4545."""
    x=noise(secs,volts,seed)-7.5; R=100e3; c1,c2,g=.0047e-6,.0068e-6,1+15/33.; k=2/H
    a=np.array([R*R*c1*c2, R*(2*c1+(1-g)*c2), 1.0]); p=np.array([1,-1.]); m=np.array([1,1.])
    A=a[0]*k*k*np.convolve(p,p)+a[1]*k*np.convolve(p,m)+a[2]*np.convolve(m,m); return lfilter(g*np.convolve(m,m)/A[0],A/A[0],x)
def snare(secs=0.3,level=1.0,low=0.06,hiss=1.0,body=True,seed=1,**k):
    n=Net(); bias(n); rom(n,'in',low); n.v('w',noise(secs,hiss,seed))
    n.c('in','a',.068e-6); n.r('a','0',33e3); n.d('b','a'); n.r('b','e',100.0); n.c('e','0',.047e-6); n.r('e','q',1e6)
    n.c('in','f',.068e-6); n.r('f','0',47e3); n.d('g','f'); n.r('g','0',47e3); n.c('g','h',.033e-6); n.r('h','s+',47e3)
    m=tee(n,'s+','o',1e6,.033e-6,470.0,**k)
    n.r(m,'u',2.2e6); n.c('u','v',1e-6); n.r('v','o',2.2e6); n.d('o','v'); n.d('v','o')
    n.c('o','y',1e-6); n.r('y','0',100e3); n.r('y','q',2.2e6)
    n.c('w','n1',.01e-6); n.r('n1','n2',15e3); n.r('n2','0',1e3); n.q('n2','q','em'); n.r('em','0',100e3); n.c('em','j',.022e-6)
    n.r('y','z',1.5e6 if body else 1e12); n.c('z','j',1e-6)
    n.v('v5',15.0); n.r('v5','p',10e3); n.r('p','0',10e3); n.amp('p','j','s',**k); n.r('j','s',470e3); n.c('j','s',68e-12)
    n.c('s','k',1e-6); n.r('k','l',1e3); n.pot('l','wi','0',10e3,level); mixer(n,'wi','snare')
    return n.run(secs,['q','o','s','mix'],H)
def clicks(n,level,k):
    """The mixer of rim shot, claves and cowbell."""
    n.v('v2',15.0); n.r('v2','hf',10e3); n.r('hf','0',10e3); n.c('sub','j',1e-6); n.amp('hf','j','s',**k); n.r('j','s',470e3)
    n.c('s','k',10e-6); n.r('k','l',1e3); n.pot('l','wi','0',10e3,level); mixer(n,'wi','rim')
def rim(secs=0.08,level=1.0,low=0.06,**k):
    n=Net(); n.v('v1',15.0); n.r('v1','v12',4.7e3); n.c('v12','0',10e-6); rom(n,'in',low)
    n.c('in','0',.01e-6); n.c('in','a',.022e-6); n.r('a','0',47e3); n.d('b','a'); n.r('b','0',47e3); n.c('b','c',.022e-6); n.r('c','+',1e3)
    n.r('v12','+',4.7e3); n.r('+','0',10e3); tee(n,'+','o',470e3,.0068e-6,4.7e3,**k)
    n.c('o','d',.0068e-6); n.r('d','e',100e3); n.d('e','0'); n.d('0','e'); n.c('e','f',.001e-6); n.r('f','0',100e3); n.r('f','sub',10e3); clicks(n,level,k)
    return n.run(secs,['o','s','mix'],H)
def claves(secs=0.08,level=1.0,low=0.06,r83=68e3,dio=(2.5e-9,1.75),off=1.0,**k):
    n=Net(); n.v('v1',15.0); n.r('v1','v13',2.2e3); n.c('v13','0',10e-6); rom(n,'in',low)
    n.c('in','0',.01e-6); n.c('in','a',.022e-6); n.r('a','0',47e3); n.d('b','a'); n.r('b','0',47e3); n.c('b','c',.022e-6); n.r('c','+',r83)
    n.r('v13','+',4.7e3); n.r('+','0',10e3); tee(n,'+','o',1e6,.0033e-6,390.0,**k)
    n.c('o','d',.01e-6); n.r('d','g',390e3); n.r('v13','g',4.7e3); n.r('g','0',10e3); n.c('g','0',.01e-6); tee(n,'g','o2',1e6,.0033e-6*off,390.0,**k)
    n.c('o2','e',1e-6); n.r('e','0',100e3); n.d('e','f',*dio); n.d('f','e',*dio); n.r('f','sub',1e6); clicks(n,level,k)
    return n.run(secs,['o','o2','s','mix'],H)
# legs of 240 and 196 ohms
TRIMS=(.70,.48)
def drum(secs=0.7,level=1.0,low=0.06,high=False,conga=False,trim=0.5,hiss=1.0,seed=1,slap=.22e-6,br=4.0,vr10=3.7e3,**k):
    n=Net(); n.v('v1',15.0); n.r('v1','v10',2.2e3); n.c('v10','0',10e-6); n.r('v10','x',4.7e3); n.r('x','0',10e3); rom(n,'in',low)
    n.c('in','a',.01e-6); n.r('a','0',1e6); n.d('l','a'); n.r('l','0',100e3); n.c('l','c',1e-6); n.r('c','+',47e3)
    n.r('v10','+',4.7e3); n.r('+','0',10e3); c=(.056 if high else .068)*1e-6
    m=tee(n,'+','o',1.5e6,c,100+200*trim,**k)
    n.r(m,'u',(1e6 if high else 2.2e6)+(300.0 if conga else (2.2e6 if high else 1e6))); n.c('u','v',1e-6); n.d('v','o'); n.d('o','v')
    if high: n.r('v','o',2.2e6)
    # The switches are labelled the other way round, closed for toms. All four recorded drums fit only as it is here (notes/drumk79.md)
    n.r('l','l2',680e3 if high else 330e3); n.c('l2','j',.01e-6); n.r('o','o3',1e6 if high else 430e3); n.c('o3','j',.01e-6)
    if conga:
        n.v('p',pink(secs,hiss,seed)); n.r('p','pk',2.2e3+vr10); n.r('pk','0',1.5e3)
        n.r('in','sw',300.0); n.c('sw','t',.15e-6); n.r('t','0',470e3); n.d('N','t'); n.c('N','0',slap); n.r('N','0',2.2e6); n.r('N','q',1e6)
        n.q('pk','q','em',br=br); n.r('em','0',100e3); n.c('em','j',1e-6)
    n.v('v5',15.0); n.r('v5','p5',10e3); n.r('p5','0',10e3); n.amp('p5','j','s',**k); n.r('j','s',330e3)
    n.c('s','k',10e-6); n.r('k','l9',1e3); n.pot('l9','wi','0',10e3,level); mixer(n,'wi','toms')
    return n.run(secs,['o','s','mix'],H)
# --- metal
# the oscillators' pitches as the drawing has them, and as one recorded unit has them
PRINTED=[272.,8529.,633.,9073.,1458.,13500.,731.,3946.]
UNIT=[281.5,8998.,661.,9610.,1439.,14398.,769.5,4105.5]
SLOW=[.0047e-6,0,.0047e-6,0,.0022e-6,0,.0047e-6,0]
def squares(secs,hz,delay=True,seed=3):
    """The comparators' outputs as the gates read them: a pull-up of 10k into a capacitor delays each rise."""
    t=np.arange(int(secs/H)+2)*H; ph=np.random.default_rng(seed).random(8); out=[]
    for f,c,p in zip(hz,SLOW,ph):
        d=(10e3*c*np.log(2) if delay else 0)*f; q=(t*f+p)%1; out.append((q>=d)&(q<0.5))
    return out
def ring1(secs,hz=PRINTED,**k):
    s=squares(secs,hz,**k); x=(s[0]^s[1]).astype(float)+(s[2]^s[3])+(s[4]^s[5]); return np.maximum(5*x/3-0.6,0)
def stack(n,mid,rb,b,col,beta):
    """The ring's transistor over the envelope's, with their junctions' capacitance."""
    n.q(mid,rb,'p',beta=beta); n.q(col,b,mid,beta=beta); n.c(rb,'p',8e-12); n.c(rb,mid,4.5e-12); n.c(b,mid,8e-12); n.c(b,col,4.5e-12)
def comparator(n,node,low=0.0039,at=0.001):
    """Pulls down through its output transistor. Without that resistance the integration would shoot past the end of so sudden a fall."""
    n.v('low_'+node,lambda t: np.where((t>=at)&(t<at+low),0.2,15.0)); n.r('low_'+node,node,300.0)
def hat(secs=0.4,level=1.0,shut=True,open_=False,hz=PRINTED,width=0.0039,beta=400.,seed=3,**k):
    n=Net(); n.v('p',15.0); n.v('r1',ring1(secs,hz,seed=seed))
    comparator(n,'cmp',width,at=0.001 if shut else 9.); n.c('p','e',.015e-6); n.d('e','cmp'); n.r('p','dv',220e3); n.r('dv','0',1e6); n.d('dv','e')
    n.r('e','b',3.3e6); n.c('e','b',100e-12); n.r('b','p',3.3e6)
    comparator(n,'lt',1.0,at=0.001 if open_ else 9.); n.c('lt','g',.22e-6); n.r('g','p',560e3); n.d('g2','g'); n.r('g2','b',4.7e6)
    n.r('rb','p',47e3); n.c('rb','rc',.001e-6); n.r('rc','r1',33e3); stack(n,'mid','rb','b','col',beta); n.r('col','0',10e3)
    n.c('col','x1',.001e-6); n.r('x1','t',220e3); n.r('t','0',1e3); n.c('t','c8',470e-12); n.c('t','b8',470e-12); n.r('b8','c8',2.2e6); n.r('c8','p',4.7e3); n.q('c8','b8','0',pnp=False,beta=400.)
    n.c('c8','y',.015e-6); n.pot('y','wi','0',10e3,level); mixer(n,'wi','hat')
    return n.run(secs,['e','col','c8','mix'],H)
def cymbal(secs=0.8,level=1.0,hz=PRINTED,width=0.0039,beta=400.,seed=3,high=True,body=True,cs=(.015e-6,.039e-6),low=15e3,**k):
    n=Net(); n.v('p',15.0); n.v('r1',ring1(secs,hz,seed=seed)); comparator(n,'cmp',width)
    n.c('p','e',cs[0]); n.d('e','cmp'); n.r('p','dv',470e3); n.r('dv','0',1e6); n.d('dv','e'); n.r('e','f',1e6); n.r('f','b',2.2e6); n.c('f','b',.0039e-6); n.r('b','p',10e6)
    n.r('rb','p',47e3); n.c('rb','rc',.001e-6); n.r('rc','r1',33e3); stack(n,'m1','rb','b','c1',beta); n.r('c1','0',10e3)
    n.c('c1','h1',.001e-6); n.r('h1','0',10e3); n.c('h1','h2',470e-12); n.c('h2','0',.0022e-6); n.r('h2','out',1e3 if high else 1e9)
    n.c('p','E',cs[1]); n.d('E','cmp'); n.r('E','F',1e6); n.r('F','B',2.2e6); n.c('F','B',.0039e-6); n.r('B','p',10e6)
    n.r('Rb','p',47e3); n.c('Rb','Rc',.01e-6); n.r('Rc','r1',33e3); stack(n,'m2','Rb','B','c2',beta); n.r('c2','0',10e3)
    n.r('c2','+',470e3); n.r('+','p',10e3); n.r('+','0',10e3); tee(n,'+','o',100e3,.047e-6,4.7e3); n.c('o','g1',.018e-6); n.r('g1','0',4.7e3); n.r('g1','out',low if body else 1e9)
    n.pot('out','wi','0',10e3,level); mixer(n,'wi','cymbal')
    return n.run(secs,['c1','c2','out','mix'],H)
def bell(secs=0.4,level=1.0,hz=PRINTED,width=0.0039,beta=400.,seed=3,**k):
    s=squares(secs,hz,seed=seed); t=np.arange(len(s[6]))*H; f=hz[6]; per=1/f
    # the lower oscillator's rounded rise (C203) goes into the sum as it is
    n=Net(); n.v('p',15.0); n.v('five',5.0)
    ph=np.random.default_rng(seed).random(8); raw=((t*f+ph[6])%1)<0.5; tau=10e3*.0047e-6; y=np.zeros(len(t)); 
    q=(t*f+ph[6])%1; y=np.where(q<0.5,5*(1-np.exp(-q*per/tau)),0.0)
    n.v('a7',y); n.v('a8',5.0*s[7]); n.v('x',5.0*(s[6]^s[7])); n.r('x','r2',680e3); n.r('a7','r2',220e3); n.r('a8','r2',100e3)
    comparator(n,'cmp',width); n.d('e','cmp'); n.c('p','e',.01e-6); n.r('e','f',1e6); n.c('f','b',.01e-6); n.r('f','b',2.2e6); n.r('b','p',3.3e6)
    n.r('rb','p',47e3); n.c('rb','r2',1e-6); stack(n,'m1','rb','b','c1',beta); n.r('c1','0',10e3)
    n.c('c1','h',.01e-6); n.r('h','i',20e3); n.r('i','0',1e3); n.r('i','sub',470e3); clicks(n,level,k)
    return n.run(secs,['e','c1','s','mix'],H)

def db(x): return 20*np.log10(np.maximum(x,1e-9))
def start(x, sr):
    return max(0, int(np.argmax(np.abs(x) > 0.02*np.abs(x).max())) - 5)
def env(x, sr, w=0.005):
    n=int(w*sr); c=np.cumsum(np.r_[0,x**2]); i=np.arange(0,len(x)-n,n//5); return i/sr+w/2, np.sqrt((c[i+n]-c[i])/n)
def falls(x, sr, w=0.005):
    t,e=env(x,sr,w); k=e.argmax(); out=[]
    for d in (10,20,30,40):
        above=np.nonzero(db(e)>db(e[k])-d)[0]; last=above[-1]
        out.append(t[last]*1e3 if last<len(e)-3 else float('nan'))
    return out
def lines(x, sr, a, b, n=6):
    y=x[int(a*sr):int(b*sr)]; 
    if len(y)<64: return []
    w=np.hanning(len(y)); s=np.abs(np.fft.rfft(y*w, 1<<18)); f=np.fft.rfftfreq(1<<18,1/sr)
    p,_=find_peaks(s, distance=int(1.5/(b-a)/f[1])); p=p[np.argsort(-s[p])][:n]
    return [(round(float(f[i]),1), round(float(db(s[i]/s.max())),1)) for i in p]

def to48(x):
    k=1 if SPICE else PARTS; y=x[-1].astype(np.float64); y=y-y[:900*k].mean(); y=resample_poly(y,1,k) if k>1 else y; return resample_poly(decimate(y,5,ftype='fir'),6,25)
# Choices that the drawing leaves open; notes/drumk79.md says where they come from.
WHITE,CLAVES=.6,1.05
# What the plug-in has otherwise than drawn.
OURS=dict(hz=UNIT[:6]+PRINTED[6:],conga=dict(br=12.0,vr10=12e3),cymbal=dict(cs=(.0177e-6,.0585e-6),low=23e3))
def drums(hz,seed,ours=False):
    c=dict(hz=hz,seed=seed+2); g=dict(conga=True,hiss=WHITE,seed=seed,**(OURS['conga'] if ours else {})); y=OURS['cymbal'] if ours else {}
    return {'bass':bass,'snare':lambda:snare(hiss=WHITE,seed=seed),'snare_body':lambda:snare(hiss=0),'rim':rim,'claves':lambda:claves(off=CLAVES),
        'tom_low':lambda:drum(trim=TRIMS[0]),'tom_high':lambda:drum(high=True,trim=TRIMS[1]),
        'conga_low':lambda:drum(trim=TRIMS[0],**g),'conga_high':lambda:drum(high=True,trim=TRIMS[1],**g),
        'conga_dry':lambda:drum(trim=TRIMS[0],**{**g,'hiss':0}),
        'hat':lambda:hat(secs=.2 if SPICE else .4,**c),'hat_open':lambda:hat(shut=False,open_=True,secs=.35 if SPICE else .5,**c),'cymbal':lambda:cymbal(secs=.5,**c,**y),'bell':lambda:bell(**c)}
# Those that are different at every stroke.
DICE=('snare','conga_low','conga_high','hat','hat_open','cymbal','bell')
if __name__=='__main__':
    if len(sys.argv)<2: sys.exit(__doc__)
    to=sys.argv[1]; os.makedirs(to,exist_ok=True); ours=bool(os.environ.get('PLUGIN')); hz=OURS['hz'] if ours else PRINTED if os.environ.get('PRINTED') else UNIT; strokes=int(os.environ.get('STROKES',1))
    at=os.environ.get('AT')
    for name in sys.argv[2:] or [n for n in drums(hz,1) if not SPICE or n in ('hat','hat_open','cymbal')]:
        rows=[]
        for i in range(strokes if name in DICE else 1):
            kept=f'{to}/{name}-{i}.npy'
            if SPICE and os.path.exists(kept): rows.append(np.load(kept))
            elif at is None or int(at)==i:
                rows.append(to48(drums(hz,i+1,ours)[name]()))
                if SPICE: np.save(kept,rows[-1])
        if at is not None: continue
        # one after the other, 0.7 s each, from the moment of the stroke
        y=np.concatenate([np.pad(r[48:],(0,33600))[:33600] for r in rows]) if strokes>1 else rows[0]
        sf.write(f'{to}/{name}.wav',y.astype(np.float32),48000,subtype='FLOAT')
        y=rows[0]; z=y[start(y,48000):]; print(name,'peak %.2f V'%np.abs(y).max(),'falls to -10, -20, -30, -40 dB, ms:',[round(q) if q==q else None for q in falls(z,48000)])
        print('   first 20 ms',lines(z,48000,0,.02)); print('   20 to 120 ms',lines(z,48000,.02,min(.12,len(z)/48000)))
