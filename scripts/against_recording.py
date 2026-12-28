#!/usr/bin/env python3
"""Measures a recording of a real synth and a render of ours in the same way. A part of a file is FILE@FROM-TO in seconds, with :1 after
the file for its second channel. notes/recordings.md says what was compared and what came out.

  waves SAW WAVE ...      each wave against a saw that took the same way through the synth and the recorder, which takes both out of it:
                          harmonics in dB below the wave's first, the pulse width that fits them, and its height in saws
  glide PART ...          the pitch from one note to another; start a part once it moves. Fits a move in hertz (an exponential, no faster than from L Hz above its end)
                          and one in semitones, and says how far each is off
  decay PART ...          one steady note through a resonant filter, from its start to before its end: how the filter's peak falls, fitted
                          with an exponential towards where it ends. Nothing below four times the note's pitch is seen
  louder PLAIN ACCENT     how many times louder one steady note is than another, in harmonics 1, 3, 5 and 7, at 20, 45, 75, 105 and 135 ms
  struck PART ...         a drum: how long it takes to fall to a tenth of its top, its pitch after 20, 60 and 150 ms, its five strongest lines, which
                          may be the sides of one tone, and the level of each octave from 63 Hz to 16 kHz against the whole
  filter SOURCE PART ...  a steady note through a low-pass of two, three or four equal poles with feedback round them, fitted to its harmonics. SOURCE is saw,
                          square, or sub for a saw with a square an octave below it, whose height is fitted too
  level PART ...          how fast a note rises and falls, in dB a second; a fall is even in dB when both its halves are as steep. A release is
                          best given as a part of its own
  self-test               measures sounds it makes itself, with known settings

  uv run --with numpy --with scipy --with soundfile scripts/against_recording.py waves "saw.wav@0.1-0.6" "pulse.wav@0.1-0.6"
"""
import sys

import numpy as np
import soundfile as sf
from scipy.optimize import least_squares


def part(name):
    """Samples and rate of FILE[:CHANNEL][@FROM-TO]. Only that part is read."""
    file, _, span = name.partition("@")
    channel = 0
    if file[-2:-1] == ":" and file[-1].isdigit():
        file, channel = file[:-2], int(file[-1])
    sr = sf.info(file).samplerate
    a, b = (float(v) for v in span.split("-")) if span else (0, None)
    x, _ = sf.read(file, start=int(a * sr), stop=b and int(b * sr), always_2d=True)
    return x[:, channel], sr


def db(a):
    return 20 * np.log10(np.abs(a) + 1e-12)


def pitch(x, sr, lo=25, hi=5000):
    """By autocorrelation, then refined on the phases of the first eight harmonics."""
    n = len(x)
    ac = np.fft.irfft(np.abs(np.fft.rfft(x * np.hanning(n), 2 * n)) ** 2)[:n]
    ac /= (ac[0] + 1e-20) * np.linspace(1, 0.3, n)
    a = int(sr / hi)
    d = ac[a:min(int(sr / lo), n // 2)]
    tops = [i for i in range(1, len(d) - 1) if d[i] >= d[i - 1] and d[i] > d[i + 1]]
    if not tops:
        raise SystemExit("no steady pitch")
    most = max(d[i] for i in tops)
    i = a + next(i for i in tops if d[i] > 0.95 * most)
    l, m, r = ac[i - 1:i + 2]
    f = sr / (i + 0.5 * (l - r) / (l - 2 * m + r))
    half, t = n // 2, np.arange(n) / sr
    w = np.hanning(half)
    for most in (1, 2, 4, 8, 8):  # a higher harmonic is finer, but may be a whole turn off until the lower ones have been used
        num = den = 0
        for k in range(1, most + 1):
            if k * f > 0.4 * sr:
                break
            z = x * np.exp(-2j * np.pi * k * f * t)
            p, q = (z[:half] * w).sum(), (z[-half:] * w).sum()
            weight = (np.abs(p) * k) ** 2
            num += weight * np.angle(q * np.conj(p)) / (2 * np.pi * (n - half) / sr) / k
            den += weight
        f += num / den
    return f


def harmonics(x, sr, f, most=40):
    w = np.hanning(len(x))
    t = np.arange(len(x)) / sr
    return np.array([2 * (x * w * np.exp(-2j * np.pi * k * f * t)).sum() / w.sum() for k in range(1, int(min(most, 0.43 * sr / f)) + 1)])


def waves(saw, others):
    saw = harmonics(saw[0], saw[1], pitch(*saw))
    faint = db(saw) < db(saw).max() - 66  # the recording ends there
    saw = saw[:np.argmax(faint) if faint.any() else None]
    for name, (x, sr) in others:
        f = pitch(x, sr)
        h = harmonics(x, sr, f)
        n = np.arange(1, min(len(h), len(saw)) + 1)
        q = db(h[:len(n)] / saw[:len(n)] / n)  # where the saw's own are 1/n
        level = np.maximum(q, q.max() + db(0.01 / n))  # a null of the pulse is as deep as the noise lets it be
        fits = []
        for w in np.arange(0.02, 0.5005, 0.0005):
            m = db(2 * np.maximum(np.abs(np.sin(np.pi * n * w)), 0.01) / n)
            c = np.average(level - m, weights=1 / n)
            fits.append((np.sqrt(np.average((level - m - c) ** 2, weights=1 / n)), w, 10 ** (c / 20)))
        err, w, height = min(fits)
        print(f"{name}: {f:.2f} Hz, first {q[0]:+.2f} dB from the saw's, 2nd to 9th {' '.join(f'{v:.1f}' for v in (q - q[0])[1:9])} dB; "
              f"as a pulse {100 * w:.2f} % wide and {height:.2f} saws high, off by {err:.2f} dB")
        yield w, height, q


def track(x, sr, lo=25, hi=2000):
    """Pitch every 5 ms, following the strongest smooth path through the autocorrelation of 50 ms windows."""
    size, hop, up = int(0.05 * sr), int(0.005 * sr), 4
    lags = np.arange(max(2, int(sr / hi)) * up, min(int(sr / lo), size * 2 // 3) * up) / up
    score = []
    for i in range(0, len(x) - size, hop):
        s = x[i:i + size] * np.hanning(size)
        s = np.diff(s, prepend=0)  # brighter, so that the peaks are narrow
        ac = np.fft.irfft(np.abs(np.fft.rfft(s, 2 * size)) ** 2)[:size]
        ac /= (ac[0] + 1e-12) * np.linspace(1, 0.2, size)
        score.append(np.interp(lags, np.arange(size), ac) - 0.02 * np.log2(lags))
    # a step moves by at most a 30th of an octave for nothing, and more costs
    cells = np.unique(np.searchsorted(lags, np.geomspace(lags[0], lags[-1], int(120 * np.log2(lags[-1] / lags[0])))))
    fine, score = score, [np.maximum.reduceat(s, cells) for s in score]
    reach = 24
    cost = 0.4 * (np.abs(np.arange(-reach, reach + 1)) / reach) ** 2
    best, back = score[0], []
    for s in score[1:]:
        wide = np.pad(best, reach, constant_values=-1e9)
        all_ = np.stack([wide[j:j + len(best)] - cost[j] for j in range(2 * reach + 1)])
        k = all_.argmax(0)
        back.append(np.arange(len(best)) + k - reach)
        best = all_[k, np.arange(len(best))] + s
    path = [int(best.argmax())]
    for b in reversed(back):
        path.append(int(b[path[-1]]))
    ends = np.append(cells, len(lags))
    f = np.array([sr / lags[cells[i] + s[cells[i]:ends[i + 1]].argmax()] for i, s in zip(path[::-1], fine)])
    return (np.arange(len(f)) * hop + size / 2) / sr, f


def glide(name, x, sr):
    t, f = track(x, sr)
    t = t - t[0]
    end = np.median(f[-5:])
    down = f[0] > end

    def moved(p):
        y, out, tau, most = p[0], [], abs(p[1]) + 1e-3, abs(p[3]) if down else 1e9
        for dt in np.diff(t, prepend=0):
            for _ in range(8):
                y += max(-most, p[2] - y) / tau * dt / 8
            out.append(y)
        return np.maximum(out, 1)

    cents = lambda g: 1200 * np.log2(g / f)
    starts = [[f[0], tau, end, most] for tau in np.geomspace(0.01, 1, 9) for most in (np.geomspace(20, 900, 7) if down else (1,))]
    starts.sort(key=lambda p: np.abs(cents(moved(p))).mean())
    hertz = min((least_squares(lambda p: cents(moved(p)), p, x_scale=[f[0], 0.1, end, 50], loss="soft_l1", f_scale=20) for p in starts[:3]),
                key=lambda r: r.cost)
    semis = lambda p: p[2] + (p[0] - p[2]) * np.exp(-t / (abs(p[1]) + 1e-3))
    other = min((least_squares(lambda p: 1200 * (semis(p) - np.log2(f)), [np.log2(f[0]), tau, np.log2(end)], x_scale=[1, 0.1, 1], loss="soft_l1", f_scale=20)
                 for tau in (0.03, 0.1, 0.4)), key=lambda r: r.cost)
    off = lambda e: np.median(np.abs(e))
    p = hertz.x
    print(f"{name}: {f[0]:.1f} to {p[2]:.1f} Hz; in hertz {abs(p[1]) + 1e-3:.3f} s{f', no faster than from {abs(p[3]):.0f} Hz above' if down else ''}, off by "
          f"{off(cents(moved(p))):.0f} cents; in semitones {abs(other.x[1]) + 1e-3:.3f} s, off by {off(1200 * (semis(other.x) - np.log2(f))):.0f} cents")
    return abs(p[1]) + 1e-3, abs(p[3])


def fall(t, y):
    """Time constant, depth and misfit of an exponential."""
    most = np.log(4 * t[-1])
    r = min((least_squares(lambda p: p[0] + p[1] * np.exp(-t / np.exp(p[2])) - y, [y[-1], y[0] - y[-1], min(np.log(tau), most - 0.1)], loss="soft_l1", f_scale=0.05,
                           bounds=([-np.inf, -np.inf, np.log(0.01)], [np.inf, np.inf, most])) for tau in (0.03, 0.1, 0.2)), key=lambda r: r.cost)
    return np.exp(r.x[2]), r.x[1], np.sqrt((r.fun ** 2).mean())


def decay(name, x, sr):
    f = pitch(x[int(0.02 * sr):int(0.12 * sr)], sr)
    n, size = int(2 * sr / f), 1 << 16
    hz = np.fft.rfftfreq(size, 1 / sr)
    inside, blur = (hz > 4 * f) & (hz < 10000), np.hanning(int(2.5 * f / (sr / size)))
    t = np.arange(n / 2 / sr + 0.004, (len(x) - n / 2 - 1) / sr, 0.5 / f)
    if len(t) < 8:
        raise SystemExit(f"{name}: too short for a decay")
    peak = []
    for at in t:
        s = x[int(at * sr) - n // 2:][:n + 1]
        p = np.abs(np.fft.rfft(np.diff(s) * np.hanning(n), size)) ** 2  # tilted, so that the peak stands out of a saw's or square's fall
        peak.append(hz[inside][np.convolve(p, blur, "same")[inside].argmax()])
    if min(peak) < 4.5 * f:
        print(f"{name}: the peak falls below what is seen; end the part sooner or play a lower note")
    tau, depth, off = fall(t, np.log(peak))
    print(f"{name}: {f:.1f} Hz, peak {peak[0]:.0f} to {peak[-1]:.0f} Hz, {depth / np.log(2):+.2f} octaves in {tau:.3f} s, off by {off / np.log(2):.2f}")
    return tau


def louder(plain, accent):
    def loud(x, sr):
        f = pitch(x[int(0.02 * sr):int(0.12 * sr)], sr)
        n = int(sr / f)
        if len(x) < 0.135 * sr + n:
            raise SystemExit(f"each part needs {0.135 + 1 / f:.2f} s from the note's start")
        part = lambda at: x[int(at * sr) - n // 2:][:n]
        turn = lambda k: np.exp(-2j * np.pi * k * f * np.arange(n) / sr)
        return np.array([np.sqrt(sum(np.abs((part(at) * turn(k)).sum() / n) ** 2 for k in (1, 3, 5, 7))) for at in (0.02, 0.045, 0.075, 0.105, 0.135)])
    ratio = loud(*accent) / loud(*plain)
    print("louder by", " ".join(f"{v:.2f}" for v in ratio))
    return ratio


def struck(name, x, sr):
    if len(x) < 0.1 * sr or not np.any(x):
        raise SystemExit(f"{name}: silent, or shorter than 0.1 s")
    x = x - np.median(x[-max(1, len(x) // 20):])
    x = x[np.argmax(np.abs(x) > 0.05 * np.abs(x).max()):]
    size = int(0.02 * sr)  # a period of 50 Hz
    level = np.sqrt(np.convolve(np.pad(x, (0, size)) ** 2, np.ones(size) / size, "valid"))
    top = level.argmax()
    under = level[top:] < level[top] / 10
    lasts = np.argmax(under) / sr if under.any() else np.nan
    turns = np.flatnonzero((x[:-1] < 0) & (x[1:] >= 0))
    turns = (turns + x[turns] / (x[turns] - x[turns + 1])) / sr  # rising zero crossings
    pitches = []
    for at in (0.02, 0.06, 0.15):
        i = np.searchsorted(turns, at)
        pitches.append(1 / (turns[i] - turns[i - 1]) if 0 < i < len(turns) else np.nan)
    size = 1 << 17
    x = x[:size].copy()
    fade = len(x) - len(x) // 2
    x[-fade:] *= np.hanning(2 * fade)[fade:]
    power = np.abs(np.fft.rfft(x, size)) ** 2
    hz = np.fft.rfftfreq(size, 1 / sr)
    tones, left = [], np.where(hz > 30, power, 0)
    for _ in range(5):
        i = left.argmax()
        tones.append((hz[i], 10 * np.log10(power[i] / power[hz > 30].max())))
        left[np.abs(hz - hz[i]) < max(12, 0.04 * hz[i])] = 0
    octaves = [10 * np.log10(power[(hz >= c / 2**0.5) & (hz < c * 2**0.5)].sum() / power[hz > 30].sum() + 1e-9) for c in (63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000)]
    print(f"{name}: a tenth after {1000 * lasts:.0f} ms; {' '.join(f'{p:.0f}' for p in pitches)} Hz after 20, 60 and 150 ms; "
          f"tones {', '.join(f'{f:.0f} ({v:.0f})' for f, v in tones)}; octaves {' '.join(f'{v:.0f}' for v in octaves)} dB")
    return lasts, pitches, tones, octaves


def ladder(name, x, sr, source):
    f = pitch(x, sr)
    h = np.abs(harmonics(x, sr, f, 100))
    n = np.arange(1, len(h) + 1)
    seen = db(h) > db(h).max() - 60
    if source == "square":
        seen &= n % 2 == 1
    n, h = n[seen], db(h[seen])
    weight = 1 / np.sqrt(n)
    weight /= np.sqrt((weight**2).sum())
    fits = []
    for poles in (2, 3, 4):
        most = 1.05 / np.cos(np.pi / poles) ** poles if poles > 2 else 100  # it rings by itself from there

        def off(p):
            wave = 1 / n if source != "sub" else np.where(n % 2, p[2] / n, 2 / n)  # a square, and a saw an octave above it
            d = db(wave / ((1 + 1j * n * f / np.exp(p[0])) ** poles + p[1])) - h
            return (d - (d * weight**2).sum()) * weight

        r = min((least_squares(off, [np.log(hz), k, 1], bounds=([np.log(20), 0, 0.05], [np.log(30000), most, 20]))
                 for hz in (100, 300, 1000, 3000, 9000) for k in (0.1, 0.6 * min(most, 8))), key=lambda r: r.cost)
        fits.append((np.sqrt(2 * r.cost), poles, np.exp(r.x[0]), r.x[1], r.x[2]))
    print(f"{name}: {f:.2f} Hz, {len(n)} harmonics; " + "; ".join(
        f"{poles} poles at {hz:.0f} Hz, feedback {k:.2f}{f', sub {sub / 2:.2f} saws high' if source == 'sub' else ''}, off by {e:.2f} dB" for e, poles, hz, k, sub in fits))
    return fits


def level(name, x, sr):
    if len(x) < 0.1 * sr or not np.any(x):
        raise SystemExit(f"{name}: silent, or shorter than 0.1 s")
    x = x[np.argmax(np.abs(x) > 0.003 * np.abs(x).max()):]
    size, hop = int(0.03 * sr), int(0.005 * sr)
    total = np.cumsum(np.r_[0, x**2])
    at = np.arange(0, len(x) - size, hop)
    e = 10 * np.log10((total[at + size] - total[at]) / size + 1e-12)
    e -= e.max()
    top = e.argmax()

    def slope(e, high, low):  # between the last time below one and the first time above the other
        b = np.argmax(e > high)
        a = b - np.argmax(e[:b + 1][::-1] < low)
        return np.polyfit(np.arange(b - a + 1) * hop / sr, e[a:b + 1], 1)[0] if e[a] < low and b - a > 2 else np.nan

    near = [np.argmax(e > -d) * hop / sr for d in (12, 6, 3)]
    rise = slope(e, -4, -24)
    falls = [slope(e[top:][::-1], h, l) for h, l in ((-5, -20), (-20, -35))]
    print(f"{name}: within 12, 6 and 3 dB of its top after {' '.join(f'{v:.3f}' for v in near)} s; rises by {rise:.0f} dB/s; "
          f"falls by {falls[0]:.0f} dB/s from 5 to 20 dB below, then by {falls[1]:.0f} to 35 dB below")
    return near, rise, falls


def self_test():
    sr = 44100
    t = np.arange(int(0.6 * sr)) / sr
    tone = lambda f, h: sum(2 / np.pi * a * np.sin(2 * np.pi * (n + 1) * f * t + n) / (1 + 1j * (n + 1) * f / 4000).__abs__() for n, a in enumerate(h))
    n = np.arange(1, 80)
    for f, w in ((65.4, 0.07), (131.1, 0.12), (262.0, 0.45), (131, 0.5), (524, 0.07), (2000, 0.07)):
        k = n[n * f < 18000]
        got, height, _ = next(waves((tone(f * 1.01, 1 / k), sr), [("pulse", (tone(f, 0.7 * 2 * np.sin(np.pi * k * w) / k), sr))]))
        assert abs(got - w) < 0.004 and abs(height - 0.7) < 0.03, (got, height)
    for a, b, tau, most in ((70, 460, 0.4, 1e9), (460, 70, 0.4, 120), (460, 70, 0.1, 120), (230, 70, 0.1, 60)):
        y, f = a, []
        for _ in range(int(1.5 * sr)):
            f.append(y)
            y += max(-most, b - y) / tau / sr
        phase = np.cumsum(f) / sr % 1
        got = glide("glide", 2 * phase - 1, sr)
        assert abs(got[0] / tau - 1) < 0.1 and (b > a or abs(got[1] / most - 1) < 0.1), got
    # a saw through a two-pole whose peak falls from 6 kHz towards 1.5
    for tau in (0.07, 0.1):
        saw, y, s1, s2 = 2 * (t * 65 % 1) - 1, [], 0.0, 0.0
        for i, v in enumerate(saw[:int(0.2 * sr)]):
            g = np.tan(np.pi * 1500 * 4 ** np.exp(-i / sr / tau) / sr)
            high = (v - (0.15 + g) * s1 - s2) / (1 + 0.15 * g + g * g)
            band = g * high + s1
            low = g * band + s2
            s1, s2 = g * high + band, g * band + low
            y.append(low)
        got = decay("decay", np.array(y), sr)
        assert abs(got / tau - 1) < 0.15, got

    notes = [sum(np.exp(-t[:8000] / tau) * np.sin(2 * np.pi * k * 65 * t[:8000]) / k for k in range(1, 20)) * a for a, tau in ((1, 1.0), (2.5, 0.2))]
    got = louder(*((y, sr) for y in notes))
    assert np.allclose(got, 2.5 * np.exp(-4 * np.array([0.02, 0.045, 0.075, 0.105, 0.135])), rtol=0.03), got

    # a drum of two tones, the higher one half as high and twice as short; its level falls to a tenth in tau times ln 10
    for f, tau in ((50, 0.2), (200, 0.05), (900, 0.02)):
        x = np.exp(-t / tau) * np.sin(2 * np.pi * f * t) + 0.5 * np.exp(-2 * t / tau) * np.sin(2 * np.pi * 3.3 * f * t)
        lasts, _, tones, octaves = struck("struck", np.r_[np.zeros(500), x], sr)
        assert abs(lasts / (tau * np.log(10)) - 1) < 0.15 and abs(tones[0][0] / f - 1) < 0.02 and min(abs(g / f / 3.3 - 1) for g, _ in tones) < 0.03, (lasts, tones)
        assert np.argmax(octaves) == np.abs(np.log2(np.array((63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000)) / f)).argmin(), octaves

    n = np.arange(1, 200)
    for f, hz, k in ((65, 400, 0.8), (65, 1500, 3.2), (131, 3000, 2)):
        near = lambda fit: fit[0] < 0.3 and abs(fit[2] / hz - 1) < 0.03 and abs(fit[3] - k) < 0.1
        h = lambda wave: np.abs(wave / ((1 + 1j * n * f / hz) ** 4 + k))[n * f < 20000]
        for source, wave in (("saw", 1 / n), ("square", n % 2 / n), ("sub", np.where(n % 2, 1.04 / n, 2 / n))):
            y = sum(a * np.sin(2 * np.pi * m * f * t[:8000] + m) for m, a in zip(n, h(wave)))
            two, _, four = ladder(source, y, sr, source)
            assert near(four) and two[0] > 2 * four[0] and (source != "sub" or abs(four[4] - 1.04) < 0.03), four

    t = np.arange(int(1.2 * sr)) / sr
    wave = np.sin(2 * np.pi * 400 * t)
    for up, down in ((300, 70), (100, 150)):
        near, rise, falls = level("level", wave * 10 ** (np.minimum(up * t - 40, np.minimum(0, -down * (t - 0.4))) / 20), sr)
        assert abs(rise / up - 1) < 0.1 and np.allclose(falls, down, rtol=0.1) and abs(near[2] - 37 / up) < 0.03, (near, rise, falls)
    _, _, falls = level("level", wave * np.maximum(1 - t, 0) ** 3, sr)  # not even: steeper towards its end
    assert falls[1] > 1.5 * falls[0], falls


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["waves", saw, *others]:
            list(waves(part(saw), [(o, part(o)) for o in others]))
        case ["glide", *parts]:
            for p in parts:
                glide(p, *part(p))
        case ["decay", *parts]:
            for p in parts:
                decay(p, *part(p))
        case ["struck", *parts]:
            for p in parts:
                struck(p, *part(p))
        case ["filter", ("saw" | "square" | "sub") as source, *parts]:
            for p in parts:
                ladder(p, *part(p), source)
        case ["level", *parts]:
            for p in parts:
                level(p, *part(p))
        case ["louder", plain, accent]:
            louder(part(plain), part(accent))
        case ["self-test"]:
            self_test()
        case _:
            sys.exit(__doc__)
