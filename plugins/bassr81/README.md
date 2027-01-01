# Bass-R81

One oscillator, saw or square, and a sixteen-step pattern to play it. Based on the Roland TB-303.

![Bass-R81's silver panel, with buttons laid out as a keyboard](../../demo/bassr81.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/bassr81/), or [hear every patch](../../demo/bassr81-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Keys

A key played before you let go of the last one slides, and a hard one (velocity 105 and up) is accented.

## The sequencer

![Bass-R81 with its pattern editor open](../../demo/bassr81-pattern.png)

**When the pattern plays:**

| MODE | The pattern plays | The keyboard |
|---|---|---|
| KEYS | only with RUN/STOP on | plays notes; while the pattern runs, moves it |
| HELD KEY | while you hold a key, from step 1 | moves the pattern: C1 (MIDI 36) is as written |
| SONG | while the song plays | moves it too |

While the song plays, its tempo and position run the pattern, in every mode. Otherwise TEMPO does. A new key takes effect at the next step. STEP sets how
long a step is, and STEPS, in the drawer, how many there are.

**Writing a pattern:** PATTERN, under the display, opens all sixteen steps in a drawer. Click a cell for its note, and again for a rest. Or write on the
panel, much as on the original:

1. Press PITCH MODE, then the notes. Each goes in the next step.
2. Press TIME MODE, then DOWN for a note, UP to hold the last one (a tie) or ACCENT for a rest, step by step.
3. Press PITCH MODE again and click a number under the keys, then TRANSPOSE, ACCENT or SLIDE to mark that step.
4. Press NORMAL MODE when you are done. PATTERN CLEAR asks for a second press.

- **SLIDE** holds the step's note and glides into the next one, which gets no new attack and goes on with this one's accent, or without.
- **ACCENT** makes a step louder, brighter and shorter, and accents in a row climb. The ACCENT knob sets how much.
- The pattern is saved with the project and in patches. Loading a patch replaces it and turns RUN off.

## Launchkey 61

Knobs: cutoff, resonance, envelope, decay, accent, tuning, tempo and number of steps. The first eight faders do the same, the ninth is volume. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn RUN/STOP on and off.

## What differs from the original

- **Left out:** its 64 pattern memories, tracks and sync sockets.
- **Added:** REPORT LATENCY.
- The mod wheel does nothing.
- **One part has another value.** All of the sound comes from the service notes' circuit, solved as it plays; the envelope's capacitor is 1.2 µF in place of 1, because the decay is then as long as the same notes say.
- **Notes start late, as the original's do:** a plain one about 15 ms after its key or step, an accented one after 9. The host is told of the 15 ms, so in a song that plays back, plain notes are on the beat and accents about 6 ms before it. Played live, you hear the delay. With REPORT LATENCY off the host doesn't make up for it, and the line lies behind the beat as beside a real one. Loading a patch leaves the switch as it is.
- **It plays on above C5,** where the original's circuit stops, and to the end of the keyboard.
- The circuit was checked against another simulation of it, and the waves, accents and starts of notes [against recordings](../../notes/recordings.md#bass-r81-and-the-tb-303) of real units; the slide has not been. [How it is made](../../notes/bassr81.md).
- It takes about 8 % of one core of an M5 Pro while it plays, on a busy Mac.
