# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The TB-303's circuits in ngspice (brew install ngspice), which shares no code with Bass-R81, to check what the plug-in plays.

  uv run scripts/tb303.py reset             C33 through the whole oscillator, by octaves: what plugins/bassr81/src/circuits/oscillator.rs goes by
  uv run scripts/tb303.py starts FILE       how a recorded TB-303's notes open, and the plug-in's: FILE is vs-resonance.mp3 of notes/recordings.md, a clone in its right channel
  uv run scripts/tb303.py voice [case ...]  notes from C33 to the OUTPUT socket, and the same from the plug-in's circuits: how far apart they are

The parts and their numbers are the service notes' (tb303_oscillator.cir, tb303_voice.cir). The transistors' gain, Early voltage and the field-effect transistors'
curves are typical ones, the same in both.
"""
import os, pathlib, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from scipy.optimize import minimize_scalar

from cores import AT_ONCE
from spice import cut_short

HERE = pathlib.Path(__file__).parent; ROOT = HERE.parent; OUT = ROOT / 'target/tb303'
MODELS = '''.model dio D(IS=2.5e-9 N=1.75)
.model npn NPN(IS=1e-14 BF=210 BR=4 VAF=100)
.model pnp PNP(IS=1e-14 BF=210 BR=4 VAF=100)
.model sw SW(VT=6 VH=0 RON=100 ROFF=1e10)
.options temp=26.8 tnom=26.8 reltol=1e-4 abstol=1e-12 vntol=1e-7 method=gear maxord=2
Vp12 p12 0 12
Vp5_3 p5_3 0 5.333333333
'''
TOP, BOTTOM, BOW, RESET, RISE = 10.835, 5.343, 0.029, 10e-6, 2.3e-6   # as in oscillator.rs

def spice(name, body, step, seconds, probes, limit=170):
    """Runs a deck, for so many seconds of processor time at the most: the times, and each probe."""
    OUT.mkdir(parents=True, exist_ok=True); (OUT / f'{name}.txt').unlink(missing_ok=True)
    (OUT / f'{name}.cir').write_text(f'* {name}\n{MODELS}{body}\n.control\ntran {step} {seconds} 0 {step}\nset wr_singlescale\nset wr_vecnames\nwrdata {name}.txt {" ".join(probes)}\nquit\n.endc\n.end\n')
    r = subprocess.run(['/bin/sh', '-c', f'ulimit -t {limit}; exec ngspice -b "$0"', f'{name}.cir'], cwd=OUT, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    if not (OUT / f'{name}.txt').exists(): sys.exit(f'{name}: {r.stdout[-600:]} {r.stderr[-600:]}')
    d = np.loadtxt(OUT / f'{name}.txt', skiprows=1, ndmin=2).T
    if why := cut_short(r.stdout + r.stderr, d[0][-1] if d.size else 0, seconds): sys.exit(f'{name}: ngspice stopped before its end: {why}')
    return d

def reset(cv):
    f = 32.703 * 2 ** (cv - 1); step = min(1e-6, 1 / f / 3000)
    deck = (HERE / 'tb303_oscillator.cir').read_text().split('\n', 1)[1] + f'VCV CV 0 {cv}\nVSTART START 0 PWL(0 12 0.001 12 0.001001 0)'
    t, v, saw, square = spice(f'reset{cv}', deck, step, 1e-3 + max(4.6 / f, .12), ['v(Q26b_1)', 'v(SAW)', 'v(SQUARE)'])
    up = [i for i in np.where((v[1:] > 8) & (v[:-1] <= 8))[0] if t[i] > 1.02e-3]
    if len(up) < 3: return f'CV {cv}: it stops after {len(up)} resets'
    period = np.interp(8, v[up[-1]:up[-1] + 2], t[up[-1]:up[-1] + 2]) - np.interp(8, v[up[-2]:up[-2] + 2], t[up[-2]:up[-2] + 2])
    a, b = up[-2], up[-1]; top = a + np.argmax(v[a:b]); low = top + np.argmin(v[top:b])
    half = np.interp((t[top] + t[low]) / 2, t, v); m = slice(top, low)
    # from a third of the way up: the time to 1/e of what is left
    w = (t > t[low]) & (t < t[low] + 15e-6) & (v > 7) & (v < 10.6); rise = -1 / np.polyfit(t[w], np.log(v[top] - v[w]), 1)[0]
    return f'CV {cv}: {1/period:.2f} Hz, {1200*np.log2(1/period/f):+.2f} cents; top {v[top]:.3f} V, bottom {v[low]:.3f}, bow {4*((v[top]-half)/(v[top]-v[low])-.5):.3f}, rise {rise*1e6:.2f} us; saw {saw[m].min():.2f} to {saw[m].max():.2f}, square {square[m].min():.2f} to {square[m].max():.2f}, high for {np.trapezoid((square[a:b] > 7) * 1., t[a:b]) / period:.3f}'

audio = lambda x: (32.1 ** x - 1) / 31.1
def pot(ohms, share): return ohms * (1 - share) + 10, ohms * share + 10

# cutoff resonance env_mod decay accent volume | accented, gate from, to | note, square, seconds, C62, steps a sample
CASES = {
    'plain':      '.4 .3 .3 .4 .5 .5  0 .03 .14  36 0 .2',
    'full resonance': '.5 1 .3 .3 .5 .5  0 .03 .14  45 0 .2',
    'accent':     '.4 .8 .6 .5 1 .5  1 .03 .12  40 0 .2',
    'bright':     '1 .5 1 .6 .5 .5  0 .03 .14  48 0 .2',
    'square':     '.5 .7 .5 .4 .5 .5  0 .03 .14  36 1 .2',
    'square accent': '.3 1 .8 .3 1 .5  1 .03 .12  33 1 .2',
    'loud':       '.8 1 .8 .5 1 1  1 .03 .12  43 0 .2',
    'high note':  '.7 .6 .4 .5 .5 .5  0 .03 .14  67 0 .2',
}
FARADS = 1.2e-6

def hertz(note):
    hz = 440 * 2 ** ((note - 69) / 12); return hz * 2 ** ((1.27 * (min(note, 72) - 45) / 12 - 1731 * 9e-6 * (min(hz, 523.25) - 110)) / 1200)

def voice(name, line, mean=None):
    # C17 starts with the wave's mean on it, as after a second of playing: a first run of a few cycles says what that is
    if mean is None:
        t, wave, *_, c11 = voice(name + ' mean', line, 0.0); q = 1 / hertz(float(line.split()[9])); m = t > 4 * q; mean = np.trapezoid(wave[m], t[m]) / (t[-1] - 4 * q), c11[-1]
    cut, res, env, decay, acc, vol, accented, a, b, note, square, secs = map(float, line.split())
    k = dict(zip(('CUT_UP', 'CUT'), pot(5e4, audio(cut)))) | dict(zip(('RES_UP', 'RES'), pot(5e4, res))) | dict(zip(('ENV_UP', 'ENV'), pot(5e4, audio(env)))) | \
        dict(zip(('ACC_UP', 'ACC'), pot(5e4, acc))) | dict(zip(('VOL_UP', 'VOL'), pot(5e4, audio(vol)))) | {'DECAY': 1e6 * audio(decay) + 10, 'C62': FARADS, 'WAVE': 'SQUARE' if square else 'SAW'}
    deck = (HERE / 'tb303_voice.cir').read_text().split('\n', 1)[1]
    for n, x in k.items(): deck = deck.replace(f'{{{n}}}', str(x))
    p = 1 / hertz(note); fall = p - RESET; x = f'(time-{p}*floor(time/{p}))'
    # C33 by its law; the pulse does nothing but have a step end at each reset
    deck += f'BC33 C33 0 V={x} < {fall} ? {TOP}-{TOP-BOTTOM}*({1+BOW}*{x}/{fall}-{BOW}*({x}/{fall})^2) : {TOP}-{TOP-BOTTOM}*exp(-({x}-{fall})/{RISE})\n'
    if mean: deck += f'.ic v(R62_2)={mean[0]} v(Q8_3)={mean[1]}\n'
    else: secs = 5 * p
    deck += f'Vmark mark 0 PULSE(0 1 {fall} 1e-7 1e-7 {RESET} {p})\nRmark mark 0 1e6\nVKEY KEY 0 PWL(0 0 {a} 0 {a+1e-6} 5 {b} 5 {b+1e-6} 0)\nVACCENT ACCENT 0 {12*accented}'
    return spice(re.sub(r'\W', '_', name), deck, 2e-6, secs, ['v(SQUARE)' if square else 'v(SAW)', 'v(OUT)', 'v(LINE)', 'v(Q12a_3)-v(TAIL)', 'v(Q31_1)', 'v(Q8_3)'])

def against(want, got, sr, lag=None):
    """The level against it in dB, and what is left of it once level and delay are the same."""
    t, y = want; n = len(got); at = (np.arange(n) + 1) / sr; m = (at > .032) & (at < t[-1] - .003)
    def off(d, full=False):
        w = np.interp(at + d, t, y)[m]; g = got[m]; w = w - w.mean(); g = g - g.mean(); k = (w @ g) / (g @ g); e = np.linalg.norm(w - k * g) / np.linalg.norm(w)
        return (-20 * np.log10(abs(k)) * 1, 20 * np.log10(e), k < 0) if full else e
    if lag is None:
        tries = np.arange(-40, 41) / sr / 2; best = tries[np.argmin([off(d) for d in tries])]
        lag = minimize_scalar(off, bounds=(best - .6 / sr, best + .6 / sr), method='bounded', options=dict(xatol=1e-9)).x
    return *off(lag, True), lag

def starts(y, sr=48000):
    """Short notes of one pitch: their first 20 ms, each as a share of the same place some cycles later, by the millisecond."""
    e = np.sqrt(np.convolve(y * y, np.ones(240) / 240, 'same')); quiet = e < .12 * np.median(e[e > np.median(e)]); i, on = 2400, []
    while i < len(y) - 9600:
        if quiet[i-720:i].all() and not quiet[i]: on.append(i); i += 2400
        else: i += 1
    a, b = np.zeros(20), np.zeros(20)
    for i in on:
        s = y[i+1440:i+3840] - y[i+1440:i+3840].mean(); p = 600 + np.argmax(np.correlate(s, s, 'full')[2399:][600:900]); k = np.arange(i + 96, i + 96 + 960)
        a += (y[k] * y[k + 2 * p]).reshape(20, 48).sum(1); b += y[k + 2 * p].reshape(20, 48).__pow__(2).sum(1)
    return f'{len(on)} notes: ' + ' '.join(f'{v:.2f}' for v in a / b)

if __name__ == '__main__':
    what, *names = sys.argv[1:] or ['voice']
    with ThreadPoolExecutor(AT_ONCE) as pool:
        if what == 'starts':
            OUT.mkdir(parents=True, exist_ok=True)
            subprocess.run(['cargo', 'test', '--release', '-q', '-p', 'bassr81', 'pattern_of_the_recording', '--', '--ignored'], cwd=ROOT, env=os.environ | {'OUT': str(OUT / 'pattern.f32')}, check=True, capture_output=True)
            x = np.frombuffer(subprocess.run(['ffmpeg', '-v', 'error', '-i', names[0], '-ar', '48000', '-f', 'f32le', '-'], capture_output=True, check=True).stdout, np.float32).reshape(-1, 2).T
            print('TB-303 ', starts(x[0])); print('TT-303 ', starts(x[1])); print('plug-in', starts(np.fromfile(OUT / 'pattern.f32', np.float32)))
        elif what == 'reset':
            for l in pool.map(reset, [1, 2, 2.75, 3, 4, 5]): print(l)
        else:
            cases = {n: c for n, c in CASES.items() if not names or n in names}; OUT.mkdir(parents=True, exist_ok=True)
            (OUT / 'cases.txt').write_text(''.join(f'{c} {FARADS} {steps}\n' for c in cases.values() for steps in (2, 8)))
            ours = pool.submit(subprocess.run, ['cargo', 'test', '--release', '-q', '-p', 'bassr81', 'circuits::tests::cases', '--', '--ignored', '--nocapture'], cwd=ROOT, env=os.environ | {'OUT': str(OUT)}, capture_output=True, text=True)
            truth = dict(zip(cases, pool.map(lambda c: voice(*c), cases.items())))
            r = ours.result(); print('\n'.join(l for l in r.stdout.splitlines() if 'missed' in l and ' missed 0 0 0, the slow way 0 0 0' not in l) if r.returncode == 0 else r.stderr[-2000:])
            for i, name in enumerate(cases):
                t, wave, out, line, foot, pin, _ = truth[name]; ladder = foot / 2200 * 1e6; gain = 1e-14 * (np.exp(pin / 2 / .02585) - 1) * 1e6
                for j, steps in enumerate((2, 8)):
                    sr = 48000 * steps; y = np.fromfile(OUT / f'{2*i+j}.f32', np.float32).reshape(-1, 5).T.astype(float); at = (np.arange(y.shape[1]) + 1) / sr
                    said = f'{name:15} x{steps}:'
                    lag = against((t, wave), y[0], sr)[3]
                    for what, w, g in (('wave', wave, y[0]), ('filter', out, y[1]), ('OUTPUT', line, y[2])):
                        db, rest, turned, _ = against((t, w), g, sr, lag); said += f' {what} {db:+.2f} dB, rest {rest:.1f}{" TURNED" if turned else ""};'
                    m = (at > .034) & (at < t[-1]); cents = 1200 * np.log2(y[3][m] / np.interp(at[m], t, ladder)); g = np.interp(at[m], t, gain)
                    said += f' cutoff {np.median(cents):+.0f} cents ({cents.min():+.0f} to {cents.max():+.0f}); gain off by {np.abs(y[4][m] - g).max():.2f} of {g.max():.1f} uA; lag {lag*1e6:.0f} us; filter {out[t > .03].min():.2f} to {out[t > .03].max():.2f} V, ours {y[1][at > .03].min():.2f} to {y[1][at > .03].max():.2f}; OUTPUT {line[t > .03].min():.2f} to {line[t > .03].max():.2f}, ours {y[2][at > .03].min():.2f} to {y[2][at > .03].max():.2f}'
                    print(said, flush=True)
