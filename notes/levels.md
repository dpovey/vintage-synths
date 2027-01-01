# How loud the patches are

All 572 patches play without going over full scale, and 49 have had their volume changed so that patches of a kind are about equally loud.
Nothing but the volume was changed. Measured on 29 December 2026. Mono-K78's five patches for the external signal processor, and
Rain Gauge, Even Keel and Dotted Lanterns, which use the compressor or an echo in time, came later, as did Dream Sequence on Mono-R82, Dream Between on Octa-Ob80,
Rule the World Bells, Chords II, Choir and Click, Take On Pluck, Bell and Glass, and all of
Drum-K66, Drum-K79, Drum-R78, Drum-R80, Drum-R81, Drum-Ob80, Drum-L82, Drum-R83, Hybrid-R87, Desk-E71, Wire-Om75, Sample-F83, Talk-E76, Octa-R81, Digi-C84, Mono-Ob74, Organ-H55 and Organ-Vo66, whose volumes were set as their patches were made. They count only in their rows' columns for
the number, the loudness after and the peak. Bass-R81 and Mono-K78 were later corrected against recordings, which moved their loudness by up to 0.7 LUFS, and so was Twin-Y77, whose volumes were then set again to within 0.5 LUFS of what they gave.
Mono-K78's were set anew when it changed to follow the original's drawings on 31 December: 19 are within 0.2 LUFS of what they gave, and seven with VOLUME at its top are 0.5 to 2.6 LUFS quieter. When their cutoffs and PEAK were set again later that day, 25 stayed within 0.2 LUFS and Second Player within 0.3.
Bass-R81's were set anew when it changed to the original's circuit on 31 December: four of them moved. String-A74 changed to follow its original's circuit on 1 January 2027 with no volume moved: Horns and Low Strings are 2.5 and 2.8 LUFS louder, the others within 1. Hybrid-R87's were set anew to within 0.2 LUFS of what they gave before. Drum-R80 and Mono-R82 were corrected too: [the patches set anew](recordings.md#patches-set-anew) are listed there, and Mono-R82's Rubber Bass and Sub Floor are now 1.9 and 4.6 LUFS
quieter, with both their sub and their volume at the top. The table has them all as they are now,
and the list at the end as they were when the volumes changed.

`scripts/levels.py OUT.tsv` measures every patch in under a minute; [levels.tsv](levels.tsv) is its last output. Each patch plays its demo phrase
through the offline host at 48 kHz. Loudness is the integrated loudness of EBU R 128, in LUFS, and the peak is the true peak.

| Synth | Patches | Median loudness before (range) | After (range) | Highest true peak, dBTP | Changed |
|---|---|---|---|---|---|
| Bass-R81 | 21 | −22.7 (−27.9 to −14.7) | −20.8 (−24.7 to −15.9) | −0.5 | 4 |
| Desk-E71 | 20 | — | −18.0 (−18.1 to −17.9) | −2.6 | 0 |
| Digi-C84 | 27 | — | −18.0 (−27.7 to −18.0) | −1.5 | 0 |
| Digi-Y83 | 33 | −20.1 (−23.8 to −19.2) | −20.0 (−23.8 to −19.2) | −2.0 | 3 |
| Drum-K66 | 9 | — | −20.8 (−22.1 to −19.1) | −2.9 | 0 |
| Drum-K79 | 16 | — | −21.3 (−24.5 to −19.4) | −0.6 | 0 |
| Drum-R78 | 9 | — | −24.1 (−27.1 to −20.9) | −1.0 | 0 |
| Drum-R80 | 19 | — | −20.4 (−24.2 to −19.1) | −0.5 | 0 |
| Drum-R81 | 10 | — | −20.7 (−23.0 to −19.1) | −0.8 | 0 |
| Drum-L82 | 10 | — | −21.1 (−22.0 to −21.0) | −1.8 | 0 |
| Drum-Ob80 | 10 | — | −21.1 (−21.2 to −20.9) | −2.1 | 0 |
| Drum-R83 | 14 | — | −22.6 (−25.0 to −20.0) | −1.6 | 0 |
| Duo-A78 | 16 | −14.2 (−19.9 to −5.4) | −15.5 (−19.9 to −14.8) | −4.6 | 8 |
| Frankensynth-26 | 36 | −16.8 (−24.8 to −13.1) | −16.9 (−23.9 to −14.6) | −1.2 | 4 |
| Grid-E71 | 20 | −18.0 (−18.1 to −17.9) | −18.0 (−18.1 to −17.9) | −3.2 | 0 |
| Hybrid-R87 | 27 | — | −17.5 (−17.8 to −17.0) | −2.9 | 0 |
| Mono-M70 | 15 | −13.3 (−17.9 to −10.7) | −15.5 (−21.6 to −15.3) | −1.6 | 8 |
| Mono-K78 | 26 | −14.1 (−22.9 to −9.3) | −17.4 (−24.0 to −9.4) | −4.9 | 9 |
| Mono-Ob74 | 12 | — | −18.0 (−18.2 to −17.7) | −1.8 | 0 |
| Mono-R82 | 8 | −20.6 (−27.4 to −10.2) | −20.4 (−25.4 to −14.6) | −3.7 | 5 |
| Octa-Ob80 | 30 | −16.0 (−21.1 to −14.3) | −16.1 (−21.1 to −14.3) | −3.4 | 0 |
| Octa-R81 | 25 | — | −18.3 (−26.4 to −14.4) | −2.1 | 0 |
| Organ-H55 | 12 | — | −18.0 (−18.0 to −18.0) | −2.2 | 0 |
| Organ-Vo66 | 12 | — | −18.0 (−20.2 to −18.0) | −6.8 | 0 |
| Poly-S78 | 18 | −17.0 (−28.7 to −11.9) | −17.2 (−24.9 to −14.6) | −1.9 | 6 |
| Poly-R82 | 15 | −15.9 (−20.7 to −13.0) | −15.9 (−20.7 to −14.1) | −2.3 | 1 |
| Quad-R78 | 24 | −17.2 (−24.5 to −14.4) | −17.2 (−24.5 to −14.4) | −1.6 | 1 |
| Sample-F83 | 22 | — | −17.9 (−20.3 to −17.1) | −2.1 | 0 |
| String-A74 | 17 | −17.3 (−20.1 to −14.3) | −17.3 (−19.1 to −13.8) | −1.8 | 0 |
| Table-P82 | 27 | −17.7 (−22.8 to −15.5) | −18.1 (−21.8 to −15.5) | −3.8 | 1 |
| Talk-E76 | 9 | — | −20.2 (−20.8 to −18.5) | −1.5 | 0 |
| Talk-E77 | 14 | −19.2 (−22.3 to −16.8) | −19.2 (−21.1 to −16.8) | −1.3 | 2 |
| Twin-Y77 | 21 | −17.7 (−20.5 to −13.4) | −17.8 (−20.5 to −14.4) | −1.1 | 1 |
| Wire-Om75 | 18 | — | −18.0 (−18.0 to −18.0) | −3.7 | 0 |

Talk-E77's row leaves out its fifteenth patch, Borrowed Voice, and Talk-E76's its tenth, Through the Wall: both are silent without a sound in the side chain.

## Setting the volume of a new patch

- Louder than −14 LUFS: turn it down to about −15.5.
- Quieter than −21 LUFS: turn it up towards −19.5, as far as the volume goes and with the true peak below −1.5 dBTP.
- Between the two, leave it.

Rule the World Bells, Choir and Click, and Take On Pluck, were still too quiet at full volume, so the level of the EQ in the effects, or Poly-R82's VCA LEVEL,
does the rest. With the EQ's bass and treble at 0 it changes the level only.

Nine patches have peaks between −1.5 and 0 dBTP, the highest Rain Gauge on Bass-R81 at −0.5.

## Different on purpose

- **Bass-R81** is about 4 dB below the rest. Its accents are the loud part, and most of its patches already have the volume at its highest.
- **Drum-K79** is about 3 dB below the rest, and Wet Cobbles (−24.5), Palm Court, Last Dance, Goat Bell, Sunday Shoes, Plain Bread and Plastic Raincoat are under −21.5. Rim shot, snare drum and claves are peaks of a millisecond or two, and the volume of these patches was set so that
  they reach about −2 dBTP. When the cymbal and the congas were then set to a recording, loudness moved by up to 0.5 LUFS and the peaks to between −1.1 and −3.0; the volumes were left.
- **Drum-R80** is about 3 dB below the rest: its hits are short peaks with gaps between them. Paper Lanterns (−22.7) stops short of full
  volume to keep its peak under −1.5 dBTP, and so did Marching Ants before its snare drum was corrected. That left it at −24.1, and Rust Belt at −22.3; their volumes were left.
- **Drum-Ob80** and **Drum-L82** are about 3 dB below the rest too, for the same reason. Drum-L82's Lavender Static (−22.0) stops where its peaks reach −1.8 dBTP.
- **Digi-C84**'s struck and plucked patches stop where their peaks reach −1.5 dBTP: Snare in a Shoebox (−27.7), Ferry Glass Piano (−22.8), Copper Clavier, Toy Planet, Street Marimba, Wire Fence and Cardboard Koto. Zip Wire stops so that a hard chord stays within 6 dB of full scale.
- **Bitten Fence** and **Homework Excuse** on Mono-K78 stay at −9.4 and −12.5 LUFS. The first feeds its output back into its filters and the second
  runs into the drive pedal, both after the volume, so the volume is part of their tone.
- **Alpine Whistle** on Mono-K78 is at −13.9, just over the limit since its triangle was corrected; it was left.
- **At the top of the volume already**, and still under −21.5 LUFS: Uneven Whistle on Digi-Y83; Corner Shop on Drum-R80; Blotting Paper on Frankensynth-26; Rotor Wash and Second Draft on
  Mono-K78; Random Robot, Rubber Bass and Sub Floor on Mono-R82; Growl Bass and Loose Rattle on Poly-S78; Synth, Trumpet and Voice on Quad-R78; Hammered Pipe
  on Table-P82. Most are short or sparse sounds, which this measure reads low.

## Chords played as hard as they go

The last column of levels.tsv is the highest sample when eight keys are struck together at velocity 127; it is blank for patches that an outside sound plays. 137 patches then go over full scale, by up to
11.1 dB. The plug-ins send floating-point samples, so a host's fader takes that back without harm. Leaving room for it would make those
patches too quiet to play normally.

## The volumes that changed

| Synth | Patch | Volume | LUFS before | LUFS after |
|---|---|---|---|---|
| Digi-Y83 | Tine Piano | 0.65 → 0.76 | −23.5 | −19.4 |
| Digi-Y83 | Northwest Tines | 0.73 → 0.78 | −21.1 | −19.3 |
| Digi-Y83 | Marble Floor | 0.71 → 0.78 | −22.0 | −19.6 |
| Duo-A78 | Brass Pair | 0.8 → 0.71 | −13.5 | −15.5 |
| Duo-A78 | Ring Bells | 0.9 → 0.62 | −8.9 | −15.4 |
| Duo-A78 | Sample Rain | 0.85 → 0.72 | −12.5 | −15.3 |
| Duo-A78 | Sync Ripper | 0.75 → 0.6 | −11.7 | −15.6 |
| Duo-A78 | Star Dyne Solo | 0.75 → 0.63 | −12.4 | −15.4 |
| Duo-A78 | Vortex Melody Bright | default → 0.45 | −5.4 | −15.4 |
| Duo-A78 | Vortex Melody | default → 0.51 | −7.8 | −15.6 |
| Duo-A78 | After Midnight Lead | 0.9 → 0.76 | −12.6 | −15.5 |
| Frankensynth-26 | Blotting Paper | 0.95 → 1 | −24.8 | −23.9 |
| Frankensynth-26 | Cold Chapel | 0.37 → 0.35 | −16.8 | −17.8 |
| Frankensynth-26 | Cold Harbour | 0.7 → 0.61 | −13.1 | −15.5 |
| Frankensynth-26 | Gravel Bass | 0.41 → 0.47 | −22.0 | −19.7 |
| Mono-M70 | Brass Swell | 0.62 → 0.54 | −13.0 | −15.4 |
| Mono-M70 | Filter Whistle | 0.8 → 0.63 | −11.3 | −15.5 |
| Mono-M70 | Round Bass | 0.62 → 0.56 | −13.7 | −15.4 |
| Mono-M70 | Shark Flute | 0.75 → 0.59 | −11.2 | −15.3 |
| Mono-M70 | Slow Wind | 1 → 0.87 | −13.0 | −15.4 |
| Mono-M70 | Three-Saw Lead | 0.75 → 0.65 | −12.9 | −15.4 |
| Mono-M70 | Motorway Riff | 0.5 → 0.38 | −10.7 | −15.5 |
| Mono-M70 | Crazy Shine Lead | 0.75 → 0.64 | −12.7 | −15.4 |
| Mono-K78 | Clockwork Thrush | 0.95 → 0.82 | −12.9 | −15.5 |
| Mono-K78 | Hollow Reed | 1 → 0.9 | −13.7 | −15.5 |
| Mono-K78 | Kettle Choir | 0.65 → 0.55 | −12.7 | −15.6 |
| Mono-K78 | Loose Change | 0.8 → 0.68 | −12.7 | −15.5 |
| Mono-K78 | Slow Thaw | 0.8 → 0.63 | −11.4 | −15.5 |
| Mono-K78 | Thumb Siren | 0.75 → 0.61 | −11.9 | −15.5 |
| Mono-K78 | Sandbag Bass | 0.9 → 1 | −22.2 | −20.4 |
| Mono-K78 | Wide Awake Signal | 0.75 → 0.68 | −13.9 | −15.6 |
| Mono-K78 | Yellow Nodder | 0.9 → 0.74 | −12.2 | −15.6 |
| Mono-R82 | Hollow Lead | default → 0.59 | −10.2 | −15.5 |
| Mono-R82 | Moving Pulse | default → 0.61 | −10.9 | −15.6 |
| Mono-R82 | Random Robot | default → 1 | −26.7 | −22.8 |
| Mono-R82 | Rubber Bass | default → 1 | −27.4 | −23.5 |
| Mono-R82 | Sub Floor | default → 0.95 | −22.5 | −19.5 |
| Poly-S78 | Growl Bass | default → 1 | −28.7 | −24.9 |
| Poly-S78 | Loose Rattle | default → 1 | −28.0 | −24.1 |
| Poly-S78 | Whistling Wind | 0.9 → 1 | −21.4 | −19.6 |
| Poly-S78 | House Fire Lead | 0.56 → 0.5 | −13.6 | −15.6 |
| Poly-S78 | Night Air Pad | default → 0.65 | −11.9 | −15.5 |
| Poly-S78 | Let's Go Sync | 0.66 → 0.59 | −13.5 | −15.5 |
| Poly-R82 | Take On Me Lead | 1.0 → 0.87 | −13.0 | −15.4 |
| Quad-R78 | Bass | 0.87 → 0.98 | −21.5 | −19.4 |
| Table-P82 | Turbine Bass | 0.88 → 1 | −22.8 | −20.6 |
| Talk-E77 | Glass Elevator | 0.74 → 0.87 | −22.3 | −19.5 |
| Talk-E77 | Large Persons | 0.83 → 0.88 | −22.1 | −21.1 |
| Twin-Y77 | Grey Gulls | 0.67 → 0.59 | −13.4 | −15.6 |
