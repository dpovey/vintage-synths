# /// script
# dependencies = ["numpy"]
# ///
"""The two capacitors that stand for the charge in a flip-flop's transistors in Organ-Vo66's generator cards: our solver's transistors hold none.
ngspice solves the first two flip-flops of a card with its transistors as scripts/organ_circuit.py has them, and then with transistors that hold nothing and
fixed capacitors instead, over a grid. Needs ngspice; about a minute a card.

  uv run scripts/organ_charge.py shape [CARD ...]    the first flip-flop's collectors and bases over its cycle
  uv run scripts/organ_charge.py margin [CARD ...]   how many cycles of the oscillator go into one of the sixth's, 64 if none skips a pulse, at higher and higher supplies
"""
import sys
import numpy as np
import organ_circuit as o
from organ_circuit import HENRIES, REST

def fixed(b, c, i, be, bc): return (f"Cbe{b}{i} {b}{i} 0 {be}p\n" if be else "") + (f"Cbc{b}{i} {b}{i} {c}{i} {bc}p\n" if bc else "")
def turn(n, be=0, bc=0, **kw):
    net = o.card(n, HENRIES[n], vibrato=f"DC {REST}", dividers=2, **kw)
    for i in (1, 2):
        for b, c in (("g", "d"), ("f", "e")):
            net += fixed(b, c, i, be, bc)
    d = o.run(net, "tran 0.1u 10m 8.7m 0.05u uic", "v(k2) v(d1) v(e1) v(f1) v(g1)", 120)
    t, k2, y = d[:, 0], d[:, 1], d[:, 2:].T
    def rises(y): i = np.flatnonzero((y[:-1] < 2) & (y[1:] >= 2)); return t[i] + (2 - y[i]) / (y[i + 1] - y[i]) * (t[i + 1] - t[i])
    top, first = rises(k2), rises(y[0])
    # from the oscillator's edge before the first collector rises, over two of its cycles
    start = top[top < first[1]][-1]; at = start + np.linspace(0, 2 * (top[-1] - top[0]) / (len(top) - 1), 4000, endpoint=False)
    edges = [float((rises(y[k])[np.searchsorted(rises(y[k]), start)] - start) * 1e6) for k in (0, 1)]
    return np.array([np.interp(at, t, v) for v in y]), edges, len(top) / len(first)

GRID = [(0, 0), (20, 0), (60, 0), (100, 0), (200, 0), (20, 6), (60, 6), (100, 6), (200, 6), (100, 12)]
def shape(n):
    cases = [dict(n=n)] + [dict(n=n, be=be, bc=bc, flops="") for be, bc in GRID]
    (want, edge, _), *all_ = o.many(lambda c: turn(**c), cases)
    print(f"{o.NOTES[n]}: with charge the collectors rise {edge[0]:.2f} and {edge[1]:.2f} us after the oscillator's edge")
    for (be, bc), (y, e, ratio) in zip(GRID, all_):
        off = np.sqrt(np.mean((y - want) ** 2, axis=1))
        print(f"  {be:3} pF to the emitter, {bc:2} to the collector: {e[0] - edge[0]:+.3f} {e[1] - edge[1]:+.3f} us; rms off {off[:2].mean():.4f} V at the collectors, {off[2:].mean():.4f} at the bases; halves {ratio:.2f}", flush=True)
def margin(n):
    def one(case):
        supply, caps = case
        net = o.card(n, HENRIES[n], vibrato=f"DC {REST * supply / o.SUPPLY}", supply=supply, flops=None if caps is None else "")
        if caps: net += "".join(fixed(b, c, i, *caps) for i in range(1, 7) for b, c in (("g", "d"), ("f", "e")))
        d = o.run(net, "tran 1u 60m 25m 1u uic", "v(k2) v(d6)", 60)
        return o.pitch(d[:, 0], d[:, 1]) / o.pitch(d[:, 0], d[:, 2])
    volts, caps = (7.5, 9, 10, 12), (None, (20, 6), (60, 6), (100, 6))
    counts = list(o.many(one, [(v, c) for c in caps for v in volts]))
    for i, c in enumerate(caps): print(f"{o.NOTES[n]}, {'with charge' if c is None else '%d and %d pF' % c:12}", ", ".join(f"{v} V: {counts[i * len(volts) + k]:.0f}" for k, v in enumerate(volts)), flush=True)

if __name__ == "__main__":
    for n in map(int, sys.argv[2:] or (6, 7)): dict(shape=shape, margin=margin)[sys.argv[1]](n)
