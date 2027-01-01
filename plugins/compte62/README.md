# Comp-Te62

A leveling amplifier for voices, basses and whole tracks: it turns loud parts down with next to no trace, and has two knobs. The louder the sound, the brighter a small panel glows, and a light sensor beside it turns the sound down. It is based on the Teletronix LA-2A of 1962.

![Comp-Te62's panel: brushed metal with a large GAIN knob, a lit needle meter in the middle and a large PEAK REDUCTION knob](../../demo/compte62.png)

[demo/compte62-levels.m4a](../../demo/compte62-levels.m4a) has a bass with soft and hard notes in turn: as it is, in COMPRESS, and hard in LIMIT. Then a voice as it is, and in COMPRESS. The parts are about as loud as each other.
Not tried in Logic yet.

## Start here

1. Turn **PEAK REDUCTION** up until the needle falls by 3 to 7 dB in the loud parts.
2. Turn **GAIN** until it is as loud as before. There is a switch, ON, to compare.

## Controls

- **PEAK REDUCTION** is how much of the sound lights the panel. At 0 nothing is turned down. There is no threshold, attack or release to set: they follow from the light.
- **GAIN** comes after it and doesn't change how much is turned down. With PEAK REDUCTION at 0, the sound comes out as loud as it went in at about 14; at 25, where it starts, 8 dB louder.
- **COMPRESS and LIMIT:** LIMIT holds loud parts more firmly. The difference shows from about 10 dB of reduction.
- **EMPHASIS** makes it listen less to the bass, so that a bass drum or a plosive no longer pulls everything down. All the way to the left is flat, as the original was delivered.
- **METER:** GAIN RED. shows by how much the sound is turned down, from 0 leftwards. +4 and +10 show how loud it comes out; 0 is then −18 or −12 dB in your music software.
- **LINK** turns both sides down together, so that the stereo picture stays still. SEPARATE makes two units of it.
- **ON:** off, the sound goes through unchanged.

**Things to know:**

- **It lets go in two steps.** Half of the reduction is gone in under a twentieth of a second, and the last decibel takes about half a second to one and a half.
- **It lets the first few milliseconds of a hard note through.** For peaks that must not pass, put a limiter after it.
- **Coming out near full scale, it clips softly,** as its last valve does. Turn GAIN down if you don't want that.

## What differs from the original

The side chain's valves are calculated part by part from the circuit in the maker's manual. The amplifier in the sound's path is so clean that ours is its calculated curve and frequency response, which agree with the circuit to about 45 dB below the sound. In the last 2 dB below full scale, where it starts to clip, they differ more.
The light cell is fitted to [recordings of a real unit](https://www.kaggle.com/datasets/riccardosimionato/optical-dynamic-range-compressors-la-2a-cl-1b). In five excerpts from [another one](https://csteinmetz1.github.io/tcn-audio-effects/), ours turns down by the same amount within 0.3 to 0.9 dB on average, once PEAK REDUCTION is set to match.

- At low settings it does less than the recorded unit. At PEAK REDUCTION 30 that turned the loud parts down by 2.2 dB and ours does by 1.0, at 40 by 4.3 and 2.9. From 60 on they are within 0.6 dB.
- After two seconds ours has forgotten all it heard. A real light sensor is said to remember for minutes.
- At the highest settings, loud bass is turned down up to 6 dB more than in the recorded unit, and so are loud sounds in LIMIT, up to 4 dB.
- Ours is stereo. The original is mono, and two could be joined.
- EMPHASIS is a screwdriver's trimmer on the original's back, and LINK a terminal there.
- It doesn't hum or hiss, and its transformers don't distort in the bass.
- How loud a sound the original gets is up to the studio. Ours takes −18 dB in your music software as its usual level, +4 dBu.
- It takes about 3 % of one core of an M5 Pro for a guitar, and about 5 % for loud noise. Twenty seconds after the sound ends it takes nothing.

[Where each value is from, and how well it fits](../../notes/comp-te62.md).
