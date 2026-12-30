# /// script
# dependencies = ["numpy", "scipy", "numba", "soundfile"]
# ///
"""The TB-303's filter as its schematic draws it, transistor by transistor, to measure `synth_dsp::bass_filter` against.

It uses the solver of drumk79_circuits.py, which shares no code with ours: Ebers-Moll transistors, 1 us steps. It has both sides
of the ladder, base currents, and followers that load what drives them. It shares with ours the part values, the transistors' gain and the ladder's current for a
cutoff, and the Early voltage; the transistor that draws the ladder's current is an ideal one.

  cargo run --release -p synth-dsp --example bass_filter -- target/bass_filter
  uv run scripts/bass_filter_circuit.py target/bass_filter [case ...]     a case is a line of cases.txt there, by number
"""
import sys, pathlib
import numpy as np
import drumk79_circuits as circuits
BETA = 210; EARLY = 100.0
SR = 96000; TIMES = 10

def saw(t, hz, x):
    """Without aliasing: the same sum as in the example."""
    n = np.arange(1, 41)
    return x * sum(-2 / np.pi / k * np.sin(2 * np.pi * k * hz * t) for k in n)

def vcf(amps, knob, x, hz, secs):
    n = circuits.Net(); h = 1 / (SR * TIMES); B = dict(pnp=False, beta=BETA, early=EARLY)
    n.v('12', 12.0); n.v('5', 5.3333)
    drive = x * 2 * 0.02585 * 222.2 / 2.2
    n.v('saw', saw(np.arange(int(secs / h)) * h, hz, drive))
    # the ladder, a and b its two sides
    n.r('12', 'top', 10e3); n.c('top', '0', 10e-6)
    for s in 'ab': n.q('12', 'top', f'{s}4', **B)
    for i, c in zip((4, 3, 2, 1), (33e-9, 33e-9, 33e-9, 18e-9)): n.c(f'a{i}', f'b{i}', c)
    for i in (3, 2, 1):
        for s in 'ab': n.q(f'{s}{i+1}', f'{s}{i+1}', f'{s}{i}', **B)
    n.q('a1', 'plus', 'tail', **B); n.q('b1', 'minus', 'tail', **B)
    # what Q11 draws, so that the ladder gets `amps`: so high a voltage and resistor that it is a steady current
    n.v('deep', -1000.0); n.r('tail', 'deep', 1004.7 / amps * BETA / (BETA + 1))
    # the amplifier
    n.c('b4', 'ba', 0.1e-6); n.c('a4', 'bb', 0.1e-6)
    n.r('ba', 'bias', 100e3); n.r('bb', 'bias', 100e3); n.r('bias', '5', 10e3); n.c('bias', '0', 1e-6)
    n.r('bias', 'q20', 10e3); n.r('q20', '0', 10e3); n.q('pair', 'q20', 'e20', **B); n.r('e20', '0', 2.2e3)
    n.q('ca', 'ba', 'pair', **B); n.q('cb', 'bb', 'pair', **B); n.r('12', 'ca', 22e3); n.r('12', 'cb', 22e3)
    n.q('12', 'cb', 'e19', **B); n.r('e19', '0', 10e3); n.c('e19', 'out', 1e-6)
    # and the way back
    n.r('out', 'wiper', 50e3 * (1 - knob) + 10); n.r('wiper', '0', 50e3 * knob + 10)
    n.c('wiper', 'c15', 1e-6); n.r('c15', 'b18', 2.2e3); n.r('b18', 'c22', 100e3); n.r('c22', '5', 100e3); n.c('c22', '0', 1e-6)
    n.q('12', 'b18', 'e18', **B); n.r('e18', '0', 10e3); n.c('e18', 'c23', 1e-6); n.r('c23', 'minus', 10e3)
    n.r('minus', 'common', 2.2e3); n.r('common', '5', 2.2e3); n.c('common', '0', 10e-6)
    n.r('saw', 'c17', 220e3); n.c('c17', 'plus', 1e-6); n.r('plus', 'common', 2.2e3)
    return n.run(secs, ['out', 'cb'], h=h, settle=8.0)[:, ::TIMES]

if __name__ == '__main__':
    out = pathlib.Path(sys.argv[1])
    cases = [[float(x) for x in l.split()] for l in (out / 'cases.txt').read_text().splitlines()]
    for i in [int(x) for x in sys.argv[2:]] or range(len(cases)):
        cutoff, amps, knob, x, hz, secs = cases[i]
        want = vcf(amps, knob, x, hz, secs)[0].astype(float)
        got = np.fromfile(out / f'{i}.f64'); fine = np.fromfile(out / f'{i}.fine.f64'); formula = np.fromfile(out / f'{i}.formula.f64')
        np.save(out / f'{i}.npy', want)
        half = len(want) // 2; a = want[half:] - want[half:].mean()
        line = f'cutoff {cutoff:.0f} knob {knob} drive {x} saw {hz:.0f}: {np.sqrt((a*a).mean()):.3f} V;'
        for name, y in (('ours', got), ('ours, 4 x the rate', fine), ('formula', formula)):
            b = y[half:len(want)] - y[half:len(want)].mean(); g = (a @ b) / (b @ b)
            line += f' {name}: {-20*np.log10(g) if g > 0 else float('nan'):+.2f} dB, rest {20*np.log10(np.linalg.norm(a - g*b)/np.linalg.norm(a)):.1f} dB;'
        print(line, flush=True)
