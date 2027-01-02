# Comp-Fa59

A stereo limiter with valves, for voices, basses, drum buses and whole mixes. It turns a sound down by making its valves amplify less, so there is no separate part that does it. It is based on the Fairchild 670 of 1959.

![Comp-Fa59's panel: a black plate with two rows, each with a lit needle meter, a small screw for DC THRESHOLD, large INPUT GAIN and THRESHOLD knobs and a TIME CONSTANT pointer; the mode switch stands between the rows, GANG and OUTPUT at the right](../../demo/compfa59.png)

[demo/compfa59-settings.m4a](../../demo/compfa59-settings.m4a), 5 clips of 5.8 seconds: drums and a bass as they are, turned down by a few dB, and turned down hard; then a voice as it is, and limited. The parts of each are equally loud.
Not tried in Logic yet.

## Start here

1. Turn **INPUT GAIN** up until the needles fall in the loud parts. At 100 on the lower scale nothing is turned down, at 50 about 3.5 dB, at 25 about 6, at 5 about 11.
2. Turn **THRESHOLD** up for more, or down for less.
3. Choose a **TIME CONSTANT** by ear: 1 lets go fastest.
4. Turn **OUTPUT** until it is as loud as before. The switch at the left compares.

## Controls

The upper row is the left channel, the lower row the right.

- **INPUT GAIN:** its marks are the dB that it takes away, in steps of 1. At 10 a soft sound comes out 1.7 dB louder than it went in, at 0 11.7 dB.
- **THRESHOLD:** from 0, where nothing is turned down, to 10, where it starts at the softest level. In the lower half little happens: the knob's track has a fixed tap in its middle.
- **TIME CONSTANT:** how fast it lets go. All are quick to turn down, 1.2 ms at 1 and 2 and 1.7 ms at 3 and 4.

| | Lets go, from 10 dB to 1 | For |
|---|---|---|
| 1 | 0.3 s | voices, drums |
| 2 | 0.8 s | pop, speech |
| 3 | 2.5 s | the maker's first suggestion for anything |
| 4 | 5 s | classical music |
| 5 | 4.4 s after a short peak, 8 after a long loud passage | levelling a whole mix |
| 6 | 0.7 s after a short peak, 19 to 21 after a long loud passage | the same, without holding down what follows a peak |

- **L-R / LAT-VERT:** L-R is a limiter for each side. In LAT-VERT one limits what both sides have in common, and the other how they differ, as for cutting a record: then a loud sound on one side turns both down together and the picture doesn't lean. A sound in the middle is limited as if it were 3 dB louder.
- **The meters** show how much current the valves still draw: fully right, at 0 VU, nothing is turned down. In LAT-VERT the upper one is the common part's.

In thin frames, because the original has them inside or not at all:

- **DC THRESHOLD** is a screw inside the original. Turned down, the sound is turned down later and then held firmly; turned up, earlier and more softly.
- **GANG** is ours. TOGETHER gives both channels the upper row's knobs, and dims the lower one. It doesn't link how far they turn down.
- **OUTPUT** is ours: ±20 dB behind everything.

## Settings to start from

| For | INPUT GAIN | THRESHOLD | TIME CONSTANT | DC THRESHOLD | |
|---|---|---|---|---|---|
| a lead voice | 8 | 9 | 2 | 6 | |
| a voice that should stay in front | 4 | 10 | 1 | 6 | OUTPUT down |
| a bass | 6 | 9 | 3 | 6 | |
| a drum bus | 6 | 9 | 1 | 3 | |
| a whole mix, 1 to 2 dB | 10 | 9 | 5 | 8 | LAT-VERT |

Nobody has tried these by ear; they come from the curves.

**Things to know:**

- **How loud you play into it matters.** A sine at −18 dB in your music software is its usual level, +4 dBu, as in [Comp-Te62](../compte62/README.md) and [Eq-Pu61](../eqpu61/README.md). As it opens, it begins to turn down there: 1.6 dB at −18, 6 at −12, 11 at −6.
- **Turned down hard, low notes get dirty** with TIME CONSTANT at 1 or 2: at 40 Hz the gain follows the wave itself, and adds 7 % of distortion and more.
- **Listen again after you move the mode or GANG:** both change how much is turned down.

## What differs from the original

- **Checked:** our circuit agrees with a circuit simulator within 0.1 dB at every level tried. Against the maker's printed curves, four of five are within 1 dB. The fifth, for a low THRESHOLD, is up to 1.8 dB off.
- **What you may notice:** the knee and the loudness at low thresholds may differ a little from a real one.
- **The attack is slower than the maker's book says:** 1.2 ms where it has 0.2. We follow its drawing, and with the parts on it 0.2 ms can't be reached.
- **After a short peak** TIME CONSTANT 5 and 6 let go about twice as slowly as the book says. Ours are for a peak of 20 ms; the book doesn't say how long its peak was.
- It amplifies 11.7 dB at most, where the book has 7 to 10.
- **Assumed,** as no source gives it: how the transformers' iron bends, and how the coils are wound. By itself it is a clean unit, with under 0.5 % of distortion. [The list](../../notes/comp-fa59.md#what-is-assumed-about-the-iron).
- No recording of a real one with its dry sound was found, and nobody has compared the two by ear.
- **Left out:** hum, noise, the supply's sag, and the meters' BAL and ZERO adjustments.
- A steady, loud tone near 11 kHz that is turned down by 7 to 12 dB gets a beat 37 to 28 dB below it, at a sample rate of 44.1 kHz.
- **It is the dearest of our effects.** It takes about 13 % of one core of an M5 Pro when nothing is turned down, 15 to 22 % for music and up to 70 % for loud noise. Single moments cost more: with a buffer of 64 samples, loud drum hits may drop out. Use 128 or more.

[How it is made](../../notes/comp-fa59.md).
