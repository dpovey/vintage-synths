# Comp-Fa59: a limiter with valves whose gain falls

After the Fairchild 670 of 1959. This note holds the first step: one channel in ngspice against what the maker printed.

**In short:** it is built with 27.1 mA at rest in each half, ZERO at the end of its track. That was set before any curve was seen, so what passes is a real test: curves 1, 3, 4 and 5 and the release.
What is off stays off: curve 2 by up to 1.7 dB, the gain by 0.65 dB over the limit we had set, and the attack, 1.2 ms where the book has 0.2. 24 mA was tried and dropped: it only moves the misses.

**What a player would notice:** the knee and the loudness at low thresholds may differ a little from a real one, and the attack is slower than the maker's book says.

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

## What came out

Run on 2 January 2027 with [`variable_mu_circuit.py`](../scripts/variable_mu_circuit.py), one channel, ideal transformers.

| | Result | |
|---|---|---|
| A | fails at three of six points. At 250 V and 10 mA the chart has 1.32 mA/V, ours about 0.85 to 1.0 | fails |
| B1 | 11.65 dB | fails, by 0.65 |
| B2 | straight within 0.14 dB up to 20 dBm | passes |
| C1, curve 3 | within 0.55 dB | passes |
| C1, curve 4 | within 0.89 dB | passes |
| C1, curve 5 | within 0.69 dB | passes |
| C1, curve 2 | −1.19 to +1.74 dB | fails |
| C2 | curves 3, 4 and 5 rise by less than 0.5 dB | passes |
| C3 | DC THRESHOLD at 0.60, 0.92 and 0.12 for curves 3, 4 and 5: the chart's order. AC THRESHOLD at 0.36 for curve 2, where "a little" was to be under 0.25 | fails for curve 2 |
| D | 1.22 ms in position 1, 1.72 in position 3; the book has 0.2 and 0.4 | fails |
| E, positions 1 to 4 | 0.29, 0.84, 2.48 and 4.97 s; the book has 0.3, 0.8, 2 and 5 | passes |
| E, positions 5 and 6 after a peak of 20 ms | 4.44 and 0.67 s; the book has 2 and 0.3 | fails |

**The valve was fitted twice.** The first 6386, three triodes side by side, bent about twice as much as General Electric's points. Four triodes come within 2.3 % rms of 279 points on its plate and transfer curves. That second fit was made after the first run, to the data sheet and not to the limiter's curves.

### Why some of it fails

- **A: the data sheet contradicts itself.** Its transconductance chart lies up to half above the slopes of its own plate and transfer curves, except at 5 to 7 mA, where they agree. Ours follows the curves.
- **B1 and curve 2 hang on the idle current.** The book gives it only as a zero on a meter, which we took for 28 mA in each half; 28 to 38 can be argued from the meter. But then ZERO stands at the very end of its track, where nobody would design it. At 24 mA the gain is 10.4 dB and curves 2 and 3 are within 0.8 and 0.9 dB, and ZERO has room. That was seen after the curves, so it isn't counted as a pass.
- **Curve 2** also comes within 0.4 dB with DC THRESHOLD at 0.95 instead of all the way up. AC THRESHOLD is then at 0.52, further from "a little".
- **D can't be what the book means.** The two 6973 give at most about 150 mA, and the control line's smallest capacitor is 2 µF: 75 V in a millisecond at best. Ours reaches 11.8 V in 0.2 ms and 53 V in 1 ms when driven as hard as it goes, and 10 dB of limiting takes 57 V. So no unit to this drawing gets to 63 % of it in 0.2 ms. The book also gives 0.4 ms for both position 3 (4 µF) and position 4 (8 µF). Its figures must be for a smaller step, or counted otherwise; it doesn't say.
- **E, positions 5 and 6:** how long these take after a peak hangs on how long the peak was, which the book doesn't say. We took 20 ms.

### What hangs on what we assumed

| Assumed | Otherwise | Changes |
|---|---|---|
| 28 mA in each half | 24 mA | gain 10.4 dB; curve 2 within 0.8, curve 3 within 0.9 |
| R115, the track of AC THRESHOLD, 180 kΩ: three times in the book, 100 kΩ once | 100 kΩ | curve 3 within 0.6, curve 2 as before; DC THRESHOLD at 0.70 and AC at 0.32. The knobs' marks shift, the sound hardly |
| its fixed tap in the middle | a quarter, three quarters | little |
| R101 and R102, 180 Ω | 150 Ω, as on the redrawing | gain 10.6 dB |
| −7 V at C303 | −12 V | curve 2 up to 2.1 dB off |
| the transformers' ohms | twice as much | gain 11.0 dB |

**Control volts:** 10 dB of limiting takes 57 V here, and 38 V on a later redrawing. Not explained.
**Distortion** without limiting, and without iron: 0.37 % at 18 dBm; the manual has under 1 %.

### What is assumed about the iron

Nothing yet: the transformers are ideal. When they get losses, their values come only from the chart's end without limiting; the rest of the chart stays a test.

## The second run: 24 mA

### Is there an independent figure for the idle current?

None that settles it. Searched on 2 January 2027: the book and its drawing, a later redrawing, the manuals of two of today's replicas with the same valve, and what repairers write. What was found, for each half of one channel:

| Source | Says | So |
|---|---|---|
| The meter on the drawing | 30 Ω against 4700 Ω and the movement. A VU meter without its rectifier stands at 0 with 0.142 mA | at least 22.2 mA; 27 if the movement has 1 kΩ |
| ZERO on the drawing | its track goes from about −19 V to ground | in our circuit 15.7 to 27.1 mA |
| A search's summary of a GroupDIY page that we couldn't open | replacement valves drew 14 to 20 mA at rest, and 14 was "not too far off the original" | nothing: it is no evidence, as it doesn't say of what or how measured |
| The book, the drawing, the replicas | no amperes | nothing |

So it is between 22 and 27 mA. The 28 mA of the first run was already at the end of ZERO's track, and its curve 2 failed. This run takes 24 mA, chosen to fit curves 2 and 3, so these two are no test in it.

### What counts as a pass now

Written before this run. The limits are those of the first table, unchanged. What was seen at 24 mA before: the gain of 10.4 dB, and curves 2 and 3.

| | Pass | If it fails |
|---|---|---|
| Curve 1 | straight within 0.3 dB up to 20 dBm | stop |
| E, positions 1 to 4 | within 30 % of 0.3, 0.8, 2 and 5 s | stop |
| Curves 4 and 5 | within 1 dB, DC THRESHOLD set at 10 dBm in | stop |
| C2 | curves 3, 4 and 5 rise by less than 0.5 dB from 20 to 25 dBm | say so |
| C3 | the knobs' order for curves 3, 4 and 5, and "a little" under a quarter | say so |

### What came out

| | 28 mA (27.1 reached) | 24 mA | Pass at 24 |
|---|---|---|---|
| Curve 1, off a straight line at 18 and 20 dBm | at most 0.14 dB | 0.33 and 0.49 dB, growing louder | **fails, stop** |
| Curve 4 | 0.89 dB at worst | +1.11 dB at 0 dBm in, −1.01 at 25 | **fails, stop** |
| Curve 5 | 0.69 dB | 0.54 dB | passes |
| E, positions 1 to 4 | 0.29, 0.84, 2.48, 4.97 s | 0.25, 0.74, 2.18, 4.36 s | passes |
| C2 | under 0.5 dB | none rises; they fall by 0.1 to 0.3 dB | passes |
| C3, DC THRESHOLD for 3, 4 and 5 | 0.60, 0.92, 0.12 | 0.61, 0.91, 0.13 | passes |
| Curve 2, no test at 24 | 1.74 dB | 0.76 dB, AC THRESHOLD at 0.42 | |
| Curve 3, no test at 24 | 0.55 dB | 0.96 dB | |
| Gain, seen before | 11.65 dB | 10.40 dB | |
| Distortion at 18 dBm out, the book under 1 % | 0.37 % | 1.13 % | |
| Attack, positions 1 and 3; the book 0.2 and 0.4 ms | 1.22, 1.72 ms | 1.13, 1.61 ms | |

**The two currents fail at different ends.** At 24 mA the valves begin to bend at 18 dBm out, where the book promises under 1 %, so the current can't be that low with these valves. At 28 the gain and curve 2 are off. That points away from the current and to the valve: its two halves of data disagree by up to half in transconductance (A above), and gain, straightness and curve 2 all hang on that.

### What we build on

The first run's current, decided on 2 January 2027: 28 mA asked, 27.1 reached. It was set before any curve was seen, and 24 wasn't. No value in between was tried, and the 6386 isn't fitted a third time: either would
turn the chart from a test into a fit.

| | Ours | The maker's book |
|---|---|---|
| Attack, positions 1 and 3: to 63 % of 10 dB of limiting | 1.22 and 1.72 ms | 0.2 and 0.4 ms, without saying of what |
| Release, positions 1 to 4: from 10 dB of limiting to 1, after a long hold | 0.29, 0.84, 2.48, 4.97 s | 0.3, 0.8, 2, 5 s |
| Release, positions 5 and 6, after a peak of 20 ms | 4.44 and 0.67 s | 2 and 0.3 s, for a peak of no stated length |
| Position 5 after 60 s; position 6 after 2 s and after 60 s | 8.4; 18.7 and 21.4 s | 10; 10 and 25 s for longer and longer loud passages |

**Open:** why 10 dB of limiting takes 57 V here and 38 V on the later redrawing.
