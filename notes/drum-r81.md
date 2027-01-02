# Drum-R81: how it is made

A drum machine based on the Roland TR-606 of 1981. Its seven drums, the mixer and the output amplifier are solved from Roland's drawing; the patterns are our own.
All drums agree with the drawing in ngspice within 0.4 dB in loudness. Against a recording of one unit their pitches are within 8 %, an accented bass drum 9, and those made of noise or metal within 2.1 dB rms in thirds of an octave.
**Only the length of the pulse that strikes them was read from that recording.** The other numbers are the drawing's, or are [assumed](#what-the-drawing-doesnt-settle).
How to use it is in the [manual](../plugins/drumr81/README.md).
Diagram: [drum-r81-flow.html](drum-r81-flow.html); select a box for what the original does there and what ours does.

## Sources

| Source | Gives |
|---|---|
| Roland, [TR-606 service notes, 6 January 1982](https://archive.org/details/roland-tr-606-service-notes-jan.-6-1982-600-dpi) | every circuit: the trigger on page 4, the voices on 5, and on 8 how the noise's trimmer is set |
| [Roland's own list of its drum machines](https://articles.roland.com/?p=10196) | the year, 1981 |
| [A set of samples on Aminet](https://aminet.net/package/mods/smpl/tr-606), taken with an Akai S3000XL in 1998 without effects, says its uploader | one unit's drums, plain and accented. Who recorded them isn't known and no licence is given, so they were measured and nothing of them is here |

## The drums

| Part | What is solved |
|---|---|
| Trigger | one pulse for all drums, 3.8 V for a plain step; an accent makes it 4.1 to 14.3 V by ACCENT. Two transistors let it through to each drum whose data line is up |
| Bass drum | two op-amps, each with a bridged T, a network that makes it ring: at 60 and 129 Hz, together |
| Snare | one such op-amp, a little sharp while it is loud, and noise that an envelope lets through a transistor |
| Toms | one op-amp each. They share an envelope that makes them sharp at first, and a little low noise |
| Metal | six oscillators of logic inverters, summed, through two filters at about 3.5 and 7 kHz |
| Cymbal | both bands, each chopped by a transistor with an envelope of its own: the low one lasts, the high one is quick at first |
| Hi-hats | the high band, chopped by one of two envelopes, and one amplifier for both |
| Mixer | the five level knobs, VOLUME and the output's op-amp |

Each drum is solved alone into what the mixer is to it, and the mixer then adds their currents.

**A stroke softer than the original's** has a copy of the circuit for itself, turned down behind it, so it neither quietens what still rings nor is drowned by it (F-2045). Each circuit is there four times.
A stroke within half a decibel of what rings goes into the same copy, as on the original, where every stroke of a drum meets what the last one left. All plain and accented strokes do. With all four ringing, the weakest gives way, but never a stroke that has just begun (F-2046).
A closed hi-hat ends an open one in any copy, as if they shared its capacitor C42. With FINE in live playing, or at a host's rate of 88.2 kHz and more, there are two copies, not four; a bounce has all.

**How the open hi-hat ends.** A stroke empties a capacitor, C41. Every tick of the tempo's clock, 48 to a beat, puts a little charge back through a diode, and when enough has gathered the sound is shut off. So it lasts a beat, fast or slow. A closed stroke shuts it at once.
Ours counts no ticks: each one brings its charge, and the circuit does the rest. The clock also runs while the pattern stands still.

| Tempo | Stopped clock | 60 | 120 | 240 |
|---|---|---|---|---|
| The open hi-hat falls by 30 dB in | 930 ms | 790 ms | 460 ms | 255 ms |

## What the drawing doesn't settle

| Question | The sources | Ours | Why |
|---|---|---|---|
| How long is the trigger? | the processor's program makes it, and isn't printed | 1.17 ms | in the recorded bass drum the wave has a kink there, where the pulse ends (F-1866) |
| How much does a clock tick bring? | the clock's parts and thresholds | 0.78 nC, calculated: 2.9 microseconds of what 15 k lets through from 4.2 V | the inverter's thresholds vary between chips: typical ones give 0.58 to 0.83 nC, the ends of the data sheet's range 0.4 to 1.3 (`drumr81_circuits.py clock`, F-2016) |
| From what volts does the logic work? | 5 V in the supply's drawing; the chips would also run from the batteries' 5.9 | 5 V | with 5.9 a plain stroke has 4.7 V, not 3.8, and ACCENT at its lowest would hardly differ from it: 4.7, not 4.1. At half and full it is the same. The recorded strokes and Roland's own levels fit 5 V better (`drumr81_circuits.py supply`) |
| Which metal? | R226 was 330 k, and 680 k from serial number 148400 on "for better CY sound" | 680 k | it is Roland's own correction. Six tones: 203, 246, 308, 367, 440 and 627 Hz |
| How loud is the noise? | trimmer TM3 is set for 130 mV | 130 mV | page 8 |
| Gain of the transistors | types only | 300 | usual for these |
| What do the headphones take? | their amplifier hangs on VOLUME as well | its input alone: 2.2 uF, 33 k, and the 15 k that the LA4140's data sheet gives | it makes the jack 1.2 to 1.3 dB quieter with VOLUME at three quarters (F-2047) |
| How do the knobs turn? | ohms only | levels evenly, VOLUME like an audio pot | assumed |
| R203 or R303? | the schematic prints one, the board the other | the same resistor | its neighbours are numbered 30x |

**Simpler than the drawing:** the noise is random numbers through the noise circuit's one low-pass, not a junction that hisses. The six oscillators are square waves at the calculated pitches, and the clock's tick is a fixed charge.
**Left out:** the processor with its pattern memory and tap writing, the trigger sockets, sync, what the headphones' amplifier does behind its input, and the supply, whose volts are taken as printed.

## Where the code is

| Part | File |
|---|---|
| The parts | [`circuits/drumr81`](../circuits/drumr81), one list for each circuit |
| Drums, metal, mixer | [`kit.rs`](../plugins/drumr81/src/kit.rs) and the files in `kit/` |
| Keys, strokes, pattern, clock | [`voice.rs`](../plugins/drumr81/src/voice.rs) |
| Panel | [`four.rs`](../crates/synth-panel/src/draw/machines/four.rs) |

## What was checked

By the tests in `plugins/drumr81/src`, `plugins/drumr81/checks.sh` and [`drumr81_circuits.py`](../scripts/drumr81_circuits.py).

### Against ngspice

One stroke of each, at 192 kHz, from a netlist typed from the service notes before our lists were written, with a tone in place of noise and metal. What is soldered to what is the same in both (`drumr81_circuits.py parts`).

| | What differs, in dB below the sound: plain, accented | Louder by | In its middle third |
|---|---|---|---|
| Bass drum | 38.9, 39.8 | +0.06, +0.03 dB | +0.08, +0.05 dB |
| Snare | 34.3, 31.3 | +0.05, +0.05 dB | +0.08, +0.04 dB |
| Hi tom | 31.4, 32.9 | 0.00, +0.01 dB | -0.09, +0.06 dB |
| Low tom | 26.3, 25.5 | -0.06, -0.13 dB | +0.09, +0.05 dB |
| Open hi-hat | 26.9, 26.6 | -0.16, -0.19 dB | -0.17, -0.20 dB |
| Closed hi-hat | 25.4, 25.0 | -0.27, -0.31 dB | -0.51, -0.52 dB |
| Cymbal | 22.5, 22.4 | -0.02, -0.10 dB | -0.01, -0.09 dB |

The test in the plug-in compares every 41st sample only, and has 0.36 dB where this table has 0.27.

### Against a recording

Nothing but the trigger's length was taken from these files (`drumr81_circuits.py recording FOLDER`).

| Rings | Recorded: pitch, and the time to fall to a third | Ours |
|---|---|---|
| Bass drum, both tones | 56 Hz, 37 ms; 138 Hz, 8 ms | 60 Hz, 37 ms; 134 Hz, 9 ms |
| Low tom | 146 Hz, 46 ms | 153 Hz, 51 ms |
| Hi tom | 208 Hz, 32 ms | 205 Hz, 36 ms |

| Hisses or rings like metal | Ours less the recorded in thirds of an octave | To 10, 20 and 30 dB down: recorded | Ours |
|---|---|---|---|
| Snare, plain | 1.2 dB rms | 25, 50, 75 ms | 35, 60, 85 ms |
| accented | 1.4 dB | the same | the same |
| Cymbal, plain | 2.1 dB | 35, 165, 530 ms | 35, 230, 780 ms |
| accented | 2.1 dB | 40, 200, 550 ms | 35, 230, 935 ms |
| Open hi-hat, plain | 0.6 dB | 295, 825, 1105 ms | 225, 605, 910 ms |
| accented | 0.5 dB | 325, 865, 1140 ms | 230, 610, 1000 ms |
| Closed hi-hat, plain | 1.3 dB | 30, 45, 60 ms | 20, 35, 50 ms |
| accented | 0.8 dB | 25, 40, 65 ms | 20, 35, 50 ms |

Only thirds within 20 dB of the loudest count, from 200 Hz to 12.7 kHz. Usual tolerances explain the pitches.
**ACCENT stands at its lowest here.** Where it stood in the recording isn't known, but there an accented stroke dies away as a plain one does, and ours only does that with ACCENT down.
**What is left:** the cymbal's tail lasts about half as long again as that unit's, plain and accented. Ours does what the drawing does in ngspice.

### Against Roland's levels

Page 1 gives the output from peak to peak, VOLUME full and the levels in the middle: 2 V with ACCENT at its lowest, 6 V at its highest. Ours as it comes out (`drumr81_circuits.py level`), nothing was set by it:

| ACCENT | Bass drum | Snare | Low tom | Hi tom | Cymbal | Open hi-hat | Closed hi-hat |
|---|---|---|---|---|---|---|---|
| lowest, V | 1.5 | 2.4 | 1.5 | 1.5 | 2.4 | 1.0 | 1.3 |
| highest, V | 3.6 | 7.7 | 4.2 | 4.8 | 7.3 | 3.8 | 3.3 |

### What could throw it off

- **A soft stroke beside one that rings,** of the same drum or its neighbour, 10 to 300 ms before, at velocities of 3 to 50: each is as loud as by itself within 0.1 dB over its first 5 and 50 ms, and what rings within 0.3.
- **A plain stroke beside an accented one** shares its circuit, and is up to 4.8 dB off what it is by itself. That is the original's: two hi-hats, for one, hang on one amplifier.
- **A stroke at all notes off,** in the same sample or up to 3 ms later, is whole, and what sounded still fades.
- **Strokes** of any strength after any other, knobs that jump and noise far too loud: every sample had an answer.
- **Hosts from 44.1 to 384 kHz** play each drum as loud as at 48, within 0.63 dB. At 8 and 22 kHz the metal loses its top.
- **Finer steps:** at 48 kHz the circuits are solved at 96, with FINE at 192. Against 384 the cymbal lacks 2.5 dB in the third of an octave at 16 kHz and 1.2 at 13, with FINE 0.5; the closed hi-hat 1.2 at 13 kHz, with FINE 0.4. All else is within 0.9 dB.
- **Another computer:** a stroke a billionth harder changes no drum by more than a ten-millionth of its height, so the last digit, which differs between kinds of processor, can't be heard.
- **Silence:** each drum comes to rest, the last within 5.3 s.
- **ACCENT** at half makes an accent 4 to 6 dB louder than at its lowest, and full up 8 to 13.

**One thing that was wrong:** the capacitor that holds the toms' envelope, C303, is filled within one step. The trapezoidal rule overshot to 18.6 V of 15, which made the low tom up to 0.55 dB louder at some rates. It is stepped by a rule that only follows (F-1869).

### What it costs

In % of a core at 48 kHz: the least of three runs of the plug-in with `scripts/cost.py`, with millions of instructions a second behind it.

| Nothing sounding | Silver Commuter | Waltz for Robots, the dearest patch | Every drum eight times a second |
|---|---|---|---|
| 0.2 (30) | 11.7 (1,672) | 15.5 (2,166) | 21.9 (3,039) |

Played by hand, where hardly two strokes are as loud, it takes more: a beat on four drums 18 %, and all seven on every sixteenth at 120, which keeps all four copies ringing, 45; with FINE, which then has two copies, 52 (F-2046).
By the wall's clock (the test `cost`), every drum on every step takes 21 %, and with FINE 35. The hi-hats and the cymbal are the dearest, at 6 to 7 each; the bass drum takes 1.4.

**Not done:** nobody has listened to it, and it hasn't been opened in Logic.
