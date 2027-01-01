# Drum-K66: the plan

Based on the Korg Mini Pops 7 (MP-7, 1966). This is the plan; the result replaces it.

- **Source:** Korg's over-all circuit diagram of the MP-7, one sheet, read twice. Lists: `circuits/drumk66`. Typed again for ngspice: `scripts/drumk66_circuits.py`.
- **Blocks:** seven voices that ring (bass drum, conga, two bongos, claves, rim shot, cow bell); six that let noise through and the quijada, all on one line of emitters, so solved as one circuit;
  seven gates; the quijada's and the guiro's pairs of transistors that switch each other; the noise's amplifier; BALANCE and the preamplifier.
- **Not in any source:** the coils' losses (100 ohms a henry for all), how loud the noise is, the transistors' gains, how the trimmers stood.
- **Left out:** the mains supply, the lamps, the clock's flip-flops and the matrix, whose rhythms are Korg's. Ours are our own.
