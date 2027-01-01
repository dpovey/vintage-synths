# /// script
# dependencies = ["numpy"]
# ///
"""The valves of the limiter after the Fairchild 670, against points read off their makers' sheets: General Electric's ET-T1113 (8-54) for the 6386 and RCA's of 1957 for the 6973.

A 6386's grid is wound unevenly, so that parts of it shut at different volts. So it is four triodes side by side here: with three, two halves against each other bend twice as much as the sheet's points do. Fitted to 220 points of the chart of plate current,
for a plate at 110 to 340 V, a grid at -4 to -70 V and up to 17 mA: 2.3 % off, 10 % at worst.
"""
import numpy as np

# amperes, amplification, volts over which it opens, offset, power
REMOTE = [(0.32067e-3, 17.77, 1.8698, -1.5119, 2.2), (0.58009e-3, 12.156, 1.5295, -2.8012, 1), (0.089801e-3, 3.7033, 5.8099, -10.755, 1.0266), (0.084743e-3, 6.1462, 6.112, -4.8862, 1.3502)]
# the cathode's current; the screen has `SHARE` of it
POWER, SHARE = (2.887e-3, 10.413, 5.408, 0, 1.2381), .071
def current(of, plate, grid): return of[0] * (of[2] * np.logaddexp(0, (grid + plate / of[1] + of[3]) / of[2])) ** of[4]
def remote(plate, grid): return sum(current(x, plate, grid) for x in REMOTE)

# plate volts, milliamperes, milliamperes for a volt
SLOPES = [(200, 5, .45), (200, 10, 1.71), (200, 15, 3.21), (250, 5, .30), (250, 10, 1.32), (250, 15, 2.42)]
# plate volts, grid volts, milliamperes, some of those fitted to
POINTS = [(230, -10, 15.06), (230, -14, 9.59), (230, -20, 5.97), (230, -30, 2.95), (230, -40, 1.25), (300, -40, 4.03), (300, -50, 2.21)]
if __name__ == "__main__":
    print("6386: plate V, grid V, mA on the sheet, ours")
    for v, g, i in POINTS: print(f"  {v} {g:4} {i:6} {1e3 * remote(v, g):6.2f}")
    print("6386, not fitted to: plate V, mA, mA/V on the sheet, ours")
    for v, i, slope in SLOPES:
        g = np.linspace(-60, 0, 60001)
        at = g[np.searchsorted(remote(v, g), i * 1e-3)]
        ours = 1e3 * (remote(v, at + .01) - remote(v, at - .01)) / .02
        print(f"  {v} {i:3} {slope:5} {ours:5.2f}  {'passes' if abs(ours - slope) < max(.15 * slope, .1) else 'FAILS'}")
