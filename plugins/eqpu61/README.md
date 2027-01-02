# Eq-Pu61

A studio's valve equalizer that can boost and cut the same bass at once, for voices, basses, drums and whole mixes. It is based on the Pultec EQP-1A of 1961.

![Eq-Pu61's panel: blue-grey metal with engraved white lettering, four large black knobs for boost and cut in a row, below them the switches for the frequencies and the bandwidth, and two small knobs for drive and level at the right](../../demo/eqpu61.png)

[demo/eqpu61-settings.m4a](../../demo/eqpu61-settings.m4a), 6 clips of 5.8 seconds, all about as loud:
drums and a bass as they are; with the bass boosted and cut at once; with a broad boost at 10 kHz and the 20 kHz cut; with all of that and DRIVE full up; then a voice as it is, and with less bass and a boost at 5 kHz.
Not tried in Logic yet.

## Controls

The four large knobs go from 0 to 10, as on the original. These are not decibels: in the bass 5 is about 7 dB, and 10 is 16 to 19.

**Bass,** at the left. Both knobs share one frequency:

- **BOOST** lifts everything below the frequency, by up to 16 dB.
- **ATTEN** lowers it, by up to 19 dB, and reaches about an octave further up.
- **LOW FREQUENCY** is 20, 30, 60 or 100 Hz (CPS, cycles per second).

**Treble,** at the right. Here boost and cut have a frequency each:

- **BOOST** lifts the sound around **HIGH FREQUENCY,** 3 to 16 kHz (KCS, kilocycles per second).
- **BANDWIDTH** makes that boost narrow (SHARP) or wide (BROAD). Wide is also lower: at 10 it gives about 10 dB, and narrow 18.
- **ATTEN** lowers the treble from about the frequency that **ATTEN SEL** says, 5, 10 or 20 kHz.

**Everything:**

- **IN / OUT** switches the boosts and cuts off. The sound still goes through the transformers and the valves.
- **DRIVE** is how hard it is played into, ±18 dB. What it adds is taken off again behind the amplifier, so the sound gets dirtier and not louder. The original has no such knob.
- **LEVEL** is the loudness after everything. A boost makes a track louder, so turn it down before you judge one.

## Boost and cut at once

The two bass knobs are two circuits that start at different frequencies, so they don't cancel. Together they lift the lowest notes and hollow out what lies above them, where a mix gets muddy:

| LOW FREQUENCY, BOOST, ATTEN | 30 Hz | 60 Hz | 100 Hz | 200 Hz | 300 Hz | 600 Hz | 1 kHz |
|---|---|---|---|---|---|---|---|
| 60 Hz, 5, 0 | +7.8 | +7.6 | +7.2 | +5.8 | +4.4 | +2.0 | +0.9 dB |
| 60 Hz, 0, 5 | −7.1 | −7.0 | −6.9 | −6.5 | −6.0 | −4.2 | −2.4 |
| 60 Hz, 6, 5 | +8.2 | +7.8 | +6.8 | +4.0 | +1.4 | −2.7 | −2.7 |
| 60 Hz, 10, 10 | +15.0 | +12.7 | +9.5 | +3.4 | −1.2 | −6.2 | −3.0 |
| 30 Hz, 5, 5 | +5.6 | +4.7 | +3.1 | −0.6 | −2.5 | −2.1 | −0.8 |

## Settings to start from

| For | Bass | Treble |
|---|---|---|
| a kick drum, or a synth bass that should be deep and clear | 60 Hz, BOOST 6, ATTEN 5 | 3 kHz, BANDWIDTH 5, BOOST 3 |
| a bass guitar under a kick drum | 100 Hz, BOOST 4 | ATTEN SEL 5, ATTEN 4 |
| a voice with less rumble and more presence | 100 Hz, ATTEN 3 | 5 kHz, BANDWIDTH 7, BOOST 4 |
| air for a voice or an acoustic guitar | | 12 kHz, BANDWIDTH 10, BOOST 5 |
| a whole mix, a little fuller and brighter | 30 Hz, BOOST 3, ATTEN 2 | 16 kHz, BANDWIDTH 10, BOOST 4 |
| a drum bus with some dirt | 60 Hz, BOOST 4, ATTEN 3, DRIVE +12 dB | 10 kHz, BANDWIDTH 10, BOOST 4, ATTEN SEL 20, ATTEN 3 |

Nobody has tried these by ear; they come from the curves.

**Things to know:**

- **It is a clean machine.** At ordinary levels its distortion is under 0.02 % at 1 kHz. The colour is in the deep bass, where the transformers' iron runs out: 0.2 to 1 % at 20 Hz. DRIVE brings more.
- **Loud, high tones with DRIVE above about +12 dB** get false tones that no valve makes: at full scale they are only 18 to 24 dB below the tone. A rate of 176.4 or 192 kHz is no better here than 44.1 or 48. Turn DRIVE or the treble's BOOST down if cymbals or a bright synth get harsh.
- **How dirty it gets depends on your level:** a sine at digital full scale is +22 dBu, as in [Comp-Te62](../compte62/README.md).
- **Left and right are two units** with the same settings.
- **Its switches glide** to the new step within a few hundredths of a second, so that they can be automated without a click. DRIVE takes about 0.15 s.

## What differs from the original

- **Checked:** its curves against those that the maker printed (about 0.5 dB off, 1.7 at worst), and its circuit against a circuit simulator. No recording of a real one with its dry sound was found, and nobody has compared the two by ear.
- **Assumed,** as no source we found says it: how soon the iron of the first two transformers runs out, some of their other data, how alike the valves' halves are, and how the knobs turn. [The list](../../notes/eq-pu61.md#assumed).
- At 20 kHz it is 1.4 dB softer than at 1 kHz with its knobs at 0. The maker promises 1 dB at most. The second transformer's leakage, which no source gives, could be the difference.
- **Left out:** hum, noise, and the supply's sag.
- **Ours:** DRIVE and LEVEL.
- It takes about 6 % of one core of an M5 Pro for a mono track, 11 % where left and right differ and 0.1 % in silence, at 48 and at 192 kHz. Loud noise takes more, and most with DRIVE full up and two different sides: 45 % at 48 kHz, 62 % at 192, where single blocks take nearly all the time there is, so the sound can break up.

[How it is made](../../notes/eq-pu61.md).
