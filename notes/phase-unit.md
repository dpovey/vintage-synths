# Phase-Cm74: the circuit, and the fault in the film

Phase-Cm74 is modelled on the Countryman 968, a phase shifter of about 1974. A 1982 BBC film shows one that "had gone wrong" and gave the explosion of the Doctor Who theme its "fireworks".
How to use ours is in the [manual](../plugins/phasecm74/README.md). Diagram: [phase-unit-flow.html](phase-unit-flow.html); select a box for what the 968 does and what ours does.

## Sources

| Source | Gives |
|---|---|
| Nicolas Collins, ["Pea Soup" – A History](https://www.nicolascollins.com/texts/peasouphistoryOLD.pdf) (2011), page 19 | the maker's hand drawing of the circuit, with values |
| The [data sheet](https://www.nicolascollins.com/semi-conducting/pictures/968brochure.pdf) | delay range, speeds, levels |
| The BBC's 1982 film | three explosions through the faulty unit, three without, and its knobs in view: sensitivity at or next to MAX, bias a touch to +, no control signal from outside |

## What the drawing says

| Part | Values | Ours |
|---|---|---|
| Six all-pass stages | 22 k and 22 k round the amplifier; 0.01 µF into a light sensor with 1 M across it | The same. The delay of low notes is 12 RC, so 0.1 to 30 ms needs 833 Ω to 250 k |
| Lamp driver ("LOG⁻¹") | two LEDs, one at a constant 0.33 mA | The delay moves evenly in octaves. Half a volt for the whole range fits a sensor whose resistance falls as the current to the power 0.66 (taking an LED's ideality as 2), which is usual for a light sensor |
| Level follower | half-wave rectifier, 270 Ω into 3.3 µF, emptied by 100 k and the 100 k sensitivity knob | 0.9 ms up. Down in 165 ms at ZERO and 113 at MAX, where the knob's wiper loads it too; the data sheet says 100 |
| Mixer | direct and delayed through equal resistors | The same at BOTH. Its loss below about 40 Hz is left out |

Two things in the drawing don't agree with the data sheet. A positive voltage at the control input makes the delay longer in the drawing and shorter in the data sheet; and the drawing's bias
is worth ±0.9 V, the data sheet's ±2. Ours has no control input, so only DELAY BIAS is affected: it covers the range and stops there.

The data sheet's slew rate is ".5mS/1mS of delay" when decreasing and "10mS/1mS" when increasing. We read it as the time for each millisecond of delay: a light sensor answers light at once and forgets it slowly.

## What the film says

Measured on two of the three explosions through the unit; the third was kept aside until every setting was fixed.

| | Film, two hits | Film, the hit kept aside | Ours, from the film's two longer dry hits |
|---|---|---|---|
| Whistles a second, 0.4 to 0.7 s | 43, 37 | 20 | 13, 37 |
| Whistles a second, 0.7 to 1.1 s | 29, 20 | 22 | 40, 25 |
| Middle gap | 23, 23 ms | 38 ms | 26, 28 ms |
| Level under the hit's peak | 31, 28 dB | 35 dB | 31, 30 dB |

**How near it is.** By eight bands and tenths of a second over 0.9 s, ours from the film's longest dry hit is 3.7 dB from the hit kept aside; without the fault it is 6.5, and the dry hit
itself 6.4. From the shorter dry hit the three figures are 7.7, 10.2 and 10.1. His three hits differ from each other by 3.8 to 7.0 dB. So the fault brings it 2.5 to
2.8 dB nearer. From the longer dry hit what is left is within his own spread; from the shorter it is just outside.

The settings were fixed before the third hit was measured, but the idea was not blind: that a whistle is a V, and that whistles start 0.3 to 0.4 s in, came from an earlier look at all three.

**The delay was at its shortest.** All three hits have lost their top against the dry ones as six stages at BOTH with 0.07 ms would take it: that leaves 1.3 to 1.6 dB of a difference of 5.0 to 5.9. So the switch was at BOTH. A plain delay fits the tone as well, so this doesn't show the stages.
No notch moves in the two hits searched; a sweep from 0.3 to 2 ms, planted in a dry hit as a test, was found. Ours lets a loud sound push the delay to 0.07 ms.

**A whistle is one tone sweeping past others.** It falls from the top of the film's band to nothing and rises again: a V. In three of them the same sweep then passes two more tones, 27 and then 22.5 kHz further on. So something ran on
at least 50 kHz past hearing, and what we hear is its difference from something fixed.

## The cause isn't known

| Idea | What the film says |
|---|---|
| Two tones above hearing pass each other | Fits. Both may be in the unit, or the fixed one in the recording chain, such as a tape machine's bias; the film can't tell |
| The delay has a clock | No: the drawing has none |
| A loop that howls | No: it would sound a series of pitches, not one |
| A bad contact or battery | Not as such: it would click, and not sweep. It may be what sets the sweep off |
| The follower fails at low level | Not supported: the first whistles come while the delay is still held at its shortest |
| A stage left on 1 M as the lamp dims | Not supported at the start, for the same reason |
| Heat | Collins's studio had a 968 that "developed odd intermittent noise", and a night in a freezer held it off for about half an hour. Whether it was the same fault is unknown |

When the whistles come is a rule we fitted: from 4 dB below the sound's peak, in spells. The film has few hits, and a time after each hit would fit as well.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Keep the plain delay? | no, not even as an option | The 968 has none, and an option would need another control. None of our patches uses the effect |
| One FAULT knob or two? | one: how many whistles, up to the film's | Their level and shape were steady in the film |
| The old FAULT's crackle and leak? | gone | Nothing in the film shows either |
| How loud is a whistle? | in proportion to the sound's peak | The film fits this and a fixed level about equally; this way a quiet track isn't drowned |
| What of the hiss after each whistle? | left out | It may be the film's own noise reduction |
| Draw it with `synth-schematic`? | not yet | It would need new parts there and in the page's own calculation: amplifiers, light sensors and the lamp driver |

## What changes in saved sounds

Everything with the effect on, in Phase-Cm74 and in a synth's PHASE pedal. No parameter moved, was renamed or changed its range.

- **Without the fault:** three notches instead of a comb, so softer. DELAYED SIGNAL no longer shifts high notes in time. The delay comes back more slowly after a loud note.
- **With it:** whistles as the sound dies, instead of crackle throughout and a ringing leak.

## What could go wrong

| Risk | What we do |
|---|---|
| Whistles fold back as wrong tones | they end at 18 kHz, and start and stop within 0.1 ms; at 96 kHz what would fold is more than 33 dB below them, tested at 44.1, 48 and 96 |
| The notches lie elsewhere at another sample rate | the lowest is exact; the highest is up to 7 % low at 48 kHz when it lies near 7 kHz |
| A bounce differs from what was heard | the random numbers start over after silence, and their timing doesn't depend on block size |
