# /// script
# dependencies = ["numpy"]
# ///
"""How near the TB-303's filter is to ringing by itself: the gain once round its loop, for small signals, at full resonance. From 1 up it rings.

It has the parts of crates/synth-dsp/src/bass_filter.rs, but its equations are written out here again, for one frequency at a time.

  uv run scripts/bass_filter_loop.py
"""
import numpy as np
VT=.02585
def loop(hz,I,gain=210.,r97=10e3,r110=22e3,tail=.503e-3,vr4=50e3,ends=(10.,10.),early=np.inf,cbc=0.,rb=0.,re=0.,ladder=(18e-9,33e-9,33e-9,33e-9),nonideal=1.0,back=True):
    """Node analysis of the whole path, a unit difference at the input pair."""
    names={};Y={}
    def n(x): return names.setdefault(x,len(names))
    M=np.zeros((60,60),complex);b=np.zeros(60,complex);w=2j*np.pi*hz
    def y(a,c,g):
        for p,q,s in((a,a,1),(c,c,1),(a,c,-1),(c,a,-1)):
            if p!='0' and q!='0': M[n(p),n(q)]+=s*g
    def gm(out,into,cp,cm,g):  # current g*(cp-cm) from out to into
        for o,s in((out,1),(into,-1)):
            for c,t in((cp,1),(cm,-1)):
                if o!='0' and c!='0': M[n(o),n(c)]+=s*t*g
    g=I/(2*VT)*nonideal; g=g/(1+g*re)
    # difference mode: each side's junction is I/2 / VT; currents are the difference / 2, capacitors from side to side count twice
    b[n('1')]-=g*1.0
    for i,c in enumerate(ladder): y(str(i+1),'0',2*w*c)
    for i in(1,2,3): y(str(i+1),str(i),g)
    y('4','0',g)
    ga=tail/(2*VT)
    y('4','b',w*.1e-6*1); y('b','0',1e-5)
    y('b','bi',1/rb if rb else 1e3); y('bi','0',ga/gain)
    gm('c','0','bi','0',ga/2*1.0)
    y('c','0',1/r110+ (tail/2/early))
    if cbc: y('c','bi',w*cbc)
    def foll(bs,e,ic):
        gg=ic/VT; y(bs,e,gg/gain); gm('0',e,bs,e,gg)
        if early<np.inf: y(e,'0',ic/early)
    foll('c','e19',.56e-3); y('e19','0',1e-4)
    k=1.0
    y('e19','out',w*1e-6); y('out','w',1/(vr4*(1-k)+ends[0])); y('w','0',1/(vr4*k+ends[1]))
    y('w','c15',w*1e-6); y('c15','b18',1/2.2e3); y('b18','h',1e-5); y('h','0',1e-5+w*1e-6)
    foll('b18','e18',.45e-3); y('e18','0',1e-4); y('e18','c23',w*1e-6); y('c23','m',1/r97)
    y('m','com',1/2.2e3); y('com','0',1/2.2e3+w*10e-6); y('com','p',1/2.2e3); y('p','c17',w*1e-6); y('c17','0',1/220e3)
    N=len(names); v=np.linalg.solve(M[:N,:N],b[:N]); return v[n('m')]-v[n('p')]
def margin(cut,**k):
    w0=2*np.pi*cut; # as Parts::amperes: ladder current for that ring
    # solve for I so that stock ladder phase turns at `cut`, ideal
    C=33e-9; v=[1,0,0,0,0]; i=[1,0,0,0,0]
    for c in(33e-9,33e-9,33e-9,18e-9):
        for q in(4,3,2,1): i[q]+=c/C*v[q-1]
        for q in range(5): v[q]+=i[q]
    I=w0*2*C*2*VT/np.sqrt(i[1]/i[3])
    f=np.geomspace(cut*.3,cut*3,4000); L=np.array([loop(x,I,**k) for x in f])
    s=np.where(np.diff(np.sign(L.imag))!=0)[0]; r=[abs(L[j]) for j in s if L[j].real>0] or [abs(L[j]) for j in s]
    return (max(r) if r else np.nan), [ (round(f[j]),complex(np.round(L[j],3))) for j in s]
if __name__ == '__main__':
    cuts = (300, 1000, 3000, 5000, 10000, 20000)
    print(f'{"cutoff":26}' + ''.join(f'{c:>8}' for c in cuts))
    for name, k in [('Early voltage 100 V (ours)', dict(early=100)), ('150 V', dict(early=150)), ('none', {}), ('100 V, R110 5 % up', dict(early=100, r110=23.1e3)), ('100 V, R110 5 % down', dict(early=100, r110=20.9e3)), ('100 V, R97 5 % up', dict(early=100, r97=10.5e3))]:
        print(f'{name:26}' + ''.join(f'{margin(c, **k)[0]:8.3f}' for c in cuts))
