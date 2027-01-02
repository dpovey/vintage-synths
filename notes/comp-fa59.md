# Comp-Fa59: how it is made

An effect plug-in based on the Fairchild 670, a stereo limiter whose sound goes through valves that amplify less the further their grids are pulled down. How to use it is in the [manual](../plugins/compfa59/README.md).
The name: Fa for Fairchild, 59 for December 1959, the date of its book and drawing.
Diagram: [comp-fa59-flow.html](comp-fa59-flow.html); select a box for what the original does and what ours does.

**In short:** it is built with 27.1 mA at rest in each half of a channel, ZERO at the end of its track. That was set before any curve was seen, so what passes is a real test: curves 1, 3, 4 and 5 and the release.
What is off stays off: curve 2 by up to 1.8 dB, the gain by 0.66 dB over the limit we had set, and the attack, 1.2 ms where the book has 0.2. 24 mA was tried and dropped: it only moves the misses.

**What a player would notice:** the knee and the loudness at low thresholds may differ a little from a real one, and the attack is slower than the maker's book says.

The circuit's parts are in [`circuits/compfa59`](../circuits/compfa59/), the sound is [`variable.rs`](../crates/synth-dsp/src/fx/variable.rs) with `variable_circuit.rs`.

## Sources

| Source | What it gives |
|---|---|
| [The maker's book of the 670](https://archive.org/details/JL10878), December 1959 | drawing A-96039 with the parts, five printed curves, the times, what its adjustments do, a photo of the front |
| [A later redrawing](https://archive.org/details/JL10881) | a few other values, and 38 V for 10 dB of limiting |
| [Sowter's replacements](https://www.sowter.co.uk/acatalog/VINTAGE-COMPRESSOR-TRANSFORMERS-A-to-K.html) for its four transformers | their turns. The drawing has only pins and colours |
| General Electric's sheet of the 6386, and sheets of the 6973 and 12BH7 | the curves that the valves are fitted to |

None of these may go into this repository, so they are only described.

## The circuit

- **INPUT GAIN** is an attenuator in front of everything. The mode switch then passes left and right on, or their sum and difference.
- **The sound path** is four 6386 side by side in push-pull, between two transformers. Nothing else amplifies it. The control line goes to all grids alike: pulled down, the valves give less, and as both halves do so alike, the pull itself isn't heard.
- **THRESHOLD** takes its share of what comes out, through a third transformer.
- **The control amplifier** makes that loud: a 12AX7, a 12BH7 and two 6973, a power amplifier with its transformer, whose only load is four rectifiers and the control line. **DC THRESHOLD** is the bias of its first valve, which lets through only what is louder.
- **TIME CONSTANT** chooses what hangs on the control line: capacitors that the rectifiers charge, and resistors that let them go.
- **The meter** shows the current of the eight halves.

## Decisions

| Question | Choice | Why |
|---|---|---|
| One circuit or two? | the sound path, then the control amplifier; what goes back arrives a step late, drawn on by one step | each alone is solved exactly, at half the work. ngspice, which has them as one, gives the same within 0.1 dB |
| How fast does it run? | twice 44.1 or 48 kHz, a higher rate as it is | 96 and 384 kHz differ by 0.3 dB at most while high tones are limited |
| THRESHOLD and DC THRESHOLD as it opens? | 9 and 6 | DC THRESHOLD at 6 is the maker's curve 3, to which units left the factory; 9 begins to limit at the usual level, −18 dB |
| INPUT GAIN before or behind the matrix? | before | the front in the book says CHANNEL A and B at these knobs, and LATERAL and VERTICAL at the others |
| GANG? | ours, in as it opens | on a stereo track both sides mostly want the same settings. It joins the knobs and not the control lines, as the original has no such link |
| L-R or LAT-VERT as it opens? | L-R | the simpler to understand. The book recommends the other for making records |
| METERING, BAL and ZERO? | left out | they adjust valves that age |
| Digital full scale? | a sine of +22 dBu | as Comp-Te62 and Eq-Pu61 |
| On the effects board of every synth? | no, a plug-in only | as [Wah-Du82](wah-du82.md#decisions), and for its cost |

## What the solver learned

These are in `steps.rs`, which most of our circuits use:

- **What cancels is gone at every rate.** A coil's ends cancel each other in the sums of other parts. That came to exactly 0 at some sample rates and to a last digit at others, so that one written code didn't serve them all.
- **What goes to and fro is held again.** A hard sample is solved with every part held back at first. Once let go, a few went to and fro between the same places until their rounds were over. Now all are held again after 40 rounds. In noise with every knob jumping 2 to 17 samples in 61,000 were missed, and now none.

- **What is shut needn't be solved for.** The slow way now leaves out parts that carry next to nothing and works them out afterwards, and when both sides ask the same, as with a sound in the middle, one answer serves both. That nearly halves the dearest moments (F-2008). Once the sides have differed, each asks for itself again until a rest or a reset, even if the sound is back in the middle: what their capacitors hold is no longer the same to the last digit.
  Each circuit has to ask for it, with `saves_rounds`: so far this one. The breadboard judges a circuit's cost with both sides alike, and would take it for half of what it is.

Of all other circuits only Drum-K66's noises got other code, without two sums that were only rounding. The sound of most is the same to the bit, among them all 42 patches of Desk-E71 and Grid-E71. Others differ by less than anybody hears: Drum-K66, Comp-Ad72, Phase-Se68 and Filter-Ma74 by −160 dB or less, Flange-An79 by −140, Comp-Ur70 by −147, Bass-R81 by −159 and Drum-R78 by −182 at most (F-2010).
Only Filter-Ma74, driven 10 dB over full scale with its knobs up, drifts away from what it played before: it is chaotic there, and any last digit does that (F-2006).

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
- **B1, the gain, hangs on an assumed ratio.** With 1:7 in the input transformer instead of 1:9 it is 9.5 dB, which passes, and curves 2 and 3 stay as they are. We keep 1:9: Sowter's replacement has it, and its 600 Ω to 50 kΩ says the same. For 1:7 there is only the pass itself. The book's way of setting up also has about 10 dB at unity, so 1:9 may well be too much.
- **Curve 2 isn't explained.** It stays 1.6 to 2.4 dB off with every ratio tried in three of the transformers.
- **Both also move with the idle current.** The book gives it only as a zero on a meter, which we took for 28 mA in each half; 28 to 38 can be argued from the meter. But then ZERO stands at the very end of its track, where nobody would design it. At 24 mA the gain is 10.4 dB and curves 2 and 3 are within 0.8 and 0.9 dB, and ZERO has room. That was seen after the curves, so it isn't counted as a pass.
- **Curve 2** also comes within 0.4 dB with DC THRESHOLD at 0.95 instead of all the way up. AC THRESHOLD is then at 0.52, further from "a little".
- **D can't be what the book means.** The two 6973 give at most about 150 mA, and the control line's smallest capacitor is 2 µF: 75 V in a millisecond at best. Ours reaches 11.8 V in 0.2 ms and 53 V in 1 ms when driven as hard as it goes, and 10 dB of limiting takes 57 V. The output transformer's turns don't explain it: from 3:1 to 10:1 the attack is 1.1 to 2.3 ms, and with the 6973's screens at 240 V 1.1.
  A later redrawing has 0.1 µF for that capacitor, C109, and then it is 0.14 ms. But everything would also let go some 20 times too fast, where with 2 µF the book's release times come out: so 2 µF is right. Nor is the book's figure one for small steps: 1 dB more takes 1.1, 2.3 and 3.2 ms in positions 1, 3 and 4.
  What does hold: after 0.2 ms ours has turned the sound down by 1.6 to 2 dB. The book doesn't say what its figure counts, and gives 0.4 ms for both position 3 (4 µF) and position 4 (8 µF).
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

**Control volts:** 10 dB of limiting takes 57 V here, and 38 V on a later redrawing. The gap is about the 19 V that the cathodes stand at, so the 38 may be counted from another place. It doesn't say.
**Distortion** without limiting, and without iron: 0.37 % at 18 dBm; the manual has under 1 %.

### What is assumed about the iron

The drawing has only pins and colours, so all of it is assumed, and nothing was moved to fit a curve:

- **The turns:** those of Sowter's replacements, 1:9, 9:1, 1:17, and 4:1 with 9.5:1 for the control amplifier's.

- **The coils' henries and ohms:** usual ones for transformers of their kind and size.
- **Where the iron of the input and output transformers runs out:** 1.2 dB above +27 dBm, where the book has the unit clip, at 40 Hz, the lowest tone that it promises. The distance is that of Eq-Pu61's output transformer, and so is the shape of the curve.
- **The two transformers of the control amplifier** have no such iron. Only the control line hears them.

With it, and without limiting: −0.20 dB at 40 Hz, −0.70 at 20 and −0.03 at 15 kHz, against the 1 dB that the book promises from 40 Hz to 15 kHz. Distortion at +18 dBm is 0.30 % at 40 Hz and 0.45 at 1 kHz, and 0.67 at 1 kHz
with 10 dB of limiting at +12 dBm; the book says under 1 for both.

### The whole table once more, with the iron

Run once on 2 January 2027, by the plug-in's own engine, with the limits unchanged.

| | Without iron, ngspice | With iron | |
|---|---|---|---|
| B1, gain | 11.65 dB | 11.66 dB | fails, by 0.66 |
| B2, curve 1 | within 0.14 dB | within 0.14 dB | passes |
| C1, curve 2 | −1.19 to +1.74 dB | −1.18 to +1.83 dB | fails |
| C1, curve 3 | within 0.55 dB | within 0.50 dB | passes |
| C1, curve 4 | within 0.89 dB | within 0.84 dB | passes |
| C1, curve 5 | within 0.69 dB | within 0.69 dB | passes |
| C3, DC THRESHOLD for curves 3, 4 and 5 | 0.60, 0.92, 0.12 | 0.60, 0.92, 0.12 | passes |
| D, attack | 1.22 and 1.72 ms | 1.22 and 1.69 ms | fails |
| E, positions 1 to 4 | 0.29, 0.84, 2.48, 4.97 s | 0.29, 0.84, 2.46, 4.92 s | passes |
| E, positions 5 and 6 after 20 ms | 4.44 and 0.67 s | 4.34 and 0.55 s | fails |

The iron changes no verdict: what failed without it fails with it.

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

**The two currents fail at different ends.** At 24 mA the valves begin to bend at 18 dBm out, where the book promises under 1 %, so the current can't be that low with these valves. At 28 the gain and curve 2 are off. The gain is the input transformer's assumed ratio (above). Curve 2 may be the valve, whose two halves of data disagree by up to half in transconductance (A above), but that isn't shown.

### What we build on

The first run's current, decided on 2 January 2027: 28 mA asked, 27.1 reached. It was set before any curve was seen, and 24 wasn't. No value in between was tried, and the 6386 isn't fitted a third time: either would
turn the chart from a test into a fit.

| | Ours | The maker's book |
|---|---|---|
| Attack, positions 1 and 3: to 63 % of 10 dB of limiting | 1.22 and 1.72 ms | 0.2 and 0.4 ms, without saying of what |
| Release, positions 1 to 4: from 10 dB of limiting to 1, after a long hold | 0.29, 0.84, 2.48, 4.97 s | 0.3, 0.8, 2, 5 s |
| Release, positions 5 and 6, after a peak of 20 ms | 4.44 and 0.67 s | 2 and 0.3 s, for a peak of no stated length |
| Position 5 after 60 s; position 6 after 2 s and after 60 s | 8.4; 18.7 and 21.4 s | 10; 10 and 25 s for longer and longer loud passages |

**Open:** curve 2, and what the book's attack counts.

## The plug-in against ngspice and itself

By `crates/synth-dsp/src/fx/variable_tests.rs`, `scripts/variable_mu_circuit.py` and the checks in `plugins/compfa59/checks.sh`. ngspice's netlist is typed apart from our lists, and has no iron.

| What | Result |
|---|---|
| 22 levels on curves 2 to 5 at 1 kHz | within 0.1 dB, the control line within 0.6 V, the distortion within a quarter of it |
| 40 and 100 Hz, limited by about 11 dB, and 40 Hz at +19.5 dBm without limiting | level within 0.1 dB, harmonics 2 to 5 within 0.1 dB |
| Attack at 1 and 3, release at all six | attack within 3 %; release within 1 % after a hold of 5 s or more, 18 % after one of 20 ms |
| Host rates of 8 to 384 kHz | within 0.1 dB at 100 Hz and 1 kHz, limited or not |
| Loud noise with every knob jumping | every sample solved; afterwards it plays as a new one |
| Folding, the worst of 11 steady tones at 44.1 kHz, against the tone | −37 dB limited by about 7 dB, −28 by about 12, both at 11 kHz; the other ten −59 and −46 or less. There the rectifiers' eighth harmonic comes back as 120 Hz |
| A microvolt more in loud noise | 135 dB down and gone: nothing howls |
| Blocks of 1 to 1024 samples; a pause with knobs turned in it; a pause with faint hiss | the same bits, and after it as a new one |
| The 6386 at seven points of General Electric's plate curves | within 0.07 mA |
| The output's sign | as the input's. The drawing has no dots at its coils, so the original's isn't known; read from top to top, it would turn the sound over |
| 56 resistors and capacitors of our lists | as in ngspice's netlist, by their names |
| A knob or a switch that jumps | no click |
| The demos' loudness | −19.5 LUFS for drums and bass and both settings, −20.3 for the voice and the voice limited |
| One core of an M5 Pro, in stereo | 9 to 11 % while nothing is turned down, 11 to 18 % for music, 34 to 44 % for noise of 6 dB over full scale, at 48 and 96 kHz |
| The dearest 64 samples, at a drum's stroke | 43 to 65 % of their time at 48 kHz, and 67 to 90 at 96; of 128 samples 41 to 60 and 55 to 67. The less where both sides are the same. In that noise up to 96 and 108 |

**The sound path isn't solved by hand.** It takes about half of what a quiet moment costs, and the valves' curves alone are three quarters of that: a version by hand needs them too. It would save a tenth of the whole, or a fifth if it also left shut grids out (F-2007).

**Do the tests notice a fault?** 49 were planted, one at a time: a part's value changed, or a line of the code wrong. They notice 47. Left out of what goes back, the first cathodes' volts or the drawn-on step move no level by more than 0.02 dB, the distortion by 0.2 points at most and the attack by 0.04 ms.

**Against recordings:** none. We found no recording of a real one together with its dry sound under a licence we can use.
