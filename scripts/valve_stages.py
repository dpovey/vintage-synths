# /// script
# dependencies = ["numpy"]
# ///
"""One valve of each kind as an amplifier, in ngspice: the numbers that `crates/synth-dsp/src/solver/valves.rs` is tested against, and the valves against the points
that they were fitted to, read off General Electric's data sheets. Other scripts take the valves from here. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/valve_stages.py            the numbers for the test
  uv run scripts/valve_stages.py sheets     each valve's current beside the data sheet's, in milliamperes
"""
import sys
import numpy as np
import spice

# amperes, amplification, volts over which it opens, offset, power: fitted to General Electric's data sheets
AX7, BH7, AQ5 = (1.1935e-3, 98.794, .3037, .4648, 1.4534), (1.496e-3, 17.474, 1.4703, 0, 1.4707), (1.203e-3, 8.4525, 1.002, 0, 1.3364)

def soft(x, volts):
    """ln(1 + e^(x / volts)) * volts, for ngspice."""
    return f"(({x})/{volts} > 40 ? ({x}) : {volts}*ln(1+exp(({x})/{volts})))"
def triode(name, p, g, k, of, times=1, ohms=2000, koren=False):
    """`koren`: Norman Koren's equation and values of a 12AX7 in its place, from normankoren.com/Audio/Tubemodspice_article.html."""
    size, mu, volts, more, power = of
    amps = f"{times * size}*{soft(f'v({g},{k})+v({p},{k})/{mu}+{more}', volts)}^{power}"
    if koren: amps = f"{times * 2 / 1060}*(max(v({p},{k}),1e-3)/600*{soft(f'600*(1/100+v({g},{k})/sqrt(300+v({p},{k})^2))', 1)})^1.4"
    return f"B{name} {p} {k} I={amps}\nBg{name} {g} {k} I={times / ohms}*{soft(f'v({g},{k})', .1)}\n"
def pentode(name, p, g, s, k, of, share=.09, knee=(1.1e-3, 15, 4)):
    """What the cathode gives goes to the plate but for `share`, and less where the plate is within `knee` volts of the cathode: the screen has the rest."""
    size, mu, volts, more, power = of
    whole = f"{size}*{soft(f'v({g},{k})+v({s},{k})/{mu}+{more}', volts)}^{power}"
    return f"""B{name} {p} {k} I={whole}
Bs{name} {s} {k} I={share}*{whole}
Bk{name} {s} {p} I={knee[0]}*{soft(f'{knee[1]}-v({p},{k})', knee[2])}
Bg{name} {g} {k} I={1 / 1000}*{soft(f'v({g},{k})', .3)}
"""

STAGES = {"12AX7A": (220e3, 1500, lambda: triode("1", "p", "g", "k", AX7)), "12BH7A": (10e3, 1000, lambda: triode("1", "p", "g", "k", BH7, ohms=1000)),
          "6AQ5A": (22e3, 1000, lambda: "Rs v s 220k\nCs s 0 1u\n" + pentode("1", "p", "g", "s", "k", AQ5))}
def net(which, source=""):
    load, bias, valve = STAGES[which]
    return f"* a stage\nVs v 0 275\nVi in 0 DC 0 {source}\nR1 in g 10k\nR2 v p {load}\nR3 k 0 {bias}\nC1 k 0 50u\n{valve()}"
def stage(which, volts):
    got = spice.run(net(which, f"SIN(0 {volts} 1000)"), "tran 2u 1.02 1 2u", "v(p)")
    t = np.linspace(1, 1.02, 10000, endpoint=False)
    y = np.interp(t, got[:, 0], got[:, 1])
    return [spice.part(y, 1000 * (n + 1), 500e3) for n in range(5)]
def test():
    jobs = [("12AX7A", .1), ("12AX7A", 3), ("12BH7A", 1), ("12BH7A", 12), ("6AQ5A", 1), ("6AQ5A", 10), ("6AQ5A", 30)]
    still = {w: spice.run(net(w), "op", "v(p)")[0][-1] for w in STAGES}
    for (which, volts), y in zip(jobs, spice.together(stage, jobs)): print(f'        ("{which}", {volts:.1f}, {still[which]:.3f}, [{", ".join(f"{x:.4f}" for x in y)}]),')

# plate (a pentode's screen), grid, milliamperes
SHEETS = {"12AX7A": (AX7, [(300, -3.5, .17), (300, -3, .55), (300, -2.5, 1.2), (300, -2, 2.12), (300, -1.5, 3.25), (250, -2.5, .45), (250, -2, 1.2), (250, -1.5, 2.1), (250, -1, 3.25), (200, -2.5, .13), (200, -2, .5), (200, -1.5, 1.2),
                           (200, -1, 2.15), (200, -.5, 3.3), (150, -2, .1), (150, -1.5, .5), (150, -1, 1.2), (150, -.5, 2.15), (150, 0, 3.25), (100, -1.5, .09), (100, -1, .47), (100, -.5, 1.2), (100, 0, 2.07), (50, -.5, .45), (50, 0, 1.2)]),
          "12BH7A": (BH7, [(25, 0, 3), (50, 0, 8.3), (75, 0, 16), (100, 0, 24.3), (75, -5, .3), (100, -5, 2.5), (125, -5, 5.3), (150, -5, 9), (175, -5, 14.3), (200, -5, 21.5), (150, -10, .7), (175, -10, 2.5), (200, -10, 5)]),
          "6AQ5A": (AQ5, [(50, 0, 14), (50, -5, 1.5), (100, 0, 34), (100, -5, 14), (100, -10, 3.3)])}
def sheets():
    for name, ((amperes, gain, soft, early, power), points) in SHEETS.items():
        print(name, "plate or screen V, grid V, sheet, ours")
        for plate, grid, sheet in points: print(f"  {plate:4} {grid:5} {sheet:6} {1e3 * amperes * (soft * np.logaddexp(0, (grid + plate / gain + early) / soft)) ** power:6.2f}")

if __name__ == "__main__": [globals()[x]() for x in sys.argv[1:] or ["test"]]
