# Synths against recordings of the originals

What recordings of the originals say about our synths, what was corrected, what [could be](#proposed-corrections), and what no recording could tell. For whoever changes a synth's sound or finds a better recording.
Some sources don't say outright that they are of hardware, or which model; each section says so. The numbers are findings in [findings.md](findings.md); this page has the overview, the method and the sources.

| Synth | Compared | Agreement | Corrected | Still unknown |
|---|---|---|---|---|
| [Mono-R82](#mono-r82-and-the-sh-101) | pulse width and its modulation, self-oscillation, filter, sub, envelope | pulse width; four poles; bass lost to resonance; the envelope's law; its LFO goes faster | sub 6 dB quieter; not yet [the pulse, too loud, and self-oscillation, too clean](#proposed-corrections) | envelopes' times, noise's level |
| [Duo-A78](#duo-a78-and-the-odyssey) | how steeply the filter falls, a square, a glide | four poles; the glide up | nothing | the glide down, the square's exact width, saw, envelopes, resonance, ranges |
| [Mono-K78](#mono-k78-and-the-ms-20) | waves, glide, the later low-pass whistling | square, PW range, the whistle | narrow pulse 12 → 7 %; triangle rounded at one tip; glide in volts, with an even fall; cutoffs from 27 Hz to 19.5 kHz, not 50 Hz to 15 kHz | the early filters, filter slope, envelopes, drift |
| [Bass-R81](#bass-r81-and-the-tb-303) | square, saw, filter, accents, gate | square's width and tone, saw up to its 5th harmonic, filter with and without resonance, accent's height, gate | shortest decay 68 → 80 ms, which is also every accent's; how a note starts | slide, the square at other pitches, how the knobs turn |
| [Twin-Y77](#twin-y77-and-the-cs-80) | waves, pulse width, noise, resonance, spread, how 14 fixed tones rise and fall | saw, pulse, high-pass at its lowest | resonance's scale, width modulation ±20 → ±40 points, darker noise, sine with harmonics, voices differ in level, the amplifier's decay, 13 fixed tones | release, the filter's envelope, touch, ring modulator, tremolo and chorus |
| [Drum-K79](#drum-k79-and-the-kr-55) | all twelve sounds, one unit; its loops for steps, swing and balance | pitches within 1.5 % from 50 ms on, but for the snare drum's and the rim shot's, most times, the metal's bands | which way the toms' switch works; the hi-hats' and the cymbal's balance | volts, how the knobs turn, why the cymbal stays loud longer |
| [Drum-R80](#drum-r80-and-the-tr-808) | all sixteen sounds at up to 25 settings, three units | toms, rim shot, maracas, accents | snare drum's tones, wires and length, hand clap, claves, bass drum, cow bell, cymbal, hi-hats | volts, the noise's own spectrum, how the knobs turn |
| [Drum-R78](drum-r78.md#against-the-recordings) (CR-78) | ten of its fourteen voices, one stroke of each, one unit: F-1272 | hi-hat, cymbal and maracas: length and octave bands; the pitch of bongos and conga | the coils' losses | claves 7 % and rim shot 8 % lower than that unit; levels; tambourine, guiro, cow bell, metallic beat |
| [Drum-K66](drum-k66.md#against-a-recording) (Mini Pops 7) | all fifteen voices, one stroke of each, one unit, from KB6's set, which may not be passed on: F-2021, F-1864 | pitches within 6 %, the tambourine apart; hi-hat, cymbals, quijada and guiro within 1.2 dB rms in thirds of an octave | how long bass drum and small bongo ring, and the snares' coils | why the tambourine is 400 Hz higher, how the trimmers stood, the claves' length |
| [Drum-R81](drum-r81.md#against-a-recording) (TR-606) | all seven drums, plain and accented, one unit, from a set without a licence: F-2015 | pitches within 8 %; snare, cymbal and hi-hats within 2.1 dB rms in thirds of an octave | the trigger's length | why the cymbal's tail is shorter there, where its knobs stood |
| [Drum-R83](drumr83.md#what-was-checked) (TR-909) | the seven analogue drums at up to 52 settings, one unit: F-1123 to F-1127 | snare, toms and clap: pitch, length and octave bands; the bass drum's bands | two gains, of the transistors that open a sound (F-1122) | why the bass drum is 9 % higher and the rim shot has less low end; volts |
| [Hybrid-R87](#hybrid-r87-and-the-d-550) | the factory bank's settings, eight factory patches made of waves only, one unit | patch files, pitches, harmonics of open waves, length of times | the filter, the level envelope, touch on the level, partial balance, ring modulator, LFOs, Chorus 1 and 2 and Dimension, Tremolo's rate, the sides of output modes 2 to 4 | reverb, half of the chorus types, vibrato by lever and touch; its sampled sounds are our own |
| [Quad-R78](#quad-r78-and-the-jupiter-4) | saw, square and pulse on 18 keys; spread, glide and arpeggio | saw, square, spread, glide | nothing | why the pulse's width follows the keys there, filter, envelopes |
| [String-A74](#string-a74-and-the-solina) | tuning, 26 keys' harmonics, ensemble, release, crescendo | all five, the highest keys apart | set from these recordings | bass cut and bass level, stereo |
| [Organ-H55](organ-h55.md#recordings) (Hammond B-3, Leslie 122) | the gears of one note and the leakage, on an M-100; how a cabinet's horn and drum speed up and slow down, model not said: F-1641, F-1642, F-1647 | the ramps, as they were fitted | nothing | the tone of every drawbar, key click, vibrato, percussion, how deep the drum's tremolo is |
| [Rotor-Le63](rotor-le63.md#what-was-checked) (Leslie 122) | how horn and drum speed up and slow down, by Organ-H55's recording | as Organ-H55 | nothing | tone, tremolo, growl: no recording with its dry sound found |
| [Sample-F83](#sample-f83-and-the-fairlight-cmi) | playback rate of one low note, the images around it | rate, and a staircase through a low-pass | nothing | filter's slope and range, envelopes, loops, vibrato, touch, sampling |
| Mono-M70 (Minimoog) | triangle, shark tooth, square, narrow pulse, pitch wander: F-58, F-59 | saw | the four waves, drift | filter, drive, contours: F-60 |
| [Poly-R82](#poly-r82-and-the-juno-6) (Juno-60) | chorus, levels, pulse width, high-pass, bender: F-31 to F-34; the waves of a Juno-6 | filter's calibration; the Juno-6's levels | set from the Juno-60's recordings | bass lost to resonance, drive: F-35 |
| Digi-Y83 (DX7) | no recording; 256 factory voices against MSFA, an open-source engine: F-337 | loudness within 0.2 dB, spectrum within 1.6 dB | nothing | everything only a real unit can show: F-101 |
| [Digi-C84](digi-c84.md#three-waves-that-the-recordings-correct) (CZ-101) | all pairs of waves with every window on a CZ-1, which has the same chip: 440 notes, F-1100 | within 0.8 dB, all of them | three waves that MAME's model of the chip has differently | envelopes' times, warps below the highest, the output filter |
| Chorus-R82, Ensemble-A74 | the Juno-60's chorus and the Solina's ensemble, as in Poly-R82 and String-A74: F-31, F-119 | both | set from these recordings | the other choruses |
| [Phase-Se68](phase-se68.md#against-a-recording-of-a-real-one) (Uni-Vibe) | how a chord's partials move at 1.4 Hz, one unit: F-611 | the shape of the sweep, with INTENSITY higher than the player's | nothing | other speeds, clipping, why the knobs differ |
| [Comp-Ur70](comp-ur70.md#against-recordings-of-a-real-one) (1176LN) | guitar and bass with all buttons in, one later unit, one setting: F-1925, F-2004 | how the loudness moves, within 0.7 to 1 dB rms | nothing | why the real one is dirtier on bass; single buttons, fast times, how loud it was fed |
| [Comp-Te62](comp-te62.md#the-cell) (LA-2A) | how the gain moves, two units | COMPRESS within 0.5 to 0.9 dB rms at eight places of PEAK REDUCTION; five excerpts of the second unit within 0.3 to 0.9 | nothing | how it behaves for minutes, and at the highest settings with loud bass, where ours turns down too much |
| Comp-Ad72 (F760X) | nothing: no recording that we may use was found (F-1551) | — | nothing | everything |
| [Phase-Cm74](phase-unit.md#what-the-film-says) (Countryman 968) | FIREWORKS only, the fault of the BBC Radiophonic Workshop's unit, in three hits of a 1982 film: F-523 | the third hit, kept aside, within 3.7 dB over eight bands | set from the other two | the healthy unit's sound; after 1.1 s ours whistles more often |
| Phase-Mx74 (Phase 90) | nothing: EGFxSet's phaser is a Phase 45, another circuit | — | nothing | everything |
| Phase-Eh74 (Small Stone) | nothing: no recording with its dry sound and a licence was found | — | nothing | everything |
| Flange-An79 (A/DA Flanger) | nothing: Mode Zero's recordings of one, some with their dry sound, are gone from the web; none other with its dry sound and a licence was found | — | nothing | everything, first of all its loss and treble at the top of the sweep; its circuit agrees with ngspice: F-1945 |
| Phase-Mx76 (Phase 100) | nothing: none with its dry sound and a licence was found | — | nothing | everything; its circuit agrees with ngspice: F-1610 |
| [Phase-Mx75](phase-mx75.md#against-recordings-of-a-real-one) (Phase 45) | eight guitar notes, dry and through one unit, at one speed: F-1618 | all: 0.6 to 1.6 dB rms off where the notes' turns agree with each other | its transistors and trimmer set from five of the notes | other speeds, how far loud sounds bend, how loud it is |
| [Wah-Du82](wah-du82.md#against-recordings-of-a-real-one) (Cry Baby) | how far the peak travels in two clean recordings of one unit, with no dry sound: F-724. Its curve against a measured pedal: F-720 | within our range | nothing | the curve, the low end of the travel, the pot's curve |
| [Drive-Pc79](drive-pc79.md#against-recordings-of-a-real-one) (Rat) | five guitar notes, dry and through a RAT2 with a later chip, at one setting: F-814 | all: 1.4 to 2.4 dB rms off, 1.2 to 2.1 with the later chip's speed | nothing | other settings, how loud it is, one with an LM308 |
| [Fuzz-Eh70](fuzz-eh70.md#against-recordings-of-a-real-one) (Big Muff) | guitar and bass, dry and through one of a version not said, at one setting: F-1064 | Ram's Head and late 1970s: 2.0 to 2.4 dB rms off, with a high-pass fitted behind the pedal | nothing | other settings, how loud it is, the Triangle, the Green Russian |
| [Organ-Vo66](organ-vo66.md#recordings) (Vox Continental) | nothing: the one usable recording has other notes over every held one, F-1296 | — | nothing | everything; its circuits agree with ngspice: F-1290 |
| Fuzz-Da66 (Fuzz Face, Rangemaster) | nothing: [only copies and an emulation](fuzz-da66.md#recordings) | — | nothing | everything; its circuits agree with another simulation of the same drawings: F-1360 |
| Fuzz-Se73 (FY-2) | nothing: [none with a licence found](fuzz-se73.md#recordings) | — | nothing | everything; its circuit agrees with another simulation of the same redraw: F-1630 |
| Fuzz-Ty75 (Octavia) | nothing: [only copies, without the dry sound](fuzz-ty75.md#recordings) | — | nothing | everything; its circuit agrees with another simulation of the maker's drawing: F-1626 |
| Fuzz-If75 (Harmonic Percolator) | nothing: [none with its dry sound found](fuzz-if75.md#recordings) | — | nothing | everything; its circuit agrees with ngspice and with the volts of two copies: F-1941, F-1939 |
| [Filter-Ma74](filter-ma74.md#what-was-checked) (Maestro FSH-1) | nothing: no recording with its dry sound found | — | nothing | everything; its circuit agrees with ngspice: F-1200 |
| [Filter-Sy75](filter-sy75.md#recordings) (Systech Harmonic Energizer) | nothing: no recording with its dry sound found | — | nothing | everything; its circuit agrees with ngspice: F-1977 |
| [Filter-Mu72](filter-mu72.md#what-was-checked) (Mu-Tron III) | nothing: no recording with its dry sound found | — | nothing | everything, first of all how fast its light sensors are; its circuit agrees with ngspice: F-1204 |
| [Phase-Mu75](phase-mu75.md#what-was-checked) (Mu-Tron Bi-Phase) | nothing: no recording that we may use found | — | nothing | everything, first of all its light sensors; its circuit agrees with ngspice: F-1821 |
| [Eq-Pu61](eq-pu61.md#what-was-checked) (Pultec EQP-1A) | nothing: no recording with its dry sound found that we may use | — | nothing | everything, first of all its iron; its curves are the maker's printed ones within 0.49 dB rms, and it agrees with ngspice: F-1967, F-1961 |
| [Comp-Fa59](comp-fa59.md) (Fairchild 670) | nothing: no recording with its dry sound found that we may use | — | nothing | everything; it agrees with the maker's printed curves within 1 dB but for one, and with ngspice: F-1997, F-1998 |
| [Flange-Eh78](flange-eh78.md#against-recordings) (Deluxe Electric Mistress) | how the delay moves, in one recording of a real one and three notes through a copy: F-1085 | the shape of the sweep, and that dry and delayed add: F-1086 | nothing | how the knobs are marked, tone |
| [Echo-R77](echo-r77.md#fitted-set-and-assumed) (RE-301) | no RE-301 with its dry sound found. An RE-201's impulse response, one unit with the same heads: F-1511 | the heads' losses, 0.31 dB rms off up to 12 kHz, 1.6 at worst | the heads' distance, gap and edges | the tape's overload, wow and flutter, chorus and spring |
| [Drive-Ib79](drive-ib79.md#against-recordings-of-a-real-one) (Tube Screamer) | five guitar notes, dry and through a Tube Screamer Mini, at one setting: F-1184 | the TS808 at the setting that the set names: 0.5 to 0.9 dB rms off | nothing | other settings, how loud it is, a TS808 or TS9 itself, the SD-1 |
| [Plate-Et57](plate-et57.md#against-recordings-of-a-real-one) (EMT 140) | how long it rings at five damper settings, one unit's 15 measured responses: F-1533 | DARK, about 8 % rms off | DARK's loss set from these recordings | its loudness by frequency, because of an unknown equaliser; how it changes with age |
| Poly-S78 (Prophet-5) | nothing: [the only lossless samples are out of reach](#waiting-for-a-person) | — | nothing | everything |
| Octa-Ob80 (OB-Xa) | nothing: [even the later OB-8's samples are out of reach](#waiting-for-a-person) | — | nothing | everything |
| Mono-Ob74 (SEM 1A) | nothing: hardly any recording of an original found, and none of single sounds | — | nothing | everything; it agrees with ngspice's simulation of the drawing: F-1311 |
| Octa-R81 (Jupiter-8) | nothing: [only finished sounds](#looked-at-and-not-used) | — | nothing | everything; its filter agrees with another simulation of the same drawing: F-641 |
| Table-P82 (PPG Wave 2.2) | nothing: [only finished sounds](#looked-at-and-not-used). Its waves are our own, so only filter and envelopes could be compared | — | nothing | everything |
| [Grid-E71](#grid-e71-and-the-vcs3) (Synthi A) | the filter's slope on noise, an oscillator's sweep | nothing speaks against either | nothing | nearly everything: the recordings give no settings |
| Desk-E71 (Synthi 100) | nothing: no recording of single sounds found | — | nothing | everything |
| Wire-Om75 (ondes Martenot) | nothing: [no recording of one that may be downloaded](#looked-at-and-not-used) | — | nothing | everything |
| Frankensynth-26 | has no original | — | — | — |

## Proposed corrections

None of these is made yet. "Certainty" is high where two units or two kinds of source agree, or one unit shows the same on every key; medium otherwise, or low where the row says why.

| Synth | Now | The original | Certainty | What would sound different |
|---|---|---|---|---|
| Mono-R82, self-oscillation | 3rd harmonic 55 dB below the 1st at the top of RESONANCE, less below it | 37 to 40 dB below at 500 to 300 Hz, 43 to 51 at 120, in 13 sweeps of one unit; 41 in one of two other samples and 57 in the other | low: the recordings disagree, and it isn't known what part makes it | a whistling filter with a little more edge, hardly audible alone |
| Mono-R82, pulse | as high as the saw | about 0.68 of it, from the resistors (680 kΩ for 470) and [measurements by others](#mono-r82-and-the-sh-101) on three units; not measured by us | medium | the pulse 3 dB quieter |

Frankensynth-26's Mono-R82 oscillator still has its sub as high as the saw, because its patches were balanced with it.

The corrections of Bass-R81 and Mono-K78 changed 29 renders and no others: all 21 patches of Bass-R81 and how it opens, by up to 0.7 LUFS, and on Mono-K78 Cellar Kick, Clockwork Thrush, Hollow Reed, Kettle Choir,
Thumb Siren, Alpine Whistle and Yellow Nodder, by up to 0.2. No setting of a patch was changed.
Those of Drum-R80 and Mono-R82 changed 18 renders and no others: every Drum-R80 kit that uses the snare drum or the closed hi-hat, and the three Mono-R82 patches with a sub, which were [set anew](#patches-set-anew).
Hybrid-R87's changed all 27 of its patches, which were [set anew](#patches-set-anew) to sound as before, and how it opens, 3.2 LUFS louder. A project saved earlier loads with its settings, and sounds different.
Twin-Y77's changed all of its own. Its house patches and three of its song patches were set anew to sound as before; a project saved earlier loads with its settings, and sounds different.

### Patches set anew

| Patch | Changed | Why |
|---|---|---|
| All 26 of Mono-K78 | both cutoffs, PEAK, VCO 2 LEVEL, VOLUME | the cutoffs are at the same frequencies, the filters ring about as before ([F-785](findings.md#mono-k78-based-on-the-korg-ms-20)) and most patches are as loud; the tone moves by 0.9 to 6.4 dB rms over octave bands ([F-781](findings.md#mono-k78-based-on-the-korg-ms-20)) |
| Hopscotch, Laundromat, Long Shadow, Night Bakery, Borrowed Machine, Budokan Clap and Seaside Studio, Drum-R80 | hand clap's level down by 0.08 | the clap is as loud as before; it was 1.6 to 3.9 dB louder at the same level |
| Ghost Train, Long Shadow, Night Bakery, Paper Lanterns, Slow Tide, Budokan Clap and Seaside Studio, Drum-R80 | rim shot's level up by 0.13 or 0.14 | the rim shot is about as loud as before |
| All 19 of Drum-R80 | bass drum's level up by 0.08 to 0.1, cow bell's by 0.02 to 0.04; cymbal's and hi-hats' down by 0.04 to 0.08 | each drum is about as loud as before; the kits are within 0.8 LUFS |
| All 17 of String-A74 | SUSTAIN LENGTH | notes fall by 20 dB in the time they did ([F-1414](findings.md#string-a74-based-on-the-arp-solina-string-ensemble)); the slider now follows the original's ([F-843](findings.md#string-a74-based-on-the-arp-solina-string-ensemble)) |
| Hollow Lead, Mono-R82 | SUB 0.25 → 0.48 | sounds as before |
| Rubber Bass, Mono-R82 | SUB 0.7 → 1, its highest | the sub is still 2.6 dB weaker against the saw, and the patch 1.9 LUFS quieter |
| Sub Floor, Mono-R82 | volume 0.95 → 1, its highest; SUB was at its highest already | the patch is 4.6 LUFS quieter |
| All 27 of Hybrid-R87 | levels, touch, envelope times and levels, cutoffs, filter envelopes, pulse widths, partial balance, rates and depths of LFOs and chorus, volume | sound as before: within 0.2 LUFS, and octave bands within 0.2 to 2.4 dB rms over the demo phrase, struck hard or softly |
| Under the Pier, Hybrid-R87 | upper chorus depth 100, its highest | its flanger sweeps 0.6 as far as before; of 40 to 100 other settings none came nearer |
| 16 of those, with Chorus 1, Chorus 2 or Dimension, Hybrid-R87 | chorus rate, depth and balance, volume; one pulse width, 44 → 41, in Steel and Straw | sound as before: within 0.2 LUFS, octave bands within 1.3 to 3.3 dB rms, sides against middle within 1.1 dB |
| Wrong Side of the Tape, Hybrid-R87 | lower filter envelope 100, its highest, and cutoff 40 | its filter opens by 4.5 octaves for the former 5.6, short at the bottom; of 40 to 100 other settings none came nearer |

## Method

`scripts/against_recording.py` measures a file in the same way whether it is a recording or a render of ours through the offline host. Its `render` makes ours, after the patch has settled.

- **Waves:** each is divided by a saw recorded through the same path, which takes the filter, the output and the recorder out of both. A pulse's width is where its harmonics vanish.
- **Glides:** the pitch every 5 ms, fitted with a move in hertz and one in semitones.
- **Decays:** where the resonant filter peaks, every half cycle, fitted with an exponential. Bass-R81's shortest, 90 ms, reads as 97 on average and as 85 to 117 by the settings and where the wave starts.
- **Accents:** harmonics 1, 3, 5 and 7 of an accented note against a plain one, at five moments; within 3 % on tones with a known ratio. On Bass-R81 the ratio varies by another 2 to 4 % (standard deviation) with where the wave starts.
- **Filters:** a steady note's harmonics, fitted with a saw, a square or a saw over a square an octave below, through two, three or four equal poles with feedback round them. What it is off by says how many poles there are.
- **A filter that rings by itself:** its pitch and level every 5 ms while an envelope falls, and its harmonics over six periods.
- **Low pulses without a saw to divide by:** the harmonics, fitted with a pulse, one high-pass for the coupling and one low-pass.
- **Noise through a filter:** quarter octaves, fitted with a diode ladder and with two, three and four equal poles, for white noise and for noise with any even tilt.
- **Levels:** how soon a note is within 3 dB of its top, and how many dB a second it falls in the first and the second half of a fall.
- **Drums:** the time to a tenth of the top, the strongest tones, and each octave's share.
- **The patch settles first.** Knobs glide to a patch's values in about 40 ms, so a note struck as the patch loads is heard while they move. `against_recording.py render` and `against_cs80.py` wait 0.3 s; `render.py` alone doesn't, unless told to with `settle`. On Drum-R80 the
  difference is large: the cymbal with both knobs in the middle takes 604 ms settled and 364 unsettled, and SNAPPY at 0 lets wires through that aren't there. All figures for Drum-R80 are of settled patches. F-424 says what it changes for the other synths compared here.
  The column "Twin-Y77 before" is of unsettled patches; on the present build that makes slow rises read 5 to 12 ms long.

`against_recording.py self-test` measures sounds with known settings: widths come back within 0.4 points, heights within 4 %, glide times within 10 %, decays within 15 % (30 % in practice, as above), a filter's
cutoff within 3 % and its feedback within 0.1, a low pulse's width within 0.2 points, a whistle's envelope within 5 % and its 3rd harmonic within 1 dB, the right ladder for each noise, levels' slopes within 10 %, a drum's time within 15 % and its tones within 3 %. A synth is corrected only where the difference is clearly
beyond the larger figure and, where there are two recordings or units, beyond the difference between them. No recording is in this repository.

## Mono-R82 and the SH-101

Two sets of samples and one recording of sweeps, none with settings. One is titled "Roland SH-101 synth samples" and comes from a magazine's cover disc, whose page doesn't say outright that they are of a hardware unit. The other,
by Martin Fay, is seven bass notes and sweeps of a saw at 130 or 260 Hz over its sub, passed on by others without its original page.
The sweeps are 13 falls of the filter ringing by itself, by freezegelman, with no oscillator in them: they say nothing about the sub, the pulse or how much bass the resonance takes.

| | SH-101 | Mono-R82 |
|---|---|---|
| Pulse width as its modulation goes from end to end (FX 36, 149 Hz) | 51 to 4.3 % | 50 to 4.9 % |
| Fastest LFO heard | 39.6 Hz | 30 Hz, the manual's figure |
| Self-oscillation, 3rd harmonic against the 1st | −57 dB at 579 Hz (FX 30), −41 at 289 Hz (FX 20) | −55 dB at the top of RESONANCE, −60 with it at 95 %, at any pitch |
| The same in the 13 sweeps, at 500, 300, 200 and 120 Hz | −37 to −38, −38 to −40, −40 to −45, −43 to −51 dB | |
| Filter's fall after the key is let go | an exponential in octaves in 11 of 13 sweeps, off by 1 to 14 cents over 2 to 3 octaves; the other two are off by 26 and 29 | an exponential in octaves |
| Loudness during that fall | straight in octaves of the filter, within 0.2 to 2 % of its top; in 8 of the 11 it reaches nothing 0.2 to 1.3 octaves above where the filter settles, in 3 at the same place | straight in octaves, within 0.5 %; reaches nothing where the filter settles |
| Filter fitted with four, three and two poles, off by (BS02) | 0.1 to 0.3, 0.3 to 0.6, 0.7 to 1.5 dB | four poles |
| Feedback with much resonance, which sets how much bass is lost; 4 is where it rings by itself | about 3 to 3.5, in fits off by 2 to 3 dB because the filter moves | 3.3 to 3.6 at the top of RESONANCE |
| Sub's height, the saw's being 1 | 0.52 with a steady filter (BS01, BS02), 0.5 to 0.7 in most fits of the resonant ones | 0.52; 1.00 before |

The samples don't say where the sub's slider stood, but the height is close to what the mixer's resistors give in the service notes: 470 kΩ for the saw, 680 for the pulse, 820 for the sub, 150 for the noise. The documents of [Lemus](https://github.com/lemus-dev/lemus),
an open-source emulator, report three units with the sub 0.5 to 0.85 dB below the saw and the pulse 1.1 to 1.5 above it, by their mean power; that is 0.52 to 0.55 and 0.65 to 0.69 of the saw's height.

The LFO stays: one recording against the manual isn't enough to change it.
The filter's own tone is now a [proposal](#proposed-corrections), because the sweeps agree with one of the two samples.
Where its 3rd harmonic arises is open. It weakens as the sound gets lower and quieter, which ours doesn't, but only half as fast as a cubic distortion after the amplifier would make it.
That the loudness is gone before the filter settles may be the amplifier's doing, or a filter that rings less at low notes.

## Duo-A78 and the Odyssey

Two collections, which don't say which model they sampled, hold finished patches: two oscillators, often synced, through a moving filter. The one thing that can be read
without knowing the settings is how steeply the filter falls above its cutoff: 24 to 30 dB an octave in both, a wave's own fall included. That is a four-pole filter, as in Duo-A78 and the Odysseys
after the first, and not the first one's two-pole. A four-pole fit is off by 0.4 to 0.6 dB. Releases steepen towards their end in one collection, at every pitch alike, which may be a fade its makers added.

Two clips by eon_polyphonic, who doesn't name the model or the settings, have single waves:

| | Odyssey | Duo-A78 |
|---|---|---|
| A pulse at 23 Hz, 60 harmonics | 47.6 % wide, the same at four moments, off by 0.24 dB; a high-pass at 61 Hz | 50 % with WIDTH at 0 |
| Glide up from 107 to 334 Hz | an exponential in semitones, 0.59 s, off by 3 cents; one in hertz is off by 14 | the same law |
| Glide down from 320 to 103 Hz | nearly even, 0.54 octaves a second, over the whole 3.3 s recorded | an exponential in semitones |

- **The square stays at 50 %.** The knob may not have stood at its end, and one unit's trimmer can be that far off.
- **The glide down is open.** Somebody may have moved the slider or the pitch by hand. A second recording with a glide both ways at one setting would tell.

## Poly-R82 and the Juno-6

voxlab recorded a Juno-6's oscillators at C2, one at a time, at 192 kHz, with the pulse width at each mark from 0 to 10. The other sliders aren't given; we take them as at 10. The Juno-6 is the Juno-60 without memories. Poly-R82 was set from a Juno-60's
[recordings](https://github.com/pendragon-andyh/Juno60), measured here in the same way.

| | Juno-6 | Juno-60 | Poly-R82 |
|---|---|---|---|
| Saw against the pulse, above the bass | +0.6 dB | set from it | +0.5 dB |
| Sub against the pulse, the same | −1.0 dB | set from it | −0.5 dB |
| Pulse width at 0, 2.5, 5, 7.5 and 10 | 48.8, 37.6, 23.5, 9.1, 2.7 % (2.5 and 7.5 read between two marks) | 49.7, 45.0, 30.7, 17.4, 5.3 % | 50, 39, 27.5, 16, 5 % |
| Noise against the pulse, 100 Hz to 1 kHz | −12.4 dB | set from it | −9.2 dB |
| Noise at 4, 8 and 16 kHz against 1 kHz, by octave | −0.6, −2.2, −6.7 dB | −2.1, −6.3, −13.3 dB | −2.5, −5.9, −11.2 dB |
| Saw at 6.5, 9.8 and 16 kHz against a true one | −1.4, −3.1, −4.8 dB | −0.5, −1.1, −2.9 dB | −0.1, −0.3, −0.9 dB |
| Saw at 66 Hz against a true one | −4.9 dB | 0 at 55 Hz | 0 |

Nothing is proposed. In width and noise, where the two units differ, Poly-R82 is close to the Juno-60 or between them. Both units' saws are 0.4 to 4 dB duller than ours above 6 kHz, and the Juno-6 has less bass, 4.9 dB in the saw and about 2.6 in the pulse at 66 Hz; the recorders may have a part in both.

## Grid-E71 and the VCS3

Three recordings, all of finished patches that keep moving. missionariojose plays patches from the manual on Bangor University's VCS3 and then changes them; odilonmarcenaro's two are of a Synthi AKS, with no
settings. The VCS3 has the Synthi A's circuits in another case. Two things can be read.

- **The filter's slope** is steeper than two equal poles and gentler than four, if the noise is white. That is what Grid-E71's diode ladder does, but three equal poles do the same. Noise bursts repeat every 0.74 s (90 to 113 s into the VCS3's recording), so 30 were averaged, at four moments of the burst.
- **An oscillator's sweep** is roughly straight in octaves, as volts per octave would have it. Between 984 and 1035 s a tone rises six times from 200 Hz to beyond 13 kHz, half of the points within 34 to 86 cents of a line. The three slower sweeps bow alike, 1.6 to 1.8 semitones flat at the bottom and 2.6 to 2.7 at the top;
  the bow may be that of the voltage which moved the tone.

| Noise fitted with | diode ladder | two poles | three poles | four poles |
|---|---|---|---|---|
| VCS3, noise taken as white | 0.8 to 1.0 dB | 1.6 to 1.8 | 0.8 to 1.0 | 1.6 to 1.8 |
| VCS3, noise with any even tilt | 0.6 to 0.9 dB at +1 to +2 dB an octave | 0.5 to 1.1 at −1.5 to −3 | 0.4 to 0.6 at +1 to +2 | 0.8 to 0.9 at about +5 |
| Grid-E71 with a loud white noise | 0.4 dB | 3.3 to 4.6 | 0.6 to 0.9 | 1.3 to 1.5 |

The noise has a COLOUR knob, whose place isn't given. In the AKS recordings other sounds lie over the noise, and no filter fits within 1.5 dB.
Levels, the envelope's times, RESPONSE, the shapes of the waves and the springs can't be read without settings.

## Mono-K78 and the MS-20

The unit is a 1978 MS-20 that its owner calls "fully working and calibrated". The page also has an MS-20 mini of 2013, recorded the same way; the module demos are MP3s of the same 1978 unit.

| | MS-20 | MS-20 mini | Mono-K78 before | Mono-K78 now |
|---|---|---|---|---|
| Narrow pulse at 131 Hz | 7.25 % | not recorded | 12.0 % | 7.0 % |
| Triangle, harmonics 2 to 5 against the 1st, at 131 Hz (the mini's at 65 Hz) | −25, −22, −32, −33 dB | −23, −23, −31, −35 dB | none, −19, none, −28 dB | −26, −22, −31, −33 dB |
| Glide down from 460 to 69 Hz at 16' | even to 124 Hz above, then settles; time constant 0.49 s | not recorded | an exponential in semitones, 0.44 s | even to 125 Hz above, then settles; 0.44 s |
| Low-pass whistling over a triangle and a square, cutoff turned down: over the notes, and its 2nd and 3rd overtones | +1.7, −21.6, −25.4 dB | +4.3, −17.2, −19.4 dB | +0.5, −26.3, −33.6 dB | +1.4, −25.2, −28.2 dB, before its amplifier was set to the next row |
| The same overtones followed by the whistle's phase, near 1, 3 and 8 kHz: 2nd; 3rd | −31, −33, −22; −26 dB | −27, −29, −23; −25 dB | −34, −39, −35; −27 dB | −32, −30, −23; −27 dB |
| The lowest and highest it whistles | 27 Hz, 19.2 kHz | 13 Hz, 21 kHz | 50 Hz, 15 kHz | 27 Hz, 19 kHz at a sample rate of 96 kHz, 16 kHz at 48 ([F-789](findings.md#mono-k78-based-on-the-korg-ms-20)) |

The last three rows are Mono-K78 with FILTER TYPE at Late and PEAK at 10. The unit has the later filters: its range and its loss of treble are those of their circuit, not of the early one's ([F-784](findings.md#mono-k78-based-on-the-korg-ms-20)).
The oscillators' levels in the recording are unknown; ours were set to fit. No recording found tells anything about the early filters.

## Bass-R81 and the TB-303

The left channel of a comparison is a real TB-303 (the right is a TT-303 clone, not used), playing C at 130 BPM as a square while its owner turns knobs. Only Bass-R81's CUT OFF FREQ, RESONANCE, ENV MOD, DECAY and ACCENT were fitted.

| | TB-303 | Bass-R81 before | Bass-R81 now |
|---|---|---|---|
| Square's width at 64.7 Hz | 47.6 % | 48.1 % | 46.4 % |
| Accent over a plain note, at its start | 7.8 dB | up to 11, by the knob | up to 11 to 14 |
| Loudness of an accent, a plain note being 1, after 45, 75, 105 and 135 ms | 2.1, 1.8, 1.6, 1.4 | 2.4, 1.8, 1.4, 1.1 | 2.4, 1.9, 1.5, 1.2 |
| Shortest decay | 100 to 120 ms from an accent's loudness; service notes 80 | 68 ms | 80 ms |
| A note's height 1, 2, 3 and 4 ms after it starts, later cycles being 1 | 0.36, 0.52, 0.60, 0.68 | full after 1 | 0.40, 0.54, 0.62, 0.68 |
| How much earlier an accent starts than its plain neighbours | 7.3 ms | 0 | 5.7 to 8.8 ms, by the knob |
| Odd harmonics to the 9th, 30 to 75 ms into a note, against the recorded unit's | – | – | within 1.4 dB |
| Even harmonics to the 10th, the same | – | – | up to 5 dB stronger, as the square is further from half |

A second unit, sampled at C2 with a 1990s sampler by an owner who gives no settings, has both waves with the filter open. Its square is 46.7 % wide. Its saw's 2nd to 5th harmonics are −3.0, −5.3, −7.2 and
−8.8 dB from the 1st, ours −1.2, −3.9, −6.7 and −9.1. The 1st is 1.8 dB stronger there, in its square too, which may be the sampler; and from the 6th up ours is darker, −18 dB for −13 at the 10th. Where the unit's
filter stood isn't known, so nothing is proposed.

The recording alone would ask for a longer decay. It is one unit, 45 years old, so ours stays at the service notes' figure. The starts of the notes decided what is inside the amplifier's chip: [one junction or two](bassr81.md#where-a-part-or-a-value-isnt-the-drawings).

## Twin-Y77 and the CS-80

31 sets of single notes from one CS-80: its raw waves and all 22 fixed tones on 61 keys, 1,891 files. By mogigrumbles on Freesound, whose readme allows non-commercial use with credit.
The files don't state the instrument's year or its settings. Each is as loud as it can be, begins with half a second or more of hum, and starts at an uneven time, so the keys were
probably played by hand. "Vel 127" is in every name and says nothing about touch. All sound at 16'. The levels between notes were recovered from the spacing of the sample values.

The second source is the service manual: the resistors that set each fixed tone, the noise and resonance circuits, and the factory's adjustments. A value was changed only where both agree
or the recording alone leaves no doubt. `scripts/against_cs80.py` measures the recordings and our builds in the same way, on six keys from C3 to E5; ± is the standard deviation over them.

| | CS-80 | Twin-Y77 before | Twin-Y77 now |
|---|---|---|---|
| Sine, 2nd and 3rd harmonic against the 1st | −34 ± 1, −27 ± 2 dB | below −100 | −33, −27 |
| Noise at 200, 400 and 3200 Hz against 1 kHz | +9 ± 2, +5 ± 1, −4 ± 0.2 dB | white: −3 ± 2, −1 ± 1, 0 | +9, +5, −3 |
| Narrowest pulse as its width is modulated, ours at full | 14 ± 2 % | 30 % | 10 % |
| Low-pass Q with the slider at about 10, 8, 4.8 and 3.3 (fits to fixed tones) | 4.4, 3.5, 2.5, 2.0 | 5.0, 3.2, 1.5, 1.1 | 5.0, 4.0, 2.7, 2.3 |
| Voices' levels, standard deviation | 1.1 to 1.25 dB | 0 | 1.2 with VOICE SPREAD at 10, 0.3 at 2.5 |
| Rise to 80 %: String 1, String 3, Flute | 525 ± 40, 790 ± 120, 125 ± 25 ms | 80, 160, 40 | 475, 595, 155 |
| Rise to 80 %: Brass 1, Brass 2 | 21 ± 3, 27 ± 4 ms | 16, 61 | 29, 48 |
| Fall by nine tenths: Harpsi 1, Harpsi 2, Bass | 3.9 ± 0.3, 1.06 ± 0.05, 3.0 ± 0.3 s | not in 8 s, 0.32, 0.56 | 3.3, 1.07, 2.8 |
| Fall by nine tenths: E piano, Guitar 2 | 2.5 ± 0.4, 5.4 ± 1.3 s | not in 8 or 12 s | 3.7, 7.6 |
| Clavi 1, Organ 2: level they settle at, of the top | 0.10 ± 0.02, 0.28 ± 0.01 | 0.40, 0.82 | 0.12, 0.26 |

**What agrees:**

- The saw is a true saw, and the pulse is as high as the saw within 0.3 dB. The square is 47 to 53 % wide, by voice.
- The high-pass, with its slider at 0, stands at 0.23 ± 0.01 of the 8' pitch plus 24 ± 4 Hz; ours stands at a quarter of it.
- One oscillator moves the pulse width of all the voices.

**What was corrected, and why:**

- **Resonance.** The circuit takes the middle of the slider's and the lever's voltages, so neither alone covers the whole range. A slider now takes the Q from 1.6 to 5; it went from 0.5.
- **Width modulation.** The circuit's resistors allow ±40 points at full. The recordings pass the ±20 we had.
- **Decay.** The amplifier heads a little below silence and stops there, so a decay's time is when the sound is gone. Ours faded to 1 % in that time, which made it twice as fast at the start.
- **Fixed tones.** The owner's manual gives slider settings that come close to them; the resistors and the recordings say otherwise for the amplifier. Preset times come out at about twice what their resistors
  calculate to, for rises and falls alike. Our sliders keep the factory's scale, 125 ms at 3.0 V, and these tones got the longer times.

**What differs and was left:**

- The 90 % pulse is 87 % wide and the 75 % pulse 62 %. The manual says 50 to 90 %, and one unit isn't enough against it.
- The sine is 5.4 dB above the square, peak to peak. The manual says 1.9, as ours.
- Its slowest width modulation is 0.16 Hz; ours, from the manual's calibration, 0.22.
- It is sharp by 30 cents at the bottom of the keyboard and 7 at the top. That is its tuning.
- Its fixed tones are duller than the charts would make them, by 0.7 to 2 octaves of cutoff. BRILLIANCE, calibration and the charts can't be told apart.
- Everything falls steeply above 10 to 12 kHz at every key, which may be the recorder.
- **String 4** rises to 80 % in 53 ms there and 210 here. The filter's envelope shapes ours, and nothing in the recording shows how far it should.
- **Clavi 2** settles at 0.01 there and 0.27 here. Its resistor gives 0.19, which we now use.

**What they can't settle:** the release, because every file ends before the key is let go; the filter's envelope, whose settings could be traded for each other; touch, as one strength was recorded;
the ring modulator, tremolo and chorus, which no file names; and which voice a new note gets. The notes go round seven voices, not eight, so one voice of this unit was probably out of use.

## Drum-K79 and the KR-55

One unit, in *Korg KR-55* by Symbion Project, a pack of single hits and of loops of all 48 rhythms at three tempos. It is sold; its terms allow use in music and forbid passing it on, so neither the files nor any sound made from them is here.
Every hit is scaled to its own peak. The tables of pitches and times, and what the recording settled, are in [the design](drumk79.md#targets); this is what it says about the unit.

- **Against the drawing.** The calculated circuit and the recording agree on the toms within 2 Hz, on the bass drum within 1 Hz from 50 ms on, and on the claves within 5 Hz. The snare drum is 5 % lower in the recording and the rim shot 3 %.
- **Its metal tones** are 1 % lower to 7 % higher than the frequencies printed in the drawing. Drum-K79's cymbal and hi-hats have the unit's, its cow bell the printed ones.
- **Its balance**, from drums struck together: hi-hats about 4 dB below the drawing with all knobs full, cymbal about 10, cow bell about 6. Drum-K79 opens with the first two.
- **Its cymbal and congas** differ from the drawing in a few values, which Drum-K79 [takes from the recording](drumk79.md#what-we-set-to-the-recording).
- **The bass drum** fades out in the file before it has fallen by 30 dB.
- **What it can't settle:** how many volts anything has, how far the knobs were turned, and the noise's level apart from its trimmer.

## Drum-R80 and the TR-808

Three units: serial number 103852, whose 116 samples Michael Fischer took from the separate outputs in 1994, each named by its knobs at 0, 25, 50, 75 or 100 %; one its owner calls an early revision, played
through 455 hits with the knobs turned but not named; and one sampled in the 1990s in 12 bits. Times and tones are Fischer's unless another is named, with ours at the same marks on plain strokes. He doesn't say whether his have an accent.

| | TR-808 | Drum-R80 before | Drum-R80 now |
|---|---|---|---|
| Bass drum, pitch | 50 to 51 Hz | 50 Hz | the same |
| Bass drum, a tenth after, TONE at 50 %, DECAY at 0, 50 and 100 % | 37, 303 to 477, 1137 ms | 40, 325, 1212 ms | 39, 318, 1190 ms |
| Low, mid, hi tom at 50 % | 88, 136, 188 Hz; 194, 128, 98 ms | 88, 137, 186 Hz; 204, 131, 100 ms | the same |
| Low, mid, hi conga at 50 % | 201, 281, 412 Hz; 177, 89, 79 ms | 196, 282, 413 Hz; 210, 101, 102 ms | the same |
| Rim shot, maracas | 9, 20 ms | 10, 18 ms | the same |
| Claves | 2422 Hz; the early unit 2299, the third 2413; 22 ms | 2524 Hz, 28 ms | 2421 Hz, 22 ms |
| Rim shot, upper tone | 1711 Hz | 1784 Hz | 1715 Hz |
| Cow bell | 122 ms | 163 ms | 152 ms |
| Cow bell's two tones | 824 and 558 Hz; the early unit 883 and 608 | 800 and 540 Hz | the same |
| Snare drum's shells | 172 and 340 Hz; the early unit 186 and 339, the third 175 and 328 | 250 and 498 Hz | 174 and 336 Hz |
| Snare drum, a tenth after, TONE at 50 %, SNAPPY at 0, 50 and 100 % | 57, 61, 78 ms | 46, 50, 49 ms | 61, 66, 77 ms |
| Snare drum at 4 kHz with SNAPPY at 25 %, over five settings of TONE | 25 to 32 dB below the whole | 10 to 16 dB more than there | within 2 dB of it |
| Closed hi-hat | 40 ms; the early unit 48 to 50; service notes 50 | 33 ms | 40 ms |
| Open hi-hat, DECAY at 75 % | 471 ms | 643 ms | 517 ms |
| Cymbal, TONE and DECAY both at 50, 75 and 100 % | 563, 527, 293 ms | 735, 725, 312 ms | 558, 502, 264 ms |
| Cymbal, TONE at 0, DECAY at 50 % | 773 ms | 1018 ms | 841 ms |
| Hand clap | 66 ms; the early unit mostly 92 to 102, the third 71 | 32 ms | 74 ms |

Cow bell, cymbal and hi-hats are the middle of nine strokes, as no two are alike; the recordings are of one.

- **The snare drum changed in production.** The service notes' page 9 prints other parts for it than the main schematic under "portion changed": C58 0.056 µF, C61 0.015 µF, R191 10 kΩ and R200 0 Ω, which calculate to 173 and 336 Hz. All three units sound like those, so Drum-R80 now has them.
- **SNAPPY.** The drum's tones and its wires were measured apart, in octaves from 1 to 16 kHz over time, with LEVEL full as on his unit. With the printed parts the wires were 13 dB too loud with SNAPPY at 25 %, and 4 to 6 dB weak from 40 ms on with it further up.
  Changing two values brought the first 110 ms within 1.5 dB with SNAPPY at 50 % or more. Heard blind beside his unit that was closer at all four settings, and his still rang slightly longer at 25, 50 and 75 %.
- **The wires' tail.** His fall ever more slowly, and at 240 ms are still there: 45 to 60 dB below the shells at 1 to 8 kHz. Ours stopped. It isn't his room or noise: with SNAPPY at 0 the same band is more than 10 dB lower, and flat. Nor is it compression: his shells fall like ours. The diode D54, before the wires' transistor Q48, accounts for it.
  The envelope's capacitor C51 empties through it, and the less voltage is left, the less current it lets through. Ours had dropped a fixed 0.57 V there. With the diode and the transistor solved as parts and three values fitted to this unit, the wires are within 2 dB of his, averaged over the three octaves from 1 to 8 kHz, in each of eight stretches from 3 to 240 ms and at each of the four settings of SNAPPY. The three are C51 at 0.6 µF for the printed 0.47, 0.28 V lost on the way to it, and a leak of 1.4 MΩ across it. The last hardly matters before 100 ms.
  What was heard blind beside his unit at 25, 50 and 75 %, and was closer again every time, had a formula for the transistor and other fitted values, and is not this version. Left over: from 2 to 8 kHz alone they are up to 2.7 dB strong after 70 ms, and from 8 to 16 kHz up to 3.6. On a plain stroke SNAPPY brings in no wires below about 20 %; none of the recordings has it between 0 and 25 %, or says which strokes are accented. Lowering their level alone had been heard as worse, because the tail was then 6 to 8 dB weak.
- **Hi-hats, cymbal and cow bell** play from their whole circuits since 1 January, with the printed values and at the level the circuits give (F-890, F-894). Before, hats and cymbal were turned down to 0.7, C63 in the closed one was 0.55 µF for the printed 0.47, and the cow bell's transistors were a formula.
- **The tones of cow bell, hats and cymbal** differ between units by up to 10 %, so ours stay.
- **The open hi-hat** is a tenth longer in ours than in Fischer's; the early unit's reaches about 730 ms at full.
- **The bass drum** plays from its whole circuit too. With the printed R170 its long ring was a third too short, so R170 is 465 kΩ for 470 (F-892). With DECAY in the middle his five strokes, one for each setting of TONE, take 303 to 477 ms, so the knob wasn't at one place; ours takes 318, and the service notes say 300 (F-888).
- **The claves** faded too slowly. With R313 at 500 kΩ for the printed 390 they fade as fast as his, 0.87 dB a millisecond (F-893). They were also 4 % too high: with op-amps of 3 MHz and C117 to C119 3 % larger they have his pitch, and the rim shot's upper tone has too (F-889).
- **The hand clap** plays from its circuit since 31 December. Set to the same height, a plain clap is within 8 dB of his and of the third unit in each stretch of 10 or 20 ms up to 100 ms, louder in most; from 130 ms on its tail is 2 to 9 dB quieter, and an accented one up to 6. It isn't known whether theirs are accented. At 500 Hz it is 5 to 6 dB weak, at 16 kHz 2 to 6 dB strong.
  The 10 kΩ that the service notes add behind the tail in later units makes no more than 2 dB of difference. Drum-R80 had emptied the capacitor that opens the clap too fast.
- **The rim shot** has the wiring and the resistor of the drawing since the same day, and is 3 to 6 dB quieter. From 250 Hz to 16 kHz each octave is within 3 dB of his.
- **The snare's wires** are brighter in ours at 16 kHz, by 1 to 4.4 dB.

## Hybrid-R87 and the D-550

The D-550 is the D-50 without its keyboard. 12bitz sampled 52 of its factory patches every three semitones, at one to three strengths: with their chorus, without their reverb (but for Horn Section), 17 cents sharp and held for 3 to 6.5 s, by patch. The factory's own bank of 64 as a SysEx file loads into Hybrid-R87
with every name and value in place, so both play the same settings; ours was measured with its reverb off, tuned alike and held as long. Sampled sounds can't be compared, as ours are our own. That leaves eight patches made of waves only. This is how far ours is from the recordings, in dB: octave bands in steps of 50 ms over whole notes, averaged over the keys 42, 54, 66 and 78, most of which played no part in the fitting.

| Patch | Struck hardest | Struck softest | Before the corrections |
|---|---|---|---|
| Stereo Polysynth | 1.8 | 2.6 | 6.7, 6.1 |
| Pianissimo | 3.7 | 2.8 | 6.0, 5.5 |
| Synthetic Electric | 3.9 | 3.8 | 5.1, 5.0 |
| Soundtrack | 4.0 | 4.0 | 9.8, 9.4 |
| JX Horns-Strings | 4.7 | 3.6 | 7.4, 6.2 |
| Afterthought | 4.7 | 4.7 | 15.7, 15.7 |
| Spacious Sweep | 4.9 | 4.9 | 13.0, 13.0 |
| Rich Brass | 4.9 | 4.4 | 6.9, 7.2 |
| Mean | 4.1 | 3.9 | 8.8, 8.5 |

**The evidence is these measurements, all of one unit.** Heard blind beside the recordings, the corrected version was picked on all three patches played, but a side was also picked on a card whose two were the same file, so the listening counts for little.

- **What agreed before:** pitches and octaves, among them a saw at pulse width 0 that sounds an octave up; the harmonics of Stereo Polysynth's start; how long a time lasts, from settings of 52 to 67.
- **The filter** counts its cutoff from the partial's own pitch, 8 steps an octave from 38. Read from held harmonics: Soundtrack at 49 lies 1.45 octaves over its pitch, Spacious Sweep at 48 lies 1.2 over, Afterthought at 36 lies 0.2 below.
- **Edges.** At a low cutoff the pulse's width has no effect on the D-550, as its two edges take up all of the low part. Soundtrack's harmonics fit that within 0.2 to 2.4 dB on 11 keys. So Afterthought's saw, set an octave below the key, is a sine at the key's pitch.
- **The filter's envelope** opens it by 0.36 steps for each step of its setting at a middling strength, up to half as much more or less with touch, in 0.65 of the level's time.
- **Pulse width and ring** are fits: 0.8 % of the cycle for each step of the width, from 24 to 40 and, on Glass Voices alone, on to 56; and a product 12 dB below two full partials, from two patches.
- **Levels** move evenly in dB: 60 dB in the time set for a fall, 0.6 of that time for a rise, 0.3 for one from silence. Spacious Sweep comes within 3 dB of its top after 0.14 s there and 0.16 s here.
- **LFOs:** the rate doubles every 10 steps, vibrato goes in steps of 9 cents, and a triangle starts at its lowest pitch and highest level.
- **Chorus** has a [section of its own](#the-d-550s-chorus).
- **Partial balance** under 50 makes partial 2 quieter. **Touch** on a level adds over a strength of 100 and takes away under it, 0.72 dB for each step and unit of strength.

**Unverified:**

- **Left and right in output modes 2 to 4.** The recordings have the lower tone at the left, on two patches. The manuals don't say, so it could be how that unit was wired; we follow it as the likelier.
- **Chorus types.** No recorded patch uses Flanger 1 or Feedback, and the one with Chor Trem was recorded in mono. Of Flanger 2 only the rate is known, of Tremolo not the depth, of Dimension not how its rate goes on over 41.
- **Vibrato by lever and by touch**, negative touch on a level, how far LFOs move the filter and the width, and pulse widths over 56 (F-595).
- **The start of two tones.** On Stereo Polysynth the upper one leads by 2.1 to 3.9 ms; ours start together (F-597).
- **Reverb**, which the recordings leave out, and how loud patches are beside each other, as each was recorded at its own level.

### The D-550's chorus

An echo at each side, turned over at one of them: the upper tone's at the left, the lower's at the right. Two triangles move them, one side later while the other comes earlier. One step of rate is 100/1024 Hz (0.098), one of depth 1/16 ms.

| Type | Echo | Steps of rate | Steps of depth | Read from |
|---|---|---|---|---|
| Chorus 1 | 15.53 ms | rate − 45 and rate − 36, at least 1 | depth − 48 and depth − 49, at least 0 | Combie Strings, Spacious Sweep, Velo-Brass; Jete Strings and Cathedral Organ foretold |
| Chorus 2 | 28.52 ms and 19.50 | − 31 and − 20 | − 45 and − 48 | Combie Strings; weakly Pianissimo |
| Dimension | 3.56 ms | 1 and 1 at 41; − 40 assumed over it | 13 together at 52, 0 at 20 | Synthetic Electric; Pipe Solo standing still |
| Tremolo | none; the left is 105° behind the right | − 21 | not to be told | Slow Rotor, Gamelan Bell |
| Flanger 2 | not to be told | − 41, or the law it had | not to be told | Afterthought, Pizzagogo |

**The echo is found in the noise between the harmonics,** where it doesn't depend on what the partials are; so patches with sampled sounds serve too. Each moment of one side is compared with the middle a little earlier, and one set of rates and depths has to fit all keys, each with a start of its own. Echoes put on our own dry renders come back at the settings given, but a flanger only on two keys.

**Its strength is known only as a sum.** What follows the path is as strong as the balance says, 0.44 at 44. The sides hold twice that much energy, on patches of every balance up to 50, and what the rest is wasn't found (F-591). Ours puts all of it into the echo, so it is about as wide as the D-550.

| Over 52 patches, at the strongest layer | Before | Now |
|---|---|---|
| Sides against middle, by octave | 4.5 dB off | 3.7; nearer on 37, farther on 9 |
| Third-octave bands every 50 ms | 10.3 dB off | 10.2; nearer on 32, farther on 10 |

The bands are far off on most of the 52 because their sampled sounds are our own.

## Quad-R78 and the Jupiter-4

Ton Rueckert's Jupiter-4, sampled with a Yamaha TX16W in 12 bits at 33 kHz: a saw on 18 keys, a square and a pulse on 16, with the filter open. Four clips of another unit gave voice spread, glide and the arpeggio's order (F-88, F-91).

| | Jupiter-4 | Quad-R78 |
|---|---|---|
| Saw against a true one | within 1 dB from 99 Hz to 1 kHz, 2 to 3 dB up from 2 to 4 kHz; −2.2 dB at 66 Hz, −8.2 at 33 | −1.4 dB at 65 Hz |
| Square | 50 % wide, 0.88 to 0.91 of the saw's height | 50 %, 0.80 |
| Pulse | 42.4 % wide at C1, growing to 49.5 at C5; 1.11 to 1.18 of the saw's height | 40, 20 or 10 % at every key; 0.80 |

Nothing in the service notes explains a width that follows the keys, or a pulse higher than the square, which may come from separate sessions. It is one unit, so ours stays.

## String-A74 and the Solina

Two units: every key of one, with the ensemble on, and clips of one made in 1976, by MFbay. F-117 to F-120 have tuning, release, ensemble and harmonics. With the crescendo at its longest a chord reaches a quarter, half and
0.71 of its top after 0.18, 0.42 and 0.74 s there, and after 0.16, 0.38 and 0.68 in 0.3.0. Since 1 January 2027 String-A74 follows the original's drawings, and F-840 to F-843 have the comparisons with both units.

## Sample-F83 and the Fairlight CMI

Greg Holmes recorded phrases straight from a Series IIx, 16-bit but at 11 kHz, so nothing over 5.5 kHz is there. They are for comparison only: nothing of them is in the repository or in a sound of ours.

One sound answers a question. `snare.wav` ends with a snare played very low, and its spectrum repeats, mirrored, around the rate at which the memory is read:

| | Recording | Calculated |
|---|---|---|
| Playback rate | 2,793.75 Hz, in the first 0.4 s | 2,793.83 Hz: the lowest F, 21.83 Hz, times 128 samples |
| Images from 1.5 to 2.7 kHz, against the sound they mirror | 1.9 dB lower than calculated, on average (0.6 to 3.6) | a staircase, without a filter |
| Images from 2.9 to 4.1 kHz | 4.8 dB lower (2.7 to 6.5) | the same |
| Images from 4.3 to 4.7 kHz | 9.7 dB lower (7.5 to 11.3) | the same |

What is missing grows with frequency, as a low-pass after the converter would have it. One to six poles fit alike, within 1.4 to 1.8 dB, so the recording doesn't say how steep the filter is.
The rate was found by comparing the spectrum with itself moved up by each rate from 1.5 to 5 kHz: 0.43 at the best, 0.05 at a typical one. The same search gives no clear rate in `tibet.wav`, `aahh.wav`, `oohh.wav`, `drips.wav`, `dog.wav` and `trambass.wav`.
The ratio between the low snare and the normal one before it couldn't be told either. The other files are phrases with unknown settings, and were left at that.

## Emulators as a yardstick

None was built or used to propose anything. An emulator is evidence only as far as someone has checked it against the original:

- **[Lemus](https://github.com/lemus-dev/lemus)** (AGPL) is the best documented: its authors report fits to nine SH-101s, to TB-303s, and to Fischer's TR-808. Those are their own reports. Only its documents were read.
- **[KR-106](https://github.com/kayrockscreenprinting/ultramaster_kr106)** (Juno-6 to Juno-106) models the circuits, with some measurements of units.
- **OB-Xf, OB-Xd, SynthiGME, string-machine and Bristol** are after the general sound, with no published comparison with a unit.
- **For the D-50** every emulator needs Roland's ROM, which hasn't been released, so none can be used.
- **For the Prophet-5, OB-Xa, PPG Wave and the EMS synths** no free emulator with a published comparison was found. Commercial ones need a purchase, an account or an installed trial.

## Looked at and not used

- **Prophet-5 and OB-Xa** (Poly-S78, Octa-Ob80): [siliconbreakdown.com's demos](https://siliconbreakdown.com/prophet-5) ([OB-Xa](https://siliconbreakdown.com/ob-xa)) are low-rate MP3s of finished patches, with no settings or revision.
- **PPG Wave** (Table-P82): the demos of the [2.0](https://archive.org/details/ppg_wave_2_0_demos), the [2.2](https://archive.org/details/ppg_wave_2_2_demos) and [Hermann Seib's page](https://ppg.synth.net/wave22/) are MP3s of finished sounds, with no
  settings. [Goldbaby's free pack](https://www.goldbaby.co.nz/freestuff.html) has three programs, recorded through studio equipment.
- **EMS Synthi and VCS3** (Grid-E71): one set's site is gone and one is sold. A commercial sample CD that somebody put on archive.org, "Sounds Of Old", forbids making a competing product from it.
- **MS-20 on the FUNET archive** (Mono-K78): taken from a commercial sample CD.
- **D-50 single partials** ([Pizzagogo](https://commons.wikimedia.org/wiki/File:D-50_Pizzagogo_-_Patch.wav), CC0): sampled sounds, which in Hybrid-R87 are our own.
- **Jupiter-8** (Octa-R81): [Legowelt's samples](https://archive.org/details/legowelt-jupiter-8-sample-pack) are, by their names, finished patches without settings. Not opened.
- **Jupiter-4 and Juno-6 patches** ([public samples](https://github.com/publicsamples/Roland-Jupiter-4)): finished patches of the owner's, with no settings.
- **Logic's own samples:** Apple's licence bars using them to test sound generators.
- **Ondes Martenot** (Wire-Om75): [Takashi Harada's recital of 2002](https://archive.org/details/Harada) is for listening only; its files may not be downloaded. A [20-second clip of an Ondomo](https://commons.wikimedia.org/wiki/File:Ondomo_audio_recording.ogg), a small
  modern relative, by Popcornduff on Wikimedia Commons (CC BY-SA 4.0), gave the time of a glide only: F-373.
- **Odyssey**: [polynominal.com's demos](https://www.polynominal.com/site/studio/gear/synth/Arp_odyssey/index.html) contradict themselves about the model.
- **Left out for their source:** packs that don't name the instrument, or that sample software.

## Waiting for a person

These would settle much of what is unknown, but need a person to ask, an account, or a browser the site trusts:

| For | What | Why it is worth having |
|---|---|---|
| Poly-S78, Octa-Ob80 | [Principleasure's free samples](https://www.principleasure.com/drop): Prophet-5, OB-8 and seven others, 24-bit, without effects. Both download links have expired, so its maker would have to be asked for new ones | the only lossless Prophet-5 found; the OB-8 is the OB-Xa's successor, so only its filter's behaviour may carry over |
| Grid-E71 | somebody with a Synthi or VCS3: one oscillator, noise through the filter at three RESPONSE settings, and one envelope, with the dials written down | the recordings there are have no settings |
| Bass-R81 | [autodafe.net's TB-303 samples](https://www.autodafe.net/tmp/TB303_samples.zip) | knob settings in the file names |
| Poly-S78, Octa-Ob80, Table-P82 | [SynthMania](https://synthmania.com/) refuses automated access | factory patches by name, as MP3, for timing only |

Settings to go with them are published: [the Prophet-5's patch sheets](https://midi.org/wp-content/uploads/2024/12/Original-Prophet-5-Patch-Sheets-1.1.pdf).

## Sources

Downloaded on 28 and 29 December 2026. Those from Freesound need an account. "SHA-256" is the first 16 digits.

| Recording | From | Terms | Files used, SHA-256 |
|---|---|---|---|
| MS-20 and MS-20 mini, uncompressed | [polynominal.com, MS-20 against mini](https://www.polynominal.com/Korg-mini-ms-20/korg-ms-20-vs-mini.htm) | its owner's copyright | `trims20.wav` 177a0db5cc152bd7, `sawms20.wav` 5b751be9fed122cb, `trimini.wav` 733a0bee67ecab0d, `sawmini.wav` 1775589ba1e3acc7, `lpms20.wav` bbfa25acf55a7084, `lpmini.wav` 621decd7380114df |
| MS-20 module by module, MP3 | [polynominal.com, MS-20](https://www.polynominal.com/site/studio/gear/synth/korg_ms20/index.html) | its owner's copyright | `XP-osc1waves.mp3` 0700a26f301761a5, `XP-osc2-waves.mp3` dd475a6bd93e1405, `xp-portamento.mp3` 266809b700e8bcfd |
| TB-303 beside a TT-303, MP3 | [polynominal.com, TT-303](https://www.polynominal.com/Cyclone-Analogic-TT303-Bass-Bot.html/index.html) | its owner's copyright | `vs-accent.mp3` cf93a1ab571e1ce7, `vs-resonance.mp3` 5dee5635e986e04f |
| SH-101 samples, 24-bit | [MusicRadar, 123 SH-101 samples](https://www.musicradar.com/news/tech/sampleradar-123-free-roland-sh-101-synth-samples-529084) | free to use in music, not to pass on | `SH101 FX 20.wav` a547095e971a3671, `SH101 FX 30.wav` db1e83aa0ea6d12a, `SH101 FX 36.wav` f9e5e33e9a203a5e |
| Odyssey samples | [MusicRadar, 976 classic synth samples](https://www.musicradar.com/news/tech/sampleradar-976-free-classic-synth-samples-225241) | free to use in music, not to pass on | `Arp B A3.wav` de57229b77b742bc, `Arp B D3.wav` 02cdf1874972d091, `Arp B F3.wav` 2ad0655e1ff9d053 |
| Odyssey single notes | [archive.org, ArpOdysseySamples](https://archive.org/details/ArpOdysseySamples) | none stated | `ODY-BS03.WAV` 10e3f0d4b62c27cc |
| CS-80, 31 sets of 61 notes, 16-bit | [mogigrumbles on Freesound](https://freesound.org/people/mogigrumbles/) | [CC BY-NC 3.0](https://creativecommons.org/licenses/by-nc/3.0/) | packs 29606 to 29636 |
| TR-808, 116 samples, 16-bit | [Michael Fischer, serial number 103852](https://github.com/tidalcycles/sounds-tr808-fischer) | CC0 | all |
| TR-808, early revision | [archive.org, TR 808 Samples](https://archive.org/details/tr-808-samples) | none stated | `samples.flac` c3e5da67ae35562e, `accent.flac` 4c84a04d294aab0e |
| TR-808, 12-bit, by "Guy" | [FUNET, yamaha-typhoon/DRUMS](https://www-test.nic.funet.fi/pub/sci/audio/instruments/yamaha-typhoon/DRUMS/) | none stated | `tr808.zip` 843d6d627f8c7bc6 |
| D-550, 52 factory patches, 2,151 files | [12bitz on archive.org](https://archive.org/details/D-550) | none stated | the archive, 87764bf3637f1df3 |
| D-50 factory bank, SysEx | [bobbyblues](https://bobbyblues.recup.ch/roland_d-50/d-50_soundbanks.html) | none stated; Roland's settings, not kept here | `PN-D50-00.zip` f487e28692d9981c |
| Jupiter-4, 12-bit, by Ton Rueckert | [FUNET, yamaha-typhoon/SYNTH/JUPITER4](https://www-test.nic.funet.fi/pub/sci/audio/instruments/yamaha-typhoon/SYNTH/JUPITER4/) | none stated | `jup4-1t.zip` 2063d3298c35fcf6, `jup4-2t.zip` 5b42ee513bbf884e, `jup4-3t.zip` 505173be666b3e86 |
| TB-303, 12-bit | [FUNET, yamaha-typhoon/SYNTH/BASSES](https://www-test.nic.funet.fi/pub/sci/audio/instruments/yamaha-typhoon/SYNTH/BASSES/) | none stated | `syntbas3.zip` a30efc2f10f1562a |
| SH-101 bass notes, by Martin Fay | [archive.org, roland samples](https://archive.org/details/tr808all) | none stated | `101-All-Samples.zip` 62c8dd60551f2d86 |
| Fairlight CMI Series IIx, 18 phrases, 11 kHz | [Greg Holmes, Fairlight CMI Examples](http://www.ghservices.com/gregh/fairligh/examples.htm) | none stated | `snare.wav` 07bc48ea666253c5 |
| VCS3 patches, 24-bit | [missionariojose on Freesound](https://freesound.org/s/205611/) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | b3318e9ffa27a40d |
| Synthi AKS, two recordings | odilonmarcenaro on Freesound, [101388](https://freesound.org/s/101388/) and [119644](https://freesound.org/s/119644/) | CC0 | d84ccebde854fcb0, b0f64df09f6244ae |
| Odyssey, pulse and glide | eon_polyphonic on Freesound, [152321](https://freesound.org/s/152321/) and [152320](https://freesound.org/s/152320/) | CC0 | c73c2ba8120c59ce, 81a37c68d8d7f4ce |
| Juno-6 oscillators at C2, 192 kHz | [voxlab on Freesound](https://freesound.org/people/voxlab/packs/40219/) | CC0 | the pack, e93e8eb17a0af454 |
| Juno-60, by pendragon-andyh | [GitHub](https://github.com/pendragon-andyh/Juno60) | MIT | `Juno 60 Noise=10.wav` cb20296ebde7b808, `Juno 60 Saw8veDwnLoA.wav` 1d08dd834ea0562a, `Juno 60 PWMMod0.wav` 952ad2b1dbdb5016 and four more |
| SH-101 self-oscillation sweeps, 96 kHz | [freezegelman on Freesound](https://freesound.org/s/418381/) | CC0 | 2f1f0d7415460f40 |
| Solina's crescendo, Ogg | [MFbay on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:ARP-Solina_Crescendo_clean.ogg) | public domain | b420765d679da268 |

Where no terms are stated, the recording is its maker's: we measured it, and pass nothing on.
