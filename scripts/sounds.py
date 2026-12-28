#!/usr/bin/env python3
"""Outside sounds for a synth that can be played by one: calculated here, so that no recording is needed or kept.

  scripts/sounds.py     writes target/sounds/guitar.wav and drums.wav, 48 kHz, mono; render.py does it for a patch that hears one

guitar: a plucked string (Karplus and Strong's: the pluck goes round a delay that dulls it), one note at a time, a phrase of our own.
drums: a bass drum, a snare drum and a closed hi-hat, two bars at 112 BPM.
"""
import array, functools, math, os, random, threading, wave
from pathlib import Path

SR = 48000
# MIDI note, how hard, seconds it sounds, seconds of rest
PHRASE = [(45, 1, .5, .08), (52, .5, .28, .05), (55, .6, .28, .05), (57, 1, .75, .15), (60, .8, .28, .04), (57, .6, .28, .04), (55, .5, .28, .04), (52, .9, .8, .2),
          (50, .5, .3, .05), (52, .7, .3, .05), (45, 1, 1.3, .3)]
FADE_S = .4
BEAT = 60 / 112
KICK, SNARE = (0, 1.5, 2.5, 4, 5.5, 6, 6.75), (1, 3, 5, 7)


def guitar():
    dice, out = random.Random(78), []
    for note, hard, on, off in PHRASE:
        period = SR / (440 * 2 ** ((note - 69) / 12))
        n = int(period - .5)   # the average of two neighbours is half a sample late, and the rest is read between them
        part = period - .5 - n
        # what a pickup hears of a string pulled aside at a fifth of its length: a pulse as wide; and the scrape of the pick
        burst = [(1.0 if i < period / 5 else 0.0) + .15 * dice.uniform(-1, 1) for i in range(n + 2)]
        for _ in range(4):
            burst = [.5 * (a + b) for a, b in zip(burst, burst[1:] + burst[:1])]
        mean = sum(burst) / len(burst)
        line, last = [hard * (b - mean) for b in burst], 0.0
        keep = math.exp(-period / SR / FADE_S)
        for i in range(int((on + off) * SR)):
            x = line[i % (n + 2)]
            a, b = line[(i + 2) % (n + 2)], line[(i + 1) % (n + 2)]
            late = a + part * (b - a)
            line[i % (n + 2)] = (keep if i < on * SR else .9) * .5 * (late + last)
            last = late
            out.append(x)
    return out


def drums():
    dice, out = random.Random(78), [0.0] * int(8 * BEAT * SR)

    def hit(beat, seconds, f):
        at = int(beat * BEAT * SR)
        for i in range(min(int(seconds * SR), len(out) - at)):
            out[at + i] += f(i / SR)

    for b in KICK:
        hit(b, .3, lambda t: math.sin(2 * math.pi * (48 * t + 2.6 * (1 - math.exp(-t / .022)))) * math.exp(-t / .09))
    for b in SNARE:
        hit(b, .25, lambda t: .45 * math.sin(2 * math.pi * 190 * t) * math.exp(-t / .05) + .5 * dice.uniform(-1, 1) * math.exp(-t / .06))
    for b in range(16):
        was = [0.0]

        def hat(t):
            x = dice.uniform(-1, 1)
            y, was[0] = x - was[0], x
            return .11 * y * math.exp(-t / .018)
        hit(b / 2, .1, hat)
    return out


lock = threading.Lock()


@functools.lru_cache
def written(name):
    samples = {"guitar": guitar, "drums": drums}[name]()
    top = .5 / max(map(abs, samples))
    to = Path("target/sounds", f"{name}.wav")
    to.parent.mkdir(parents=True, exist_ok=True)
    part = to.with_suffix(f".{os.getpid()}")
    with wave.open(str(part), "wb") as w:
        w.setparams((1, 2, SR, 0, "NONE", ""))
        w.writeframes(array.array("h", (round(32767 * top * x) for x in samples)).tobytes())
    part.replace(to)
    return str(to)


def sound(name):
    """The path of its file, which this makes once in a run."""
    with lock:
        return written(name)


if __name__ == "__main__":
    os.chdir(Path(__file__).resolve().parent.parent)
    print(sound("guitar"), sound("drums"))
