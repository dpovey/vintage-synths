# /// script
# dependencies = ["numpy", "scipy"]
# ///
"""How quickly a light sensor beside an LED follows it, fitted to the data sheet of the VTL5C3: the four curves of its page 2, read off by eye. The numbers of
`VTL5C3_2` in `crates/synth-dsp/src/led_cell.rs` are from here; notes/phase-mx76.md has the sources.

  uv run scripts/led_cell_fit.py
"""
import numpy as np
from scipy.optimize import least_squares

# milliseconds after the light goes on or off, and kilohms; the cell has been dark before, or lit for long
ON = {40: ((.2, 50), (.5, 18), (1, 6.6), (2, 2.9), (3, 1.75), (4, 1.33), (6, 1.05), (8, 1.0)), 10: ((.5, 130), (1, 52), (2, 19.5), (3, 10.5), (4, 7.0), (6, 4.0), (8, 3.0), (10, 2.55))}
OFF = {40: ((3, 3.7), (6.5, 10), (10, 21), (20, 92), (30, 190), (40, 290), (60, 470), (80, 640), (100, 900)), 10: ((3, 9), (5, 17), (10, 42), (20, 140), (30, 235), (40, 350), (60, 530), (80, 720), (97, 1000))}
RESTS = {40: 1000., 10: 400.}   # microsiemens that each ends at, or starts from: of the curves' own ends

def play(p, ma, on, ms):
    """Microsiemens, as `LedCell::step` has it: in the light as much more in every step as the LED's current says, up to where it rests; in the dark ever less, down to there."""
    build, loss, law = p
    dt, g, out = .01, 1e-3 if on else RESTS[ma], []
    for k in range(int(max(ms) / dt) + 2):
        out.append(g)
        g = min(g + dt * build * ma, RESTS[ma]) if on else g - dt * loss * g ** law
    return np.interp(ms, np.arange(len(out)) * dt, out)
def off_by(p):
    got = []
    for on, curves in ((1, ON), (0, OFF)):
        for ma, points in curves.items():
            ms, k = np.array(points).T
            got.append(np.log(play(p, ma, on, ms) * k / 1e3))
    return np.concatenate(got)
if __name__ == "__main__":
    fit = least_squares(off_by, [5, .016, 1.58])
    print("build %.3f uS a ms and mA, loss %.5f a ms, law %.3f" % tuple(fit.x))
    print("times what the sheet has:", np.exp(off_by(fit.x)).round(2))
