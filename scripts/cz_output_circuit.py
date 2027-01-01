# /// script
# dependencies = ["numpy"]
# ///
"""The CZ-101's output in ngspice, from the held sample to the volume control: `plugins/digic84/src/output.rs` against the same parts typed a second time, with a real
transistor as the follower. notes/digi-c84.md has the sources. Needs `ngspice` on the path (brew install ngspice).

  uv run scripts/cz_output_circuit.py            the filter's curve, which the test in output.rs holds, and what the follower adds
"""
import numpy as np
from spice import db, part, run

# the supply and the follower's bias are not readable in the drawing: 5 V with the base at half of it
def net(source="AC 1"):
    return f"""* the output
.model q npn(IS=2e-14 BF=200)
Vcc vcc 0 5
Vbb vbb 0 2.5
Vi in 0 DC 0 {source}
R1 in a 3.3k
C1 a 0 2.2n
L1 a b 31.4m
C2 a b 1.1n
C3 b 0 4.03n
L2 b c 31.7m
C4 b c 1.5n
C5 c 0 4.44n
L3 c d 40.5m
C6 c d 311p
C7 d 0 2.81n
R2 d 0 3.3k
C8 d base 1u
R3 base vbb 220k
Q1 vcc base e q
R4 e 0 5.1k
C9 e out 3.3u
R5 out 0 10k"""

HZ = [5, 20, 100, 1000, 5000, 10000, 15000, 17000, 18000, 20000, 23000, 25000, 30000, 40000]
curve = run(net(), "ac dec 400 1 100k", "vdb(out) vp(out)")
print("curve:", ", ".join(f"({f}.0, {np.interp(f, curve[:, 0], curve[:, 1]):.2f})" for f in HZ))
turn = np.interp([900, 1100], curve[:, 0], np.unwrap(curve[:, 2]))
print(f"group delay at 1 kHz: {-(turn[1] - turn[0]) / (2 * np.pi * 200) * 1e6:.1f} us")
for volts in (0.5, 1.0):
    rate, hz = 1e6, 1000
    y = run(net(f"SIN(0 {volts} {hz})"), f"tran {1 / rate} 120m 100m {1 / rate}", "v(out)")
    t = np.arange(0.1, 0.12, 1 / rate)
    y = np.interp(t, y[:, 0], y[:, 1])
    parts = [part(y, hz * n, rate) for n in (1, 2, 3)]
    print(f"follower, {volts} V in: 2nd harmonic {db(parts[1] / parts[0]):.0f} dB, 3rd {db(parts[2] / parts[0]):.0f} dB")
