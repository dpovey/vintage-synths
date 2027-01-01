# /// script
# dependencies = ["numpy"]
# ///
"""The shape of a transformer's iron for `crates/synth-dsp/src/iron.rs`, fitted to CineMag's sheet of the CM-S217D, and from it the flux at which two other transformers run out (`full` in
circuits/types.txt), each from one distortion, which is assumed: see below.

  uv run scripts/iron_fit.py

Flux counts as a share of `full`. The current at that flux is the coil's own, less what the iron makes easier (a row of stops, which is Rayleigh's law with its loss), and more where it runs out.
"""
import numpy as np

STOPS, SOFTENS, END, POWER = 8, .8, .5, 9        # the last three are assumed
TAU = 2 * np.pi

def current(flux, loss):
    gives = SOFTENS / loss * np.geomspace(1 / 2 ** (STOPS - 1), 1, STOPS)
    stiff = loss * np.diff(np.concatenate([[0], gives]))
    at, last, out = np.zeros(STOPS), 0., np.zeros_like(flux)
    for i, b in enumerate(flux):
        at = np.clip(at + b - last, -gives, gives); last = b
        out[i] = b + (stiff * at).sum() - SOFTENS * b + END * b ** POWER
    return out
def third(peak, loss):
    """The third harmonic's share in the current, for a tone of flux."""
    n = 512
    f = abs(np.fft.rfft(current(peak * np.sin(TAU * np.arange(4 * n) / n), loss)[-n:]))
    return f[3] / f[1]
def between(low, high, right):
    """Where a rising function crosses 0, by ratios."""
    for _ in range(40):
        mid = (low * high) ** .5
        low, high = (mid, high) if right(mid) < 0 else (low, mid)
    return low

# The sheet: 600 ohms on both sides, 38.1 H, 0.1 % at 20 Hz and 0 dBu, which is 3.47 V over the plates' winding; and +20 dBm at most, which we take as 1.2 dB below `full`
henries, ohms, soft = 38.1, 571, 3.47 * 2 ** .5 / (TAU * 20)
full = soft * 10 ** ((20 + 1.2) / 20)
loss = between(.1, 8, lambda c: third(soft / full, c) - .001 * TAU * 20 * henries / ohms)
print(f"S-217-D: full={full:.4f}; LOSS = {loss:.3f}")
for dbm in (-20, -10, 0, 10, 20): print(f"  {dbm:+} dBm at 20 Hz: {100 * third(soft / full * 10 ** (dbm / 20), loss) * ohms / (TAU * 20 * henries):.3f} %")
# Assumed. A search engine's words on Triad's present sheets, which we could not open, are that the highest input level, +22 dBu for the HS-29 and +20 for the HS-56, is that for 1 % at 20 Hz and for 2 % at
# 10 Hz. Nothing says that the transformers of 1961 were the same. HS-29's henries are those of `eq_circuit.py henries`, HS-56's are assumed
for name, henries, ohms, volts, hertz, share in (("HS-29", 400, 1e4, 9.76, 20, .01), ("HS-56", 10, 300, 7.75, 10, .02)):
    peak = between(1e-3, 1, lambda b: third(b, loss) - share * TAU * hertz * henries / ohms)
    print(f"{name}: full={volts * 2 ** .5 / (TAU * hertz) / peak:.4f}")
