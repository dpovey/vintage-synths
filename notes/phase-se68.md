# Phase-Se68: how it is made

An effect plug-in based on the Shin-ei Uni-Vibe, the pulsing phaser of the late 1960s: four stages, one lamp, and notches that aren't evenly spaced. How to use it is in the [manual](../plugins/phasese68/README.md).
The name: Se for Shin-ei, 68 for the year of its manual. Diagram: [phase-se68-flow.html](phase-se68-flow.html); select a box for what the original does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Darabundit, Wedelich and Bischoff, [Digital Grey Box Model of the Uni-Vibe](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf), DAFx-19, CC BY 3.0: "the paper" | equations for a stage; one unit's gains, capacitors and range of each light sensor (table 1); one sensor's movement at 4 Hz (figure 8); noise through the pedal (figure 9) |
| R. G. Keen, [The Technology of the Univibe](http://www.geofex.com/Article_Folders/univibe/univtech.htm), 1998 | drawings of every section, with the values that the paper's own drawing leaves out |
| Photographs of the pedal and its foot control, among them [one of the EMP Museum's](https://commons.wikimedia.org/wiki/File:Shin-ei_Uni-Vibe_%281968%29,_Jimi_Hendrix,_EMP_Museum.jpg) | the panel: what is where, its colours and its lettering. The artwork is ours |

The paper's authors measured each sensor at 14 speeds and 11 intensities and stored 640 curves made from that. Those aren't published, so ours is a model fitted to what is.

## The circuit

| Part | Values | Ours |
|---|---|---|
| Preamp | gain of about 4; feeds the first stage and the dry side | a level, no more |
| Four stages, each a capacitor against a light sensor | 0.015 µF, 0.22 µF, 470 pF, 0.0047 µF; 1 µF and 4.7 k in series with the sensor | the same, with the paper's gains: 0.95 to 1.01 on one side and 1.09 to 1.11 on the other |
| Clipping | each stage clips, one side sooner; Keen puts the limit at about 3.4 V | a soft curve with an offset, then a filter that takes the offset out again: without it the original clicks as the lamp dims. The paper doesn't give the curve's settings, so they are ours: at full scale the second and third harmonics are 24 and 25 dB below a tone |
| Oscillator | three 1 µF capacitors, a double 100 k pedal; up to 7.6 Hz. It gets stronger as it gets faster | a sine from 0.87 Hz, which is calculated from Keen's parts, to the measured 7.6. How much stronger it gets isn't published; the fit found it. INTENSITY moves the original's rate a little, which ours leaves out |
| Lamp | 28 V, 40 mA; "almost dark to very bright in almost-flashes" | a hot wire: it warms by the power in it, cools by what it shines, and its light grows steeply with its heat |
| Light sensors | 6 k to 4 M, each different; quick to light, slow to dark | light sets charges free, and they find each other ever more slowly as they get fewer. One law for all four, with each sensor's own speed, dark value and least resistance |
| Output | CHORUS: dry and wet through 100 k each. VIBRATO: wet alone, through 47 k with 220 k to ground | the same: VIBRATO is 1 dB below CHORUS with both sides in step |

**Where the sources differ.** Keen's drawing has the 470 pF in the last stage; the paper has it in the third. Exchanging them moves the notches by 3 % at most, so we follow the paper, whose sensors were measured in that order. Keen's text lists them in that order too.
The paper's equation 20 lacks a factor, the tan() of the corner. As printed, with the sensors at their mean and at 48 kHz, the stages are 86 dB too loud at 1 kHz; with it, they agree with the circuit.

## Where the notches are

Calculated from the parts with [`vibe_notches.py`](../scripts/vibe_notches.py), in CHORUS, with all four sensors at the ends of their measured ranges:

| Lamp | Lower notch | Upper notch |
|---|---|---|
| Dark | below hearing | 33 Hz |
| Sensors at their mean | 7.6 Hz | 412 Hz |
| Bright | 167 Hz | 9.5 kHz |

So for most of a sweep only one notch is heard, and the second comes in from below as the lamp flashes. In the paper's plot of a real unit, at INTENSITY 7 and not at the end, the upper one peaks at 6 to 8 kHz, read by eye.
The upper notch is 17 dB deep and not bottomless, because a stage's two sides aren't equally loud. The same inequality lifts the wet sound by about 3 dB at the top, and the 1 µF capacitors cut its bass when the lamp is bright: at 50 Hz it is 3 dB below the dry sound.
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
| The same: when it passes four values as it falls, and as it rises | | 1/64 of a turn sooner; up to 1.4/64 later |
| Figure 9: the upper notch's highest point at 2 Hz and INTENSITY 7 | 6.9 kHz | 5.7 kHz |
| **Not fitted:** when that notch passes 627, 1186 and 2725 Hz, before and after its highest point | | on the way up 2/64 of a turn later, on the way down within 1/64 |

- **A first version failed its check.** Fitted to table 1 and figure 8 alone, with all of figure 9 kept out, the notch got up to 2.6 kHz, not 6.9. It has since had a least resistance for each sensor and an oscillator strength that is fitted and not guessed, and the notch's highest point is part of the fit.
  So that point no longer tests anything, and only the timing does.
- **Nothing fitted says that these are the real unit's physical values.** From other starting points the fit ends elsewhere, about as well (`--fit 1` and `--fit 2`). They are plausible for cadmium sulphide: light of 630 nm, and conductance that grows as the light to the power 0.61.
- **The oscillator's strength** at the slowest speed is 0.57 of that at the fastest. Calculated from Keen's parts (`--oscillator`) it would be 0.2, and the fastest 3.9 Hz where the paper measured 7.6: his drawing, or our transistors, are not that unit's.
- **The least certain part is the speeds between.** Figure 8 is one sensor at 4 Hz and figure 9 is at 2 Hz. The recording below adds 1.4 Hz. Elsewhere only the ends in table 1 hold the model.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Measured curves or a model of the lamp? | a model | the curves aren't published, and a model serves the LA-2A and the Mu-Tron III next |
| How is it fitted? | to table 1, figure 8 and the highest point of figure 9; when its notch is where is kept aside to check it | what a fit was made from can't test it |
| At what rate does it run? | double the host's, with plain steps | at 48 kHz the third stage's corner reaches 27 kHz, more than a filter there can have. At double rate the highest notch is 3.1 % low at 48 kHz and 3.6 % at 44.1. The paper's correction, stage by stage, puts it 13 % high |
| How does it get to double rate and back? | through half-band filters of all-pass sections, and the dry sound with it | their delay is short, so it plays live; and dry and wet must be turned alike, or CHORUS would cut in other places |
| Mono or stereo? | both sides through the same lamp | as Phase-Cm74: the picture stays still. The original is mono |
| Which controls? | SPEED, INTENSITY, VOLUME, CHORUS or VIBRATO, CANCEL | the original's, with its foot pedal on the panel for SPEED |
| Speed in time with the song? | not in the first version | the original has none. It would be ours, and marked so |
| What does CANCEL do? | lamp off, as on the original | it isn't a true bypass: the sound still goes through the stages. The host has its own bypass |
| On the effects board of every synth? | no, a plug-in only | a ninth effect [wouldn't fit](pitch-shifter.md#decisions) without arrows to scroll |
| Digital full scale is how loud? | where the original runs out of volts, an assumption | nothing gives the level a player fed it |
| Where is VOLUME even? | at 7.5 on its scale, an assumption | then there is room to turn it up |

## What was checked

By the tests in `crates/synth-dsp/src/fx/throb_tests.rs` and the check `phasese68` in `scripts/check.sh`:

- **Notches,** the sensors held still, at 44.1, 48 and 96 kHz: 409 to 419 Hz at the mean, where the circuit has 412; 167 Hz and 9.2 to 9.4 kHz when bright, where it has 167 Hz and 9.5 kHz. 17 dB deep, as in the circuit.
- **The wet sound alone,** when bright: 3 dB down at 50 Hz and 2 dB up at 10 kHz.
- **Folding:** a tone of 3.1 kHz at full scale brings nothing back above -105 dB of it. Going to double rate and back passes sound evenly up to 0.445 of the host's rate, 21 kHz at 48.
- **Clicks:** none at any speed at full INTENSITY, with a low note and in silence. Silence stays silent.
- **Loudness** with pink noise: CHORUS 1.8 dB softer than what comes in, VIBRATO 0.2 louder.
- **CANCEL** sends the sensors to 4 to 15 M and the notches below 100 Hz.
- **Cost:** 1 % of one core of an M5 Pro, with stereo sound.

## Against a recording of a real one

Fret Junkies' [recording of an original](https://commons.wikimedia.org/wiki/File:Original_Shin-Ei_Univibe_demo_with_Stratocaster_on_clean_amp_%28with_spring_reverb%29.ogg), 14 minutes of guitar into a clean amplifier with reverb, is free to use under CC BY 3.0, and so is [one long chord](https://commons.wikimedia.org/wiki/File:Shin-Ei_Univibe_-_Long_chord_ringing.ogg) from it.
[`vibe_recording.py`](../scripts/vibe_recording.py) follows each partial of a chord that rings on, and lays the model over it at the speed found there. Only the moment at which a turn starts is free. Nothing in the model was fitted to it.

| Passage | Speed | INTENSITY that agrees best | How alike there (correlation) | At INTENSITY 4 |
|---|---|---|---|---|
| the long chord | 1.37 Hz | 8.5 to 9.5 | 0.70 | 0.13 |
| from 179 s, 5 s long | 1.36 Hz | 8.5 | 0.61 | 0.25 |
| from 314 s, 5 s long | 1.37 Hz | 8 to 8.5 | 0.43 | 0.27 |
| from 584 s, 5 s long | 1.89 Hz | can't tell | 0.23 at most | 0.18 |

- **The sweep has the real one's shape** at this speed: a slow deep notch going down, a quick one going up, and the lower notch cutting at 150 to 200 Hz as the lamp flashes.
- **The knob doesn't agree.** Its player says that INTENSITY was at 4 to 5 of 10, and ours has to be at 8 to 9 to swing as far. The paper's unit, which ours follows, swings less at 4 to 5. The recorded unit may differ, or its knob have been read loosely; one recording can't settle it, so ours stays with the measured unit.
- **What limits it:** the reverb fills the notches, and in the best passage one half of the turns differs from the other by 2 dB rms, where the movement is 3.7 and the model is 2.9 off.

**Not done:** faster speeds against that recording, where no chord rings on for long enough, and blind pairs by ear: the dry sound of the recording isn't published.

**Units differ.** The paper's second original was rated further from the first than their model was, though it may have been faulty. Ours is like one unit, not like all of them.
