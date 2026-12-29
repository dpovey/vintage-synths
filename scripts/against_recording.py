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
  whistle PART ...        a filter that rings by itself and follows an envelope, one part for each fall, from where the key is let go: whether its pitch falls as an
                          exponential in octaves, whether its level is straight in octaves and where that reaches nothing, and its harmonics 3 and 5 against the 1st along the way
  pulse PART ...          the width of a steady low pulse with no saw to divide by; the coupling's high-pass and a low-pass are fitted with it
  noise PART ...          noise through a low-pass, all parts averaged: which ladder fits its quarter octaves, with white noise and with any even tilt of it
  render SYNTH PATCH PHRASE FILE.wav
                          a sound of ours to measure, with the plug-ins built and from the repository's root: SYNTH is its folder in plugins/, PATCH a patch file or
                          values as JSON, PHRASE as in scripts/synth. The patch has settled before FILE starts, with the phrase
  self-test               measures sounds it makes itself, with known settings, and checks that `render` waits for the patch; from the repository's root

  uv run --with numpy --with scipy --with soundfile scripts/against_recording.py waves "saw.wav@0.1-0.6" "pulse.wav@0.1-0.6"
"""
import json, sys, tempfile
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.optimize import least_squares

SETTLE = 0.3  # seconds: knobs glide to a patch, and a note struck before they are there isn't the patch's


def ours(synth, patch, phrase, tail=0.5, **where):
    """Our render of `phrase`, from its start, as frames x channels, and its rate. `patch` is a patch's contents or only its values."""
    from render import render

    patch = patch if "values" in patch else {"values": patch}
    with tempfile.TemporaryDirectory() as d:
        render(synth, {"name": "measured", **patch}, phrase, "run", tail, "wav", f"{d}/x.wav", settle=SETTLE, **where)
        x, sr = sf.read(f"{d}/x.wav", always_2d=True)
    return x[round((0.1 + SETTLE) * sr):], sr  # render() runs a synth for 0.1 s before it loads the patch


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


def whistle(name, x, sr):
    size, t, f, a = int(0.03 * sr), [], [], []
    w, n = np.hanning(size), np.arange(size) / sr
    hz = np.fft.rfftfreq(8 * size, 1 / sr)
    inside = (hz > 60) & (hz < 3000)
    half = size // 2
    for i in range(0, len(x) - size, int(0.005 * sr)):
        s = x[i:i + size]
        g = hz[inside][np.abs(np.fft.rfft(s * w, 8 * size))[inside].argmax()]
        for _ in range(4):
            z = s * np.exp(-2j * np.pi * g * n)
            p, q = ((v * np.hanning(half)).sum() for v in (z[:half], z[-half:]))
            g += np.angle(q * np.conj(p)) / (2 * np.pi * (size - half) / sr)
        t.append(i / sr)
        f.append(g)
        a.append(2 * np.abs((s * w * np.exp(-2j * np.pi * g * n)).sum()) / w.sum())
    t, f, a = np.array(t), np.log2(np.maximum(f, 1)), np.array(a)
    lost = (a < 0.08 * a.max()) | (f < np.log2(80))
    end = np.argmax(lost) if lost.any() else len(t)
    if end < 20:
        raise SystemExit(f"{name}: no whistle to follow")
    t, f, a = t[:end], f[:end], a[:end]
    line = np.polyfit(f, a, 1)
    straight, silent = np.abs(np.polyval(line, f) - a).mean() / a.max(), 2 ** (-line[1] / line[0])
    fits = [least_squares(lambda p: 1200 * (p[0] + p[1] * np.exp(-t / np.exp(p[2])) - f), [f[-1] - 0.5, 2, np.log(tau)], loss="soft_l1", f_scale=5) for tau in (0.2, 0.5, 1)]
    r = min(fits, key=lambda r: r.cost)
    off = np.median(np.abs(1200 * (r.x[0] + r.x[1] * np.exp(-t / np.exp(r.x[2])) - f)))
    up = np.flatnonzero((x[:-1] < 0) & (x[1:] >= 0))
    up = up + x[up] / (x[up] - x[up + 1])
    over = {}
    for want in (500, 300, 200, 120):
        long = (up[6:] - up[:-6]) / 6 / sr
        at = np.flatnonzero((np.abs(np.log2(1 / long / want)) < 0.05) & (up[:-6] / sr < t[-1]))
        if len(at):  # six periods, stretched to one length
            y = np.interp(np.interp(np.arange(0, 6, 1 / 256), np.arange(7), up[at[0]:at[0] + 7]), np.arange(len(x)), x)
            y = db(np.fft.rfft(y * np.hanning(len(y))))  # the window hides the level's fall
            over[want] = [y[6 * k] - y[6] for k in (3, 5)]  # the 2nd is hidden by what the falling pitch spreads
    print(f"{name}: {2**f[0]:.0f} to {2**f[-1]:.0f} Hz in {t[-1]:.2f} s; in octaves an exponential of {np.exp(r.x[2]):.3f} s to {2**r.x[0]:.0f} Hz, off by {off:.0f} cents; level straight in octaves "
          f"within {100 * straight:.1f} % of its top, to nothing at {silent:.0f} Hz; harmonics 3 and 5 " + ", ".join(f"at {k} Hz {' '.join(f'{v:.0f}' for v in h)}" for k, h in over.items()) + " dB")
    return np.exp(r.x[2]), 2 ** r.x[0], off, straight, silent, over


def pulse(name, x, sr):
    f = pitch(x, sr, 15)
    h = np.abs(harmonics(x, sr, f, 60))
    n = np.arange(1, len(h) + 1)
    h = db(h * n)

    def off(p):
        most = p[1] - 40 * np.log10(1 + (n * f / np.exp(p[2])) ** 2) - 10 * np.log10(1 + (p[3] / n / f) ** 2)
        # a null is as deep as the noise lets it be, so nothing below 40 dB counts
        return most + db(np.maximum(np.abs(np.sin(np.pi * n * p[0])), 0.01)) - np.maximum(h, most - 40)

    starts = [[w, h.max(), np.log(hz), f] for w in np.arange(0.03, 0.5, 0.005) for hz in (30 * f, 100 * f, 400 * f)]
    starts.sort(key=lambda p: np.abs(off(p) - np.median(off(p))).mean())
    r = min((least_squares(off, p, bounds=([0.02, -200, np.log(4 * f), 0], [0.5, 200, 11, 6 * f]), x_scale=[0.01, 5, 0.5, 10], loss="soft_l1") for p in starts[:8]),
            key=lambda r: r.cost)
    e = np.sqrt((off(r.x) ** 2).mean())
    print(f"{name}: {f:.2f} Hz, {100 * r.x[0]:.1f} % wide, high-pass at {r.x[3]:.0f} Hz, {len(h)} harmonics off by {e:.2f} dB")
    return r.x[0], r.x[3], e


# what stands under each one's response, to which the feedback is added; and the feedback at which it rings by itself
LADDERS = {"diodes": (lambda s: s**4 + 19 / 3 * s**3 + 35 / 3 * s**2 + 6 * s + 1 / 3, 9.8), "2 poles": (lambda s: (1 + s) ** 2, 200),
           "3 poles": (lambda s: (1 + s) ** 3, 8), "4 poles": (lambda s: (1 + s) ** 4, 4)}


def noise(name, parts):
    sr = parts[0][1]
    if any(rate != sr for _, rate in parts):
        raise SystemExit("the parts have different sample rates")
    size, power, count = 4096 * round(max(1, sr / 48000)), 0, 0
    for x, _ in parts:
        for i in range(0, len(x) - size + 1, size // 2):
            power = power + np.abs(np.fft.rfft(x[i:i + size] * np.hanning(size))) ** 2
            count += 1
    if not count:
        raise SystemExit(f"each part needs {size / sr:.3f} s")
    hz = np.fft.rfftfreq(size, 1 / sr)
    c = 60 * 2 ** (np.arange(33) / 4)
    c = c[c < min(0.4 * sr, 18000)]
    y = np.array([10 * np.log10(power[(hz >= f / 2**0.125) & (hz < f * 2**0.125)].mean() / count + 1e-20) for f in c])
    out = {}
    for tilt in (0.001, 6):
        for kind, (under, rings) in LADDERS.items():

            def off(p):
                h = np.abs((under(0) + p[1]) / (under(1j * c / np.exp(p[0])) + p[1])) ** 2
                return 10 * np.log10(10 ** (p[2] / 10) * h * (c / 300) ** (p[4] / 3.0103) + 10 ** (p[3] / 10)) - y

            r = min((least_squares(off, [np.log(f), k * rings, y[:5].mean(), y.min(), 0], x_scale=[1, rings / 4, 10, 10, 2],
                                   bounds=([3, 0, -200, -200, -tilt], [10, rings, 200, 200, tilt])) for f in (100, 300, 900) for k in (0.1, 0.6)), key=lambda r: r.cost)
            out[kind, tilt > 1] = np.sqrt((r.fun**2).mean()), r.x[4]
    print(f"{name}: {count} spectra; off by, with white noise, " + ", ".join(f"{k} {out[k, False][0]:.2f}" for k in LADDERS)
          + " dB; with a tilt " + ", ".join(f"{k} {out[k, True][0]:.2f} ({out[k, True][1]:+.1f} dB an octave)" for k in LADDERS))
    return out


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

    for tau, third in ((0.3, 0.02), (0.8, 0.005)):
        e = np.exp(-t / tau)
        turn = 2 * np.pi * np.cumsum(60 * 2 ** (3 * e)) / sr
        sound = np.sin(turn) + third * np.sin(3 * turn) + 0.01 * np.sin(5 * turn) + 0.02 * np.sin(4 * turn)
        got, end, off, straight, silent, over = whistle("whistle", e * sound, sr)
        assert abs(got / tau - 1) < 0.05 and abs(end / 60 - 1) < 0.03 and off < 5 and straight < 0.01 and abs(silent / 60 - 1) < 0.03, (got, end, off, straight, silent)
        assert {300, 200, 120} <= set(over) and np.allclose(list(over.values()), [20 * np.log10(third), -40], atol=1), over
    *_, straight, silent, _ = whistle("whistle", np.maximum(e - 0.2, 0) * sound, sr)  # nothing is left 0.6 octaves above the end
    assert straight < 0.01 and abs(silent / 60 / 2**0.6 - 1) < 0.03, (straight, silent)
    *_, straight, _, _ = whistle("whistle", e**3 * sound, sr)
    assert straight > 0.03, straight

    for f, w in ((23, 0.475), (23, 0.5), (60, 0.2), (33, 0.05)):
        n = np.arange(1, int(8000 / f))
        a = 2 * np.sin(np.pi * n * w) / n / np.sqrt(1 + (50 / n / f) ** 2) / (1 + (n * f / 2500) ** 2) ** 2
        got, high, e = pulse("pulse", sum(b * np.sin(2 * np.pi * k * f * t + k) for k, b in zip(n, a)), sr)
        assert abs(got - w) < 0.002 and abs(high / 50 - 1) < 0.05 and e < 0.5, (got, high, e)

    white, hz = np.fft.rfft(np.random.default_rng(1).normal(size=20 * sr)), np.fft.rfftfreq(20 * sr, 1 / sr)
    for kind, (under, rings) in LADDERS.items():
        y = np.fft.irfft(white / (under(1j * hz / 400) + 0.3 * min(rings, 10)))
        got = noise(kind, [(y + 1e-4 * np.abs(y).max() * np.random.default_rng(2).normal(size=len(y)), sr)])
        assert min(LADDERS, key=lambda k: got[k, False][0]) == kind and got[kind, False][0] < 0.5, got
    tilted = white * np.r_[0, hz[1:] / 300] ** (3 / 6.0206) / LADDERS["4 poles"][0](1j * hz / 400)  # 3 dB an octave up
    got = noise("tilted", [(np.fft.irfft(tilted), sr)])
    assert got["4 poles", True][0] < 0.5 and abs(got["4 poles", True][1] - 3) < 0.3, got

    with tempfile.TemporaryDirectory() as d:  # a host whose sound is the seconds since the patch, silent before the note
        host = Path(d, "host")
        host.write_text(f"""#!{sys.executable}
import sys
import numpy as np, soundfile as sf
now = patch = note = 0
for a, b in zip(sys.argv, sys.argv[1:]):
    if a == "run": now += float(b)
    if a == "ctl": patch = now
    if a == "midi" and b == "90": note = now
    if a == "wav": t = np.arange(round(now * 48000)) / 48000; sf.write(b, np.where(t > note - 1e-6, t - patch, 0), 48000, subtype="FLOAT")
""")
        host.chmod(0o755)
        x, _ = ours("monok78", {"attack": 0.01}, "60:.2", host=host)
        assert x[0, 0] > 0.25 and abs(x[0, 0] - SETTLE) < 1e-3 and abs(len(x) / 48000 - 0.7) < 1e-3, (x[0], len(x))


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
        case ["whistle", *parts]:
            for p in parts:
                whistle(p, *part(p))
        case ["pulse", *parts]:
            for p in parts:
                pulse(p, *part(p))
        case ["noise", *parts] if parts:
            noise(f"{parts[0]} and {len(parts) - 1} more" if len(parts) > 1 else parts[0], [part(p) for p in parts])
        case ["louder", plain, accent]:
            louder(part(plain), part(accent))
        case ["render", synth, patch, phrase, file]:
            sf.write(file, *ours(synth, json.loads(patch if patch.lstrip().startswith("{") else Path(patch).read_text()), phrase), subtype="FLOAT")
        case ["self-test"]:
            self_test()
        case _:
            sys.exit(__doc__)
