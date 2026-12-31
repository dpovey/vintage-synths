# Phase-Se68: how it is made

An effect plug-in based on the Shin-ei Uni-Vibe, the pulsing phaser of the late 1960s: four stages, one lamp, and notches that aren't evenly spaced. How to use it is in the [manual](../plugins/phasese68/README.md).
The name: Se for Shin-ei, 68 for the year of its manual. Diagram: [phase-se68-flow.html](phase-se68-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Darabundit, Wedelich and Bischoff, [Digital Grey Box Model of the Uni-Vibe](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf), DAFx-19, CC BY 3.0: "the paper" | one unit's gains, capacitors and range of each light sensor (table 1); one sensor's movement at 4 Hz (figure 8); noise through the pedal (figure 9) |
| R. G. Keen, [The Technology of the Univibe](http://www.geofex.com/Article_Folders/univibe/univtech.htm), 1998 | drawings of every section, with the values that the paper's own drawing leaves out |
| General Guitar Gadgets' [Neo-Vibe](https://generalguitargadgets.com/effects-projects/modulationecho/univibe/), a clone after Keen's drawings: its build document | a parts list, and the voltages that a built one has |
| Photographs of the pedal and its foot control, among them [one of the EMP Museum's](https://commons.wikimedia.org/wiki/File:Shin-ei_Uni-Vibe_%281968%29,_Jimi_Hendrix,_EMP_Museum.jpg) | the panel: what is where, its colours and its lettering. The artwork is ours |

The paper's authors measured each sensor at 14 speeds and 11 intensities and stored 640 curves made from that. Those aren't published, so ours is a model fitted to what is.

## The circuit

The sound goes through the circuit itself, solved part by part at each step: ten transistors, the resistors and capacitors around them, and the four sensors. The parts are in
[`throb_circuit.rs`](../crates/synth-dsp/src/fx/throb_circuit.rs), and [the circuit solver](circuit-solver.md) does the rest. The lamp, the sensors and the oscillator are models.

| Part | Values | Ours |
|---|---|---|
| Preamp | three transistors in one loop. From the jack to the first stage the sound gets 2.5 times as loud | the circuit |
| Four stages, each a capacitor against a light sensor | 0.015 µF, 0.22 µF, 470 pF, 0.0047 µF; 1 µF and 4.7 k in series with the sensor | the circuit. The two sides of a stage aren't equally loud: 0.98 to 1.00 by way of the sensor, 1.08 to 1.12 by way of the capacitor |
| Clipping | the transistors run out of volts, one side sooner; Keen puts the limit at about 3.4 V | what the circuit does. At full scale the second and third harmonics are 28 and 29 dB below a tone in VIBRATO; at half of it, 50 and 62 |
| Oscillator | three 1 µF capacitors, a double 100 k pedal; up to 7.6 Hz. It gets stronger as it gets faster | a sine from 0.87 Hz, which is calculated from Keen's parts, to the measured 7.6. How much stronger it gets isn't published; the fit found it. INTENSITY moves the original's rate a little, which ours leaves out |
| Lamp | 28 V, 40 mA; "almost dark to very bright in almost-flashes" | a hot wire: it warms by the power in it, cools by what it shines, and its light grows steeply with its heat |
| Light sensors | 6 k to 4 M, each different; quick to light, slow to dark | light sets charges free, and they find each other ever more slowly as they get fewer. One law for all four, with each sensor's own speed, dark value and least resistance |
| Output | CHORUS: dry and wet through 100 k each. VIBRATO: wet alone, through 47 k with 220 k to ground | the circuit, with the volume's 100 k on it: VIBRATO is 1 dB below CHORUS with both sides in step |

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The resistor between the preamp's two emitters | Keen's text: 3.9 k. His drawing and the Neo-Vibe's parts list: 3.3 k | 3.3 k | the first stage's capacitor side was measured 1.10 times as loud as its sensor side. The circuit gives 1.08 with 3.3 k and 0.96 with 3.9 k |
| Why a stage's two sides aren't equally loud | the paper measured it, 1.10 to 1.15 between them, and has no reason | the circuit does it by itself: 1.08 to 1.14 | the 100 k and 47 k that set each base's voltage hang on the emitter through 1 µF and load it, and not the collector. So the measured gains aren't put in any more: they check the circuit |
| Which stage has the 470 pF | Keen's drawing: the last. The paper, and Keen's text: the third | the third | the sensors were measured in the paper's order. Exchanging the two moves the notches by 3 % at most |
| The supply of the sound's half | Keen 16 V, the Neo-Vibe 15 V, the paper 17 V | 16 V | the other values are Keen's. It decides only how loud a sound may be before it clips, by 3 to 9 % a volt |
| The transistors | Keen: 2SC539 and 2SC828 | one kind, with a gain of 300 | from 100 to 500 a stage's two sides change by 1.2 % at most |
| The voltages at rest | the Neo-Vibe's drawing: 10.9 V at a stage's collector, 4.1 at its emitter, 6.1 and 5.4 in the last | 11.4, 3.7, 6.0 and 5.4 at its 15 V | the last stage agrees. The others are 0.5 V off, not explained: that drawing has 4.1 V at a base and at its emitter, and both can't be right |
| How fast the oscillator goes | calculated from Keen's drawing 4.3 Hz, measured 7.6 | 7.6 Hz | the measured unit decides. See [the oscillator](#the-oscillator) |
| The paper's equation 20 | lacks a factor, the tan() of the corner | not used | as printed the stages are 86 dB too loud at 1 kHz, with the sensors at their mean and at 48 kHz |

### The oscillator

Ours is a sine from 0.87 to 7.6 Hz whose strength was fitted. The drawing calculated transistor by transistor (`vibe_circuit.py oscillator`) goes from 0.86 to 4.3 Hz. The paper's speeds come from the oscillator's own signal, so 7.6 Hz is no miscount.

Of the changes tried, **one part explains both ends: 2.2 k in place of the 4.7 k beside each half of the pedal gives 0.86 to 7.8 Hz.** Smaller capacitors reach 7.6 Hz but start at 1.5; another supply or other transistors change little.
So the measured unit may have had other resistors there, or the drawing is wrong; nothing we have seen says which. Ours has no circuit there yet; if it gets one, 2.2 k is the value that gives the measured speed.

## Where the notches are

From the whole circuit in ngspice with [`vibe_circuit.py`](../scripts/vibe_circuit.py), in CHORUS, with all four sensors at the ends of their measured ranges:

| Lamp | Lower notch | Upper notch |
|---|---|---|
| Dark | 22 Hz | 95 Hz |
| Sensors at their mean | 24 Hz | 437 Hz |
| Bright | 168 Hz | 9.5 kHz |

So for most of a sweep only one notch is heard, and in the dark only a bass has something for it. The second comes in from below as the lamp flashes. In the paper's plot of a real unit, at INTENSITY 7 and not at the end, the upper one peaks at 6 to 8 kHz, read by eye.
The formula in the paper, which leaves out what loads each base, puts the notch at the mean at 412 Hz ([`vibe_notches.py`](../scripts/vibe_notches.py)). The lamp and the sensors below were fitted with that formula.
Mean or bright, the upper notch is 16 to 17 dB deep and not bottomless, because a stage's two sides aren't equally loud. The same inequality lifts the wet sound by about 3 dB at the top, and the 1 µF capacitors cut its bass when the lamp is bright: at 50 Hz it is about 3 dB below the dry sound.
That is the throb.

## The lamp and the sensors

The values were found by [`vibe_lamp.py`](../scripts/vibe_lamp.py), which moves them until the model agrees with table 1, figure 8 and the highest point of figure 9. The rest of figure 9 was kept out, to check with.

| | Measured on the real unit | Ours |
|---|---|---|
| Sensor 1, least and most | 12.7 k, 2.79 M | 17.9 k, 3.01 M |
| Sensor 2 | 6.9 k, 2.59 M | 6.9 k, 2.36 M |
| Sensor 3 | 7.7 k, 3.32 M | 7.6 k, 3.36 M |
| Sensor 4 | 6.2 k, 4.16 M | 6.0 k, 3.58 M |
| Figure 8: sensor 1 at 4 Hz, the most it reaches at INTENSITY 3 to 10 | 0.53 to 1.20 M | within 5 % |
| The same at INTENSITY 2 | 0.34 M | 13 % more |
| The same: when it passes four values as it falls, and as it rises | | about 2/64 of a turn too soon; within 1.3/64 |
| Figure 9: the upper notch's highest point at 2 Hz and INTENSITY 7 | 6.9 kHz | 5.7 kHz; 5.6 through the circuit |
| **Not fitted:** when that notch passes 627, 1186, 2725 and 3792 Hz, before and after its highest point | | on the way up 2.3 to 2.6/64 of a turn too late, on the way down within 1.2/64 |

- **INTENSITY's scale is our reading of the paper.** Its text gives the knob the marks 1 to 9 with a minimum and a maximum, and figure 8 runs from 1 to 10. Its 640 curves are ten intensities at 64 speeds, and it used the minimum to measure the noise; so we take 10 for the maximum, and the numbers here are those on the panel.
- **A first version failed its check.** Fitted to table 1 and figure 8 alone, with all of figure 9 kept out, the notch got up to 2.6 kHz, not 6.9. It has since had a least resistance for each sensor and an oscillator strength that is fitted and not guessed, and the notch's highest point is part of the fit.
  So that point no longer tests anything, and only the timing does.
- **Nothing fitted says that these are the real unit's physical values.** From other starting points the fit ends elsewhere, about as well (`--fit 1` and `--fit 2`). They are plausible for cadmium sulphide: light of 630 nm, and conductance that grows as the light to the power 0.61.
- **The oscillator's strength** at the slowest speed is 0.57 of that at the fastest. Calculated from Keen's drawing it would be about 0.3.
- **The least certain part is the speeds between.** Figure 8 is one sensor at 4 Hz and figure 9 is at 2 Hz. The recording below adds 1.4 Hz. Elsewhere only the ends in table 1 hold the model.

## Decisions

| Question | Choice | Why |
|---|---|---|
| The circuit, or formulas for what it does? | the circuit | its parts are known, and so nothing about the stages' loudness or clipping has to be measured or chosen. It costs about 6 % of a core where the formulas took 1 |
| Measured curves or a model of the lamp? | a model | the curves aren't published, and a model serves the LA-2A and the Mu-Tron III next |
| How is it fitted? | to table 1, figure 8 and the highest point of figure 9; when its notch is where is kept aside to check it | what a fit was made from can't test it |
| At what rate does it run? | double the host's, with plain steps | at 48 kHz the third stage's corner reaches 27 kHz, more than a filter there can have. At double rate the highest notch is 3 % low |
| How does it get to double rate and back? | through half-band filters of all-pass sections, and the dry sound with it | their delay is short, so it plays live; and dry and wet must be turned alike, or CHORUS would cut in other places |
| Mono or stereo? | both sides through the same lamp | as Phase-Cm74: the picture stays still. The original is mono |
| Which controls? | SPEED, INTENSITY, VOLUME, CHORUS or VIBRATO, CANCEL | the original's, with its foot pedal on the panel for SPEED |
| Speed in time with the song? | not in the first version | the original has none. It would be ours, and marked so |
| What does CANCEL do? | lamp off, as on the original | it isn't a true bypass: the sound still goes through the stages. The host has its own bypass |
| On the effects board of every synth? | no, a plug-in only | a ninth effect [wouldn't fit](pitch-shifter.md#decisions) without arrows to scroll |
| Digital full scale is how loud? | 1 V at the jack, an assumption | nothing gives the level a player fed it. That is about where the circuit runs out of volts, and what a loud pickup gives at its peaks |
| Where is VOLUME even? | at 7.5 on its scale, an assumption | then there is room to turn it up |

## What was checked

By the tests in `crates/synth-dsp/src/fx/throb_tests.rs` and the check `phasese68` in `scripts/check.sh`:

- **The circuit against ngspice,** a simulator that shares no code with ours, in CHORUS and VIBRATO: within 0.1 dB from 30 Hz to 8 kHz with the sensors at their mean and bright, and 0.5 dB on the flank of the upper notch.
  With a 1 kHz tone of 0.5 to 4 V the tone agrees within 1 %, and its second and third harmonics within 1 dB.
- **Notches,** the sensors held still, at 44.1, 48 and 96 kHz: 439 Hz at the mean, where ngspice has 437; 167 Hz and 9.2 to 9.4 kHz when bright, where it has 168 Hz and 9.5 kHz. The upper one is 16 dB deep and the lower one, when bright, 34.
- **Folding,** at full scale and 48 kHz: what comes back is 70 dB below a tone of 3.1 kHz, 59 below one of 5 kHz and 50 at 9 and 11 kHz. Little music has tones that high and that loud. Going to double rate and back passes sound evenly up to 0.445 of the host's rate, 21 kHz at 48.
- **Clicks:** none at any speed at full INTENSITY, with a low note up to full scale and in the silence after it. After a sound 10 dB louder than full scale the preamp takes some seconds to find its rest again: the output drifts, too slowly to be heard as a tone, from 23 dB below full scale after one second. So the host is told of a tail of 6 s, by when the drift is 80 dB below full scale.
- **What could throw it off:** noise 30 dB over full scale with the sensors jumping, and input that is no number. Every sample was solved.
- **Loudness** with pink noise: CHORUS 1.8 dB softer than what comes in, VIBRATO as loud.
- **CANCEL** sends the sensors to 4 to 15 M. In CHORUS one notch stays at about 80 Hz, 17 dB deep, which a bass shows.
- **Cost:** 5.5 to 7 % of one core of an M5 Pro for a chord in stereo, 10 % if that is 10 dB over full scale, 13 % for white noise at full scale and 48 % for white noise 10 dB over it, the worst we found. It runs on for some seconds after a sound, until the circuit is at rest.
- **Silence:** after 50 ms of it the effect rests and the lamp waits, so the next note starts where the pulse stood.

## Against a recording of a real one

Fret Junkies' [recording of an original](https://commons.wikimedia.org/wiki/File:Original_Shin-Ei_Univibe_demo_with_Stratocaster_on_clean_amp_%28with_spring_reverb%29.ogg), 14 minutes of guitar into a clean amplifier with reverb, is free to use under CC BY 3.0, and so is [one long chord](https://commons.wikimedia.org/wiki/File:Shin-Ei_Univibe_-_Long_chord_ringing.ogg) from it.
[`vibe_recording.py`](../scripts/vibe_recording.py) follows each partial of a chord that rings on, and lays the model over it at the speed found there. Nothing in the model was fitted to it. The moment at which a turn starts and INTENSITY are free, which makes anything agree a little, so three controls have the same freedom:
the model run backwards, the model with its partials exchanged at random (the best of 100), and a plain sweep, as quick up as down, without lamp or sensors.

| Passage | Speed | Movement in dB rms; odd turns against even | INTENSITY that agrees best | Correlation there | At INTENSITY 4 | Backwards | Exchanged, best | Plain sweep |
|---|---|---|---|---|---|---|---|---|
| the long chord | 1.37 Hz | 3.7; 2.0 | 8.5 to 9.5 | 0.70 | 0.13 | 0.33 | 0.56 | 0.51 |
| from 179 s, 5 s long | 1.36 Hz | 3.8; 3.8 | 8.5 | 0.61 | 0.25 | 0.29 | 0.43 | 0.51 |
| from 314 s, 5 s long | 1.37 Hz | 3.9; 3.7 | 8 to 8.5 | 0.43 | 0.27 | 0.28 | 0.35 | 0.38 |
| from 584 s, 5 s long | 1.89 Hz | 4.1; 3.0 | none | 0.23 | 0.18 | 0.17 | 0.28 | 0.23 |

- **The first two passages have the model's shape:** a slow deep notch going down, a quick one going up, and the lower notch cutting at 150 to 200 Hz as the lamp flashes. The model agrees better there than any control. The third says little, and the fourth nothing.
- **All of that is one speed,** 1.4 Hz, and one unit.
- **The knob doesn't agree.** Its player says that INTENSITY was at 4 to 5 of 10, and ours has to be at 8 to 9 to swing as far. The paper's unit, which ours follows, swings less at 4 to 5. The recorded unit may differ, or its knob have been read loosely; one recording can't settle it, so ours stays with the measured unit.
- **What limits it:** the reverb fills the notches, and a chord that changes or fades moves by itself: in all but the first passage one half of the turns differs from the other by nearly as much as they move.

**Not done:** faster speeds against that recording, where no chord rings on for long enough, and blind pairs by ear: the dry sound of the recording isn't published.

**Units differ.** The paper's second original was rated further from the first than their model was, though it may have been faulty. Ours is like one unit, not like all of them.
