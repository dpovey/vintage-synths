# Desk-E71

A studio's worth of modules in one desk, based on the EMS Synthi 100 of 1971: twelve oscillators, eight filters, three envelopes and a sequencer of 256 events, joined by pins on two matrices.
Each of its two keyboards plays one note at a time.

![Desk-E71's console: a light grey panel in a wooden case with rows of coloured knobs, an oscilloscope, eight meters, two small pin matrices, two joysticks and eight channel faders above a keyboard](../../demo/deske71.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/deske71/), or [hear every patch](../../demo/deske71-presets.m4a), [in this order](../../patches/README.md#desk-e71). Bindings, effects and scripts work [the same in every
synth](../../docs/using.md). If pins are new to you, start with the smaller [Grid-E71](../gride71/README.md).

## Four pages

| Page | What is on it |
|---|---|
| CONSOLE | every control, the oscilloscope, the meters, and both matrices small; click one to open it |
| SIGNAL PINS | what you hear, and what starts envelopes and the sequencer: 47 rows by 54 columns |
| VOLTAGE PINS | what moves the controls: pitches, envelopes, joysticks, sequences; 50 rows by 59 columns |
| SEQUENCER | the events, drawn as bars, and the sequencer's controls |

## Pins

A row is an output and a column an input. Click a hole to put a pin in, and click it again to take it out. A new instance has ten: two oscillators through filter 1 and envelope 1 to channel 1, with some
reverberation on channel 2.

![The signal matrix with filter 1 selected: its row and column are blue, what feeds it orange and what it feeds green; on the right are the list of pins and the filter's own knobs](../../demo/deske71-pins.png)

- **Find** a module, row or column: type part of its name at the top right, such as `osc 7 sync`, and click the line you want. Enter gives the keyboard back to the host.
- **Follow a signal:** click a name to select its module. The module turns blue, everything that reaches it orange, everything it reaches green, and what does both a mix of the two. Its pins and its own knobs appear at the bottom right; click one of those pins to go on to the next module.
- **See all pins:** PINS IN lists them. Click a line to see where it is, or its x to take it out.
- **Read it more easily:** TWICE AS LARGE shows a part of the matrix. Move it with the mouse wheel, with Shift for sideways, or on the small map.
- **Colours:** white and red pins let everything through, green a fifth. Red is only there to mark some.
- **Several pins in a column add up,** and a row feeds as many columns as you like, also back into its own module.
- Pins and events are saved with the project and in patches. The host can't automate or undo them. Scripts put pins in with `scripts/synth plug "osc1_sine > ring1_a"`.

Some to try on a new instance:

| Pin | Page | What it does |
|---|---|---|
| Oscillator 10 triangle to Filter 1 frequency | voltage | a wobble; turn the oscillator's frequency down for a slow sweep, and its triangle level down for less of it |
| Upper keyboard velocity to Filter 1 frequency | voltage | harder keys are brighter |
| Oscillator 1 ramp to Oscillator 7 sync | signal | oscillator 7 falls into step with oscillator 1 when it is near its pitch or a multiple of it: turn oscillator 7's frequency slowly |
| Oscillator 1 ramp to Oscilloscope Y1 | signal | shows the wave on the console |

**To let one oscillator's sound bend another's pitch,** use a channel as the bridge between the matrices: pin the first to a channel on the signal page, switch that channel OFF so that you don't hear it, and pin the channel to the second's frequency on the voltage page.
Slow Lantern does this three times.

## When it sounds

**It stays silent until you play a key, press an envelope's START or press FORWARD or REVERSE.** Starting the host's song does it too if CLOCK is at SONG and FORWARD or REVERSE is lit. Loading a patch or a project never starts it, and silences
what the last one left running unless you hold a key.

Cloud Chamber, Far Carriage, Slow Lantern and Time Room then go on by themselves. Long Playing, Observatory, Paper Engine and Shortwave Reader play their own sequence. To stop one, load another patch, or stop all notes in the host; pressing
the lit FORWARD or REVERSE stops a sequence. A sequence that waits after loading has its button lit already: press a key or start the song.

## The modules

- **OSCILLATORS 1 to 9** go from 10 Hz to 10 kHz, **10 to 12** from 0.5 to 500 Hz. SHAPE bends the sine into arches, quieter the further it goes, and leans the triangle until it is a ramp, louder the further it goes, and lower as a voltage to the right; for a square it is the width. Each wave has its own level and row.
- **FILTERS 1 to 4** let the low part through, **5 to 8** the high part. RESPONSE does its work past its middle; below it, little changes. There filters 1 to 4 first ring and lose some of their low end, whistle by themselves from about 5.6, and from 6.5 on let little else through. Filters 5 to 8 whistle as soon as the knob is past its middle, and louder the further it goes. A keyboard's pitch pinned to their frequency then plays them in tune.
- **OCTAVE FILTER BANK:** eight bands, each with a level.
- **ENVELOPE SHAPERS:** a signal goes in and comes out shaped, over DELAY, ATTACK, ON and DECAY. The two TRAPEZOIDS are the same shape as voltages, upside down left of their middle; the second one is a stage late: it rises during the first one's ON. MODE is one
  of FREE RUN (it repeats), HOLD ON (a key holds it), SINGLE CYCLE and MULTI CYCLE (it repeats while the key is held).
- **REVERBERATIONS** are two pairs of springs. **RING MODULATORS** give the sums and differences of what goes into A and B, and nothing for a voltage that stands still. B stays clean with louder sounds than A does, but above about 2 V, more than one oscillator normally gives, it comes through itself.
- **RANDOM VOLTAGES:** two new ones at each step, with a key. MEAN is the time between steps and VARIANCE how much it varies.
- **SLEW** makes a voltage slide. **FOLLOWER** turns a sound's loudness into a voltage, **PITCH TO VOLTAGE** its pitch.
- **CHANNELS** go to the left and right of the one stereo output with PAN. FILTER takes away the top left of its middle and the bottom right of it.

## Keyboards, wheels and joysticks

- **BOTH ALIKE** gives both keyboards the same keys. The same knob can **split** them at a key, or give the upper one the **highest key** and the lower one the lowest, for two parts at once.
- Each keyboard gives three voltages: pitch, velocity, and a key for as long as one is held.
- PITCH in its middle gives an octave for an octave.
- **Pitch wheel:** moves the left joystick sideways if a pin is in that row, and otherwise bends both keyboards two semitones.
- **Mod wheel:** pushes the left joystick up.

## Sequencer

![The sequencer's page: bars in three colours over 64 counts, a line where it plays, and below them stems for the second voltages](../../demo/deske71-sequencer.png)

It holds 256 events. An event on layers 1 to 3 has two voltages and a key: A and B on layer 1, C and D on 2, E and F on 3. An event on layer 4 has only a key. **You hear nothing of it until you pin those rows to something.**

1. On the voltage page, pin SEQUENCER A to an oscillator's frequency and SEQUENCER KEY 1 to an envelope's KEY. A step is a semitone while A's range is in its middle. Leave KEY 1's where it is: its middle is nothing.
2. On the sequencer page, click to add an event. Drag its end to make it longer and its middle to move it. TAKE OUT removes the selected one. The strip below has its second voltage.
3. For a loop, click in the bottom lane where it should go round, which adds a key on layer 4, and on the signal page pin SEQUENCER KEY 4 to SEQUENCER RESET. Without that pin it runs through all 8,192 counts.
4. Press FORWARD or REVERSE.

With CLOCK at SONG it follows the host's tempo and place in the song, 4 counts to a beat or as many as you set. At OWN CLOCK it goes by CLOCK RATE.

**To record,** choose a layer, pin UPPER KEYBOARD PITCH to SEQUENCER A, C, E IN and UPPER KEYBOARD KEY to SEQUENCER KEY IN on the voltage page, press RECORD and FORWARD, and play. New events are added to those that are there. Loading a
project or a patch turns RECORD off.

## Launchkey 61

Faders: the eight channels, and reverberation 1's level. Knobs: the frequencies of oscillators 1, 2 and 7 and of filter 1, RESPONSE of filter 1, ATTACK and DECAY of envelope 1, and MIX of reverberation 1. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn FORWARD on and stop the sequencer.

## What differs from the original

- **Left out:** the inputs for microphones and external equipment. The original's four outputs are one stereo output here.
- **Ours:** green pins, silence until the first touch, the song's clock, the page of bars, and one MIDI keyboard shared as two.

Ranges, levels and connections follow the maker's specification and a restored unit's manual. Most circuits follow the maker's own drawings: oscillators, noise, high-pass filters, octave bank, ring modulators, reverberation drive, followers and
channels. The low-pass filters' own drawing is missing: they have the parts from the layout of their board, connected as in the maker's smaller VCS3. The springs reach as far down and up as the maker's specification says; the rest of their sound is ours. Its sound has not been compared with a real unit.
[How it is built](../../notes/deske71.md). Where the numbers come from: [findings](../../notes/findings.md#desk-e71-based-on-the-ems-synthi-100).
