# /// script
# dependencies = ["numpy"]
# ///
"""The two capacitors that stand for the charge in a flip-flop's transistors in Organ-Vo66's generator cards: our solver's transistors hold none.
ngspice solves the first two flip-flops of a card with its transistors as scripts/organ_circuit.py has them, and then with transistors that hold nothing and
fixed capacitors instead, over a grid. What is compared is the first flip-flop's collectors and bases over its cycle. Needs ngspice; about two minutes.

  uv run scripts/organ_charge.py [CARD ...]
"""
import sys
import numpy as np
import organ_circuit as o
from organ_circuit import HENRIES, REST

def turn(n, be=0, bc=0, **kw):
    net = o.card(n, HENRIES[n], vibrato=f"DC {REST}", dividers=2, **kw)
    for i in (1, 2):
        for b, c in (("g", "d"), ("f", "e")):
            if be: net += f"Cbe{b}{i} {b}{i} 0 {be}p\n"
            if bc: net += f"Cbc{b}{i} {b}{i} {c}{i} {bc}p\n"
    d = o.run(net, "tran 0.1u 10m 8.7m 0.05u uic", "v(k2) v(d1) v(e1) v(f1) v(g1)", 120)
    t, k2, y = d[:, 0], d[:, 1], d[:, 2:].T
    def rises(y): i = np.flatnonzero((y[:-1] < 2) & (y[1:] >= 2)); return t[i] + (2 - y[i]) / (y[i + 1] - y[i]) * (t[i + 1] - t[i])
    top, first = rises(k2), rises(y[0])
    # from the oscillator's edge before the first collector rises, over two of its cycles
    start = top[top < first[1]][-1]; at = start + np.linspace(0, 2 * (top[-1] - top[0]) / (len(top) - 1), 4000, endpoint=False)
    edges = [float((rises(y[k])[np.searchsorted(rises(y[k]), start)] - start) * 1e6) for k in (0, 1)]
    return np.array([np.interp(at, t, v) for v in y]), edges, len(top) / len(first)

if __name__ == "__main__":
    grid = [(0, 0), (20, 0), (60, 0), (100, 0), (200, 0), (20, 6), (60, 6), (100, 6), (200, 6), (100, 12)]
    for n in map(int, sys.argv[1:] or (6, 7)):
        cases = [dict(n=n)] + [dict(n=n, be=be, bc=bc, flops="") for be, bc in grid]
        (want, edge, _), *all_ = o.many(lambda c: turn(**c), cases)
        print(f"{o.NOTES[n]}: with charge the collectors rise {edge[0]:.2f} and {edge[1]:.2f} us after the oscillator's edge")
        for (be, bc), (y, e, ratio) in zip(grid, all_):
            off = np.sqrt(np.mean((y - want) ** 2, axis=1))
            print(f"  {be:3} pF to the emitter, {bc:2} to the collector: {e[0] - edge[0]:+.3f} {e[1] - edge[1]:+.3f} us; rms off {off[:2].mean():.4f} V at the collectors, {off[2:].mean():.4f} at the bases; halves {ratio:.2f}", flush=True)
