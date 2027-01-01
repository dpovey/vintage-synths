# Comp-Fa59: a limiter with valves whose gain falls

After the Fairchild 670 of 1959. This note holds the first step: one channel in ngspice against what the maker printed. Nothing is built yet.

## What counts as a pass

Written before the first run of the circuit, on 2 January 2027. "Limiting" is how far the output is under what it would be without the control amplifier.

| | What is checked | Pass |
|---|---|---|
| A | The 6386's transconductance at 200 and 250 V and 5, 10 and 15 mA, which its values weren't fitted to, against General Electric's chart | within 15 % or 0.1 mA/V |
| B1 | Gain without limiting. The manual gives 7 dB, and elsewhere "approx. 10 dB attenuation" for a gain of one | 6 to 11 dB |
| B2 | Curve 1: a straight line up to 20 dBm out | within 0.3 dB |
| C1 | Curves 2 to 5, at each 5 dB of input from where they leave curve 1 up to 25 dBm | within 1 dB |
| C2 | How much curves 3, 4 and 5 still rise from 20 to 25 dBm in | under 0.5 dB |
| C3 | Where the knobs stand for it, against the words on the chart: curve 3, AC all the way up; 4, AC all the way up and DC a little down; 5, AC all the way up and DC a little up; 2, AC a little up and DC all the way up | the order holds, and "a little" is under a quarter of the way |
| D | Time to 63 % of the control voltage after a jump to 10 dB of limiting: 0.2 ms in positions 1, 2 and 6, 0.4 ms in 3, 4 and 5 | 0.1 to 0.4 ms, and 0.2 to 0.8 ms |
| E | Time from 10 dB of limiting to 1 dB: 0.3, 0.8, 2 and 5 s in positions 1 to 4; after a short peak 2 s in 5 and 0.3 s in 6 | within 30 % |

**One knob is set for each curve, at one point:** DC THRESHOLD for curves 3, 4 and 5 and AC THRESHOLD for curve 2, so that the output is the chart's with 10 dBm in. The other knob stays where
the chart's words have it. The input attenuator is set once, for curve 1. Nothing else may be changed to meet the table: what had to be assumed is listed in the script with its reason, and is
run again at other values to show what hangs on it.

Seen but no part of the pass: the control voltage at 10 dB of limiting (38 V, written on a later redrawing), and distortion, which needs the iron.
