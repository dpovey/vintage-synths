# fxmatch: an effect against its circuit and against a real one

For whoever builds or checks [an effect from its circuit](building-an-effect.md): which command answers what, and what each can't tell. It works with a unit's drawing, its published measurements and recordings of a real one.
Diagram: [fxmatch-flow.html](fxmatch-flow.html); select a box for what goes in, what comes out and what it replaces.

It needs `ngspice` and `uv` (`brew install ngspice uv`).

| Question | Command |
|---|---|
| Has the solver's circuit the drawing's parts? | `fxmatch.py wiring vibe` |
| Is it as loud at each frequency, and where are its peaks and notches? | `fxmatch.py curve vibe dark bright` |
| Does it agree with a paper's figure? | `fxmatch.py curve wah heel --measured scripts/measured/wah-heel.txt` |
| Does it distort alike, from soft to loud? How much folds back? | `fxmatch.py drive vibe mean --hz 110 1000` |
| What values have the parts that no drawing gives? | `fxmatch.py fit wah heel=heel.txt --hold toe=toe.txt --free coil=0.3:0.8 loss=1e4:1e6` |
| Which bands, levels and moments differ from a recording of a real one? | `fxmatch.py pair dry.wav wet.wav ours.wav`, or `--unit rat` in place of the last file |
| How fast does the real one move, and does ours move alike? | `fxmatch.py movement wet.wav ours.wav --dry dry.wav` |
| Is there a recording of a real one? | `fxmatch.py fetch RAT Bridge/6-3 Neck/5-2` |

All are in `scripts/`; `-h` after a command lists its options. `vibe` stands for `scripts/vibe_circuit.py`, which ends with a [`UNIT`](building-an-effect.md#4-the-two-compared).
With `--within DB` a command ends with an error if ours is further off, so a script can use it: `curve` and `drive` go by the worst place, `pair` and `fit` by the rms over all, so one octave may be further off. `fit` and `movement` do so when they can't tell. `wiring` only lists what differs, for you to judge, so a script can't rely on it.

## Reading the results

**`curve`** is about small sounds, with the knobs standing still. The greatest difference is often beside a notch, where a few hertz are many dB: compare the dips themselves too. It names three causes apart:

- what the solver's steps cost, by playing ours again in steps four times as fine;
- what our simpler transistors leave out, by the `alike` in the `UNIT`;
- what is left: a fault.

**`drive`** compares harmonics that are less than 60 dB below the tone: the 2nd to the 5th each by itself, and all from the 6th to 20 kHz as one. It also says if the tone comes out upside down, if a harmonic up to the 10th, and 10 kHz, is turned the other way (then ours bends on the wrong side, which no level shows) and if ours hums with nothing going in. Its rows are ready to be a test's numbers. What folds back is measured with tones of 3110 and 5002 Hz, since what folds in a tone like 1000 Hz at 96 kHz lands on its harmonics and can't be seen.
This is at the circuit's own rate; the plug-in's way back to the host's rate comes on top.

**`fit`** starts from several places, and then moves each part away from its best value, with the others following, until the fit is a tenth of a dB worse. That range is printed. Where its ends are more than 1.35 times apart, or only `--free` stops it, the points don't settle the part.
A fit that is more than 0.5 dB off (`--within`) means that the drawing doesn't make the points, whatever the values. Hold a setting back with `--hold`: without that, a good fit shows only that the circuit can be bent to the points.

**`pair`** finds how late the real one is, up to half a second, and takes out the gain that most octaves share. Then:

- **How loud the unit is** it tells only with `--levels-kept`. EGFxSet evened its files out.
- **How many volts went in** no recording says. With `--unit` it tries several (`--volts`) and shows the nearest, so that much is fitted.
- **On a single note that dies away,** soft and late are the same moments, and it says that it can't part them.
- **It compares how loud each octave is,** not which harmonics, nor phase. It looks every 10 ms at 43 ms of sound, so the attack of a compressor is blurred.
- **Where the recording has only hiss** it compares nothing, unless ours is louder there. Noise that was sent in loud isn't hiss.
- **Below 2 times as clear as any other place** the delay is marked as doubtful. A strong distortion does that to a right one too: say it with `--late` if you know it.
- **Upside down** counts as a fault; where it can't tell, it says so. With `--levels-kept`, so does being louder. A stereo file is taken as its mean, with a warning if its sides differ; `--channel` takes one.

**`movement`** follows the partials of a chord or a low note that rings on. It needs five partials that stand apart. With `--dry` the note's own movement is taken out.

- **It can't judge a phaser by single notes of EGFxSet:** the recording's own turns are 3.3 to 4.4 dB apart there (F-1149). `phase45_recording.py` leaves out the moments where they disagree.
- **It can't tell** where odd turns differ from even ones by more than half of the movement: then nothing repeats.
- **Ours has to beat wrong movements** that get the same freedom, its own run backwards and with its partials exchanged. A sweep that goes up as it goes down is its own backwards, so there only the second counts.
- **To move alike, ours also has to be as fast** (3 %) **and as deep** (0.75 to 1.33 times), and one turn less than half of the movement off.
- **Two strings that beat** repeat as well as an effect does. Give it the dry sound: if that repeats at the same speed, it can't tell. Without it, it warns.
- **Every partial of a tremolo moves alike,** so exchanging them changes nothing, and it can't tell a right one from a wrong one.
- **It follows partials up to 2 kHz** and takes out how loud each is: ask `pair` about the rest.
- **It needs three turns or more.** It looks up to 8 turns a second, and further where a multiple fits as well: 9 a second is found, but at 12 the partials of a chord blur, and it can't tell.

## Checked against known answers

`scripts/fxmatch_tests.py`, which `scripts/check.sh` runs, gives each command something with a known answer and then a fault to find. On real circuits and units:

| Command | Known | `fxmatch` |
|---|---|---|
| `curve vibe` | [Phase-Se68's notches](phase-se68.md#where-the-notches-are): 95 Hz dark, 437 at the mean, 168 Hz and 9.5 kHz bright | 95.3, 437.6, 167.7 and 9505 Hz in ngspice; ours has the last at 9.2 kHz, as its tests found |
| `drive vibe mean,vibrato=1` | at 1 V: 1.892 V out, harmonics 27.8 and 28.5 dB below | the same. With the same transistors on both sides, solver and ngspice are within 0.2 dB from 0.2 to 4 V |
| `fit wah`, its coil from the paper's heel curve, with the toe held back | [the drawing's 0.5 H](wah-du82.md) | 0.503 H, 0.489 to 0.519 do as well; the toe is 0.44 dB rms off. What the coil's core loses isn't settled: 29 kΩ to 1 MΩ beside it |
| `movement`, the chord of [Phase-Se68's recording](phase-se68.md#against-a-recording-of-a-real-one) | 1.37 turns a second, 3.7 dB | the same: `vibe_recording.py` now uses its functions |
| `movement`, four EGFxSet notes through a Phase 45 | "120 bpm", so about 2 a second | 1.92 in each |
| the same through a CE-3 | "120 bpm" | 2.16 in each |
| the same through a RAT, which doesn't move | none | can't tell, in each |
| `pair`, a RAT | its files are cut to start together | 1 to 4 samples apart in four notes, marked as doubtful, as a RAT leaves little of the shape |

EGFxSet (Pedroza, Meza-de la Rosa, Roman and others, 2022) is under [CC BY 4.0](https://zenodo.org/records/7044411).

## Decisions

| Question | Choice | Why |
|---|---|---|
| In `refmatch`, which compares a cover with its record? | no, here | that is about songs, stems and notes, and is private. Whoever builds an effect from this repository needs these |
| How is ours played? | through a test of the circuit, `bench::play` | it needs no plug-in, takes volts, and runs at any rate. For a finished plug-in give `pair` and `movement` a file. `auhost feed` takes a header of 44 bytes: ffmpeg writes a longer one, which then plays as a click, unless it gets `-fflags +bitexact -flags:a +bitexact -map_metadata -1` |
| Who types the settings? | the `UNIT`, once | ngspice and ours get the same numbers, and a knob that ours doesn't ask for is an error |
| Everything in the first proposal? | all but the slow release of a compressor | the LA-2A is the first to need it, and [its recordings](next-effects.md#recordings-to-compare-with) are one archive of 20 GB, so it couldn't be tried on a real one yet |
| `vibe_lamp.py`, which fits the Uni-Vibe's lamp? | left as it is | it fits 21 values to a table and two figures of movement; `fit` is for curves |
