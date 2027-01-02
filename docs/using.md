# Using the synths

What works the same in every synth: the app, controllers, effects, and control from a script. What a synth has of its own is in its manual,
listed in the [README](../README.md).

## The app

The [installer](../README.md#download) puts it in Applications > Vintage Synths, or [build it](../README.md#build-and-hear-one). Click a synth to open its panel, the same one as in Logic. Drag the
panel's bottom right corner to resize it.

The synth's name above the panel opens a menu of all of them, grouped by type, with the original each is based on. Pick with the mouse, or with the
arrow keys and Return; Escape closes it. The first letters of a name go to it. Sound goes on meanwhile, and MIDI keyboards still play.

![Quad-R78 in the app, with the menu of synths open under its name](../demo/app-menu.png)

- **Sound out:** goes to the Mac's sound output with a 128-sample buffer until you choose others. The first page shows the
  delay the output adds. If the chosen output is unplugged, the app uses the Mac's until it is back.
- **Sound in:** the voice for a vocoder, see [below](#a-vocoder-in-the-app). Nothing else uses it.
- **MIDI in:** every connected MIDI keyboard plays, including one plugged in later. Untick a keyboard in the menu to ignore it. To hear only one of several, untick All keyboards
  and tick that one.
- **Without a keyboard:** the computer's keys A to P play, laid out as in Logic's Musical Typing. Z and X change octave.
- **Settings:** the app opens with the last synth as you left it, with its bindings. They are kept in
  `~/Library/Application Support/vintage-synths`.
- **Glow on played keys:** a tick box on the first page, for all synths; see [On the panel](#on-the-panel).

### A vocoder in the app

Talk-E76 and Talk-E77 need a voice as well as notes:

1. On the first page, choose the microphone or the interface under **Sound in**, and the channel if it has several.
2. Click Talk-E76 or Talk-E77. The first time, macOS asks whether the app may use the microphone.
3. With the computer's own microphone, put headphones on and press **I wear headphones**. Through loudspeakers it would hear the vocoder and could howl, so it stays out until then.
   The app asks again when the sound moves to another output. On some Windows computers it can't notice that headphones are unplugged, so choose **No input** first.
   With any other microphone, use headphones too, or turn the loudspeakers down.
4. Hold a chord and speak. The meter above the panel shows the voice.

The input is open only while a vocoder is on. If you refused the microphone, press **Allow the microphone** above the panel: it opens the page of System Settings where you can turn it on.

### Without a song

There is no song to follow, so Table-P82's arpeggio, Sample-F83's patterns and an echo set to a note keep 120 beats a minute. So do the arpeggiators of
Mono-R82, Quad-R78 and Octa-R81 when their clock is set to the song's instead of their own. Once the pattern of Bass-R81, Drum-K66, Drum-K79, Drum-R78, Drum-R80, Drum-R81, Drum-Ob80,
Drum-L82 or Drum-R83 has run, its echo keeps to the TEMPO knob. [Live control](#live-control) works as it does in a DAW. `--help` on the program inside the app
lists its options for testing.

## On the panel

- **Mouse:** rest it on a control for half a second and a small label shows its name and value. While you turn a control, the label follows it.
- **Hardware:** while a knob or fader on your controller moves a control, its printed name turns into its value, in amber.
- **Glow on played keys**, for videos and lessons: right-click a key and click the box that opens; the same turns it off again. Each key lights in amber as it plays,
  brighter the harder it was struck, and turns towards magenta with aftertouch, whether or not the patch uses that. Bass-R81's note buttons and the drum
  machines' pads light too. The computer keeps the setting for all synths, not in a patch or a project; a sandboxed host keeps one of its own.

## Controllers

- **Any controller:** right-click a control on the panel, then move a knob, fader or wheel. Shift-right-click removes
  the binding. Bindings are saved with the project. The sustain pedal can't be bound.
- **Pickup:** a hardware control does nothing until it reaches the panel's value, so the sound never jumps. An amber
  line shows where the hardware is.
- **Novation Launchkey 61:** its faders and knobs work without learning; each manual says what they move.
  - **MK3 and MK4:** in DAW mode, by the numbers in Novation's guides: not tried on either keyboard. Custom modes send their own numbers: use learn.
  - **MK2:** in Basic mode on MIDI channel 1, as it comes. The ninth fader sends the MIDI number for volume (CC 7). In
    the app that turns the synth's volume, from any keyboard (except on channel 16); Desk-E71 and Grid-E71 have none, so there it moves what the manual
    gives the ninth fader. In a host it isn't bound, because a fade in a song would turn the synth down with it: right-click a
    control and move the fader.
  - **The MK2's transport buttons,** which act when you press them. PLAY and STOP start and stop what a synth runs by itself: the pattern of Drum-K66, Drum-K79, Drum-L82, Drum-Ob80, Drum-R78, Drum-R80, Drum-R81, Drum-R83, Bass-R81 and Sample-F83,
    the arpeggio of Table-P82 and the sequencer of Desk-E71 (forward). If your host uses the two buttons for its own transport, they start the song instead and the synth may not see them;
    a drum machine with START BY at SONG then runs with it. Not on the MK3 or MK4 yet, whose buttons nobody has tried.
  - **On the drum machines** REWIND and FAST FORWARD also load the patch before and the next, while the window is open. A new patch stops the pattern: press PLAY again. The loop button asks for a fill, except on
    Drum-K66 and Drum-R78.
- **Pitch and mod wheels, sustain:** pitch bend, vibrato and hold, unless the mod wheel is bound to something else.
  The manuals say where a synth differs. Wheels and benders on the panel work with the mouse.

Limit: a hardware move made while the synth's window is closed is heard, and saved with the project, but the host is only told
of it when the window is opened. Until then the host records no automation from it, and may not ask you to save.

## Effects in every synth

![The effects open over Poly-S78's panel](../demo/effects.png)

Every synth has the same eight effects after it. EFFECTS on the panel opens and closes them; its light is on when any effect
is. They are ours, not part of the originals, so they sit on a board of their own. Poly-R82's built-in chorus is separate
and stays on its panel.

| In order | Knobs | |
|---|---|---|
| EQ | bass, treble, level | bass and treble are gentle slopes, about half way at 250 Hz and 3 kHz; level makes up for them |
| Compressor | threshold, ratio, level | turns down what is louder than the threshold, so soft and loud notes come closer: to even out a bass, or a synth played live; level makes up for it. The lamps show how much it turns down, from 1 to 20 dB |
| Drive | drive, tone, mix | an overdriven amplifier; a synth keeps about its level as you turn it up; tone takes the top off |
| Phase | delay, follow, fault, mix | [Phase-Cm74](../plugins/phasecm74/README.md) without its panel; a mix of 50 % is its BOTH, 100 % its DELAYED SIGNAL |
| Pitch | left, right, delay, repeats, mix | [Pitch-Ev75](../plugins/pitchev75/README.md) in its CLEAN sound: shifts each side by its own cents and sends the result round again. The delay goes to 120 ms |
| Chorus | rate, depth, mix | the two sides sweep in opposite directions, so a mono synth becomes stereo |
| Echo | time, repeats, mix, note | each repeat is a little duller and thinner; the time is in ms, or [a note of the song](#echoes-in-time) |
| Reverb | decay, tone, mix | decay is the time to fall by 60 dB; tone sets how long the treble lasts |

- **What a mix of 40 % means:** 40 parts of the effect to 60 of the dry sound, then both scaled together to keep the loudness.
  At a mix of 15 to 50 %, switching the phase unit, pitch shifter, chorus, echo or reverb on changes the level by less than 1.5 dB.
- **Why this order:** the EQ comes first, so a bass cut also keeps low notes from working the compressor. The compressor comes before the drive,
  which then distorts soft and loud notes about as much, and before the echo and the reverb, whose tails it would otherwise pump. The phase unit
  hears each note's own level, the pitch shifter and the chorus widen a note before it repeats, and the reverb comes last so the echoes are in the room too. The order
  is fixed.
- **Off by default,** and then the sound passes unchanged. A patch brings its own effects, and a patch without any turns them
  off. Projects saved before there were effects open with them off.
- They are parameters like the rest: automate them in the host, bind them to a knob, or set them with `scripts/synth`
  (`fx_chorus=On fx_chorus_mix=0.4`).

Listen: [soft and hard bass notes without and with the compressor](../demo/effects-compressor.m4a), about equally loud; and
[an arpeggio with free echoes, then with dotted eighths](../demo/effects-tempo-echo.m4a), which stay in time when the song slows down.

### The compressor

Its model is a studio unit of 1976, which has the same three controls. It takes the level of both sides together and turns both down alike, so
the stereo picture stays still. 0 dB on the threshold is a sine at full scale on both sides. The ratio goes from 1:1 to ∞:1, which holds everything
at the threshold. There is no knob for speed: the louder a note, the sooner it is caught, and it is let go at 120 dB a second.

### Echoes in time

The arrows beside NOTE step from Free, where TIME sets the time, through 1/32 to 1/1. T is a triplet and D is dotted. TIME is then dimmed and shows how long the
note lasts at the song's tempo.

- **A tempo that changes** takes the echoes with it, without a click.
- **A song too slow:** the longest echo is 4 seconds. A note that would last longer is halved until it fits, so the echoes stay in time: 1/1 at 40
  beats a minute repeats every 3 seconds, as 1/2 would.
- **A stopped song** keeps its tempo. If the host gives none, the last one it gave counts, and 120 if it never gave one.
- **Bass-R81, Drum-K66, Drum-K79, Drum-R78, Drum-R80, Drum-R81, Drum-Ob80, Drum-L82 and Drum-R83** go by their TEMPO knob from when the pattern runs by itself until the song plays.

## Live control

`scripts/synth` sets and plays a synth that is running in any host or in the app, from a shell or an AI agent. It is in the [source code](../README.md#build-and-hear-one), not in the installer, and needs only Python 3. It doesn't work on Windows yet.

```sh
scripts/synth list                              # which synths are running
scripts/synth patch "Rule the World Chords"     # load a built-in patch, or a .json file
scripts/synth set cutoff=0.4 track=Half         # change parameters; `get` lists them with their ranges
scripts/synth play "62+66:.2:.12 60+64:.5"      # notes : seconds held : gap
scripts/synth play "60@110^0-127:2"             # one note at velocity 110, pressed harder and harder
scripts/synth save my-patch.json "My Patch"
scripts/synth plug "mg_tri > vca_in"            # Mono-K78, Frankensynth-26, Grid-E71 and Desk-E71: plug a cable or pin; `cables` lists them and the jacks, `unplug` takes them out
scripts/synth sound 2 door.wav                  # Sample-F83: a WAV or AIFF file, or one of its own sounds, into slot 2; `sounds` lists them
scripts/synth sequence                          # the synths with a sequencer that is part of a patch: prints it as text, or sets it
scripts/synth load bank.syx                     # Digi-Y83, Digi-C84 and Hybrid-R87: the original's patch files
```

`scripts/synth --help` has the rest. It talks to a Unix socket that each synth opens in `~/Library/Caches/vintage-synths`,
readable only by you: one JSON object per line, described in `crates/synth-plugin/src/remote.rs`. A sandboxed host may
block the socket; the synth then works without it. Notes need the host's audio running.

The limit under [Controllers](#controllers) applies here too: with the synth's window closed, the host isn't told of a change.
