<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/logo-on-dark.svg">
    <img src="logo/logo-on-light.svg" width="420" alt="Vintage Synths">
  </picture>
</h1>

Software versions of classic synths, and of effects from them, in Rust, with panels that look and work like hardware. They run as
Audio Units in Logic Pro and MainStage, as VST® 3 and CLAP plug-ins in [other music software](notes/packaging.md#formats), and the synths also in
[an app of their own](#play-without-a-daw). MIT licensed.

**[Hear them all on the website](https://dpovey.github.io/vintage-synths/), and [play the synths in your browser](https://dpovey.github.io/vintage-synths/play/).**

An independent project, not made or endorsed by the makers of the originals. Read [how close the synths come to them](#how-close-to-the-originals),
or [get them](#download).

In the order of the originals' years, which end each name. (Sources differ on the Phase 100, 1975 or 1976; as Phase-Mx75 is the Phase 45, it is Phase-Mx76.) Click a name for its manual, with a large picture. Each has something to listen to: every patch of a synth, of Talk-E76 or of Talk-E77, or a demo of the effect.

| | Synth | Based on | What it is |
|---|---|---|---|
| [<img src="demo/small/organh55.png" width="200" alt="Organ-H55">](plugins/organh55/README.md) | [Organ-H55](plugins/organh55/README.md) | Hammond B-3 with a Leslie 122 | a tonewheel organ: every key at once, drawbars, pedals, vibrato and percussion, and a cabinet whose horn and drum turn; its valves are calculated part by part; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/organvo66.png" width="200" alt="Organ-Vo66">](plugins/organvo66/README.md) | [Organ-Vo66](plugins/organvo66/README.md) | Vox Continental | a transistor organ: every key at once, and drawbars; its generators are solved from their circuit; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/drumk66.png" width="200" alt="Drum-K66">](plugins/drumk66/README.md) | [Drum-K66](plugins/drumk66/README.md) | Korg Mini Pops 7 | a rhythm box of the sixties whose fifteen voices play from their circuits: twenty rhythms of our own, and the trimmers from inside its lid; not yet tried in Logic |
| [<img src="demo/small/monom70.png" width="200" alt="Mono-M70">](plugins/monom70/README.md) | [Mono-M70](plugins/monom70/README.md) | Minimoog Model D | one note at a time; three oscillators |
| [<img src="demo/small/deske71.png" width="200" alt="Desk-E71">](plugins/deske71/README.md) | [Desk-E71](plugins/deske71/README.md) | EMS Synthi 100 | one note at a time on each of two keyboards; a studio of modules, two matrices of pins and a sequencer of 256 events |
| [<img src="demo/small/gride71.png" width="200" alt="Grid-E71">](plugins/gride71/README.md) | [Grid-E71](plugins/gride71/README.md) | EMS Synthi A, with the AKS's keyboard and sequencer | one note at a time; pins instead of cables, a joystick, and drones that play themselves |
| [<img src="demo/small/monoob74.png" width="200" alt="Mono-Ob74">](plugins/monoob74/README.md) | [Mono-Ob74](plugins/monoob74/README.md) | Oberheim SEM 1A | one note at a time, or four; a two-pole filter that plays from its circuit and goes from low-pass through notch to high-pass; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/stringa74.png" width="200" alt="String-A74">](plugins/stringa74/README.md) | [String-A74](plugins/stringa74/README.md) | ARP Solina String Ensemble | strings on every key at once |
| [<img src="demo/small/wireom75.png" width="200" alt="Wire-Om75">](plugins/wireom75/README.md) | [Wire-Om75](plugins/wireom75/README.md) | ondes Martenot, seventh model | one note at a time, slid along a wire while the other hand gives the volume; speakers with springs, a gong and strings |
| [<img src="demo/small/twiny77.png" width="200" alt="Twin-Y77">](plugins/twiny77/README.md) | [Twin-Y77](plugins/twiny77/README.md) | Yamaha CS-80 | eight voices of two layers; answers to touch and pressure on each key |
| [<img src="demo/small/duoa78.png" width="200" alt="Duo-A78">](plugins/duoa78/README.md) | [Duo-A78](plugins/duoa78/README.md) | ARP Odyssey Mk III | two notes at a time |
| [<img src="demo/small/monok78.png" width="200" alt="Mono-K78">](plugins/monok78/README.md) | [Mono-K78](plugins/monok78/README.md) | Korg MS-20 | one note at a time; two filters, and cables you drag between its jacks. A guitar or drums can play it; that is not yet tried in Logic |
| [<img src="demo/small/polys78.png" width="200" alt="Poly-S78">](plugins/polys78/README.md) | [Poly-S78](plugins/polys78/README.md) | Sequential Circuits Prophet-5 | five or ten voices; modulation between the oscillators |
| [<img src="demo/small/quadr78.png" width="200" alt="Quad-R78">](plugins/quadr78/README.md) | [Quad-R78](plugins/quadr78/README.md) | Roland Jupiter-4 | four voices; arpeggiator and ensemble |
| [<img src="demo/small/drumr78.png" width="200" alt="Drum-R78">](plugins/drumr78/README.md) | [Drum-R78](plugins/drumr78/README.md) | Roland CR-78 | a rhythm box whose fourteen voices play from their circuits: 34 rhythms of our own with variations and fills, and four programs you write; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/drumk79.png" width="200" alt="Drum-K79">](plugins/drumk79/README.md) | [Drum-K79](plugins/drumk79/README.md) | Korg KR-55 | a rhythm box: ten drum sounds, and 48 rhythms of our own with intros, fills and swing |
| [<img src="demo/small/drumob80.png" width="200" alt="Drum-Ob80">](plugins/drumob80/README.md) | [Drum-Ob80](plugins/drumob80/README.md) | Oberheim DMX | 23 drums from twenty samples on ten cards, from keys and pads or a sixteen-step pattern |
| [<img src="demo/small/drumr80.png" width="200" alt="Drum-R80">](plugins/drumr80/README.md) | [Drum-R80](plugins/drumr80/README.md) | Roland TR-808 | sixteen drum sounds, from keys and pads or a sixteen-step pattern |
| [<img src="demo/small/octaob80.png" width="200" alt="Octa-Ob80">](plugins/octaob80/README.md) | [Octa-Ob80](plugins/octaob80/README.md) | Oberheim OB-Xa | eight voices with two filters each; one patch, or two at once: split over the keys or both on every key |
| [<img src="demo/small/bassr81.png" width="200" alt="Bass-R81">](plugins/bassr81/README.md) | [Bass-R81](plugins/bassr81/README.md) | Roland TB-303 | bass lines, from a sixteen-step pattern |
| [<img src="demo/small/drumr81.png" width="200" alt="Drum-R81">](plugins/drumr81/README.md) | [Drum-R81](plugins/drumr81/README.md) | Roland TR-606 | a small drum machine whose seven drums play from their circuits, with a sixteen-step pattern; the open hi-hat lasts as long as the tempo lets it; not yet tried in Logic |
| [<img src="demo/small/octar81.png" width="200" alt="Octa-R81">](plugins/octar81/README.md) | [Octa-R81](plugins/octar81/README.md) | Roland Jupiter-8 | eight voices whose filter plays from its circuit; one patch, or two at once; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/druml82.png" width="200" alt="Drum-L82">](plugins/druml82/README.md) | [Drum-L82](plugins/druml82/README.md) | LinnDrum | fifteen sampled drums through a mixer, from keys and pads or a sixteen-step pattern; two snares to choose from |
| [<img src="demo/small/monor82.png" width="200" alt="Mono-R82">](plugins/monor82/README.md) | [Mono-R82](plugins/monor82/README.md) | Roland SH-101 | one note at a time; arpeggiator |
| [<img src="demo/small/polyr82.png" width="200" alt="Poly-R82">](plugins/polyr82/README.md) | [Poly-R82](plugins/polyr82/README.md) | Roland Juno-60 | six voices; stereo chorus |
| [<img src="demo/small/tablep82.png" width="200" alt="Table-P82">](plugins/tablep82/README.md) | [Table-P82](plugins/tablep82/README.md) | PPG Wave 2.2 | eight voices; sweeps through 31 wavetables of our own |
| [<img src="demo/small/digiy83.png" width="200" alt="Digi-Y83">](plugins/digiy83/README.md) | [Digi-Y83](plugins/digiy83/README.md) | Yamaha DX7 | sixteen voices of FM; loads the original's patch files |
| [<img src="demo/small/drumr83.png" width="200" alt="Drum-R83">](plugins/drumr83/README.md) | [Drum-R83](plugins/drumr83/README.md) | Roland TR-909 | seven drums that play from their circuits, and hi-hats and cymbals of our own, from keys and pads or a sixteen-step pattern with flams and shuffle; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/samplef83.png" width="200" alt="Sample-F83">](plugins/samplef83/README.md) | [Sample-F83](plugins/samplef83/README.md) | Fairlight CMI Series IIx | eight voices of 8-bit samples: your own files, or sounds you draw; and a pattern sequencer |
| [<img src="demo/small/digic84.png" width="200" alt="Digi-C84">](plugins/digic84/README.md) | [Digi-C84](plugins/digic84/README.md) | Casio CZ-101 | eight voices of one line or four of two; phase distortion; loads and saves the original's sound files; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/hybridr87.png" width="200" alt="Hybrid-R87">](plugins/hybridr87/README.md) | [Hybrid-R87](plugins/hybridr87/README.md) | Roland D-50 | sixteen voices, or eight of two layers: short sampled attacks joined to digital waves; loads the original's patch files |
| [<img src="demo/small/frankensynth26.png" width="200" alt="Frankensynth-26">](plugins/frankensynth26/README.md) | [Frankensynth-26](plugins/frankensynth26/README.md) | no original: parts of the other synths | eight voices; you choose which synth's oscillators, filter, envelopes and other parts it is made of, and patch cables between them |

| | Effect | Based on | What it is |
|---|---|---|---|
| [<img src="demo/small/plateet57.png" width="200" alt="Plate-Et57">](plugins/plateet57/README.md) | [Plate-Et57](plugins/plateet57/README.md) | EMT 140 | a plate reverb that plays every resonance of a steel sheet, with a damper to move while it sounds; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/rotorle63.png" width="200" alt="Rotor-Le63">](plugins/rotorle63/README.md) | [Rotor-Le63](plugins/rotorle63/README.md) | Leslie 122 | an organ's rotating loudspeaker for any track: a horn and a drum that turn, each in its own time, behind a valve amplifier that growls; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/eqpu61.png" width="200" alt="Eq-Pu61">](plugins/eqpu61/README.md) | [Eq-Pu61](plugins/eqpu61/README.md) | Pultec EQP-1A | a studio's valve equalizer that boosts and cuts the same bass at once; its network, valves and transformers are calculated part by part; not yet tried in Logic |
| [<img src="demo/small/compte62.png" width="200" alt="Comp-Te62">](plugins/compte62/README.md) | [Comp-Te62](plugins/compte62/README.md) | Teletronix LA-2A | a leveling amplifier: valves, and a light sensor that turns the sound down; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/fuzzda66.png" width="200" alt="Fuzz-Da66">](plugins/fuzzda66/README.md) | [Fuzz-Da66](plugins/fuzzda66/README.md) | Dallas Arbiter Fuzz Face, Dallas Rangemaster | a fuzz pedal that cleans up with the guitar's volume knob, and a treble booster, played from their circuits with the guitar that they load; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/phasese68.png" width="200" alt="Phase-Se68">](plugins/phasese68/README.md) | [Phase-Se68](plugins/phasese68/README.md) | Shin-ei Uni-Vibe | the pulsing phaser of the late 1960s, moved by a light bulb that can't quite keep up; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/fuzzeh70.png" width="200" alt="Fuzz-Eh70">](plugins/fuzzeh70/README.md) | [Fuzz-Eh70](plugins/fuzzeh70/README.md) | Electro-Harmonix Big Muff | a fuzz pedal with a long sustain that plays from its circuit, in four versions; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/tape70.png" width="200" alt="Tape-70">](plugins/tape70/README.md) | [Tape-70](plugins/tape70/README.md) | no single machine: a studio reel-to-reel recorder | records a phrase, then plays it backwards or at any speed |
| [<img src="demo/small/compur70.png" width="200" alt="Comp-Ur70">](plugins/compur70/README.md) | [Comp-Ur70](plugins/compur70/README.md) | UREI 1176LN | a limiter that acts within a tenth of a millisecond, with four ratio buttons that also go in all at once; not yet tried in Logic |
| [<img src="demo/small/compad72.png" width="200" alt="Comp-Ad72">](plugins/compad72/README.md) | [Comp-Ad72](plugins/compad72/README.md) | Audio & Design F760X "Compex" | a compressor, a peak limiter and an expander or gate, which share one transistor; newer than the 0.3.0 installers |
| [<img src="demo/small/filtermu72.png" width="200" alt="Filter-Mu72">](plugins/filtermu72/README.md) | [Filter-Mu72](plugins/filtermu72/README.md) | Musitronics Mu-Tron III | a filter that each note sweeps up or down, as hard as you play; plays from its circuit; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/fuzzse73.png" width="200" alt="Fuzz-Se73">](plugins/fuzzse73/README.md) | [Fuzz-Se73](plugins/fuzzse73/README.md) | Shin-ei FY-2 | a fuzz pedal with the middle of the sound taken out; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/ensemblea74.png" width="200" alt="Ensemble-A74">](plugins/ensemblea74/README.md) | [Ensemble-A74](plugins/ensemblea74/README.md) | the ensemble in the ARP Solina String Ensemble | three detuned copies of the sound |
| [<img src="demo/small/filterma74.png" width="200" alt="Filter-Ma74">](plugins/filterma74/README.md) | [Filter-Ma74](plugins/filterma74/README.md) | Maestro FSH-1 Filter/Sample Hold | a filter that opens with each note, or jumps to a new place at each beat, and plays from its circuit; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/filtersy75.png" width="200" alt="Filter-Sy75">](plugins/filtersy75/README.md) | [Filter-Sy75](plugins/filtersy75/README.md) | Systech Harmonic Energizer | a filter pedal that lifts out one band and overdrives it, played from its circuit; not yet tried in Logic |
| [<img src="demo/small/phasecm74.png" width="200" alt="Phase-Cm74">](plugins/phasecm74/README.md) | [Phase-Cm74](plugins/phasecm74/README.md) | Countryman 968 | a phaser for any track that follows how loud the sound is, with a recreation of the BBC Radiophonic Workshop's faulty one |
| [<img src="demo/small/phasemx74.png" width="200" alt="Phase-Mx74">](plugins/phasemx74/README.md) | [Phase-Mx74](plugins/phasemx74/README.md) | MXR Phase 90 | a phaser with one knob that plays from its circuit, in its older and its later version; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/phaseeh74.png" width="200" alt="Phase-Eh74">](plugins/phaseeh74/README.md) | [Phase-Eh74](plugins/phaseeh74/README.md) | Electro-Harmonix Small Stone | a phaser whose COLOR switch adds peaks and a longer, slower sweep, that plays from its circuit; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/phasemx75.png" width="200" alt="Phase-Mx75">](plugins/phasemx75/README.md) | [Phase-Mx75](plugins/phasemx75/README.md) | MXR Phase 45 | the milder phaser of the two, with one knob and one notch, that plays from its circuit; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/phasemu75.png" width="200" alt="Phase-Mu75">](plugins/phasemu75/README.md) | [Phase-Mu75](plugins/phasemu75/README.md) | Musitronics Mu-Tron Bi-Phase | two phasers in a row or side by side, with two sweep generators and a pedal; plays from its circuit; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/pitchev75.png" width="200" alt="Pitch-Ev75">](plugins/pitchev75/README.md) | [Pitch-Ev75](plugins/pitchev75/README.md) | Eventide H910 Harmonizer | two pitch shifters with delay and feedback: widens, shimmers and climbs; not yet tried in Logic |
| [<img src="demo/small/fuzzty75.png" width="200" alt="Fuzz-Ty75">](plugins/fuzzty75/README.md) | [Fuzz-Ty75](plugins/fuzzty75/README.md) | Tycobrahe Octavia | a fuzz pedal that folds the sound over with a transformer and two diodes, so that it comes out an octave up; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/fuzzif75.png" width="200" alt="Fuzz-If75">](plugins/fuzzif75/README.md) | [Fuzz-If75](plugins/fuzzif75/README.md) | Interfax Harmonic Percolator | a fuzz pedal of one germanium and one silicon transistor, in two sets of values; not yet tried in Logic |
| [<img src="demo/small/phasemx76.png" width="200" alt="Phase-Mx76">](plugins/phasemx76/README.md) | [Phase-Mx76](plugins/phasemx76/README.md) | MXR Phase 100 | the biggest of the three orange phasers: ten stages and five notches, with two widths of sweep, each with or without feedback; plays from its circuit; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/talke76.png" width="200" alt="Talk-E76">](plugins/talke76/README.md) | [Talk-E76](plugins/talke76/README.md) | EMS Vocoder (5000) | a bigger vocoder: 22 bands, a patchboard of many pins, a pitch extractor and a frequency shifter; not yet tried in Logic |
| [<img src="demo/small/talke77.png" width="200" alt="Talk-E77">](plugins/talke77/README.md) | [Talk-E77](plugins/talke77/README.md) | EMS Vocoder 2000 | makes a chord or another synth speak with a voice; not yet tried in Logic |
| [<img src="demo/small/echor77.png" width="200" alt="Echo-R77">](plugins/echor77/README.md) | [Echo-R77](plugins/echor77/README.md) | Roland RE-301 Chorus Echo | a tape echo with three heads, a chorus and a spring, by milliseconds or in time with the song; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/flangeeh78.png" width="200" alt="Flange-Eh78">](plugins/flangeeh78/README.md) | [Flange-Eh78](plugins/flangeeh78/README.md) | Electro-Harmonix Deluxe Electric Mistress | a flanger with the original's delay chip and circuit, that sweeps or stands still; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/flangean79.png" width="200" alt="Flange-An79">](plugins/flangean79/README.md) | [Flange-An79](plugins/flangean79/README.md) | A/DA Flanger | a flanger whose sweep goes from 15 ms to 0.4, with a switch for even or odd harmonics and a threshold; plays from its circuit; not yet tried in Logic |
| [<img src="demo/small/echoeh78.png" width="200" alt="Echo-Eh78">](plugins/echoeh78/README.md) | [Echo-Eh78](plugins/echoeh78/README.md) | Electro-Harmonix Deluxe Memory Man (EH-7850) | a dark echo of 40 to 520 ms from two delay chips, with a chorus and a vibrato, that runs away when its feedback is turned up; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/drivepc79.png" width="200" alt="Drive-Pc79">](plugins/drivepc79/README.md) | [Drive-Pc79](plugins/drivepc79/README.md) | ProCo Rat | a distortion pedal, from slight grit to nearly a fuzz, that plays from its circuit; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/chorusbo79.png" width="200" alt="Chorus-Bo79">](plugins/chorusbo79/README.md) | [Chorus-Bo79](plugins/chorusbo79/README.md) | Boss CE-2 Chorus | a mono chorus with two knobs, played through its circuit; not yet tried in Logic |
| [<img src="demo/small/chorusr79.png" width="200" alt="Chorus-R79">](plugins/chorusr79/README.md) | [Chorus-R79](plugins/chorusr79/README.md) | Roland Dimension D (SDD-320) | a studio chorus with four buttons that widens a sound and leaves it in place; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/driveib79.png" width="200" alt="Drive-Ib79">](plugins/driveib79/README.md) | [Drive-Ib79](plugins/driveib79/README.md) | Ibanez Tube Screamer | an overdrive pedal that keeps the attack of each note, plays from its circuit, and has three versions; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/echobo81.png" width="200" alt="Echo-Bo81">](plugins/echobo81/README.md) | [Echo-Bo81](plugins/echobo81/README.md) | Boss DM-2 Delay | a short, dark echo of 18 to 299 ms from one delay chip, by milliseconds or in time with the song, that runs away when its feedback is turned up; newer than the 0.4.0 installers, and not yet tried in Logic |
| [<img src="demo/small/wahdu82.png" width="200" alt="Wah-Du82">](plugins/wahdu82/README.md) | [Wah-Du82](plugins/wahdu82/README.md) | Dunlop Cry Baby GCB-95 | a wah that plays from its circuit, moved by the mouse, automation or a foot pedal over MIDI; newer than the 0.3.0 installers, and not yet tried in Logic |
| [<img src="demo/small/chorusr82.png" width="200" alt="Chorus-R82">](plugins/chorusr82/README.md) | [Chorus-R82](plugins/chorusr82/README.md) | the chorus in the Roland Juno-60 | a slow or a faster stereo chorus |
| [<img src="demo/small/chorusbo85.png" width="200" alt="Chorus-Bo85">](plugins/chorusbo85/README.md) | [Chorus-Bo85](plugins/chorusbo85/README.md) | Boss DC-2 Dimension C | a stereo chorus with four buttons, whose two delays move in opposite directions; newer than the 0.3.0 installers, and not yet tried in Logic |

## How close to the originals

Most ranges come from the originals' manuals and circuits. Parts of Mono-M70, Mono-K78, Mono-R82, Duo-A78, Bass-R81, Poly-R82, Grid-E71, Quad-R78, String-A74, Twin-Y77, Drum-R78, Drum-K79, Drum-R80, Drum-R83, Hybrid-R87, Sample-F83, Chorus-R82, Ensemble-A74, Digi-C84, Phase-Cm74, Phase-Se68, Phase-Mx75, Fuzz-Eh70, Wah-Du82, Drive-Pc79, Drive-Ib79, Flange-Eh78 and Comp-Te62 have been
[checked against recordings of the originals](notes/recordings.md), and the drums of Drum-Ob80 and Drum-L82 fitted to measurements of the originals' sounds. The rest have not been compared with an original, and no synth has been patch by patch. The end of each manual says what was measured and
what was left out. Frankensynth-26 has no original to compare with.

The makers' product names belong to their owners and are used here only to say what each synth or effect is based on. Songs, artists and
Doctor Who are named to say which sound a patch is after; none of them endorses it.

## Download

**[Version 0.3.0](https://github.com/dpovey/vintage-synths/releases/tag/v0.3.0)** is a beta. The Mac installer is signed, and checked by Apple. The Windows one is unsigned, and nobody has played it on a real PC.

- **If you have an older version,** install this over it. [Desk-E71 and Phase-Cm74 sound different](notes/release-0.3.0.md), also in your saved projects.
- **On a Mac it needs** macOS 15 or later, on Apple silicon or Intel. We have run it on macOS 27.2 with Apple silicon only, and the Intel half under Rosetta.
- **Only tried briefly in Logic so far,** with 0.2.1's Bass-R81 and Wire-Om75, whose panels opened. Saving and reopening a project there is untried, and so are the others. All plug-ins pass Apple's validator.
- **On Windows,** Digi-Y83 and Hybrid-R87 can't load or save patch files yet.
- **It installs** every synth and effect as VST 3 and CLAP, on a Mac also as an Audio Unit, and the app. The installer lists them all, so you can untick what you don't want.
- **To remove it** from a Mac, open `Uninstall.command` in Applications > Vintage Synths, in your home folder if you installed only for yourself. Your settings stay.

<img src="docs/vst-compatible.png" width="100" alt="VST Compatible">

## Code signing policy

**The Mac installer** is signed with the maintainer's Apple Developer ID, and checked by Apple.

**The Windows installer** is not signed yet. We mean to sign it with a certificate in the maintainer's name.

- **What gets signed:** only the plug-ins and the app, built from the source in this repository, and the installer made from them.
- **Committer, reviewer and approver:** [dpovey](https://github.com/dpovey). Changes that others send are reviewed before they are merged, and each release is approved by hand.
- **Privacy:** this program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

## Build and hear one

You need a Mac with Apple silicon, about 2 GB of free disk space and an internet connection. Tried on macOS 27.2 with Rust 1.99 only;
Rust older than 1.88 can't build it.

1. Install the Xcode command line tools: run `xcode-select --install` and wait until its window says that it is done.
2. Install Rust as [rustup.rs](https://rustup.rs) says, then open a new Terminal window.
3. Get the code and build the app, which takes a few minutes:

```sh
git clone --depth 1 https://github.com/dpovey/vintage-synths.git    # without --depth 1 every old version comes too, 300 MB more
cd vintage-synths
scripts/app.sh                          # builds the app; warnings are normal
open "target/Vintage Synths.app"
```

Click Mono-R82 and press A on the computer's keyboard: that is a C.

## Install your own build in Logic and MainStage

Get the code [as above](#build-and-hear-one), close Logic and MainStage, then:

```sh
scripts/bundle.sh monor82 --install      # one synth or effect: its name in small letters without the dash
for p in $(ls plugins); do scripts/bundle.sh $p --install; done    # or all of them
scripts/bundle.sh monor82 --uninstall
```

- **A synth:** on a software instrument track, AU Instruments > Dpvy > Mono-R82.
- **An effect:** in any track's Audio FX slot, Audio Units > Dpvy > Chorus-R82.
- **Talk-E76** and **Talk-E77** need [a few steps more](plugins/talke77/README.md#set-it-up).

## Play without a DAW

The [installer](#download) brings the app; [building](#build-and-hear-one) makes it too. Click a synth and play it from a MIDI keyboard, or from the computer's keys. [More about the app](docs/using.md#the-app).

![The app's first page: a picture of each synth to click, with the sound output and MIDI keyboards below](demo/app.png)

## Play a guitar through the effects

[Vintage Pedalboard](pedalboard/README.md) is a Mac program with the effects as pedals on a board: drag them into another order, hide them, add more, while you play. It needs an audio interface. The [Mac installer](#download) brings it; [building](pedalboard/README.md#get-it) makes it too.

## Play

Click a panel's display for its patches. [Using the synths](docs/using.md) covers what they share:

- [knobs, faders and wheels](docs/using.md#controllers) of a MIDI controller
- [the eight effects in every synth](docs/using.md#effects-in-every-synth)
- [control from a script or an AI agent](docs/using.md#live-control)

[The patch library](patches/README.md) lists the patches made for songs, and where their settings come from.

## Roadmap

The next synth is based on the Mellotron M400, for tape recordings you download yourself ([why, and what there is to work from](notes/next-synths.md)).

Also planned, in no order yet:

- for Drum-R80: 32 steps, songs made of patterns, writing by tapping along
- parts from later synths in Frankensynth-26
- a signed [installer for Windows](notes/packaging.md)

## Work on it

[CONTRIBUTING.md](CONTRIBUTING.md): build and check, how the code is laid out, and the rules for a new synth. [notes/](notes) has the
designs, and [the findings](notes/findings.md) with their evidence.

## Licences

- Code, presets and [our logo](logo/README.md) here: MIT.
- The sound chip in Digi-C84 is written after [MAME's model](https://github.com/mamedev/mame/blob/master/src/devices/sound/upd933.cpp) by Devin Acker: BSD-3-Clause.
- The sounds of Drum-Ob80 and Drum-L82: ours, MIT, and free recordings of drums, CC0 ([Drum-Ob80's](plugins/drumob80/SOURCES.md), [Drum-L82's](plugins/druml82/SOURCES.md)).
- The guitar in `demo/guitar-chords.wav` and `demo/guitar-lead.wav`, cut from [Guitar-TECHS](https://zenodo.org/records/14963133) by Pedroza Villalobos, Taheri, Abreu, Corey and Roman (2025), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/); and the recordings of Phase-Se68, Fuzz-Eh70, Fuzz-Da66, Fuzz-Se73, Fuzz-Ty75, Fuzz-If75, Filter-Mu72, Filter-Ma74, Filter-Sy75, Phase-Mx74, Phase-Eh74, Phase-Mx75, Phase-Mu75, Phase-Mx76, Wah-Du82, Drive-Pc79, Flange-Eh78, Flange-An79, Drive-Ib79, Chorus-Bo79, Chorus-Bo85, Chorus-R79, Echo-Eh78, Echo-Bo81 and Rotor-Le63 with it, changed by those effects and, but for Rotor-Le63, an amplifier.
- The voice in `demo/talke77-voice.wav`, and in the recordings of Talk-E76, Talk-E77, Comp-Te62, Comp-Ad72 and Comp-Ur70, is from a [LibriVox reading](notes/vocoder.md) in the public domain.
- `vendor/` holds patched MIT, ISC and Apache-2.0 libraries with their licences (`vendor/README.md` lists the patches). The
  editor embeds egui's default fonts (OFL and Ubuntu font licence), and Michroma, Jost, Petit Formal Script and Liberation Sans, regular and bold (OFL,
  `crates/synth-panel/fonts`). [THIRD-PARTY.txt](THIRD-PARTY.txt) has every notice, and is in the installers and behind About in the app.
- VST is a registered trademark of Steinberg Media Technologies GmbH. The VST Compatible logo is Steinberg's, not under our licence.
