# vintage-synths

Software versions of classic synths, and of effects from them, in Rust, with panels that look and work like hardware. They run as
Audio Units in Logic Pro and MainStage, and the synths also in [an app of their own](#play-without-a-daw). MIT licensed.

An independent project, not made or endorsed by the makers of the originals. Read [how close the synths come to them](#how-close-to-the-originals),
or [build one](#build-and-hear-one).

In the order of the originals' years, which end each name. Click a name for its manual, with a large picture. Each has something to listen to: every patch of a synth or of Talk-77, or a demo of the effect.

| | Synth | Based on | What it is |
|---|---|---|---|
| [<img src="demo/small/mono70.png" width="200" alt="Mono-70">](plugins/mono70/README.md) | [Mono-70](plugins/mono70/README.md) | Minimoog Model D | one note at a time; three oscillators |
| [<img src="demo/small/desk71.png" width="200" alt="Desk-71">](plugins/desk71/README.md) | [Desk-71](plugins/desk71/README.md) | EMS Synthi 100 | one note at a time on each of two keyboards; a studio of modules, two matrices of pins and a sequencer of 256 events |
| [<img src="demo/small/grid71.png" width="200" alt="Grid-71">](plugins/grid71/README.md) | [Grid-71](plugins/grid71/README.md) | EMS Synthi A, with the AKS's keyboard and sequencer | one note at a time; pins instead of cables, a joystick, and drones that play themselves |
| [<img src="demo/small/string74.png" width="200" alt="String-74">](plugins/string74/README.md) | [String-74](plugins/string74/README.md) | ARP Solina String Ensemble | strings on every key at once |
| [<img src="demo/small/wire75.png" width="200" alt="Wire-75">](plugins/wire75/README.md) | [Wire-75](plugins/wire75/README.md) | ondes Martenot, seventh model | one note at a time, slid along a wire while the other hand gives the volume; speakers with springs, a gong and strings |
| [<img src="demo/small/twin77.png" width="200" alt="Twin-77">](plugins/twin77/README.md) | [Twin-77](plugins/twin77/README.md) | Yamaha CS-80 | eight voices of two layers; answers to touch and pressure on each key |
| [<img src="demo/small/duo78.png" width="200" alt="Duo-78">](plugins/duo78/README.md) | [Duo-78](plugins/duo78/README.md) | ARP Odyssey Mk III | two notes at a time |
| [<img src="demo/small/mono78.png" width="200" alt="Mono-78">](plugins/mono78/README.md) | [Mono-78](plugins/mono78/README.md) | Korg MS-20 | one note at a time; two filters, and cables you drag between its jacks. A guitar or drums can play it; that is not yet tried in Logic |
| [<img src="demo/small/poly78.png" width="200" alt="Poly-78">](plugins/poly78/README.md) | [Poly-78](plugins/poly78/README.md) | Sequential Circuits Prophet-5 | five or ten voices; modulation between the oscillators |
| [<img src="demo/small/quad78.png" width="200" alt="Quad-78">](plugins/quad78/README.md) | [Quad-78](plugins/quad78/README.md) | Roland Jupiter-4 | four voices; arpeggiator and ensemble |
| [<img src="demo/small/drum79.png" width="200" alt="Drum-79">](plugins/drum79/README.md) | [Drum-79](plugins/drum79/README.md) | Korg KR-55 | a rhythm box: ten drum sounds, and 48 rhythms of our own with intros, fills and swing |
| [<img src="demo/small/drum80.png" width="200" alt="Drum-80">](plugins/drum80/README.md) | [Drum-80](plugins/drum80/README.md) | Roland TR-808 | sixteen drum sounds, from keys and pads or a sixteen-step pattern |
| [<img src="demo/small/drumob80.png" width="200" alt="Drum-Ob80">](plugins/drumob80/README.md) | [Drum-Ob80](plugins/drumob80/README.md) | Oberheim DMX | 23 drums from twenty samples on ten cards, from keys and pads or a sixteen-step pattern |
| [<img src="demo/small/octa80.png" width="200" alt="Octa-80">](plugins/octa80/README.md) | [Octa-80](plugins/octa80/README.md) | Oberheim OB-Xa | eight voices with two filters each; one patch, or two at once: split over the keys or both on every key |
| [<img src="demo/small/bass81.png" width="200" alt="Bass-81">](plugins/bass81/README.md) | [Bass-81](plugins/bass81/README.md) | Roland TB-303 | bass lines, from a sixteen-step pattern |
| [<img src="demo/small/druml82.png" width="200" alt="Drum-L82">](plugins/druml82/README.md) | [Drum-L82](plugins/druml82/README.md) | LinnDrum | fifteen sampled drums through a mixer, from keys and pads or a sixteen-step pattern; two snares to choose from |
| [<img src="demo/small/mono82.png" width="200" alt="Mono-82">](plugins/mono82/README.md) | [Mono-82](plugins/mono82/README.md) | Roland SH-101 | one note at a time; arpeggiator |
| [<img src="demo/small/poly82.png" width="200" alt="Poly-82">](plugins/poly82/README.md) | [Poly-82](plugins/poly82/README.md) | Roland Juno-60 | six voices; stereo chorus |
| [<img src="demo/small/table82.png" width="200" alt="Table-82">](plugins/table82/README.md) | [Table-82](plugins/table82/README.md) | PPG Wave 2.2 | eight voices; sweeps through 31 wavetables of our own |
| [<img src="demo/small/digi83.png" width="200" alt="Digi-83">](plugins/digi83/README.md) | [Digi-83](plugins/digi83/README.md) | Yamaha DX7 | sixteen voices of FM; loads the original's patch files |
| [<img src="demo/small/sample83.png" width="200" alt="Sample-83">](plugins/sample83/README.md) | [Sample-83](plugins/sample83/README.md) | Fairlight CMI Series IIx | eight voices of 8-bit samples: your own files, or sounds you draw; and a pattern sequencer |
| [<img src="demo/small/hybrid87.png" width="200" alt="Hybrid-87">](plugins/hybrid87/README.md) | [Hybrid-87](plugins/hybrid87/README.md) | Roland D-50 | sixteen voices, or eight of two layers: short sampled attacks joined to digital waves; loads the original's patch files |
| [<img src="demo/small/frankensynth26.png" width="200" alt="Frankensynth-26">](plugins/frankensynth26/README.md) | [Frankensynth-26](plugins/frankensynth26/README.md) | no original: parts of the other synths | eight voices; you choose which synth's oscillators, filter, envelopes and other parts it is made of, and patch cables between them |

| | Effect | Based on | What it is |
|---|---|---|---|
| [<img src="demo/small/tape70.png" width="200" alt="Tape-70">](plugins/tape70/README.md) | [Tape-70](plugins/tape70/README.md) | no single machine: a studio reel-to-reel recorder | records a phrase, then plays it backwards or at any speed |
| [<img src="demo/small/ensemble74.png" width="200" alt="Ensemble-74">](plugins/ensemble74/README.md) | [Ensemble-74](plugins/ensemble74/README.md) | the ensemble in the ARP Solina String Ensemble | three detuned copies of the sound |
| [<img src="demo/small/phase74.png" width="200" alt="Phase-74">](plugins/phase74/README.md) | [Phase-74](plugins/phase74/README.md) | Countryman 968 | a flanger for any track that follows how loud the sound is |
| [<img src="demo/small/talk77.png" width="200" alt="Talk-77">](plugins/talk77/README.md) | [Talk-77](plugins/talk77/README.md) | EMS Vocoder 2000 | makes a chord or another synth speak with a voice; not yet tried in Logic |
| [<img src="demo/small/chorus82.png" width="200" alt="Chorus-82">](plugins/chorus82/README.md) | [Chorus-82](plugins/chorus82/README.md) | the chorus in the Roland Juno-60 | a slow or a faster stereo chorus |

## How close to the originals

Most ranges come from the originals' manuals and circuits. Parts of Mono-70, Mono-78, Mono-82, Duo-78, Bass-81, Poly-82, Grid-71, Quad-78, String-74, Twin-77, Drum-79, Drum-80, Hybrid-87, Chorus-82 and Ensemble-74 have been
[checked against recordings of the originals](notes/recordings.md); the rest have not been compared with one, and no synth has been patch by patch. The end of each manual says what was measured and
what was left out. Frankensynth-26 has no original to compare with.

The makers' product names belong to their owners and are used here only to say what each synth or effect is based on. Songs, artists and
Doctor Who are named to say which sound a patch is after; none of them endorses it.

## Build and hear one

You need a Mac with Apple silicon, about 2 GB of free disk space and an internet connection. No installer has been published yet. Tried on macOS 27.2 with Rust 1.99 only;
Rust older than 1.88 can't build it.

1. Install the Xcode command line tools: run `xcode-select --install` and wait until its window says that it is done.
2. Install Rust as [rustup.rs](https://rustup.rs) says, then open a new Terminal window.
3. Get the code and build the app, which takes a few minutes:

```sh
git clone --depth 1 https://github.com/dpovey/vintage-synths.git    # without --depth 1 every old version comes too, 200 MB more
cd vintage-synths
scripts/app.sh                          # builds the app; warnings are normal
open "target/Vintage Synths.app"
```

Click Mono-82 and press A on the computer's keyboard: that is a C.

## Install in Logic and MainStage

Get the code [as above](#build-and-hear-one), close Logic and MainStage, then:

```sh
scripts/bundle.sh mono82 --install      # one synth or effect: its name in small letters without the dash
for p in $(ls plugins); do scripts/bundle.sh $p --install; done    # or all of them
scripts/bundle.sh mono82 --uninstall
```

- **A synth:** on a software instrument track, AU Instruments > Dpvy > Mono-82.
- **An effect:** in any track's Audio FX slot, Audio Units > Dpvy > Chorus-82.
- **Talk-77** needs [a few steps more](plugins/talk77/README.md#set-it-up).

## Play without a DAW

The app is what [Build and hear one](#build-and-hear-one) makes. Click a synth and play it from a MIDI keyboard, or from the computer's keys. [More about the app](docs/using.md#the-app).

![The app's first page: a picture of each synth to click, with the sound output and MIDI keyboards below](demo/app.png)

## Play

Click a panel's display for its patches. [Using the synths](docs/using.md) covers what they share:

- [knobs, faders and wheels](docs/using.md#controllers) of a MIDI controller
- [the seven effects in every synth](docs/using.md#effects-in-every-synth)
- [control from a script or an AI agent](docs/using.md#live-control)

[The patch library](patches/README.md) lists the patches made for songs, and where their settings come from.

## Roadmap

In no order yet:

- for Drum-80: 32 steps, songs made of patterns, writing by tapping along
- parts from later synths in Frankensynth-26
- publishing [installers for Mac and Windows](notes/releasing.md)

## Work on it

[CONTRIBUTING.md](CONTRIBUTING.md): build and check, how the code is laid out, and the rules for a new synth. [notes/](notes) has the
designs, and [the findings](notes/findings.md) with their evidence.

## Licences

- Code and presets here: MIT.
- The sounds of Drum-Ob80 and Drum-L82: ours, MIT, and free recordings of drums, CC0 ([Drum-Ob80's](plugins/drumob80/SOURCES.md), [Drum-L82's](plugins/druml82/SOURCES.md)).
- The voice in `demo/talk77-voice.wav`, and in Talk-77's recordings, is from a [LibriVox reading](notes/vocoder.md) in the public domain.
- `vendor/` holds patched MIT, ISC and Apache-2.0 libraries with their licences (`vendor/README.md` lists the patches). The
  editor embeds egui's default fonts (OFL and Ubuntu font licence), and Michroma, Jost, Petit Formal Script and Liberation Sans, regular and bold (OFL,
  `crates/synth-panel/fonts`). [THIRD-PARTY.txt](THIRD-PARTY.txt) has every notice, and is in the installers and behind About in the app.
- VST is a registered trademark of Steinberg Media Technologies GmbH.
