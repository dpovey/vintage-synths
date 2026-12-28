# Using the synths

What works the same in every synth: the app, controllers, effects, and control from a script. What a synth has of its own is in its manual,
listed in the [README](../README.md).

## The app

The [README](../README.md#play-without-a-daw) says how to build it. Click a synth to open its panel, the same one as in Logic. The bar
above the panel changes to another synth. Drag the panel's bottom right corner to resize it.

- **Sound:** goes to the Mac's sound output with a 128-sample buffer until you choose others. The first page shows the
  delay the output adds. If the chosen output is unplugged, the app uses the Mac's until it is back.
- **Keyboards:** every connected MIDI keyboard plays, including one plugged in later. Untick one to ignore it.
- **Without a keyboard:** the computer's keys A to P play, laid out as in Logic's Musical Typing. Z and X change octave.
- **Settings:** the app opens with the last synth as you left it, with its bindings. They are kept in
  `~/Library/Application Support/vintage-synths`.

There is no song to follow, so the arpeggiators of Mono-82 and Quad-78 keep 120 beats a minute at note values.
[Live control](#live-control) works as it does in a DAW. `--help` on the program inside the app lists its options for
testing.

## Controllers

- **Any controller:** right-click a control on the panel, then move a knob, fader or wheel. Shift-right-click removes
  the binding. Bindings are saved with the project. The sustain pedal can't be bound.
- **Pickup:** a hardware control does nothing until it reaches the panel's value, so the sound never jumps. An amber
  line shows where the hardware is.
- **Launchkey 61:** the CC numbers of its DAW mode are bound by default; each manual says to what.
  In a host, the keyboard's custom modes send their own numbers: use learn.
- **Pitch and mod wheels, sustain:** pitch bend, vibrato and hold, unless the mod wheel is bound to something else.
  The manuals say where a synth differs. Wheels and benders on the panel work with the mouse.

Limit: a hardware move made while the editor is closed is heard but not saved until the editor is next opened. In the app,
that means while its window is minimised or covered.

## Effects in every synth

![The effects open over Poly-78's panel](../demo/effects.png)

Every synth has the same six effects after it. EFFECTS on the panel opens and closes them; its light is on when any effect
is. They are ours, not part of the originals, so they sit on a board of their own. Poly-82's built-in chorus is separate
and stays on its panel.

| In order | Knobs | |
|---|---|---|
| EQ | bass, treble, level | bass and treble are gentle slopes, about half way at 250 Hz and 3 kHz; level makes up for them |
| Drive | drive, tone, mix | an overdriven amplifier; a synth keeps about its level as you turn it up; tone takes the top off |
| Phase | delay, follow, fault, mix | [Phase-74](../plugins/phase74/README.md) without its panel; a mix of 50 % is its BOTH, 100 % its DELAYED SIGNAL |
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
