#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy", "scipy", "soundfile"]
# ///
"""The model of the Phase 45's stages and oscillator against recordings of a real one: single guitar notes, dry and through it, by `scripts/fxmatch.py fetch Phaser NOTE...`.

  scripts/phase45_recording.py FOLDER NOTE [NOTE ...]      a note is Bridge-6-3
  scripts/phase45_recording.py --doubts FOLDER NOTE...     other circuits than the drawn one, and other limits than WITHIN, fitted to the first five notes; then the other notes by that

Each partial is followed in both files. How much louder or softer it comes through at each moment is held against the two stages with a gate that moves as the oscillator's circuit
moves it at this speed. Free are: the corner below which the recording loses its lows, where in its turn each note starts and how much it was turned up or down; and, for all notes alike, what is asked: the lowest volts of the gates, how
far they move, and what the transistors conduct for a volt squared. It fits with each held as we play it, and with all free; then on every note by what the other notes gave.
For notes/phase-mx75.md.
"""
import sys
import numpy as np
from scipy import signal
from scipy.optimize import least_squares
import fxmatch_sound as sound
import phase45_circuit as pedal

HOP, STEPS, MOMENTS, HERTZ = 480, 256, 32, 1.92
# turns that differ by more dB than this say nothing at that moment
WITHIN = 2
# what `--doubts` changes: each stage's capacitor, how many stages there are, and what is beside a transistor
FARADS, STAGES, BESIDE = 47e-9, 2, 20e3

def tracks(dry, wet, rate, pitch):
    """Hertz of the dry sound's partials, seconds within a turn, and dB of the wet one over it at each: NaN where that can't be told. And the window that looked."""
    f = np.arange(1, int(6000 / pitch)) * pitch
    # strings are stiff: each partial is a little sharp, so where it really is
    size = 1 << 19; y = np.abs(np.fft.rfft(dry * np.hanning(len(dry)), size)); at = np.fft.rfftfreq(size, 1 / rate); stiff = 0
    found = []
    for n, x in enumerate(f, 1):
        near = np.flatnonzero(np.abs(at - x * np.sqrt(1 + stiff * n * n)) < .2 * pitch); hz = at[near[np.argmax(y[near])]]
        if n >= 4: stiff = .8 * stiff + .2 * max(0, ((hz / x) ** 2 - 1) / n ** 2)
        found.append(hz)
    f, w = np.array(found), np.hanning(int(3 / pitch * rate)); w /= w.sum()
    t = np.arange(len(dry)) / rate
    follow = lambda x: np.array([np.abs(signal.fftconvolve(x * np.exp(-2j * np.pi * hz * t), w, "same")[::HOP]) for hz in f])
    a, b = follow(dry), follow(wet); t = t[::HOP]
    keep = (t > .1) & (t < min(3.5, t[-1] - .1)); a, b, t = a[:, keep], b[:, keep], t[keep]
    y = 20 * np.log10(np.maximum(b, 1e-9) / np.maximum(a, 1e-9)); y[a < 3e-3 * a.max()] = np.nan
    # all turns laid over each other. Where they disagree, another string or hiss is heard, and it says nothing
    k = (t * HERTZ % 1 * MOMENTS).astype(int); m, spread = np.full((2, len(f), MOMENTS), np.nan)
    for n in range(MOMENTS):
        z = y[:, k == n]; ok = np.isfinite(z).sum(1) >= 3
        m[ok, n] = np.nanmedian(z[ok], 1); spread[ok, n] = np.nanstd(z[ok], axis=1)
    m[spread > WITHIN] = np.nan
    good = np.isfinite(m).sum(1) > .5 * MOMENTS
    return f[good], (np.arange(MOMENTS) + .5) / MOMENTS / HERTZ, m[good], w

def gates(hz):
    """One turn of the gates' volts above what shuts the transistors, at this speed, by the oscillator's circuit."""
    low, high = 0, 500e3
    for _ in range(12):
        ohms = np.sqrt(max(low, 100) * high); got = pedal.one_turn(ohms, steps=STEPS)
        if got[0] > hz: low = ohms
        else: high = ohms
    return got[0], ohms, got[2] + pedal.SHUT

def through(f, volts, beta, rate, w, hertz, corner):
    """What comes through at each frequency (rows) as the gates turn, seen through the same window: complex."""
    g = 2 * beta * np.maximum(volts, 0) + 1 / BESIDE
    s = 2j * np.pi * f[:, None] * FARADS / g
    # what the output's 47 nF meets in whatever recorded it
    y = .75 * (1 + ((s - 1) / (s + 1)) ** STAGES) / (1 - 1j * corner / f[:, None])
    # the window, in steps of a turn
    n = max(1, round(len(w) / rate * hertz * STEPS)); look = np.hanning(n + 2)[1:-1]; look /= look.sum()
    return np.fft.ifft(np.fft.fft(y, axis=1) * np.conj(np.fft.fft(np.roll(np.pad(look, (0, STEPS - n)), -(n // 2)))), axis=1)

FREE = "lowest", "moves", "beta", "corner"
def main(folder, *names, doubt=None):
    notes = []
    for name in names:
        (dry, wet), rate = sound.loads([f"{folder}/Clean-{name}.wav", f"{folder}/Phaser-{name}.wav"])
        by = sound.delay(dry, wet, rate)[0]; wet = np.nan_to_num(sound.shifted(wet, -by, len(dry)))
        string, fret = map(int, name.split("-")[1:]); pitch = 440 * 2 ** (([64, 59, 55, 50, 45, 40][string - 1] + fret - 69) / 12)
        size = 1 << 19; y = np.abs(np.fft.rfft(dry * np.hanning(len(dry)), size)); at = np.fft.rfftfreq(size, 1 / rate); near = np.abs(at - pitch) < .04 * pitch; pitch = at[near][np.argmax(y[near])]
        notes.append((name, *tracks(dry, wet, rate, pitch), rate))
    hertz = HERTZ
    got, ohms, shape = gates(hertz); own = [shape.min(), np.ptp(shape), pedal.BETA * 1e3, 330.]; shape = (shape - shape.min()) / np.ptp(shape)
    if doubt == 'mirrored': shape = shape[::-1]
    if doubt == 'cosine': shape = (1 - np.cos(2 * np.pi * np.arange(STEPS) / STEPS)) / 2
    if not doubt: print(f"the oscillator with {ohms / 1e3:.1f} k of the pot: {got:.3f} Hz, its gates from {own[0]:.3f} V above what shuts them, over {own[1]:.3f} V")
    def off(note, all3, start, gain):
        _, f, t, y, w, rate = note; lowest, moves, beta, corner = all3
        x = 20 * np.log10(np.abs(through(f, lowest + moves * shape, beta * 1e-3, rate, w, hertz, corner)) + 1e-4)
        at = (t * hertz + start) % 1 * STEPS; i = at.astype(int) % STEPS; part = at - np.floor(at)
        d = np.clip(x[:, i] * (1 - part) + x[:, (i + 1) % STEPS] * part, -28, None) + gain - np.clip(y, gain - 28, None)
        return np.where(np.isfinite(d), d, 0), np.isfinite(d)
    def place(note, all3):
        """How far off it is, where the note starts and how loud it is, by trying."""
        best = None
        for start in np.arange(0, 1, 1 / 24):
            d, use = off(note, all3, start, 0); gain = -np.median(d[use]); e = np.abs(off(note, all3, start, gain)[0]).sum() / use.sum()
            if best is None or e < best[0]: best = e, start, gain
        return best
    def fit(notes, free, held=None):
        base = np.array(held if held is not None else own, float)
        # a coarse look first, as the wrong valley is easily found: added to the lowest volts, and times the others
        tries = [np.array([low if "lowest" in free else base[0], base[1] * (m if "moves" in free else 1), base[2] * (b if "beta" in free else 1), base[3]])
                 for low in ((-.05, 0, .05, .1) if "lowest" in free else (0,)) for m in ((.6, 1) if "moves" in free else (1,)) for b in ((.35, .5, .7, 1, 1.4) if "beta" in free else (1,))]
        base = min(tries, key=lambda v: sum(place(n, v)[0] for n in notes)); places = np.array([[p[1], p[2]] for p in (place(n, base) for n in notes)])
        def own3(p): return [base[i] + .1 * p[free.index(n)] if n == "lowest" and n in free else base[i] * np.exp(p[free.index(n)]) if n in free else base[i] for i, n in enumerate(FREE)]
        def left(p):
            q = p[len(free):].reshape(-1, 2)
            return np.concatenate([(d / np.sqrt(use.sum())).ravel() for n, (s, g) in zip(notes, q) for d, use in [off(n, own3(p), s, g)]])
        found = least_squares(left, np.r_[np.zeros(len(free)), places.ravel()], loss="soft_l1", f_scale=.05, x_scale=np.r_[np.full(len(free), .2), np.tile([.05, 1], len(notes))], max_nfev=40)
        q = found.x[len(free):].reshape(-1, 2); rms = [np.sqrt((d ** 2).sum() / use.sum()) for n, (s, g) in zip(notes, q) for d, use in [off(n, own3(found.x), s, g)]]
        return own3(found.x), rms, q
    if doubt:
        # a filter that doesn't move has only its place to fit
        held, free = (own[:1] + [0.] + own[2:], ["lowest", "corner"]) if doubt == "still" else (None, ["lowest", "beta", "corner"])
        r = fit(notes[:5], free, held); others = fit(notes[5:], [], r[0])[1]
        return f"{np.mean(r[1]):.2f} dB off on five notes, {np.mean(others):.2f} on the others by what they gave; {r[0][0]:+.3f} V, {r[0][2]:.2f} mA/V2, {r[0][3]:.0f} Hz"
    say = lambda title, r: print(f"{title}: lowest {r[0][0]:.3f} V, moves {r[0][1]:.3f} V, {r[0][2]:.2f} mA/V2, {r[0][3]:.0f} Hz; dB rms off by note {np.round(r[1], 2).tolist()}")
    for n in notes: print(f"  {n[0]}: {len(n[1])} partials, {n[1][0]:.0f} to {n[1][-1]:.0f} Hz, move by {np.nanstd(n[3] - np.nanmean(n[3], 1, keepdims=True)):.1f} dB rms")
    say("as we play it", fit(notes, ["corner"]))
    say("the trimmer free", fit(notes, ["lowest", "corner"]))
    say("the trimmer and the transistors free", fit(notes, ["lowest", "beta", "corner"]))
    every = fit(notes, list(FREE)); say("all free", every)
    print("  notes start at", np.round(every[2][:, 0] % 1, 2).tolist(), "of a turn; dB louder", np.round(every[2][:, 1], 1).tolist())
    for n, (start, gain) in zip(notes[:4:3], every[2][:4:3]):
        print(f"  {n[0]}, dB at every second of {MOMENTS} moments: the recording, and the model")
        d, use = off(n, every[0], start, gain)
        for f, a, b in zip(n[1], n[3], d): print(f"  {f:6.0f}", " ".join(f"{x:5.0f}" for x in a[::2])); print("        ", " ".join(f"{x + max(y, gain - 28):5.0f}" for x, y in zip(b[::2], a[::2])))
    r = []
    for i, n in enumerate(notes):
        others = fit(notes[:i] + notes[i + 1:], ["lowest", "beta", "corner"]); r.append((np.round(others[0], 3).tolist(), round(fit([n], [], others[0])[1][0], 2)))
    print("each note by what the others gave (trimmer and transistors):", r)
    return notes, off, every, shape

def doubts(folder, *names):
    drawn = dict(WITHIN=WITHIN, FARADS=FARADS, STAGES=STAGES, BESIDE=BESIDE)
    jobs = [("as drawn", {}, "drawn"), ("22 nF, not 47", dict(FARADS=22e-9), "drawn"), ("33 nF", dict(FARADS=33e-9), "drawn"), ("100 nF", dict(FARADS=100e-9), "drawn"), ("four stages", dict(STAGES=4), "drawn"),
            ("nothing beside the transistors", dict(BESIDE=1e9), "drawn"), ("the sweep backwards", {}, "mirrored"), ("the sweep a cosine", {}, "cosine")]
    jobs += [(f"moments within {w} dB{', a filter that stands still' if how == 'still' else ''}", dict(WITHIN=w), how) for w in (1.5, 2, 3, 5, 1e9) for how in ("drawn", "still")]
    for title, other, how in jobs:
        globals().update(drawn | other); print(f"{title}: {main(folder, *names, doubt=how)}", flush=True)

if __name__ == "__main__": doubts(*sys.argv[2:]) if sys.argv[1] == "--doubts" else main(*sys.argv[1:])
