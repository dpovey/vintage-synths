# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""The CR-78's circuits against recordings of one real unit: wikter's pack of ten single hits on Freesound, CC0 (https://freesound.org/people/wikter/packs/40417/).

  uv run scripts/drumr78_recordings.py FOLDER coils          the two kinds of coil's losses: fitted to claves, hi-hat and cymbal, tried on rim shot and maracas
  uv run scripts/drumr78_recordings.py FOLDER [voice ...]    each voice as the plug-in plays it beside its recording

FOLDER has the site's previews, 7236NN_95338-lq.ogg: compressed, so nothing is said above 14 kHz, and levels aren't known. Needs ffmpeg. None of the sounds is in this repository.
"""
import subprocess, sys
from pathlib import Path
import numpy as np
from scipy.optimize import minimize_scalar
from scipy.signal import resample_poly
import drumr78_circuits as c

FILES = {v: f"7236{n}_95338-lq.ogg" for v, n in zip("bass claves cymbal high hat low conga maracas rim snare".split(), range(10, 20))}
RATE = 48000
def recorded(folder, voice):
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", folder / FILES[voice], "-f", "f32le", "-ac", "1", "-ar", str(RATE), "-"], capture_output=True, check=True).stdout
    return started(np.frombuffer(raw, "<f4").astype(float))
def started(x):
    """From where it first reaches a twentieth of its peak."""
    return x[np.argmax(np.abs(x) > .05 * np.abs(x).max()):]
def slower(x): return started(resample_poly(x, RATE // 1000, c.RATE // 1000))
def pitch(x, a=0., b=1.):
    y = x[int(a * len(x)):int(b * len(x))]
    p = np.abs(np.fft.rfft(y * np.hanning(len(y)), 1 << 18)); p[:200] = 0; return np.fft.rfftfreq(1 << 18, 1 / RATE)[p.argmax()]
def fall(x):
    """Ms until all but a hundredth of its energy has passed."""
    e = np.cumsum(x ** 2); return np.argmax(e > .99 * e[-1]) / RATE * 1e3
def rings(x):
    """Ms for a factor e: a line through its peaks' logarithms, from just after the start to a twentieth."""
    y = np.abs(x); at = np.nonzero((y[1:-1] > y[:-2]) & (y[1:-1] >= y[2:]))[0] + 1
    at = at[y[at] > .05 * y.max()]; at = at[at >= np.argmax(y)]
    return -1e3 / RATE / np.polyfit(at, np.log(y[at]), 1)[0]
OCT = 1 / 6
MIDS = 2000 * 2 ** np.arange(0, 2.81, OCT)
def spectrum(x):
    """Decibels in sixths of an octave from 2 to 14 kHz, without their mean."""
    p, f = np.abs(np.fft.rfft(x * np.hanning(len(x)) ** .25, 1 << 15)) ** 2, np.fft.rfftfreq(1 << 15, 1 / RATE)
    y = np.array([10 * np.log10(p[(f >= m * 2 ** (-OCT / 2)) & (f < m * 2 ** (OCT / 2))].mean()) for m in MIDS]); return y - y.mean()
def hats(ohms, balance=25e3, bus=3.3e3):
    """The same of white noise through the hats' transistor: its coil with what hangs on it, and the base's way in."""
    f = MIDS; s = 2j * np.pi * f
    into = 1 / (12.9e3 + 1 / (s * 8.2e-9) + 1 / (1 / 33e3 + 1 / 300e3))      # C528, R531 into the base
    last = 1 / (s * 470e-12) + bus                                           # C523
    middle = 1 / (1 / last + 1 / balance)
    load = 1 / (1 / (ohms + s * 45e-3) + s * 6.8e-9 + 1 / (1 / (s * 470e-12) + middle))
    out = load * middle / (1 / (s * 470e-12) + middle) * bus / last
    high = (1 / 220e3 + s * 250e-12) / (1 / 220e3 + s * 250e-12 + 1 / 227e3)  # C700, were HIGH recorded
    y = 20 * np.log10(np.abs(into * out)); z = y + 20 * np.log10(np.abs(high)); return y - y.mean(), z - z.mean()

def coils(folder):
    real = {v: recorded(folder, v) for v in FILES}
    want = rings(real["claves"])
    def claves(ohms): return slower(c.drawn("claves", 60, over={"RL1": ohms}))
    for ohms in (1, 50, 150, 300, 600): print(f"0.7 H with {ohms:4} ohm: claves ring {rings(claves(ohms)):.2f} ms for a factor e at {pitch(claves(ohms)):.0f} Hz; the recording {want:.2f} at {pitch(real['claves']):.0f}")
    r = minimize_scalar(lambda o: (np.log(rings(claves(o)) / want)) ** 2, bounds=(1, 2000), method="bounded", options={"xatol": 3}).x
    print(f"fitted to the claves: {r:.0f} ohm")
    for ohms in (1, r, 2 * r):
        y = slower(c.drawn("rim", 20, over={"RL2": ohms})); x = real["rim"]
        print(f"  rim shot with {ohms:.0f}: falls in {fall(y):.2f} ms at {pitch(y):.0f} Hz; the recording in {fall(x):.2f} at {pitch(x):.0f}")
    s = {v: spectrum(real[v]) for v in ("hat", "cymbal", "maracas")}
    def off(ohms, which, jack): return np.sqrt(np.mean([(hats(ohms)[jack] - s[v]) ** 2 for v in which]))
    for jack, name in enumerate(("LOW", "HIGH")):
        r = minimize_scalar(lambda o: off(np.exp(o), ("hat", "cymbal"), jack), bounds=(0, 9), method="bounded").x; r = np.exp(r)
        print(f"45 mH, recorded at {name}: {r:.0f} ohm, off by {off(r, ('hat', 'cymbal'), jack):.1f} dB in hi-hat and cymbal, {off(r, ('maracas',), jack):.1f} in maracas; "
              + ", ".join(f"{o} ohm: {off(o, ('hat', 'cymbal'), jack):.1f} and {off(o, ('maracas',), jack):.1f}" for o in (30, 100, 300, 600, 1000)))
    print("kHz          " + " ".join(f"{m / 1e3:5.1f}" for m in MIDS))
    for name, y in (*s.items(), ("ours, fitted", hats(r)[1])): print(f"{name:12} " + " ".join(f"{v:5.1f}" for v in y))

EDGES = [40, 80, 160, 320, 640, 1280, 2560, 5120, 10240, 14000]
def bands(x):
    p, f = np.abs(np.fft.rfft(x, 1 << 15)) ** 2, np.fft.rfftfreq(1 << 15, 1 / RATE)
    return np.array([10 * np.log10(p[(f >= a) & (f < b)].sum() / p.sum() + 1e-7) for a, b in zip(EDGES, EDGES[1:])])
def beside(folder, names):
    names = names or list(FILES)
    for v, y in zip(names, c.ours([(v, 700, {"noise": True}) for v in names])):
        x, y = recorded(folder, v), slower(y); y = y[:len(x)]
        a, b = bands(x), bands(y)
        print(f"{v:8} pitch {pitch(x):6.0f} Hz, ours {pitch(y):6.0f}; fall {fall(x):4.0f} ms, ours {fall(y):4.0f}; ours less the recording in dB, octaves from 40 Hz: " + " ".join(f"{d:+5.1f}" if at > -30 else "    ." for d, at in zip(b - a, a)))

if __name__ == "__main__":
    folder, what = Path(sys.argv[1]), sys.argv[2:]
    coils(folder) if what == ["coils"] else beside(folder, what)
