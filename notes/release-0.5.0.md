# Release notes for 0.5.0

What is below the line is the [release page](https://github.com/dpovey/vintage-synths/releases/tag/v0.5.0), a pre-release titled "Vintage Sims 0.5.0, beta", with the two Mac installers and the Windows one ([how](releasing.md#publish)).
The website takes some of these sections by their headings. The links are whole addresses because a release page can't follow a repository's own.

---

Software versions of classic synths, and of effects from them, with panels that look and work like hardware. This is a beta: 32 synths and 38 effects as plug-ins, an app that plays the synths without other music software, and one to play a guitar through the effects, for the Mac and Windows. Free, with the source code under the MIT licence. [See and hear them all](https://github.com/dpovey/vintage-synths#readme), or [play the synths in your browser](https://dpovey.github.io/vintage-synths/play/) before you install anything.

An independent project, not made or endorsed by the makers of the originals.

New since 0.3.0 are nine synths, 31 effects, an app for guitarists and a hands-on guide to circuits. Six synths play from more of their originals' circuits. There was no 0.4.0.

**The project is now called Vintage Sims,** since it has more effects than synths. The apps are still Vintage Synths and Vintage Pedalboard, your projects and settings are untouched, and both apps and the website have new lettering.

### Before you install it over an older version

- **Before you play an old project with Grid-E71, turn your speakers down, then the LEVELs of its two channels.** It can be 17 dB louder than in 0.3.0, and with low LEVELs more.
- **Your own patches and projects with these synths will sound different:** Grid-E71, Mono-K78, String-A74, Desk-E71, Drum-R80 and Bass-R81, and a little so with Hybrid-R87. What to set again is below, under [Settings to change in your own projects](https://github.com/dpovey/vintage-synths/blob/main/notes/release-0.5.0.md#settings-to-change-in-your-own-projects). To finish a project as it is, stay on [0.3.0](https://github.com/dpovey/vintage-synths/releases/tag/v0.3.0) until then. We haven't tried going back to it from this version. If you come from 0.2.x, [0.3.0's changes](https://github.com/dpovey/vintage-synths/blob/main/notes/release-0.3.0.md) to Desk-E71 and Phase-Cm74 come on top.
- **There is no CLAP version any more.** Bitwig, REAPER, FL Studio and the others that took it take the VST® 3. Installing this version removes the old CLAPs, if you install the same way as before, for everyone or only for you: on a Mac those of the synths you install as VST 3, on Windows all. **If a project uses a CLAP, stay on 0.3.0 until it is finished,** or write down its settings: the project won't find the synth, and the VST 3 can't read what the CLAP saved.
- **Then close your music software and run the installer.** Choose the same as last time, for everyone or only for you: otherwise both versions are on the Mac, and MainStage may not list the synths.

### New synths

- **[Octa-R81](https://github.com/dpovey/vintage-synths/blob/main/plugins/octar81/README.md),** based on the Roland Jupiter-8: eight voices, and two patches at once. Its filter is calculated from the parts in the original's circuit diagram.
- **[Drum-R83](https://github.com/dpovey/vintage-synths/blob/main/plugins/drumr83/README.md),** a drum machine based on the Roland TR-909, with shuffle, flams and ten separate outputs. Bass drum, snare, toms, rim shot and hand clap are calculated from the original's circuits. **Hi-hats, crash and ride are our own sounds,** not the original's recordings. The patterns that come with it take 4 to 11 % of one core of an M5 Pro.
- **[Digi-C84](https://github.com/dpovey/vintage-synths/blob/main/plugins/digic84/README.md),** based on the Casio CZ-101. It makes its sounds by phase distortion, with eight voices of one line or four of two, and shows all six envelopes at once. On a Mac it loads and saves the original's sound files.
- **[Organ-H55](https://github.com/dpovey/vintage-synths/blob/main/plugins/organh55/README.md),** a tonewheel organ with a rotating loudspeaker, based on the Hammond B-3 and the Leslie 122. Every key sounds at once, through nine drawbars. The keys' click, percussion, vibrato, chorus and the growl of the cabinet's valves come from the original's circuits. It takes 5 to 12 % of one core of an M5 Pro while something plays.
- **[Organ-Vo66](https://github.com/dpovey/vintage-synths/blob/main/plugins/organvo66/README.md),** a transistor organ based on the American version of the Vox Continental: every key at once, and six drawbars. Its generators are solved from the original's circuit diagrams. Ten keys with all drawbars out take 3 to 4 % of a core.
- **[Mono-Ob74](https://github.com/dpovey/vintage-synths/blob/main/plugins/monoob74/README.md),** based on the Oberheim SEM 1A, for one note or four. Its filter is calculated part by part from the original's circuit diagram. Its own patches take 2 to 9 % of a core, and four notes with everything turned up as much as 24.
- **[Drum-R78](https://github.com/dpovey/vintage-synths/blob/main/plugins/drumr78/README.md),** a rhythm box based on the Roland CR-78. All fourteen voices are calculated from the parts of their circuits. It has 34 rhythms of our own in the styles that the original's buttons name, variations, fills and four programs that you draw. It takes 5 to 13 % of a core with a rhythm running.
- **[Drum-K66](https://github.com/dpovey/vintage-synths/blob/main/plugins/drumk66/README.md),** a drum machine based on the Korg Mini Pops 7 of 1966: fifteen voices calculated from its circuit, and twenty rhythms of our own. How long its coils ring is partly fitted to a recording of one unit. With VOLUME near the top, many voices struck together are rounded off. It takes 8 to 11 % of a core with a rhythm running, and 17 with every voice struck eight times a second.
- **[Drum-R81](https://github.com/dpovey/vintage-synths/blob/main/plugins/drumr81/README.md),** a small drum machine based on the Roland TR-606. All seven drums are calculated from the parts of their circuits; only the length of the pulse that strikes them was read from a recording. The open hi-hat lasts about a beat, whatever the tempo, as on the original. You write patterns of up to sixteen steps, with a second one and a fill. It takes 11 to 16 % of a core with its own patterns.

**Played by hand, with every stroke of another loudness,** Drum-K66, Drum-R78 and Drum-R81 take more: 26 to 45 % of a core if every drum is struck eight times a second, and more with QUALITY at FINE.

The two organs and Mono-Ob74 haven't been compared with a real one.

### New effects

**Turn your speakers down before you turn up the feedback of Echo-Bo81, Echo-Eh78, Echo-R77 or Pitch-Ev75.** Past a point the echo grows by itself, and its peaks go beyond full scale. One note is enough to start it, and at short delays of Echo-Eh78 even a track's faint noise.

**Turn them down before you switch on Fuzz-If75 too:** as it starts it makes soft sounds and hiss 38 to 49 dB louder. Filter-Sy75 with its knobs up makes a soft note at its peak 36 dB louder, so turn its VOLUME down as you turn up GAIN or BANDWIDTH. Flange-An79 with ENHANCE far up and Comp-Ur70 with INPUT and OUTPUT far up get loud as well.

Each is calculated part by part from its original's circuit, apart from some parts that are models, which the manuals name: the steel sheet of Plate-Et57, the tape of Echo-R77 and the turning horn and drum of Rotor-Le63 among them. "Processor" is the share of one core of an M5 Pro that music takes, such as a guitar; loud noise takes up to five times as much.

| Effect | Based on | What it is | Processor |
|---|---|---|---|
| [Phase-Se68](https://github.com/dpovey/vintage-synths/blob/main/plugins/phasese68/README.md) | Shin-ei Uni-Vibe | a phaser that throbs with a light bulb | 5 % |
| [Phase-Mx74](https://github.com/dpovey/vintage-synths/blob/main/plugins/phasemx74/README.md) | MXR Phase 90 | a phaser with one knob; its older and its later version on a switch | 2 % |
| [Phase-Mx75](https://github.com/dpovey/vintage-synths/blob/main/plugins/phasemx75/README.md) | MXR Phase 45 | a milder phaser with one knob | 1.5 % |
| [Phase-Mx76](https://github.com/dpovey/vintage-synths/blob/main/plugins/phasemx76/README.md) | MXR Phase 100 | a phaser with five notches, a wide or a narrow sweep, and feedback | 4 %, with feedback 7 to 9 % |
| [Phase-Mu75](https://github.com/dpovey/vintage-synths/blob/main/plugins/phasemu75/README.md) | Musitronics Mu-Tron Bi-Phase | two phasers in a row or side by side, with two sweep generators and a pedal | 3.5 % |
| [Phase-Eh74](https://github.com/dpovey/vintage-synths/blob/main/plugins/phaseeh74/README.md) | Electro-Harmonix Small Stone | a phaser with one knob, and a switch for more peaks and a longer, slower sweep | 6 to 7 % |
| [Flange-Eh78](https://github.com/dpovey/vintage-synths/blob/main/plugins/flangeeh78/README.md) | Electro-Harmonix Deluxe Electric Mistress | a flanger | 2 % |
| [Flange-An79](https://github.com/dpovey/vintage-synths/blob/main/plugins/flangean79/README.md) | A/DA Flanger | a flanger with a very wide sweep, from 15 ms to 0.4, a switch for even or odd harmonics, and a threshold below which only the clean sound is left | up to 12 %, held at its shortest delay 18 % |
| [Chorus-R79](https://github.com/dpovey/vintage-synths/blob/main/plugins/chorusr79/README.md) | Roland Dimension D | a studio chorus with four buttons, which widens a sound and hardly moves it | 4 to 5 % |
| [Chorus-Bo79](https://github.com/dpovey/vintage-synths/blob/main/plugins/chorusbo79/README.md) | Boss CE-2 | a mono chorus with two knobs | 4 % |
| [Chorus-Bo85](https://github.com/dpovey/vintage-synths/blob/main/plugins/chorusbo85/README.md) | Boss DC-2 Dimension C | a stereo chorus with four buttons | 3 to 4 % |
| [Echo-R77](https://github.com/dpovey/vintage-synths/blob/main/plugins/echor77/README.md) | Roland RE-301 | a tape echo with three heads, sound on sound, a chorus and a spring, in milliseconds or by the song's tempo | 5 to 8 % |
| [Echo-Eh78](https://github.com/dpovey/vintage-synths/blob/main/plugins/echoeh78/README.md) | Electro-Harmonix Deluxe Memory Man | a dark echo of 40 to 520 ms with a chorus and a vibrato | 3 to 4 % |
| [Echo-Bo81](https://github.com/dpovey/vintage-synths/blob/main/plugins/echobo81/README.md) | Boss DM-2 | a short, dark echo of 18 to 299 ms | 4 to 5 % |
| [Rotor-Le63](https://github.com/dpovey/vintage-synths/blob/main/plugins/rotorle63/README.md) | Leslie 122 | Organ-H55's rotating loudspeaker for any track: a horn and a drum that turn, each in its own time, behind a valve amplifier that goes from clean to a growl | 4 % |
| [Plate-Et57](https://github.com/dpovey/vintage-synths/blob/main/plugins/plateet57/README.md) | EMT 140 | a plate reverb that plays all 26,500 resonances of the steel sheet | 3 to 4 % |
| [Wah-Du82](https://github.com/dpovey/vintage-synths/blob/main/plugins/wahdu82/README.md) | Dunlop Cry Baby | a wah: drag its treadle, automate it, or use a foot pedal over MIDI | 2 % |
| [Filter-Ma74](https://github.com/dpovey/vintage-synths/blob/main/plugins/filterma74/README.md) | Maestro FSH-1 | a filter that opens with each note, or jumps at each beat of a clock | 2 % |
| [Filter-Mu72](https://github.com/dpovey/vintage-synths/blob/main/plugins/filtermu72/README.md) | Musitronics Mu-Tron III | a filter that each note sweeps up or down, the harder you play the further; its lamp follows your playing while it is off, so it starts in the right place when you switch it on | 3 % |
| [Filter-Sy75](https://github.com/dpovey/vintage-synths/blob/main/plugins/filtersy75/README.md) | Systech Harmonic Energizer | a filter that lifts out one band, as a wah does that stands still, and overdrives it | 3 % |
| [Drive-Ib79](https://github.com/dpovey/vintage-synths/blob/main/plugins/driveib79/README.md) | Ibanez Tube Screamer | an overdrive; its successor and the Boss SD-1 on a switch | 6 % |
| [Drive-Pc79](https://github.com/dpovey/vintage-synths/blob/main/plugins/drivepc79/README.md) | ProCo Rat | a distortion whose circuit you can change | 8 % |
| [Fuzz-Eh70](https://github.com/dpovey/vintage-synths/blob/main/plugins/fuzzeh70/README.md) | Electro-Harmonix Big Muff | a fuzz in four versions, from about 1972 to the 1990s | 5 % |
| [Fuzz-Da66](https://github.com/dpovey/vintage-synths/blob/main/plugins/fuzzda66/README.md) | Dallas Arbiter Fuzz Face and Dallas Rangemaster | three fuzzes and a treble booster, with the guitar's pickup and volume knob | 3 to 6 % |
| [Fuzz-Se73](https://github.com/dpovey/vintage-synths/blob/main/plugins/fuzzse73/README.md) | Shin-ei FY-2 | a harsh fuzz with the middle taken out | 4 % |
| [Fuzz-Ty75](https://github.com/dpovey/vintage-synths/blob/main/plugins/fuzzty75/README.md) | Tycobrahe Octavia | a fuzz that puts an octave on top of soft and high notes; on a switch the older pedal that the Octavia was made after, whose BOOST goes down further, for a much clearer octave on soft and medium notes | 5 to 6 % |
| [Fuzz-If75](https://github.com/dpovey/vintage-synths/blob/main/plugins/fuzzif75/README.md) | Interfax Harmonic Percolator | a thick fuzz with a lot of the octave above, from one germanium and one silicon transistor; two sets of values on a switch | 5 % |
| [Comp-Te62](https://github.com/dpovey/vintage-synths/blob/main/plugins/compte62/README.md) | Teletronix LA-2A | a leveling amplifier for voices, basses and whole tracks | 3 % |
| [Comp-Ad72](https://github.com/dpovey/vintage-synths/blob/main/plugins/compad72/README.md) | Audio & Design F760X "Compex" | a compressor, a peak limiter and an expander or gate | 7 to 9 % |
| [Comp-Ur70](https://github.com/dpovey/vintage-synths/blob/main/plugins/compur70/README.md) | UREI 1176LN | a limiter that acts within a tenth of a millisecond, for drums, voices and basses; all four ratio buttons go in at once | 4 to 6 % |
| [Eq-Pu61](https://github.com/dpovey/vintage-synths/blob/main/plugins/eqpu61/README.md) | Pultec EQP-1A | a studio's valve equalizer that can boost and cut the same bass at once | 6 % in mono, 11 % in stereo |

As far as we know, Logic Pro sends no MIDI to effects: assign Wah-Du82's pedal to its parameter there.

**You can change [Drive-Pc79](https://github.com/dpovey/vintage-synths/blob/main/plugins/drivepc79/README.md)'s circuit while you play.** CIRCUIT opens its drawing. Put in one of eight known changes, such as the Turbo RAT's red LEDs, or click a part and change its value, take it out, bridge it or add another. Your project keeps what you did.

### Vintage Pedalboard

[Vintage Pedalboard](https://github.com/dpovey/vintage-synths/blob/main/pedalboard/README.md) is an app for the Mac and Windows to play an electric guitar through 36 of the effects, all but the two vocoders, without other music software. They stand on a board as pedals: change their order, hide them and add more while you play. You need an audio interface or a mixer with an instrument input, and an amplifier or something that sounds like one, as the app has none.

- **macOS asks whether it may use the microphone,** because to macOS every sound input is one. Windows doesn't ask. The app records nothing but what you put on Tape-70, and sends nothing anywhere.
- **Start with the volume low and the headphones off your ears.** If the sound comes back into its own input it howls. The app listens for that and turns itself off, but it can take some seconds, sometimes more than a minute, and it misses some cases, above all with Rotor-Le63 at FAST or a fast square sweep of Phase-Mu75. So use headphones, or keep the loudspeakers well away from the guitar and any microphone. It doesn't protect your hearing. [What it misses](https://github.com/dpovey/vintage-synths/blob/main/pedalboard/README.md#if-it-howls).
- **Loud playing without rests can look like such a loop, and the app then tests it:** it turns the sound down for an eighth of a second. Every third time it goes silent instead, for as long, or for up to a second if you mute the strings just then. You may hear such a silence up to four times in the first minute, and about once a minute after.
- **A usual board of four pedals takes about 15 % of one core of an M5 Pro.** All 36 switched on at once are too much for it.
- **On Windows** it uses Windows' own way to the sound device. With short blocks it takes the device for itself, so other programs are silent meanwhile. [More about it](https://github.com/dpovey/vintage-synths/blob/main/pedalboard/README.md#on-windows).
- **It has been tried with one guitar, through a Zoom L-12 mixer on a Mac, and not without trouble.** With a guitar in one device and the sound out at another, the sound came later and later. The two devices weren't kept in step. They are now, but nobody has tried it again with a guitar. Fuzzes and the wah also gave static, and we don't know why.
- **The Windows one** has never run on a real PC or with a real interface, only through a virtual cable. With blocks of 512 samples, which go through Windows' own mixer, we measured about 2 short gaps in 20 seconds, and once 7, on GitHub's virtual computers; with 64 up to 2, and with 256 none. Most of them are our program's fault, not the computer's, so a real PC may have them too. The mend comes with the next version; if you hear gaps until then, take 256.

### Settings to change in your own projects

The patches that come with these synths are set again where they needed it. Yours aren't.

**[Grid-E71](https://github.com/dpovey/vintage-synths/blob/main/plugins/gride71/README.md)** plays from the VCS3's circuit: filter, oscillators, ring modulator, noise, envelope shaper and output channels. A new instance takes about 7 % of one core of an M5 Pro from the first key on, in silence too, up from 4.

- **Channel LEVELs:** set them again. 6 is now as loud as 8 was, and a low LEVEL is much louder than before, by some 5 dB at 8 and 20 at 5. A voltage in a CHANNEL LEVEL column adds loudness evenly instead of 15 dB a volt, so less of it opens a channel: turn that LEVEL and what is pinned there down.
- **Filter:** RESPONSE now does most between 4 and 6.5 and sings from about 5.7. The filter makes sounds up to 20 dB louder, so turn its LEVEL down. Low notes of a filter that sings are sharp, and a quick voltage or a tone in its FREQUENCY column moves it less, as in the circuit.
- **FREQUENCY of what an oscillator moves:** most waves no longer have their middle at 0 V, so an oscillator that moves a pitch or the filter also shifts it, up or down depending on SHAPE. Set that FREQUENCY again.
- **SHAPE:** oscillator 2's and 3's triangle leans the other way than in 0.3.0. It rises slowly with SHAPE to the left and falls slowly to the right, so set SHAPE to the other side for the slope that you had. The square goes the same way as before, but close to either end it is gone. The sine gets quiet towards both ends.
- **Oscillator levels:** oscillator 2's triangle and all of oscillator 3 are 1 to 3 dB louder. Oscillator 1's two outputs share a row, as do oscillator 2's, so each is about half as loud there as at its knob.
- **DECAY and ATTACK:** loudness follows the envelope evenly and not by decibels, so the same DECAY sounds longer and ends more suddenly. Some 0.4 times the old DECAY and ATTACK are nearest to what you had. Where TRAPEZOID moves a pitch or the filter, that move gets quicker too, so take something between. The shaper's signal is about 8 dB quieter.
- **ON:** after a key the envelope stays on twice as long as ON says, so halve ON. With OFF at 8 or more that counts from when you let go, below 8 from the end of the attack.
- **Voltages:** the trapezoid's goes from +2.8 to −3.05 V. A voltage in the DECAY column does more: 0.255 V doubles it, where it took 0.4. A steady or very slow voltage no longer gets through CHANNEL 1, CHANNEL 2, the envelope shaper or the ring modulator, so the ring modulator can't turn a control voltage over.
- **Ring modulator:** it sounds nearly the same, but turned over against 0.3.0's, which matters if you mix it with what goes into it.
- **REVERBERATION MIX:** it reaches the springs alone at 6.2 instead of 10. For a MIX above 2, take 2 and half of what it was above that. A voltage in its column does two and a half times as much.
- **Output filters and COLOUR:** they take treble away much more steeply to the left, and are a little darker in the middle; at 6.7 they are flattest. The CHANNEL rows of the matrix carry the sound behind the output filter.

**[Mono-K78](https://github.com/dpovey/vintage-synths/blob/main/plugins/monok78/README.md)** follows the MS-20's circuit, and its late filters a recorded unit too. The same goes for Mono-K78 Insert.

- **VOLUME and VCO 2 LEVEL** rise more evenly, so they are louder at the same setting. For the level you had, multiply VOLUME's old setting by itself and divide by 10: 7 becomes 4.9. For VCO 2 LEVEL, 7 becomes 6 and 5 becomes 3.
- **Both cutoffs** reach further, from 13 Hz to 30 kHz with FILTER TYPE at EARLY and 27 Hz to 19.5 kHz at LATE, instead of 50 Hz to 15 kHz. The middle stays where it was. The old 0 is now about 1.9 (EARLY) or 1.5 (LATE), and the old 10 about 9.1 or 9.6.
- **PEAK** begins to whistle at about 7.3 with EARLY, where it was 8.3, and at 9 with LATE, where it was 8.7. Set it by ear, with your notes playing: loud oscillators now hold the early filters' whistle down.
- **LATE** also has the later units' amplifier, which is darker and bends loud sounds.

**[String-A74](https://github.com/dpovey/vintage-synths/blob/main/plugins/stringa74/README.md)** follows the Solina's circuit. Strings are thinner in the bass, a crescendo brings the low tones in before the high ones, CELLO and CONTRABASS have the original's tone, OUTPUT at LOW has its shape, and the brass comes from the circuit's own transistors. It takes 3 to 5 % of one core of an M5 Pro, up to a third more than in 0.3.0.

- **SUSTAIN LENGTH** now does most in its upper third, so the same position gives another length. For the one you had, set it by the time that the panel shows:

  | 0.3.0 showed | The same position shows now | Set it to |
  |---|---|---|
  | 0.28 s | 122 ms | 220 ms |
  | 0.38 s | 144 ms | 330 ms |
  | 0.68 s | 222 ms | 990 ms |
  | 1.21 s | 1.07 s | 1.26 s |
  | 2.15 s | 1.84 s | 1.75 s |

**[Desk-E71](https://github.com/dpovey/vintage-synths/blob/main/plugins/deske71/README.md)** calculates its filters, ring modulators, sines and triangles from their circuits' parts. It takes about 5 % of one core of an M5 Pro as it opens, and up to 15 % in the patch that costs most of the four we measured, from the first key on and in silence too.

- **Filters 1 to 4:** low notes ring a little differently. With RESPONSE turned down they are up to 3 dB louder below their frequency and about 3 dB quieter at it, so your patches may need another level. A fast sweep from very low thumps, as in the circuit. Filters 5 to 8 sound almost the same as before.
- **Ring modulators:** moderate sounds are as before. With more than about 2 V at input B, that sound itself comes through: turn it down for a clean ring modulator. The sound is turned over against 0.3.0's, which matters if you mix it with what goes into it.
- **Sines and triangles:** off the middle, SHAPE gives slightly different waves to the left and to the right. A triangle leaned to the right sits lower, by up to a third of its height, so if you use one as a control voltage, you may have to turn up what it controls. High sines are a little quieter, 0.7 dB at 8 kHz.

**[Drum-R80](https://github.com/dpovey/vintage-synths/blob/main/plugins/drumr80/README.md)** plays its hand clap, rim shot, bass drum, cow bell, cymbal, hi-hats and the snare drum's wires from the TR-808's circuits, and its claves fade as a recorded TR-808's do. Claves and rim shot are about 0.7 of a semitone lower than in 0.3.0, where recorded ones are. The clap lasts about twice as long, with a tail. The cymbal is about a quarter shorter and the open hi-hat up to a fifth. Its patterns take 4 to 10 % of one core of an M5 Pro, about half as much again as in 0.3.0, and up to 33 with every drum struck eight times a second.

- **For the balance you had:** your own kits come out up to 4 dB quieter as a whole. On the knobs' scale of 0 to 10, turn the bass drum up by about 0.9 and the rim shot by 1.3; turn the clap down by 0.8, and cymbal and hi-hats by 0.6. The claves are 5 to 6 dB quieter; the rim shot's LEVEL is theirs too.

**[Bass-R81](https://github.com/dpovey/vintage-synths/blob/main/plugins/bassr81/README.md)** plays from the whole of the TB-303's circuit: envelopes, accent, oscillator, filter and amplifier. It takes about 6 % of one core of an M5 Pro while it plays, where it took 1.

- **VOLUME** turns as the original's does. How much that matters depends on the patch: at its top most are 1 to 6 dB louder than in 0.3.0, at 9 about as loud, and from 5 to 8 mostly 1 to 3 dB quieter.
- **Notes start later and more softly,** as the circuit's do: about 15 ms after the key or step, and accents after about 9. Your music software is told of the 15 ms and plays the synth that much earlier, so in a song plain notes stay on the beat and accents come about 6 ms before it. We haven't tried that in Logic or with the VST 3 yet. Played live, you hear the delay. The new switch REPORT LATENCY, turned off, leaves the line behind the beat.

### Smaller changes

- **[Hybrid-R87](https://github.com/dpovey/vintage-synths/blob/main/plugins/hybridr87/README.md)'s Chorus 1, Chorus 2, Dimension and Tremolo** sweep as a recorded D-550's do, and a pulse goes on narrowing up to a width of 56, where it slowed down from 40. Your own patches with these sound a little different, and change by about 1 dB at most; the patches that come with it are set again where they needed it.
- **[Drum-K79](https://github.com/dpovey/vintage-synths/blob/main/plugins/drumk79/README.md) stops as the KR-55 does:** about 0.12 s after STOP, what the rhythm struck falls silent; drums played by keys ring on. The congas' slap is up to about half a dB louder. **Its hi-hats are brighter,** by 2 to 4 dB above 15 kHz, as their circuit and a recorded KR-55 are, and as loud as before.
- **Drum-R80 and Drum-K79 calculate more finely in a bounce,** so it can differ very slightly from what you heard. Their new switch QUALITY at FINE comes closer to it live, for nearly twice the processor time.
- **Choruses go on through rests.** The chorus in every synth's effects, Chorus-R82 and Ensemble-A74 no longer stop turning while nothing plays, as the originals never do. After a pause, notes meet another point of the sweep than before.
- **[Ensemble-A74](https://github.com/dpovey/vintage-synths/blob/main/plugins/ensemblea74/README.md)** is a little brighter above 5 kHz, and the String-A74 oscillator of [Frankensynth-26](https://github.com/dpovey/vintage-synths/blob/main/plugins/frankensynth26/README.md) a little fuller, by 1.3 dB at most in its lowest harmonic.
- **What you change in a synth's effects while nothing plays** holds from the next note's first sample. Before, the next note could start much too loud after you turned the compressor's level down, or bend with the chorus. With the pitch shifter on, a note after a pause is no longer too soft at its start.
- **When your music software resets a synth, it is silent at once.** In 13 synths the last notes' ends could still be heard, for example at the start of a bounce. Effects that sweep, such as the chorus, now also start from the same place each time.
- **[Tape-70](https://github.com/dpovey/vintage-synths/blob/main/plugins/tape70/README.md) at SONG keeps its phrase when the tempo changes inside the recorded bars.** With some block sizes, what was recorded before the change was lost.
- **Novation Launchkey MK2:** PLAY and STOP run Desk-E71's sequencer, as its manual already said. STOP no longer freezes [Talk-E76](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke76/README.md), [Talk-E77](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke77/README.md) or their Inserts.
- **A bounce as an Audio Unit no longer cuts off what an effect still plays:** effects now tell Logic and other hosts when their tail changes. VST 3 has no such message; there the music software has to ask.
- **On a Mac a panel always shows as soon as it opens.** Sometimes its place stayed empty until you played a note, mostly in the app after a change of synth.
- **On a Mac an Audio Unit's panel no longer goes empty** when your music software changes the sample rate, or takes the panel out of its window and puts it back. A knob you hold during a change of the sample rate is let go properly afterwards.
- **A VST 3's panel no longer goes empty,** or ends the music software on a Mac, when it is taken out of its window and put back.
- **On Windows the app opens within the screen,** on small and scaled screens too.
- **What you let go of outside the window is let go.** On Windows a key could sound on until the mouse came back.
- **The Mac installer is much smaller, and there are two:** one of SIZE OF THE PKG MB for Apple silicon and one of SIZE OF THE INTEL PKG MB for Intel, in place of one of 399.

### New on the website

- **[How to make music with circuits](https://dpovey.github.io/vintage-synths/learn/sound/),** a hands-on guide for people who know no electronics. Its first thirteen lessons go from what a note is to an oscillator that stays in tune, with circuits you can turn, hear and see on an oscilloscope.
- **How seven originals work, circuit by circuit:** the TB-303, TR-808, KR-55, MS-20 and Solina, the EMS VCS3 with the Synthi A, and the Synthi 100. Touch a part of the circuit, change it and hear what happens; their history, well-known songs and sources are there too. Each is linked from the page of our synth after it, such as [Bass-R81's](https://dpovey.github.io/vintage-synths/bassr81/how-it-works/).

## What you need

- A Mac with macOS 15 or later, Apple silicon or Intel. We have run them on macOS 27.2 with Apple silicon only; the Intel version was tested under Rosetta, not on an Intel Mac.
- For the plug-ins, music software that takes Audio Units (Logic Pro, MainStage, GarageBand and others) or VST® 3. They were made for Logic and MainStage; other programs are untried. Pro Tools can't load them.

What the Windows version needs is [with the Windows part](#windows).

## Install

Two installers are for the Mac. To see which one you need, choose Apple menu > About This Mac. If it says "Chip", take `vintage-synths-0.5.0-mac-apple-silicon.pkg`; if it says "Processor", take `vintage-synths-0.5.0-mac-intel.pkg`. If your music software runs under Rosetta, take the Intel one. If you move from an Intel Mac to one with Apple silicon and bring your files along, install the Apple silicon version there.

Open the `.pkg`. It is signed, and [Apple has checked it for malicious software](https://support.apple.com/en-au/102445), so macOS should let it open. If macOS blocks your copy, don't go around the block: delete the file, download it again from this page, and [tell us](https://github.com/dpovey/vintage-synths/issues) if it happens twice.

The installer lists the apps, synths, effects and formats: untick what you don't want. If your music software doesn't list them, restart it or let it scan for plug-ins again.

In Logic a synth is under AU Instruments > Dpvy, and an effect under Audio Units > Dpvy. Talk-E76 and Talk-E77 go in the Instrument slot, from AU MIDI-controlled Effects > Dpvy ([the steps](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke77/README.md#set-it-up)). The apps are in Applications > Vintage Synths; if you installed only for yourself, that is the Applications folder inside your home folder.

To see that your copy is the one we published, run `shasum -a 256` in Terminal with the file's name, for example `shasum -a 256 ~/Downloads/vintage-synths-0.5.0-mac-apple-silicon.pkg`. It shows

- `SHA-256 OF THE PKG` for `vintage-synths-0.5.0-mac-apple-silicon.pkg`
- `SHA-256 OF THE INTEL PKG` for `vintage-synths-0.5.0-mac-intel.pkg`

## How close to the originals

- **Partly checked against recordings of the originals:** Bass-R81, Digi-C84, Drum-K66, Drum-K79, Drum-R78, Drum-R80, Drum-R81, Drum-R83, Duo-A78, Grid-E71, Hybrid-R87, Mono-K78, Mono-M70, Mono-R82, Poly-R82, Quad-R78, Sample-F83, String-A74, Twin-Y77, Chorus-R82, Comp-Te62, Comp-Ur70, Drive-Ib79, Drive-Pc79, Ensemble-A74, Flange-Eh78, Fuzz-Eh70, Phase-Cm74, Phase-Mx75, Phase-Se68, Plate-Et57 and Wah-Du82. Some recordings are of a close relative: a CZ-1 for Digi-C84, a RAT2 for Drive-Pc79, a Tube Screamer Mini for Drive-Ib79. [What agreed and what didn't](https://github.com/dpovey/vintage-synths/blob/main/notes/recordings.md).
- **Fitted to measurements of the originals' sounds:** the drums of Drum-Ob80 and Drum-L82.
- **Made from manuals, circuits and descriptions, and not compared with an original:** the others.
- **No sound is copied from an original.** The waves of Table-P82, the sampled sounds of Hybrid-R87 and Sample-F83, and Drum-R83's hi-hats, crash and ride are ours; the drums of Drum-Ob80 and Drum-L82 are ours or free recordings of other drums.
- Frankensynth-26 has no original: it is made of parts of the others.

The end of each manual says what was measured and what was left out.

## Windows

**A beta that nobody has played on a real PC.** It was built and tested only on GitHub's computers, which run Windows Server 2025 and have no sound and no graphics card. We have not tried it on Windows 11. It holds the same 32 synths and 38 effects, as VST® 3, and both apps. Vintage Pedalboard was tried there only through a virtual sound cable: no interface, no guitar.

It is meant for Windows 11 on an Intel or AMD processor. [Live control](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md) doesn't work there yet, and Digi-Y83, Digi-C84 and Hybrid-R87 can't load or save patch files there.

**Windows will probably warn you.** It says "Windows protected your PC", because the file has no signature from a company Windows knows. The warning doesn't mean that something was found in the file, and it doesn't mean that the file was checked either. If you would rather not go on, wait for a signed version.

1. Check that your copy is the one we published. In a Command Prompt, run `certutil -hashfile "%USERPROFILE%\Downloads\vintage-synths-0.5.0-windows-unsigned.exe" SHA256`. It must show `1e670f7ce58717479c9b9baf69c6f6536dae12011dbeabab85375b58d43887a2`. If it shows anything else, delete the file.
2. Open it, choose *More info*, then *Run anyway*.

If Smart App Control is on, Windows blocks the installer without offering *Run anyway*, and may block the plug-ins. We don't suggest turning it off for this.

[Tell us](https://github.com/dpovey/vintage-synths/issues) how it went, also if all is well: your Windows version, graphics card and music software, and which synths you played. If a panel stays empty or shows a message, a screenshot helps most.

## Known limits

- **Only tried briefly in Logic so far,** with two synths of 0.2.1, Bass-R81 and Wire-Om75, whose panels opened. Saving a project there and opening it again has not been tried. The other synths and all effects have not been opened in Logic yet. All plug-ins pass Apple's validator.
- **Knobs on your controller:** a move made while the synth's window is closed is heard and saved with the project. But your music software records no automation from it, and may not ask you to save.
- **Novation Launchkey MK3 and MK4:** their knobs and faders are bound by the numbers in Novation's guides, and not tried on either keyboard. The MK2's are what one really sends, but its transport buttons haven't been tried with the synths yet, and may start your music software's song instead. [Any controller's can be learned](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md#controllers).
- **Changing format:** a project saved with the Audio Unit doesn't find its settings in the VST 3.
- **The app** plays one synth at a time and has no sound input, so the vocoders and Mono-K78 Insert are plug-ins only. The other effects are in Vintage Pedalboard.
- **A bounce with another buffer size isn't an exact copy** in 19 of our 34 synths and vocoders. Drift, noise and slow sweeps fall a little differently, and Duo-A78's sample and hold plays other notes.
- **Soft strokes by hand on Drum-R80 and Drum-R83:** one after a louder stroke of the same drum turns down what still rings, and starts too loud itself. On Drum-R83 a soft closed hi-hat does the same to the open one.

## If something is wrong

**The effects are listed in MainStage or Logic, but the synths aren't.** This can happen if another version of the same plug-ins, such as one you built yourself, is also on the Mac.

1. Quit MainStage and Logic. The plug-ins are in /Library/Audio/Plug-Ins/Components if they were installed for everyone, and in the same folder inside your home folder if only for you. If both have Vintage Synths plug-ins, remove the older ones.
2. Open MainStage or Logic, open its Plug-in Manager, select the Vintage Synths plug-ins and click Reset & Rescan Selection.
3. Quit it and open it again.

If they are still missing, use Full Audio Unit Reset in the Plug-in Manager, then quit and open it again. That scans every Audio Unit on the Mac anew, which can take a while.

**Anything else:** [open an issue](https://github.com/dpovey/vintage-synths/issues) with the synth, the version (choose About on the app's first page), your macOS or Windows version, your music software and its version, and what you did. If the sound is wrong, a recording of the original and its settings help most. Please report a security problem [privately](https://github.com/dpovey/vintage-synths/security).

## Uninstall

**On Windows,** use Settings > Apps > Installed apps, and look for "Vintage Sims 0.5.0".

**On a Mac,** close your music software and open `Uninstall.command` in Applications > Vintage Synths. Use the one that this version installs: an older copy doesn't find the new files. Type y to confirm, and your Mac's password if you installed for everyone. Your projects and settings stay, but the projects miss their synths until you install them again.

## Code signing policy

**The Mac installer** is signed with the maintainer's Apple Developer ID, and checked by Apple.

**The Windows installer** is not signed yet. We mean to sign it with a certificate in the maintainer's name.

- **What gets signed:** only the plug-ins and both apps, built from the source in this repository, and the installer made from them.
- **Committer, reviewer and approver:** [dpovey](https://github.com/dpovey). Changes that others send are reviewed before they are merged, and each release is approved by hand.
- **Privacy:** this program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

VST is a registered trademark of Steinberg Media Technologies GmbH.
