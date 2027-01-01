# Drum-R80

Sixteen drum sounds made by circuits, and a sixteen-step pattern to play them. Based on the Roland TR-808. There are no recordings of drums in it.

![Drum-R80's dark panel: a column of knobs for each drum, and sixteen buttons in red, orange, yellow and white](../../demo/drumr80.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumr80/), or [hear every kit](../../demo/drumr80-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play it

From a keyboard, pads or an electronic kit, by General MIDI's drum notes:

| Sound | Notes (C1 is 36) | Sound | Notes |
|---|---|---|---|
| Bass drum | 35, **36** | Rim shot | **37** |
| Snare drum | **38**, 40 | Claves | **75** |
| Low tom | 41, **43**, 58 | Hand clap | **39** |
| Mid tom | **45**, 47 | Maracas | 69, **70**, 82 |
| Hi tom | **48**, 50 | Cow bell | **56** |
| Low conga | **64** | Cymbal | **49**, 51, 52, 53, 55, 57, 59 |
| Mid conga | **63** | Open hi-hat | 26, **46** |
| Hi conga | **62** | Closed hi-hat | 22, **42**, 44 |

- **Velocity:** 64 is a plain step of the pattern. From there to 127 it rises to an accented step, as loud as ACCENT is set. Below 64 the same sound gets quieter,
  which the original can't do.
- **Two sounds, one channel:** a tom and its conga, rim shot and claves, hand clap and maracas share a circuit or an output, so the second cuts off the first. A note picks its
  sound whatever the switch says; the switch is for the pattern.
- **Hi-hats:** the closed one stops the open one. The pedal's note 44 does too.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the open hi-hat.
- **C0 (24)** runs the pattern while you hold it, and **C#0 (25)** asks for a fill.

Clicking a name on the panel plays its sound too.

## Write a pattern

![Drum-R80 with its pattern drawer open: a row of steps for each drum](../../demo/drumr80-pattern.png)

1. PATTERN WRITE chooses what you write: A, B or the fill.
2. Choose an instrument: click its name, or its two letters around INSTRUMENT SELECT.
3. Press the sixteen buttons. A lit one is a stroke. It works while the pattern plays.
4. AC is a row of its own: every stroke on an accented step is louder, by as much as ACCENT's LEVEL.

PATTERN at the top opens all twelve rows at once. PATTERN CLEAR empties the pattern you are writing and asks for a second press.

| Control | What it does |
|---|---|
| START/STOP | runs the pattern; while the song plays, it goes by the song's tempo and position, otherwise by TEMPO |
| START BY | SONG: the pattern also runs whenever the song plays |
| BASIC VARIATION | plays A, B, or both in turn, bar by bar |
| AUTO FILL IN | makes the last of every 16, 12, 8, 4 or 2 bars the fill |
| TAP | makes the next bar the fill |
| PRE-SCALE | how long a step is: 1 is an eighth triplet, 2 a sixteenth triplet, 3 a sixteenth, 4 a thirty-second |
| LAST STEP | how many steps a bar has: drag it, 1 to 16 |
| QUALITY | FINE: the circuits are calculated in finer steps, which comes a little closer to them and takes nearly twice the processor time. When a host says that it renders ahead of time, as for a bounce, the steps are finer still, whatever this says, so a bounce can differ very slightly from what you heard live. At 88.2 kHz and above FINE changes nothing, and from 176.4 kHz neither does a bounce. Changing it cuts short what still rings |

A bar has as many steps as LAST STEP, so with 12 or 14 it drifts against a song in 4/4. The patterns are saved with the project and in patches. Loading a patch replaces all three
and turns START/STOP off, but leaves START BY, OUTPUTS and QUALITY where they are.

In a script a row is text, a letter for each step: `scripts/synth set bd_1="x...x...x...x..." ch_1="x.x.x.x.x.x.x.x."`. `_1` is A, `_2` B and `_3` the fill.

## Separate outputs

Drum-R80 has a stereo output for the mix and one for each of its eleven channels. In Logic, add it as a multi-output instrument, then set OUTPUTS to APART. Each channel then leaves the mix
and goes to its own output, before MASTER VOLUME and the effects.

**With an ordinary stereo instrument, or in the app, APART is silent**: nothing is connected to the other outputs. This has been tried in our test host, not yet in Logic.

## Launchkey 61

Faders: levels of bass drum, snare drum, low, mid and hi tom, hand clap, closed and open hi-hat; the ninth is volume. Knobs: bass drum tone and decay, snare drum tone and
snappy, open hi-hat decay, cymbal tone and decay, accent. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn START/STOP on and off. Its loop button asks for a fill; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **Left out:** its memory of twelve rhythms and four fills, chains of patterns for a whole song, the second half of a 32-step pattern, writing by tapping along, and its trigger outputs and sync
  socket. Swing is left out because it had none.
- **Added:** velocity below a plain step, LAST STEP as a number, START BY, separate outputs in the host, QUALITY, and the effects.
- MASTER VOLUME goes further up than its mixer did, so that a kit is about as loud as the other synths.
- SNAPPY brings in no wires on a plain step until it is about a fifth of the way up.
- Pitch wheel and mod wheel do nothing.
- Every sound is calculated from the service notes' circuits. Read as on a scope, how long each lasts, how loud and how high it is comes near the notes' table, except that the cymbal falls sooner and the cow bell later
  ([figures](../../notes/drum-machine.md#against-the-service-notes)). Against [recordings of three real units](../../notes/recordings.md#drum-r80-and-the-tr-808), bass drum, snare drum, toms, rim shot, claves,
  maracas, closed hi-hat and cymbal agree, but with DECAY in the middle the bass drum is a third shorter; the cow bell is a quarter longer and the open hi-hat a tenth. The hand clap is as long as theirs, but weaker around 500 Hz and in its tail.

How it works: [design](../../notes/drum-machine.md). Where the numbers come from: [findings](../../notes/findings.md#drum-r80-based-on-the-roland-tr-808).
