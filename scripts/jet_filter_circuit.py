# /// script
# dependencies = ["numpy", "numba"]
# ///
"""The Jupiter-8's filter as its drawing has it, to measure `synth_dsp::jet_filter` against.

Its equations are written out by hand here and stepped by Runge-Kutta at 32 times 96 kHz: no matrices, no rounds and no code shared with ours. It shares
with ours the part values and the picture of the chips: each amplifier a plain pair of transistors, the followers perfect.

  cargo run --release -p synth-dsp --example jet_filter -- target/jet_filter
  uv run scripts/jet_filter_circuit.py target/jet_filter       each case: how far apart the harmonics are, after two stages and after four
  uv run scripts/jet_filter_circuit.py resonance               how much has to go round for the figure in section 17 of the service notes
"""
import sys, pathlib
import numpy as np, numba as nb

SR = 96_000; TIMES = 32
PAIR = 0.0517
R, FOOT, C = 68e3, 560.0, 240e-12
CH, RH, FH = 680e-12, 150e3, 470.0

@nb.njit(cache=True)
def slopes(s, x, dx, A, H, B, d):
    """s: the high-pass's follower, the four capacitors, what C46 and C44 hold. d: their slopes."""
    h = s[0]
    d[0] = dx - H * np.tanh(h * FH / (FH + RH) / PAIR) / CH
    # into the resonance's two inputs
    ia = (h - s[5]) / (150e3 + 1 / (1 / 10e3 + 1 / 101.5e3))
    d[5] = ia / 0.1e-6
    plus = (h - s[5] - 150e3 * ia) * 1.5e3 / 101.5e3
    ib = (s[4] - s[6]) / 101.5e3
    d[6] = ib / 0.47e-6
    back = B * np.tanh((plus - 1.5e3 * ib) / PAIR)
    for i in range(4):
        if i == 0: v = (h / 150e3 + s[1] / R + back) / (1 / 150e3 + 1 / R + 1 / FOOT)
        else: v = (s[i] + s[i + 1]) / R / (2 / R + 1 / FOOT)
        d[1 + i] = -A * np.tanh(v / PAIR) / C

@nb.njit(cache=True)
def run(x, h, A, H, B):
    """x at twice as many places as there are steps, for the middles."""
    n = (len(x) - 1) // 2; s = np.zeros(7); k = np.zeros((4, 7)); y = np.zeros((n, 2))
    for i in range(n):
        x0, xm, x1 = x[2 * i], x[2 * i + 1], x[2 * i + 2]
        a, m, b = (4 * xm - 3 * x0 - x1) / h, (x1 - x0) / h, (3 * x1 + x0 - 4 * xm) / h
        slopes(s, x0, a, A, H, B, k[0]); slopes(s + h / 2 * k[0], xm, m, A, H, B, k[1])
        slopes(s + h / 2 * k[1], xm, m, A, H, B, k[2]); slopes(s + h * k[2], x1, b, A, H, B, k[3])
        s += h / 6 * (k[0] + 2 * k[1] + 2 * k[2] + k[3])
        y[i, 0] = s[2]; y[i, 1] = s[4]
    return y

def filtered(x, h, high, hz, back):
    # what a pair has to carry to turn at that pitch, and to send that much round
    A = 2 * np.pi * hz * C * PAIR * (2 + R / FOOT)
    H = 2 * np.pi * high * CH * PAIR * (FH + RH) / FH
    return run(x, h, A, H, back * PAIR * 101.5e3 / 1.5e3 / R)

def level(y, hz):
    """Of each harmonic below 15 kHz, over whole turns."""
    n = int(round(int(len(y) / SR * hz) * SR / hz)); y = y[-n:]; t = np.arange(n) / SR
    return np.array([abs(np.mean(y * np.exp(-2j * np.pi * k * hz * t))) * 2 for k in range(1, int(15e3 / hz))][:40])

def compare(out):
    for i, l in enumerate((out / 'cases.txt').read_text().splitlines()):
        high, hz, back, x, pitch, secs = map(float, l.split())
        n = int(secs * SR); h = 1 / (SR * TIMES); t = np.arange(2 * n * TIMES + 1) * h / 2; v = np.zeros(len(t))
        for k in range(1, 41): v -= x * 2 / np.pi / k * np.sin(2 * np.pi * k * pitch * t)
        want = filtered(v, h, high, hz, back)[TIMES - 1::TIMES]
        got = np.fromfile(out / f'{i}.f64').reshape(-1, 2)
        line = f'high {high:.0f} cutoff {hz:.0f} back {back} at {x} V, {pitch:.0f} Hz:'
        # ours may give the same sample a little earlier or later than Runge-Kutta counts it, so levels and not waves
        for k, name in enumerate(('two', 'four')):
            a, b = level(want[n // 2:, k], pitch), level(got[n // 2:, k], pitch)
            on = a > a.max() * 1e-3
            d = 20 * np.log10(b[on] / a[on])
            line += f'  {name}: {d[np.argmax(np.abs(d))]:+.2f} dB at worst of {on.sum()}, loudest {d[np.argmax(a[on])]:+.2f};'
        print(line, flush=True)

def resonance():
    """A square of 659 Hz with CUTOFF at 10: what the ringing has after the step and before the next, 8 to 2 in the figure."""
    h = 1 / (SR * TIMES); hz, pitch = 18_350.0, 659.3; half = int(round(SR * TIMES / pitch / 2))
    x = np.where(np.arange(24 * half + 1) // (2 * half) % 2 == 0, 5.0, -5.0)
    for back in np.arange(3.5, 3.96, 0.05):
        y = filtered(x, h, 0.5, hz, back)[:, 1][-2 * half:-half]
        turn = int(SR * TIMES / hz)
        # peak to peak in the second turn, after the step itself, and in the last
        first, last = np.ptp(y[turn:2 * turn + turn // 4]), np.ptp(y[-turn - turn // 4:])
        print(f'{back:.2f}: {first:.2f} V falls to {last:.2f}, {first / last:.1f} to 1')

if __name__ == '__main__':
    if sys.argv[1] == 'resonance': resonance()
    else: compare(pathlib.Path(sys.argv[1]))
