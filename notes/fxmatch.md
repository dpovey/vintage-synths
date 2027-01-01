# fxmatch: an effect or a drum against its circuit and against a real one

For whoever builds or checks [an effect from its circuit](building-an-effect.md), or a drum machine: which command answers what, and what each can't tell. It works with a unit's drawing, its published measurements and recordings of a real one.
Diagram: [fxmatch-flow.html](fxmatch-flow.html); select a box for what goes in, what comes out and what it replaces.

It needs `ngspice` and `uv` (`brew install ngspice uv`).

| Question | Command |
|---|---|
| What does this scan say, and where on the sheet? | `fxmatch.py sheet notes.pdf --page 13 --out FOLDER`, then `--at 250 300 400 450` for one place, larger |
| Did two readers type the same circuit from the drawing? | `fxmatch.py readings reading-a reading-b` |
| Has the solver's circuit the drawing's parts? | `fxmatch.py wiring vibe` |
| Is it as loud at each frequency, and where are its peaks and notches? | `fxmatch.py curve vibe dark bright` |
| Does it agree with a paper's figure? | `fxmatch.py curve wah heel --measured scripts/measured/wah-heel.txt` |
| Does it distort alike, from soft to loud? How much folds back? | `fxmatch.py drive vibe mean --hz 110 1000` |
| What values have the parts that no drawing gives? | `fxmatch.py fit wah heel=heel.txt --hold toe=toe.txt --free coil=0.3:0.8 loss=1e4:1e6` |
| Which bands, levels and moments differ from a recording of a real one? | `fxmatch.py pair dry.wav wet.wav ours.wav`, or `--unit rat` in place of the last file |
| How fast does the real one move, and does ours move alike? | `fxmatch.py movement wet.wav ours.wav --dry dry.wav` |
| Does a drum or a single note start, sound and die away like the real one's? | `fxmatch.py hit --real a1.wav a2.wav a3.wav --ours b1.wav b2.wav b3.wav` |
| Is there a recording of a real one? | `fxmatch.py fetch RAT Bridge/6-3 Neck/5-2` |

All are in `scripts/`; `-h` after a command lists its options. `vibe` stands for `scripts/vibe_circuit.py`, which ends with a [`UNIT`](building-an-effect.md#4-the-two-compared).
With `--within DB` a command ends with an error if ours is further off, so a script can use it: `curve` and `drive` go by the worst place, `pair` and `fit` by the rms over all, so one octave may be further off. `fit`, `movement`, `readings`, `hit` and `sheet` do so without it, also when they can't tell. `wiring` only lists what differs, for you to judge, so a script can't rely on it.

## Results of ngspice are kept

`spice.run` keeps each result in `target/ngspice` and gives it again when the same is asked: the same netlist, commands and columns, the same files behind `.include` and `.lib` with those that they include, the same ngspice with its start-up files.
What it can't be sure of, such as random numbers or a command that reads a file, it calculates each time. It keeps 2 GB, and drops what was used longest ago.

- **To go without:** `fxmatch.py --fresh ...`, or `SPICE_FRESH=1` for any script.
- **A run that takes too long** ends after `spice.SECONDS` of processor time, with the netlist's first line and the commands.
- **A run that ngspice gave up** gives what it had by then, and ngspice calls that a success. `spice.run` says `BEWARE` and doesn't keep it.
- **A wave that ends before the time `tran` asked for** gets the same warning. One that `stop` or `step` cuts on purpose gets none, and isn't kept either.
- **A result cut short by a full disk** ends the script with an error, whether of `tran`, `ac` or `dc`. So do two whole ones: with `set numdgt=3`, and with a column of an earlier `tran` than the last.
- **A script that starts ngspice itself** has none of this. It can ask `spice.cut_short` whether its wave is whole.

## Reading the results

**`sheet`** makes pictures of at most 1400 pixels, enlarged so that the drawing's small letters are 18 pixels tall. `index.md` says what each shows, in thousandths of the sheet's width and height, and `overview.png` shows them all. Neighbours share a fifth.
It refuses a folder inside any Git checkout, or one that leads there by a link. It also refuses pictures under 200 dots on a side and over 400 million dots. It warns where the scan's letters have fewer than 9 dots, and where it can't tell how tall they are. It doesn't read: a smudged digit stays smudged.

**`readings`** takes two netlists, or two folders with a netlist for each part of the machine and perhaps a `parts.csv` (columns `part` and `printed` or `value`, and `sure` and `why` for what was hard to read). Parts need the drawing's numbers. SPICE wants the kind first, so VR51 is `RVR51a` and `RVR51b`. Nodes may have any names.

- **It names** each part with another value, type or connection, one that is turned round, one that only one reader has, and one with another number at the same place.
- **It also finds** what ngspice reads otherwise than it was meant, even if both readers typed that: `1M` is a thousandth of an ohm, `4k7` is 4 k, and a capacitor of `0.022` has 0.022 farads.
- **It compares the volts** that sources hold or send into each node. It names each source that only one reader has, and each that it can't read. The volts at which `.ic` begins a node count too.
- **It can't tell** what both misread alike or both left out, so give the two readers nothing of each other's.
- **It doesn't compare** what stands for the inside of a chip that the two built in different ways, and names the chip. It compares a transistor's type, not the numbers of its model, which no drawing gives.
- **Knobs may stand anywhere** if both have the potentiometer's whole value in their `parts.csv`. Without that, another setting shows as another value.
- **It can't tell which way round** a capacitor of 1 µF or more is, as SPICE has no plus, and says so where the two typed its ends in other orders.

**`hit`** measures each stroke by itself and compares the middle one of ours with the middle one of the real: attack, how long all of it and each octave take to fall by 10, 20 and 30 dB, pitch from 10 to 640 ms, how loud and how high each line is that every stroke has, and how the octaves are balanced over the first 100 ms.

- **It takes three strokes of each or more,** and gives no verdict on fewer. A cymbal's oscillators run on between strokes, so one stroke can be twice as long as the next.
- **A figure agrees or differs** only if that holds for the range in which the middle of all strokes lies, 19 times in 20. One line or octave among dozens differs only at 999 in 1000, as a few would by chance. Otherwise it says how many strokes would settle it.
- **Agreeing means** within 10 % (or 5 ms) in a fall, 1 % in pitch, 3 dB in an octave, 6 dB in a line, 25 % (or 2 ms) in the attack.
- **A line's pitch** it tells to 1 % in strokes that hold their pitch, a sixth of a semitone. Where pitch wanders from stroke to stroke, or hiss covers the line, it takes more, and a line that can't be settled makes the verdict "can't tell". Each report says how far off a line would have to be to show.
- **Snares and plain noise** never come out as alike, so it can find a fault in them but not confirm them.
- **Its last lines say what it didn't compare,** also when all the rest is alike. Read them before you call a drum right.
- **Hiss or hum in a recording** hides the end of a fall, and above 38 dB below the stroke also the attack. It compares down to 10 dB above the hiss, and can't tell the rest.
- **A clipped recording** gets no verdict. If a filter came after the clipping, its tops are no longer flat and `hit` can't see it.
- **A recording that breaks off** counts up to there, also where the last bit's noise follows. What would have come after, it can't tell. A fade into a hiss at about -54 dB it doesn't see as a cut.
- **A tom that loses 20 % within its first 10 ms,** and then falls as the real one does, passes.
- **Strokes at other settings of the knobs** pass for strokes that differ. Give it one setting.
- **How loud it is** it compares only with `--levels-kept`.
- **Two tones less than 25 Hz apart** count as one line, and further apart in strokes shorter than 160 ms. It compares the 40 loudest lines of each, down to 20 dB below the loudest. An octave more than 30 dB below the loudest counts only if ours has more of it.

**What isn't sound** `hit`, `pair` and `movement` refuse: numbers without a header, and samples of 16 bits or more whose header names another size or byte order. Samples of 8 bits under a header of 16 they take for sound. A header inside the sound, as in most files of one set of a TR-909, is said and left out.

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
| `readings`, two readings of Roland's CR-78, 443 and 478 parts | not known: this was its trial | 59 differences. 43 are parts that only one has, five of them at D350, and 7 are connections, such as R650 and R651 at each other's pin of IC502. Two nodes get other volts. C565 is 27 pF in one and 47 in the other |
| `readings`, one of the two against a copy with other node names, other order and one slip | 160 slips: 40 values, 40 parts left out, 40 turned round, 40 moved to another node | 159 found by name, with nothing else. The other was inside a chip, which it says it doesn't compare. Without a slip it finds nothing |
| `sheet`, page 13 of the CR-78's service notes | the page's print | six pictures, in which the small values can be read |
| `hit`, 7 cymbal strokes out of a real KR-55's loops against 16 of [Drum-K79](drumk79.md)'s | not known | nothing differs for sure. The four strongest lines are within 3 Hz, and the falls at 8 and 16 kHz agree. Ours has 3.6 dB more at 16 kHz, which 7 strokes don't settle. The recordings hiss 35 dB below the stroke, so the attack and the end of the fall can't be told |

EGFxSet (Pedroza, Meza-de la Rosa, Roman and others, 2022) is under [CC BY 4.0](https://zenodo.org/records/7044411).

## Decisions

| Question | Choice | Why |
|---|---|---|
| In `refmatch`, which compares a cover with its record? | no, here | that is about songs, stems and notes, and is private. Whoever builds an effect from this repository needs these |
| How is ours played? | through a test of the circuit, `bench::play` | it needs no plug-in, takes volts, and runs at any rate. For a finished plug-in give `pair` and `movement` a file. `auhost feed` takes a header of 44 bytes: ffmpeg writes a longer one, which then plays as a click, unless it gets `-fflags +bitexact -flags:a +bitexact -map_metadata -1` |
| Who types the settings? | the `UNIT`, once | ngspice and ours get the same numbers, and a knob that ours doesn't ask for is an error |
| Who compares the middles in `hit`? | Student's t for the middle of a few strokes, with no fitted limits | three strokes that vary by a quarter can't show 10 %, and it should say so |
| Why pair parts by their numbers in `readings`, and by their values in `wiring`? | our solver's netlist has no numbers | with numbers, equal parts that changed places show too |
| Everything in the first proposal? | all but the slow release of a compressor | the LA-2A is the first to need it, and [its recordings](next-effects.md#recordings-to-compare-with) are one archive of 20 GB, so it couldn't be tried on a real one yet |
| `vibe_lamp.py`, which fits the Uni-Vibe's lamp? | left as it is | it fits 21 values to a table and two figures of movement; `fit` is for curves |
