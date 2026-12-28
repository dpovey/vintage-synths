# vintage-synths

Software versions of classic synths, and of effects from them, in Rust, with panels that look and work like hardware. They
run as Audio Units in Logic Pro and MainStage, and the synths also in [an app of their own](#play-without-a-daw). MIT
licensed.

| Synth | Based on | State |
|---|---|---|
| Mono-82 | Roland SH-101 | plays; ranges and curves not yet matched to a real unit |
| Poly-78 | Sequential Circuits Prophet-5 | plays; several ranges set from the service manual, sound not yet compared with a real one |
| Mono-78 | Korg MS-20 | plays, with a patch panel whose cables you drag; both versions of the filter; ranges from the owner's and service manuals, filters from published circuit analyses, sound not yet compared with a real one; without the external signal processor |
| [Grid-71](plugins/grid71/README.md) | EMS Synthi A, with the AKS's keyboard and sequencer | plays, with a matrix of 16 by 16 pins; ranges and levels from the maker's handbook and service notes, sound not yet compared with a real one; without the audio inputs |
| Mono-70 | Minimoog Model D | plays; ranges set from the published specification, waveforms and drift from recordings of a real unit; filter drive and whole patches not yet compared with a real one |
| Poly-82 | Roland Juno-60 | plays; ranges set from the service notes and recordings of a real unit, chorus matched to those recordings; whole patches not yet compared with a real one |
| Duo-78 | ARP Odyssey Mk III | plays; ranges set from the service manual and schematics, sound not yet compared with a real one |
| Quad-78 | Roland Jupiter-4 | plays; ranges set from the service notes, voice spread and glide checked against recordings of a real unit; whole patches not yet compared with a real one |
| Octa-80 | Oberheim OB-Xa | plays; ranges set from the owner's and service manuals and calculated from the schematics, sound not yet compared with a real one; one patch, or two at once: split over the keys or both on every key |
| Twin-77 | Yamaha CS-80 | plays, with velocity and pressure on each key; ranges calculated from the service manual's circuits, tones from the owner's manual, sound not yet compared with a real one |
| Bass-81 | Roland TB-303 | plays, with the sixteen-step sequencer; filter, envelopes, accent and slide calculated from the service notes' schematic and published analyses, sound not yet compared with a real one |
| Digi-83 | Yamaha DX7 | plays, and loads the original's patch files; built from published studies of the sound chip and its firmware, and checked against another open-source engine; not yet compared with a real one |
| Table-82 | PPG Wave 2.2 | plays, with 31 wavetables of our own in the original's format, so the factory sounds won't match exactly; display, keypad and pages follow the manuals, envelope and LFO times and the steps of its software are partly ours; sound not yet compared with a real one; without the eight-track sequencer |
| Graft-26 | no original: parts of Mono-82, Poly-78, Mono-70, Poly-82, Duo-78 and Quad-78, Octa-80's two-pole filter, String-74's divided tones and ensemble, Twin-77's filter pair, ring modulator, chorus and tremolo, Bass-81's filter, Mono-78's filters, a pair of Digi-83's operators, six of Table-82's wavetables, and Grid-71's oscillators and filter | plays; you choose which synth's oscillators, filter, envelopes and other parts it is made of, and patch cables between them |
| String-74 | ARP Solina String Ensemble | plays; circuit taken from the service manual, tone and ensemble checked against recordings of real units; whole patches not yet compared with a real one |

| Effect | Based on | State |
|---|---|---|
| Chorus-82 | the chorus in the Roland Juno-60 | works on any track; sweeps, balance and tone matched to recordings of a real unit; without the original's noise |
| Ensemble-74 | the ensemble in the ARP Solina String Ensemble | works on any track; sweeps matched to recordings of a real unit; without the original's noise |
| Phase-74 | Countryman 968 | works on any track; delays, follower and slewing from the maker's data sheet; not yet compared with a real one |
| Talk-77 | EMS Vocoder 2000, with a pin matrix and band levels after the 5000's | makes a chord or another synth speak with a voice; filters and followers from the service manual, where it gives values; not yet compared with a real one, nor tried in Logic |
| Tape-70 | no single machine: a studio reel-to-reel recorder | records a phrase, then plays it backwards or at any speed; tone set by ear and measurement, not matched to a real machine |

This is an independent project, not made or endorsed by the makers of the originals. Their product names belong to
their owners and are used here only to say what each synth or effect is based on.

![Mono-82](demo/mono82.png)
![Poly-78](demo/poly78.png)
![Mono-78](demo/mono78.png)
![Grid-71](demo/grid71.png)
![Mono-70](demo/mono70.png)
![Poly-82](demo/poly82.png)
![Duo-78](demo/duo78.png)
![Quad-78](demo/quad78.png)
![Octa-80](demo/octa80.png)
![Twin-77](demo/twin77.png)
![Bass-81](demo/bass81.png)
![Digi-83](demo/digi83.png)
![Table-82](demo/table82.png)
![Graft-26](demo/graft26.png)
![String-74](demo/string74.png)
![Chorus-82](demo/chorus82.png)
![Ensemble-74](demo/ensemble74.png)
![Phase-74](demo/phase74.png)
![Tape-70](demo/tape70.png)
![Talk-77](demo/talk77.png)

## Play without a DAW

```sh
scripts/app.sh                        # builds target/Vintage Synths.app; double-click it
```

![The app's first page: a picture of each synth to click, with the sound output and MIDI keyboards below](demo/app.png)

Click a synth to open its panel, the same one as in Logic. The bar above the panel changes to another synth. Drag the
panel's bottom right corner to resize it.

- **Sound:** goes to the Mac's sound output with a 128-sample buffer until you choose others. The first page shows the
  delay the output adds. If the chosen output is unplugged, the app uses the Mac's until it is back.
- **Keyboards:** every connected MIDI keyboard plays, including one plugged in later. Untick one to ignore it.
- **Without a keyboard:** the computer's keys A to P play, laid out as in Logic's Musical Typing. Z and X change octave.
- **Settings:** the app opens with the last synth as you left it, with its bindings. They are kept in
  `~/Library/Application Support/vintage-synths`.

There is no song to follow, so the arpeggiators of Mono-82 and Quad-78 keep 120 beats a minute at note values.
[Live control](#live-control) works as it does in a DAW. `--help` on the program inside the app lists its options for
testing.

To add a synth to the app: a line in `app/src/synths.rs`, its crate in `app/Cargo.toml`, and its picture in `demo/`.
`scripts/check.sh` fails until it is there. Effects and Talk-77 are not in it: the app has no sound input.
[How the app hosts the synths](notes/app.md) has the design, and what Windows still needs.

## Layers

| Crate | Does | Depends on |
|---|---|---|
| `crates/synth-dsp` | oscillators (one with hard sync), a wavetable oscillator with its tables (8 bits in steps, or clean), a divider that sounds every key from twelve clocks, four-pole OTA, transistor-ladder, diode-ladder and integrator-cascade low-pass filters, a two-pole one, a two-pole low- and high-pass pair in the two builds of the MS-20, one with low-, band- and high-pass outputs, a high-pass, filters worked out from a circuit's parts, ring modulator, sample-and-hold, a sixteen-step pattern player, ADSR and attack-release envelopes, one that starts below its resting level, LFOs, stereo chorus, three-line string ensemble, rotating-speaker chorus and tremolo, FM operators with their algorithms and four-rate envelopes (exact in the steps of 1980s chips, or clean), resampling, effects (EQ, drive, phase, chorus, echo, reverb), a vocoder in parts, a reader for sound at any speed, two arpeggiators and a song clock, mono, two-note and poly note handling, 2x oversampling | nothing |
| `crates/synth-parts` | the parts of the synths by kind (oscillators, filters, envelopes and so on), numbered for good, in slots that change part without a click | `synth-dsp` |
| `crates/synth-surface` | hardware controllers: bindings, learn, pickup; patch cables | nothing |
| `crates/synth-panel` | draws a panel from a description; mouse, preset list, keyboard | nih-plug, egui |
| `crates/synth-plugin` | the plug-in itself: host, MIDI, controllers and editor, for any `Instrument`, or for an effect on its own (`outboard`); live control of synths from outside | all of the above |
| `patches/<synth>` | the patch library, built into the synth ([how patches work](patches/README.md)) | nothing |
| `plugins/<synth>` | parameters, panel layout, voice | all of the above |
| `plugins/<effect>` | parameters, panel layout | all but `patches` |
| `app` | plays any of the synths without a DAW | all of the above |

MIDI reaches the voice directly. A bound CC changes the sound at once; the open editor then passes the change to the
host, which moves the panel and records automation. A new synth
implements `Instrument` (parameters, panel, patch) and `Engine` (the sound) from `synth-plugin`, and exports itself with
`synth_plugin::export!`, which needs the `plugin` feature in its `Cargo.toml` (copy an existing synth's).

A new effect plug-in implements `outboard::Effect` for an effect in `synth_dsp::fx`, exports itself with
`synth_plugin::export_effect!`, and has `KIND=effect` in its `bundle.env`. Chorus-82 is the example to copy.

An effect that also needs notes, a panel with keys or a side chain is an `Instrument` that says which `INPUTS` it has. Talk-77 is the
example, and also of two Audio Units in one bundle.

## Build and check

macOS on Apple silicon, with Rust and the Xcode command line tools.

```sh
scripts/check.sh                      # tests, licence check, offline host checks (no sound, no Logic)
scripts/bundle.sh mono82 --install    # build and install; close Logic and MainStage first
auval -v aumu Mo82 Dpvy               # Apple's validator (Poly-78: poly78, Po78; Mono-70: mono70, Mo70; Poly-82: poly82, Po82; Duo-78: duo78, Du78; Quad-78: quad78, Qu78; Octa-80: octa80, Oc80; Twin-77: twin77, Tw77; Bass-81: bass81, Ba81; Mono-78: mono78, Mo78; Grid-71: grid71, Gd71; Digi-83: digi83, Dg83; Table-82: table82, Ta82; Graft-26: graft26, Gr26; String-74: string74, St74)
auval -v aufx Ch82 Dpvy               # the same for an effect (Chorus-82: chorus82; Ensemble-74: ensemble74, En74; Phase-74: phase74, Ph74; Tape-70: tape70, Ta70; Talk-77 Insert: talk77, Ti77)
auval -v aumf Tk77 Dpvy               # and for Talk-77 itself
scripts/bundle.sh mono82 --uninstall
scripts/demo.py --reel poly78         # record a synth's patches into demo/; without a name, every synth's
scripts/effect_demos.sh               # render the effects' and Talk-77's demos into demo/
```

Optional: `cargo install kache --locked`. `check.sh` and `bundle.sh` then compile through
[kache](https://github.com/kunobi-ninja/kache), so a second worktree reuses the first one's compiled crates.
`NO_KACHE=1` turns it off. For direct `cargo` commands, `source scripts/kache.sh` first.

Installers for Mac and Windows are not built yet: [the investigation and plan](notes/packaging.md).

In Logic or MainStage: software instrument > AU Instruments > Dpvy > Mono-82. An effect is in any track's Audio FX slot:
Audio Units > Dpvy > Chorus-82. Talk-77 needs [a few steps more](#talk-77).

## Controllers

- **Any controller:** right-click a control on the panel, then move a knob, fader or wheel. Shift-right-click removes
  the binding. Bindings are saved with the project. The sustain pedal can't be bound.
- **Pickup:** a hardware control does nothing until it reaches the panel's value, so the sound never jumps. An amber
  line shows where the hardware is.
- **Launchkey 61:** the CC numbers of its DAW mode are bound by default. Mono-82: faders to the mixer, envelope and
  volume; knobs to the filter, LFO, width and glide. Poly-78: faders to both envelopes and volume; knobs to the filter,
  mixer, LFO and poly-mod. Mono-70: faders to the mixer, contours and volume; knobs to the filter, attacks, tuning of
  oscillators 2 and 3, and glide. Poly-82: faders to the envelope, sub, noise, PWM, level and volume; knobs to both
  filters, LFO rate and chorus. Duo-78: faders to the mixer, both envelopes and volume; knobs to both filters, their
  envelope and sample-and-hold amounts, LFO rate, oscillator 2's sample-and-hold or envelope amount, and portamento.
  Quad-78: faders to both envelopes and volume; knobs to both filters, the filter's envelope and LFO amounts, the trigger and
  LFO rates, and vibrato. Octa-80: faders to both envelopes and volume; knobs to the filter's frequency, resonance and envelope amount,
  oscillator 2's frequency, pulse width, LFO rate, and the LFO's depths on pitch and width. Twin-77: faders to the mix, brilliance,
  resonance, sustain, portamento, the three amounts of pressure on the sub oscillator, and volume; knobs to the sub oscillator, ring modulator and tremolo.
  Bass-81: knobs to cutoff, resonance, envelope, decay, accent, tuning, tempo and number of steps; the first eight faders to the same, the ninth to volume.
  Mono-78: faders to the mixer, frequency modulation, envelope 2 and volume; knobs to both filters' cutoff and peak, the low-pass's two modulation amounts, MG frequency
  and VCO 2's pitch.
  Digi-83: faders to the six operators' output levels, feedback, LFO speed and volume; knobs to the
  algorithm, the LFO's two depths and delay, operator 1's decay and release, transpose, and portamento time.
  Table-82: faders to group A's envelopes 1 and 2 and volume; knobs to group A's cutoff, emphasis, both WAVES knobs, envelope 1's amounts on filter and waves and LFO rate, and to the
  wavetable.
  Grid-71: [in its manual](plugins/grid71/README.md#launchkey-61).
  Graft-26: faders to both envelopes and volume; knobs to the filter's cutoff, resonance and envelope amount, drive, both
  oscillators' levels, ring modulator and LFO rate.
  String-74: faders to the bass volume, crescendo, sustain, all the registers but the horn, and volume; knobs to the horn,
  modulation, output and tuning.
  Talk-77: faders to the odd bands' levels and volume; knobs to the speech, excitation, noise and oscillator levels, pitch, slew rate,
  detune and glide.
  In a host, the keyboard's custom modes send their own numbers: use learn.
- **On the panel:** wheels and the bender work with the mouse. Mono-82's bender goes sideways for pitch and filter and
  up for vibrato, by the three sliders above it, and springs back. Poly-82's bends pitch and filter by the amounts set above it, and pushing it up brings in the LFO.
- **Duo-78's keys and pads:** oscillator 1 and the filter follow the lowest key held, oscillator 2 the highest, so two keys
  give two notes. The pads bend down, add vibrato and bend up, more the lower you click. The pitch and mod wheels do the
  same.
- **Mono-82's arpeggiator:** choose Down, U & D or Up and hold a chord; Hold keeps it going after you let go. CLOCK at LFO
  steps once per cycle of the LFO, as the original does; at a note value it follows the host's tempo, on the song's grid
  while it plays.
- **Quad-78's arpeggiator:** push Up, Down, Up & Down or Random and hold a chord. It repeats the keys, in the order you pressed
  them, over up to four octaves. The TRIGGER RATE slider sets its speed; with ARPEGGIO at EXT it follows the host's tempo at
  the note value on EXT CLOCK. HOLD keeps it going after you let go. The same clocks can step the filter at random (VCF MOD).
- **Quad-78's voices:** Poly 1 takes the next voice in turn, Poly 2 the lowest free one. Unison 1 puts all four on the lowest key
  held; Unison 2 shares them between the keys. The bender springs back; three switches choose whether it bends the pitch, filter and
  level or brings in the LFO on them.
- **Octa-80's voices:** each key takes the next of eight voices, and each has its own small errors in tuning, filter and envelopes. VARIATION
  sets how large they are and SPREAD how far apart the voices stand from left to right. AUTO keeps the oscillators tuned; off, they are as far out
  as before the original's tuning routine. UNISON puts all eight, or a half's four, on the lowest key held.
- **Octa-80's two patches:** SPLIT plays one patch below a key and another from it up, DOUBLE both on every key, each with four of the eight voices.
  LOWER and UPPER choose the one whose knobs you see; colours on the panel and over the keys show which. SPLIT POINT and the two TRANSPOSE
  boxes are set by dragging, and BALANCE turns one half up and the other down. The other pair of LOWER and UPPER buttons, by the levers, chooses which half bend and vibrato
  reach. SPREAD at 10 puts the lower half on the left and the upper on the right, as the original leaves the factory. With SPLIT and DOUBLE off,
  the patch you see plays on all eight voices. In a host the upper half's parameters are the ones that start with "Upper"; a Launchkey's knobs and faders stay with the
  lower half.
- **Octa-80's filters:** a two-pole, bright and open, and with 4 POLE a darker one. The mixer has switches and no knobs, as the original does: the
  other colour is in the oscillators, with SYNC, and F-ENV, which sends the filter's envelope to oscillator 2's pitch.
- **Octa-80's CHORD and HOLD:** press CHORD while you hold a chord, and one key then plays it, from its lowest note up. The chord isn't
  saved with the project. In a split each half keeps its own notes of it. HOLD keeps notes going after you let go. The PORTAMENTO buttons beside the keys make it go in semitones (STEPS) or at a different speed in each voice (OFFSET).
- **Twin-77's touch:** how hard you play and how hard you then press each set brightness and level, by an amount for each layer. Pressure can come
  for each key or for the whole keyboard. For keyboards that send neither, the mod wheel presses every key you hold.
- **Bass-81's keys:** a key played before you let go of the last one slides, and a hard one (velocity 105 and up) is accented. [Its sequencer](#bass-81) is below.
- **Mono-78's keys and wheel:** the highest key held plays, and its envelopes start again only after you let go of all keys. The wheel beside the keys bends the pitch two semitones either way
  until you plug a cable into its jack; on the panel it stays where you leave it. The mod wheel adds vibrato.
- **Digi-83's controllers:** how hard you play matters most, by an amount set for each operator. The mod wheel, foot control (CC 4), breath
  control (CC 2) and the keys' pressure (channel aftertouch) each have a range and three switches: pitch, amplitude and EG bias, which
  opens the operators that have amplitude sensitivity. The wheel and the pressure start out as vibrato.
- **Table-82's touch:** nothing answers to velocity or pressure until a patch or the DIGITAL page sends it somewhere. The original's keys measure one pressure for the whole keyboard, so here the hardest
  one counts. The mod wheel brings in the LFO, where the DIGITAL and TUNING pages send it.
- **String-74's keys:** all of them can sound at once, and how hard you play makes no difference. CONTRABASS and CELLO play only the
  lowest key held, on the lowest 20 keys. HORN takes over from TRUMPET when both are on. CRESCENDO sets how quietly the strings and bass
  start before they fade in, from the first key only; the brass comes in at once. SUSTAIN LENGTH is how long notes last after you let go.
- **String-74's OUTPUT:** the original has two sockets: HIGH is the bright one, LOW is duller at the top. MODULATION off takes the
  ensemble away.
- **Pitch and mod wheels, sustain:** pitch bend, vibrato and hold, unless the mod wheel is bound to something else. On Poly-82 the
  mod wheel acts as its LFO TRIG button, by degrees. On Talk-77 it is the swell pedal.

Limit: a hardware move made while the editor is closed is heard but not saved until the editor is next opened. In the app,
that means while its window is minimised or covered.

## Twin-77

Eight voices, each of two complete synths, I and II, that you mix. Most of its expression is in the keys.
[demo/twin77-presets.m4a](demo/twin77-presets.m4a) has every patch, played with velocity and pressure.

- **Tones:** the upper row of the TONE SELECTOR chooses what I plays, the lower row what II plays. Eleven buttons in each row are fixed tones, set from the
  charts in the original's owner's manual. PANEL plays the sliders at the top right, whose upper row is I and lower row II.
- **Memories:** MEMORIES, under the diagram, opens the lid. The four rows of small sliders are what the Memory buttons play. They take the
  place of the two panels until you close it, and are saved with the patch like any other control.

![Twin-77 with the lid open: four rows of small sliders in place of the two panels](demo/twin77-memories.png)

- **Levers go down for more.** MIX, BRILLIANCE, RESONANCE and KEYBOARD CONTROL rest in the middle. BRILLIANCE and RESONANCE move all the filters of whatever tones you
  chose, fixed ones too.
- **IL and AL:** the filter's envelope starts below the slider's cutoff by IL, rises above it by AL, and settles on it.
- **The sine** goes round both filters, so it stays when they close.
- **TOUCH RESPONSE:** INITIAL and AFTER beside each panel, 0 to 10. The levers in the middle add a bend up to the note when you strike, and speed, vibrato and
  wah from the sub oscillator when you press.
- **Ribbon:** drag along the strip above the keys. The pitch follows how far you go from where you started, up to an octave up or down to nothing, and returns when
  you let go. A hardware ribbon or wheel that sends pitch bend works too, by BEND RANGE.
- **Foot switch:** the sustain pedal holds notes. If you turn on SUSTAIN or PORTA/GLISS under FOOT SWITCH, it brings those in instead, as on the original.
  An expression pedal (CC 11) sets the volume, or volume and filter with EXP WAH.
- **Ours:** VOICE SPREAD, how much the voices differ; BEND RANGE; and OFF for the sub oscillator, where the original has an input for an external signal.

[The signal's path, box by box](notes/twin77-flow.html): download it and open it in a browser. Where the numbers come from: [findings](notes/findings.md), under Twin-77.

## Mono-78

Two oscillators through a high-pass and then a low-pass, which both whistle by themselves at a high PEAK. [demo/mono78-presets.m4a](demo/mono78-presets.m4a) has every patch.

- **FILTER TYPE** is ours: EARLY is the circuit of the first units, whose diodes bend everything loud that passes; LATE, that of the later ones, bends mostly the resonance and is cleaner.
- **RING** on VCO 2 multiplies both oscillators' pulses, so PW changes it too.
- **EG 1** starts after DELAY TIME, rises and falls. **EG 2** keeps its note for HOLD TIME after you let go.
- **Left out** of the original: the external signal processor, which needs sound coming in, and the headphone socket.

### Patch cables

Drag from a jack to another to plug a cable; the jacks that can take it light up. Drag a plug out of an input to move it, or let it go over nothing to take it out.

- **A cable goes from an output to an input.** An input takes one, and a second takes its place. An output feeds as many as you like.
- **With no cable, an input has the connection printed on the panel**: the modulation generator goes to TOTAL, envelope 1 to FREQ, envelope 2 to both cutoffs.
- **A cable sets where a signal goes, and the knob how much.** At the filters' CUTOFF FREQ, for example, that is the EG 2/EXT knob.
- **Loops are allowed.** SIGNAL OUT into EXT SIGNAL IN is the classic one. Turn VOLUME down first.
- **A cable in TRIG IN or INITIAL GAIN can hold a note without a key.** It starts with the next key you play. Pull the cable, or stop all notes in the host, to end it.
- Cables are saved with the project and in patches. The host can't automate or undo them. A few to try:

| Cables | What it does |
|---|---|
| MG triangle to the modulation amplifier's IN, its OUT to TOTAL | vibrato that arrives after EG 1's DELAY TIME |
| WHITE to SAMPLE & HOLD IN, MG rectangle to CLOCK, OUT to the low-pass's CUTOFF FREQ | a new random brightness at each step |
| the wheel's jack to the low-pass's CUTOFF FREQ | the wheel opens the filter |

[How the cables work](notes/cables.md).

## Bass-81

One oscillator, saw or square, and a sixteen-step pattern to play it. [demo/bass81-presets.m4a](demo/bass81-presets.m4a) has every patch.

![Bass-81 with its pattern editor open](demo/bass81-pattern.png)

**When the pattern plays:**

| MODE | The pattern plays | The keyboard |
|---|---|---|
| KEYS | only with RUN/STOP on | plays notes; while the pattern runs, moves it |
| HELD KEY | while you hold a key, from step 1 | moves the pattern: C1 (MIDI 36) is as written |
| SONG | while the song plays | moves it too |

While the song plays, its tempo and position run the pattern, in every mode. Otherwise TEMPO does. A new key takes effect at the next step. STEP sets how long a step is, and STEPS, in the drawer, how many there are.

**Writing a pattern:** PATTERN, under the display, opens all sixteen steps in a drawer. Click a cell for its note, and again for a rest. Or write on the panel, much as on the original:

1. Press PITCH MODE, then the notes. Each goes in the next step.
2. Press TIME MODE, then DOWN for a note, UP to hold the last one (a tie) or ACCENT for a rest, step by step.
3. Press PITCH MODE again and click a number under the keys, then TRANSPOSE, ACCENT or SLIDE to mark that step.
4. Press NORMAL MODE when you are done. PATTERN CLEAR asks for a second press.

- **SLIDE** holds the step's note and glides into the next one, which gets no new attack and goes on with this one's accent, or without.
- **ACCENT** makes a step louder, brighter and shorter, and accents in a row climb. The ACCENT knob sets how much.
- The pattern is saved with the project and in patches. Loading a patch replaces it and turns RUN off.
- **Left out** of the original: its 64 pattern memories, tracks and sync sockets. The mod wheel does nothing.

## Digi-83

Six sine-wave operators, joined by one of 32 algorithms: the lower ones are heard, the others change their tone.

![Digi-83 with its editor open](demo/digi83-editor.png)

- **Playing:** the 32 buttons play the synth's own voices, or the cartridge's after you press CARTRIDGE. A click on the display lists
  them all.
- **Editing on the panel**, as on the original: press EDIT and the buttons take the functions printed in lilac, press FUNCTION and
  they take the brown ones. Then move DATA ENTRY, or press NO and YES. A button with several values, such as EG RATE, goes to the next
  one each time you press it. OPERATOR SELECT chooses the operator. EDIT again compares with the voice as it was.
- **Editing in the drawer:** EDITOR opens it under the keys, with every value. Drag a box up or down; double-click it for its default.
- **Patch files:** LOAD takes the original's SysEx files (`.syx`): a bank of 32 voices goes in the cartridge, a single voice is played.
  SAVE writes the cartridge as such a file. STORE and then a number keeps the voice you hear in the cartridge, which is saved with
  the project. From a shell: `scripts/synth load FILE.syx`. A damaged file is refused. The files have no room for effects, volume or
  the function settings, and voices sent as SysEx over MIDI are ignored.
- **ORIGINAL or CLEAN** (function button 8): ORIGINAL computes with the chip's tables, at its sample rate, and rounds as its converter did, which
  leaves a fine grain in loud and fading notes. CLEAN is the same synth without the rounding.

## Table-82

Eight voices, each with a main and a sub oscillator that read one wavetable, an analogue-style four-pole filter and three envelopes. A table has 64 waves; moving
through them is the sound. [demo/table82-presets.m4a](demo/table82-presets.m4a) has every patch.

**The wavetables are ours,** calculated by `crates/synth-dsp/src/wavetable/tables.rs`. None of the original's wave data is here, and Table-82 doesn't load it.

- **Moving through a table:** WAVES-OSC. sets where the main oscillator starts, and ENV. 1 > WAVES how far envelope 1 pushes it. WAVES-SUB. is the sub's distance from it. Positions 60 to 63 are
  a triangle, a pulse, a square and a saw in every table. Past 63 a sweep runs on into the upper waves.
- **Groups A and B** are two sets of settings. GROUP switches the knobs between them, and in KEYB. mode 0 also chooses the one you hear. Modes 1 to 3 stack two, four or eight voices on a key,
  modes 4 to 8 split the keyboard at KEYB-SPLIT, A above and B below. Odd voices play A and even ones B in modes 1 to 3.
- **Display and keypad:** a DISPLAY-SELECT key opens a page, the arrows move the cursor and the digits set the number it is on. A program's number has two digits: 07.
- **PANEL** opens the drawer: the wavetable with the places that are playing, both waves, the envelopes, and every number the display has. Drag a box up or down.
- **An automatic envelope:** with ATTACK 1 or 2 at 52 or more it runs to its end by itself, whether you hold the key or not.
- **Arpeggio:** set SEQM on the SEQUENCE page, press RUN/STOP and hold a chord. It plays the keys in the order you pressed them, in time with the host.
- **ORIGINAL or CLEAN** (SOUND, on the SEQUENCE page): ORIGINAL reads 8-bit samples from a fixed clock and moves everything every 5 ms, so high notes ring with false tones and sweeps come in steps. CLEAN reads the
  same waves without either.
- **Left out** of the original: the eight-track sequencer and its LOOPS, two arpeggio modes, the table of sampled attacks (31), knobs that move both groups at once, and the brightness knob for the
  display, whose place SEQU. CLOCK has. MIDI velocity (VF and VL) came to the original with its MIDI software. The drawer is ours.

[The signal's path, box by box](notes/table82-flow.html): download it and open it in a browser. Where the numbers come from: [findings](notes/findings.md), under Table-82.

## Graft-26

A synth made of the others' parts. Each voice has fixed slots; the plate in a module says which synth its part comes from. Click the
plate for the next part, and the module takes on that synth's face and the controls the part has.

- **Slots:** two oscillators, a high-pass, a filter, two envelopes, an LFO, sample-and-hold, a ring modulator, an amplifier and a chorus. The mixer
  is ours; its RING MOD is Duo-78's, of the two oscillators' pulses. Octa-80 gives only its two-pole filter, Twin-77 its filter pair, ring modulator and chorus or tremolo, Bass-81 its
  filter, Grid-71 its oscillators' shapes and its filter, and Mono-78 both versions of its low-pass and high-pass. That high-pass is the only one in its slot with a resonance.
- **Digi-83 as an oscillator** is two of its operators: one plays the note, the other modulates it. RATIO sets the second one's
  pitch, INDEX how far it bends the first and so how bright the sound is, and FEEDBACK roughens it. The index has its own attack, decay and
  sustain. Route Velocity to Index 1 or 2 for a sound that opens with touch.
- **String-74 as an oscillator** takes all its notes from one clock, so octaves stay in step however many keys you hold, and DRIFT doesn't reach
  it. 8' is the note, 4' the octave above, and SUB the octave below. MELLOW keeps the gates partly closed, which dulls the sound. The registers'
  own filters aren't here: the filter slot takes their place.
- **Table-82 as an oscillator** has six of its wavetables: Opens, Synced, Folds, Vowels, Choir and Bells. PLACE IN TABLE chooses the wave, and PLACE LFO or the matrix's Width moves it.
- **Grid-71 as an oscillator** has a SHAPE for each wave: the sine bends into a row of arches, the triangle leans until it is a saw, and the pulse narrows. The saw has none.
- **Changing a part keeps the settings.** The cutoff stays at the same frequency, and a control the new part lacks comes back with
  the old one. Notes go on sounding.
- **Twin-77's filter** is a high-pass and a low-pass, each with its own resonance. Bring them together for a narrow band. What moves the low-pass
  moves the high-pass too, a third to half as far; keys, and a row to Resonance, move both alike. Filter HP, in MODULATION, moves only the high-pass.
- **RING MODULATOR** holds Twin-77's: a tone that multiplies all you play together. Slow, it throbs; fast, it clangs. DEPTH lets its ATTACK and
  DECAY sweep the speed, once for each phrase.
- **MODULATION:** six rows, each with a source, a destination and an amount either way. Drag a box up or down, or click its
  arrows. Pressure is one of the sources. Oscillators and noise move their destination at audio rate. The first row starts as vibrato on the mod wheel.
- **MODE:** eight voices, one, or all eight on one key. DETUNE appears in Unison.
- **CABLES,** at the top, shows the [patch cables](#cables-in-graft-26) in full, dimmed, or only their plugs. Point at a jack to see its own cables anyway.
- **House patches:** each combines parts that no other synth here has together. Hear them in
  [demo/graft26-presets.m4a](demo/graft26-presets.m4a), in alphabetical order; [the list](patches/README.md#graft-26) says what
  each is made of.

### Cables in Graft-26

The strip below each module holds its jacks; outputs stand on a light plate. Plugging works [as on Mono-78](#patch-cables), and any output goes to any
input.

- **With no cable, the synth is connected as ever.** A plug in an input takes the place of what comes there from inside; pull it out and that comes back.
- **A cable sets where a signal goes, and the knob how much.** A cable in the filter's LFO jack moves the cutoff by what the LFO knob is set to, and does nothing at 0.
- **ROW 1 to ROW 6** replace the FROM of a row in MODULATION, so a cable can reach every destination there, by any amount.
- **Loops are allowed,** and get about as loud at most as the synth can be without cables. With everything turned up that is loud: turn VOLUME down first.
- **No key, no sound:** envelope 2 still ends each note, whatever is plugged into its LEVEL.
- **Each voice has its own set of cables.** After VOICES the sound of all keys is one signal, and a cable from there back into the voices feeds all of them.
- **Changing a part leaves its cables in.** A jack that the new part has no use for does nothing until a part that has one is back.

| Cables | What they do | Patch |
|---|---|---|
| MIX to the filter's IN, the high-pass's OUT to ADD under ENVELOPE 2 / AMP | the two filters side by side, not one after the other | Split Tide |
| the filter's OUT to oscillator 1's WIDTH | the filtered sound bends the wave it is made from | Tail Eater |
| OSC 2 to the same ADD | the second oscillator goes past the filter | Clear over Dark |
| OSC 1 to the sample and hold's IN, OSC 2 to its TRIG, S&H to the mixer's OSC 1 | a low sample rate, with its false tones | Cheap Clock |
| LFO to envelope 1's GATE | the envelope starts again at every turn of the LFO | Rain Gutter |
| the chorus's OUT to the mixer's NOISE | the whole sound comes back into each voice's filter | Long Corridor |

[The design](notes/modular.md) says how to add a part or a jack.

## Chorus-82

The Juno-60's chorus for any track, mono or stereo. On a mono track, choose the mono to stereo version: the width comes from
the two sides sweeping in opposite directions.

- **OFF, I and II** work as on the original: I is slow, II faster, and both together a quick, shallow shimmer. OFF passes the
  sound unchanged.
- **Mix** is ours. Double-click it for the original's balance, 57 %. Up to there the loudness
  changes by about 1.5 dB at most.
- Its controls can be automated in the host. Controller learn, presets and `scripts/synth` are for the synths only.

It has the same sweeps as Poly-82's own chorus. The Chorus under [Effects in every synth](#effects-in-every-synth) has free rate and depth instead.

## Ensemble-74

String-74's ensemble for any track: three copies of the sound, each moved by a slow and a fast sweep a third of a turn apart.
The inputs are summed to mono first, as the original has one. On a mono track, choose the mono to stereo version.

- **MODULATION** off passes the sound unchanged.
- **MIX** is ours. At 100 %, the default, only the three copies are heard, as in the original.

## Phase-74

A flanger that follows the sound instead of sweeping by itself: the louder it gets, the shorter the delay. Mixed with the dry sound,
the delay cuts a comb of notches, which slides down as each note fades. The panel is the block diagram, as on the original.
[demo/phase74-explosion.m4a](demo/phase74-explosion.m4a) has a noise explosion from Duo-78 three times: dry, through the unit, and
with FAULT at 70 %.

- **DELAY BIAS** sets the delay of a silent input, 0.1 to 30 ms. Towards + is shorter. Automate it for a sweep by hand.
- **CONTROL SENSITIVITY** sets how far the level moves it. At ZERO it stays where DELAY BIAS puts it.
- **The switch:** DIRECT SIGNAL passes the sound unchanged; BOTH is the flanger; DELAYED SIGNAL is the delay alone, which bends the pitch.
- **FAULT is our guess,** and not on the original, which has its battery switch there. The BBC's unit "had gone wrong", and nobody has said how.
  Ours crackles, throwing the delay about, and leaks the delayed sound back in, which makes it whistle. After silence it starts over,
  so a bounce comes out the same each time.

The original's DELAY BIAS reaches four times as far as ours either way, to offset strong control signals, and it takes a control
signal from outside. Ours has no such input.

## Tape-70

A tape recorder you play. A sound can't come out backwards before it has gone in, so it works in two steps: record, then play.
The tape holds 60 seconds of stereo. **A project saves the settings, not the tape.**

By hand: press **1 RECORD**, play the phrase, then press **2 PLAY**. With REVERSE on it plays from the end. STOP lets the reels
slow down.

In a song, so that every bounce comes out the same:

1. Set RECORD FROM BAR, FOR BARS and PLAY FROM BAR. Playback must start after the recorded bars end.
2. Press **SONG**. The host's position now runs the machine.
3. Start playback or a bounce before the bar it records from, because a reopened project has an empty tape.

- **SPEED** runs from a quarter to four times, and pitch follows it.
- **MOTOR** is how long the reels take to reach speed, stop or turn round, and the pitch bends on the way.
- **WOW** wavers the pitch. **DRIVE** saturates the tape and dulls the treble. At 0 they leave the sound alone.
- **INPUT** and **TAPE** set how much you hear of each. Turn INPUT down to hear only the tape.
- **ECHO** comes after the machine and also repeats the input.

Automate the keys only when a few milliseconds don't matter: a host applies them to the nearest block. SONG is exact to the sample.
Keep the tempo steady across the recorded bars, or bars and tape drift apart. SONG counts bars from the song's start in one time signature,
so a change of signature before the last bar it uses puts it in the wrong place.

**The backwards-reverb "gulp"** before each note, as in the 1980 Doctor Who bass: one Tape-70 turns the phrase round, a reverb after
it plays fully wet, and a second Tape-70 turns that round again. Set both to SONG and REVERSE with MOTOR, WOW, DRIVE and INPUT at 0. Record a bar or
two more on the second for the reverb's tail, then move the result slightly early against the dry bass.

- [demo/tape70-gulp.m4a](demo/tape70-gulp.m4a): a Mono-82 bass phrase dry, its gulp alone, then both.
- [demo/tape70-motor.m4a](demo/tape70-motor.m4a): the phrase, then played from a standing start, turned round and stopped, with echo.

[How it works, and why](notes/tape-machine.md).

## Talk-77

A vocoder: it measures how loud a voice is in 16 bands and gives another sound, the excitation, the same levels, so that the sound
speaks. It has oscillators and noise inside, so a voice and a keyboard are enough. It comes as two plug-ins in one file. **None of
the steps below has been tried in Logic or MainStage yet;** both plug-ins pass the offline checks.

**Play chords with a voice (Talk-77), in Logic:**

1. Put the voice on an audio track: a recording, or a microphone with input monitoring on.
2. Make a software instrument track. In its Instrument slot choose AU MIDI-controlled Effects > Dpvy > Talk-77.
3. In the top right of the plug-in's window, set **Side Chain** to the voice's track.
4. Select the instrument track and play while the voice sounds.
5. To hear only the vocoder, set the voice track's output to No Output. If that silences the vocoder too, send the voice to an unused bus
   and choose that bus in Side Chain.

**In MainStage:** add a software instrument channel strip with Talk-77 in its Instrument slot, and choose the voice's audio channel strip
or a bus in Side Chain.

**Make another synth speak (Talk-77 Insert):** put it in an Audio FX slot of the voice's own track, from Audio Units > Dpvy, and set Side
Chain to the synth's track. Set the oscillator's GATE to OFF, or choose the patch Borrowed Voice, to hear only that synth. Logic sends no
notes to a plug-in in this slot, so its own oscillator drones at OSC. PITCH.

- **V/UV:** the lamps show whether the voice is on a vowel (V) or a consonant (UV). At V/UV a GATE lets the noise in only on consonants,
  or the oscillator only on vowels. 'S' GENERATOR makes consonants out of the side chain's sound.
- **SLEW RATE** slurs the voice as you turn it down. FROZEN holds the sound of the moment. TIME SYMMETRY to the right starts words quickly and
  lets them fade slowly.
- **The pin matrix:** each column is a band of the excitation, and its pin sits in the row of the voice's band that opens it. Click a hole to
  move the pin there, and click the pin to take it out. On the diagonal the speech is plain.
- **PAUSE STUFFING** lets the excitation, or the voice itself, through between words.
- **SWELL:** the mod wheel fades from the vocoder to the voice or the excitation, as a pedal does on the original.
- **OSC. PITCH** at 261.63 Hz, the start, puts the keys in tune. PULSE is the original's thin buzz; SAW is ours and fuller.

Put the voice in at a level where the meter reaches about 0. [demo/talk77-presets.m4a](demo/talk77-presets.m4a) has the house patches in alphabetical order, all
with the same words, then the one for the Doctor Who theme; [demo/talk77-insert.m4a](demo/talk77-insert.m4a) is Quad-78 speaking through the insert. The words are from a public-domain reading.

[What comes from the circuit, what is a guess, and why there are two plug-ins](notes/vocoder.md).

## Effects in every synth

![The effects open over Poly-78's panel](demo/effects.png)

Every synth has the same six effects after it. EFFECTS on the panel opens and closes them; its light is on when any effect
is. They are ours, not part of the originals, so they sit on a board of their own. Poly-82's built-in chorus is separate
and stays on its panel.

| In order | Knobs | |
|---|---|---|
| EQ | bass, treble, level | bass and treble are gentle slopes, about half way at 250 Hz and 3 kHz; level makes up for them |
| Drive | drive, tone, mix | an overdriven amplifier; a synth keeps about its level as you turn it up; tone takes the top off |
| Phase | delay, follow, fault, mix | [Phase-74](#phase-74) without its panel; a mix of 50 % is its BOTH, 100 % its DELAYED SIGNAL |
| Chorus | rate, depth, mix | the two sides sweep in opposite directions, so a mono synth becomes stereo |
| Echo | time, repeats, mix | each repeat is a little duller and thinner; the time is in ms, not tied to the host's tempo |
| Reverb | decay, tone, mix | decay is the time to fall by 60 dB; tone sets how long the treble lasts |

- **What a mix of 40 % means:** 40 parts of the effect to 60 of the dry sound, then both scaled together to keep the loudness.
  At a mix of 15 to 50 %, switching the phase unit, chorus, echo or reverb on changes the level by less than 1.5 dB.
- **Why this order:** the EQ shapes the synth and what the drive gets, the phase unit hears each note's own level, the chorus thickens a note before it repeats, and the reverb
  comes last so the echoes are in the room too. The order is fixed.
- **Off by default,** and then the sound passes unchanged. A patch brings its own effects, and a patch without any turns them
  off. Projects saved before there were effects open with them off.
- They are parameters like the rest: automate them in the host, bind them to a knob, or set them with `scripts/synth`
  (`fx_chorus=On fx_chorus_mix=0.4`).

Later: a compressor, and echo times that follow the tempo.

## Live control

`scripts/synth` sets and plays a synth that is running in any host or in the app, from a shell or an AI agent. It needs only Python 3.

```sh
scripts/synth list                              # which synths are running
scripts/synth patch "Rule the World Chords"     # load a built-in patch, or a .json file
scripts/synth set cutoff=0.4 track=Half         # change parameters; `get` lists them with their ranges
scripts/synth play "62+66:.2:.12 60+64:.5"      # notes : seconds held : gap
scripts/synth play "60@110^0-127:2"             # one note at velocity 110, pressed harder and harder
scripts/synth save my-patch.json "My Patch"
scripts/synth plug "mg_tri > vca_in"            # Mono-78, Graft-26 and Grid-71: plug a cable or pin; `cables` lists them and the jacks, `unplug` takes them out
scripts/synth load bank.syx                     # Digi-83 only: the original's patch files
```

`scripts/synth --help` has the rest. It talks to a Unix socket that each synth opens in `~/Library/Caches/vintage-synths`,
readable only by you: one JSON object per line, described in `crates/synth-plugin/src/remote.rs`. A sandboxed host may
block the socket; the synth then works without it. Notes need the host's audio running.

The limit above applies here too: with the synth's window closed, changes are heard but not saved with the project.

## Roadmap

Order open: parts from later synths in Graft-26; Roland D-50; the external signal processor for Mono-78. The
[Doctor Who theme study](notes/doctor-who-theme.md) adds the full Synthi 100, whose first stage is Grid-71 ([what is left](notes/matrix.md#what-stage-2-would-add)).

## Rules for a new synth

- **Naming:** descriptions say "based on the Juno-60". The original's name never goes in the synth's own name, on its
  panel or in a logo.
- **Look:** the panel follows the original's arrangement, case, controls and style of lettering, closely enough that its
  owner would know where everything is. Name, nameplate and artwork are ours; no logos or copied graphics.
- **Parts:** oscillators, filters, envelopes and effects go in `synth-dsp` as blocks that know nothing about the synth
  they came from, with cutoff in Hz, times in seconds and levels as plain numbers. Graft-26 mixes parts from
  different ones: [add the new synth's](notes/modular.md#to-add-a-part) to `synth-parts`. The plug-in holds only the wiring, the ranges and the panel.

## Licences

- Code and presets here: MIT.
- `vendor/` holds patched MIT, ISC and Apache-2.0 libraries with their licences (`vendor/README.md` lists the patches). The
  editor embeds egui's default fonts (OFL and Ubuntu font licence), and Michroma, Jost, Petit Formal Script and Liberation Sans, regular and bold (OFL,
  `crates/synth-panel/fonts`); a binary release must include those notices.
- nih-plug's `vst3` feature stays off: it brings in GPL code. `scripts/check.sh` fails if any GPL crate is linked.
- GPL synths are references to run and measure, never sources to copy. Their renders go in `reference/` (not in git).
