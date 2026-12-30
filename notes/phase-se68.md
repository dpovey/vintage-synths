# Phase-Se68: the design

A plan for an effect plug-in based on the Shin-ei Uni-Vibe, the pulsing phaser of the late 1960s: four stages, one lamp, and notches that aren't evenly spaced. Nothing is built yet.
The name is a proposal: Se for Shin-ei, 68 for the year of its manual. Diagram: [phase-se68-flow.html](phase-se68-flow.html); select a box for what the original does and what ours will do.

## Sources

| Source | Gives |
|---|---|
| Darabundit, Wedelich and Bischoff, [Digital Grey Box Model of the Uni-Vibe](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf), DAFx-19, CC BY 3.0: "the paper" | equations for a stage; one unit's gains, capacitors and range of each light sensor (table 1); one sensor's movement at 4 Hz (figure 8); noise through the pedal (figure 9) |
| R. G. Keen, [The Technology of the Univibe](http://web.archive.org/web/20080124044136/http://geofex.com/Article_Folders/univibe/univtech.htm), 1998 | drawings of every section, with the values that the paper's own drawing leaves out |

The paper's authors measured each sensor at 14 speeds and 11 intensities and stored 640 curves made from that. Those aren't published, so we fit a model to what is.

## The circuit

| Part | Values | Ours |
|---|---|---|
| Preamp | gain of about 4; feeds the first stage and the dry side | a level, no more |
| Four stages, each a capacitor against a light sensor | 0.015 µF, 0.22 µF, 470 pF, 0.0047 µF; 1 µF and 4.7 k in series with the sensor | the same, with the paper's gains: 0.95 to 1.01 on one side and 1.09 to 1.11 on the other |
| Clipping | each stage clips, one side sooner; Keen puts the limit at about 3.4 V | a soft curve with an offset, then a filter that takes the offset out again: without it the original clicks as the lamp dims. The paper doesn't give the curve's settings |
| Oscillator | three 1 µF capacitors, a double 100 k pedal; up to 7.6 Hz. It gets stronger as it gets faster | a sine. The slowest speed is to be calculated from Keen's parts. How much stronger it gets isn't published, so that is ours to assume. INTENSITY moves the original's rate a little, which we leave out |
| Lamp | 28 V, 40 mA; "almost dark to very bright in almost-flashes" | brightness from the power in it, with a lag |
| Light sensors | 6 k to 4 M, each different; quick to light, slow to dark | one model, with each sensor's own range |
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

## Decisions

| Question | Choice | Why |
|---|---|---|
| Measured curves or a model of the lamp? | a model | the curves aren't published, and a model serves the LA-2A and the Mu-Tron III next |
| How is it fitted? | to the ranges in table 1 and the shape in figure 8; figure 9 is kept aside to check it | what a fit was made from can't test it |
| At what rate does it run? | double the host's, with plain steps | at 48 kHz the third stage's corner reaches 27 kHz, more than a filter there can have. At double rate the highest notch is 3.1 % low at 48 kHz and 3.6 % at 44.1. The paper's correction, stage by stage, puts it 13 % high |
| Mono or stereo? | both sides through the same lamp | as Phase-Cm74: the picture stays still. The original is mono |
| Which controls? | SPEED, INTENSITY, VOLUME, CHORUS or VIBRATO, CANCEL | the original's, with the pedal's speed on the panel |
| Speed in time with the song? | not in the first version | the original has none. It would be ours, and marked so |
| What does CANCEL do? | lamp off, as on the original | it isn't a true bypass: the sound still goes through the stages. The host has its own bypass |
| On the effects board of every synth? | no, a plug-in only | a ninth effect [wouldn't fit](pitch-shifter.md#decisions) without arrows to scroll |
| Digital full scale is how loud? | to be set by ear, then written down as an assumption | nothing gives the level a player fed it |

## Steps, and what each must pass

1. **Stages** in `crates/synth-dsp`, the resistances held still. Notches within 5 % of what the script prints, at 44.1, 48 and 96 kHz.
2. **Lamp and sensors.** At the slowest speed and full INTENSITY each sensor reaches both ends of its range in table 1 within 20 %. The paper doesn't say at which settings it found them. At 4 Hz and full INTENSITY the first moves as in figure 8, from about 1.2 MΩ to about 0.1 and back, falling several times faster than it rises.
3. **Together.** Noise at INTENSITY 7 and 2 Hz against figure 9: the notch's path and its highest point.
4. **Clipping,** and what folds back: no worse than Phase-Cm74 (F-524). No click at any speed at full INTENSITY, with sound and without.
5. **Plug-in,** by [the list for a new effect](../CONTRIBUTING.md#to-add-a-synth-or-an-effect).
6. **Listening:** blind pairs against a recording of a real one, if we find one we may use. None has been looked for yet beyond the paper.

## What could go wrong

- **The lamp's model may not fit.** Figure 8 is one sensor at one speed. How the sweep shrinks as SPEED rises would then rest on the lag we choose. If it doesn't fit, ask the paper's authors for their curves.
- **Units differ.** The paper's second original was rated further from the first than their model was, though it may have been faulty. Ours will be like one unit, not like all of them.
