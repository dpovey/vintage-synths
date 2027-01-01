# Phase-Mx76

The biggest of the three orange phasers: five notches, where [Phase-Mx74](../phasemx74/README.md) has two and [Phase-Mx75](../phasemx75/README.md) one. The middle ones move up and down through the sound while the lowest and the highest nearly stand. It is based on the MXR Phase 100 of the mid-1970s, the pedal behind the [swirling guitar](https://www.guitarworld.com/magazine/out-box-guitar-world-celebrates-time-honored-history-mxr-effect-pedals) on the Rolling Stones' "Shattered".

![Phase-Mx76's panel: an orange steel box with a SPEED knob, an INTENSITY knob with four places and a foot switch](../../demo/phasemx76.png)

[demo/phasemx76-guitar.m4a](../../demo/phasemx76-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with it, at 0.5 Hz with INTENSITY at 1; then an overdriven lead the same way. The amplifier comes after the pedal.
[demo/phasemx76-settings.m4a](../../demo/phasemx76-settings.m4a) has a plucked string as it is, and at 0.5 Hz with INTENSITY at 1, 2, 3 and 4; then three chords as they are, and at 0.15 Hz with INTENSITY at 1 and 2.
Not tried in Logic yet.

The year in the name: several sources say 1975 and one 1976, and Phase-Mx75 is already the Phase 45.

## Controls

- **SPEED** goes from one turn in 10.5 seconds to 8 a second. At the fastest the notches go a little further than at the slowest.
- **INTENSITY** has four places:

  | | Sweep | Feedback |
  |---|---|---|
  | **1** | wide | none |
  | **2** | wide | some of the sound goes round again, which makes peaks between the notches |
  | **3** | narrow | none |
  | **4** | narrow | as 2 |

- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **It is clean.** Without feedback no sound up to full scale is bent. With feedback, notes on a peak are from about a third of full scale.
- **It is about as loud as the sound that comes in:** 1.1 dB quieter at 1 and 3, 1.8 dB louder at 2 and 4, measured with noise.

## What differs from the original

The sound and the sweep both come from the original's circuit, calculated part by part, from one drawing that a builder made from a real unit. We found no measurement of how strongly its light sensors answer so little light: there we follow a data sheet of a near relation. It decides how far the sweep goes.

- It hasn't been compared with a recording of a real one.
- Units differ from each other: in their light sensors, in a small trimmer inside, and in some parts from year to year.
- Ours is stereo, with both sides in the same sweep. The original is mono.
- It doesn't hiss.
- The first ones had no lamp.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- Switched off, the sweep goes back to where it starts. While the plug-in is on it goes on through rests, as the original's does, unless your music software stops a plug-in that has nothing to play.
- It takes about 4 % of one core of an M5 Pro with INTENSITY at 1 or 3, and 7 to 9 % at 2 or 4.

[Where each value is from, and how well it fits](../../notes/phase-mx76.md).
