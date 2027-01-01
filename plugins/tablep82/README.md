# Table-P82

Eight voices, each with a main and a sub oscillator that read one wavetable, an analogue-style four-pole filter and three envelopes. Based on the PPG Wave 2.2.

![Table-P82's blue panel with a green display and a keypad](../../demo/tablep82.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/tablep82/), or [hear every patch](../../demo/tablep82-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## The panel

A table has 64 waves; moving through them is the sound.

**The wavetables are ours,** calculated by `crates/synth-dsp/src/wavetable/tables.rs`. None of the original's wave data is here, and Table-P82 doesn't load it.

- **Moving through a table:** WAVES-OSC. sets where the main oscillator starts, and ENV. 1 > WAVES how far envelope 1 pushes it. WAVES-SUB. is the sub's
  distance from it, while SW on the DIGITAL page is 0. Positions 60 to 63 are
  a triangle, a pulse, a square and a saw in every table. Past 63 a sweep runs on into the upper waves.
- **Groups A and B** are two sets of settings. GROUP switches the knobs between them, and in KEYB. mode 0 also chooses the one you hear. Modes 1 to 3 stack
  two, four or eight voices on a key,
  modes 4 to 8 split the keyboard at KEYB-SPLIT, A above and B below. Odd voices play A and even ones B in modes 1 to 3.
- **Display and keypad:** a DISPLAY-SELECT key opens a page, the arrows move the cursor and the digits set the number it is on. A program's number has two
  digits: 07.
- **PANEL** opens the drawer: the wavetable with the places that are playing, both waves, the envelopes, and every number the display has. Drag a box up or down.
- **An automatic envelope:** with ATTACK 1 or 2 at 52 or more it runs to its end by itself, whether you hold the key or not.
- **Arpeggio:** set SEQM on the SEQUENCE page, press RUN/STOP and hold a chord. It plays the keys in the order you pressed them, in time with the host.
- **ORIGINAL or CLEAN** (SOUND, on the SEQUENCE page): ORIGINAL reads 8-bit samples from a fixed clock and moves everything every 5 ms, so high notes ring
  with false tones and sweeps come in steps. CLEAN reads the
  same waves without either.

![Table-P82 with its drawer open under the keys](../../demo/tablep82-drawer.png)

## Touch

Nothing answers to velocity or pressure until a patch or the DIGITAL page sends it somewhere. The original's keys measure one pressure for the whole
keyboard, so here the hardest
one counts. The mod wheel brings in the LFO, where the DIGITAL and TUNING pages send it; ML
swings the loudness without the wheel.

## Launchkey 61

Faders: group A's envelopes 1 and 2 and volume. Knobs: group A's cutoff, emphasis, both WAVES knobs, envelope 1's amounts on filter and waves and LFO rate,
and the wavetable. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn RUN/STOP on and off.

## What differs from the original

- **Left out:** the eight-track sequencer and its LOOPS, two arpeggio modes, the table of sampled attacks (31), knobs that move both groups
  at once, and the brightness knob for the
  display, whose place SEQU. CLOCK has. MIDI velocity (VF and VL) came to the original with its MIDI software. The drawer is ours.
- The 31 wavetables are in the original's format, but the factory sounds won't match exactly. Display, keypad and pages follow the manuals; envelope and LFO
  times and the steps of its software are partly ours. Its sound has not been compared with a real unit: [no usable recording was found](../../notes/recordings.md#looked-at-and-not-used).

[The signal's path, box by box](../../notes/tablep82-flow.html): download it and open it in a browser. Where the numbers come from:
[findings](../../notes/findings.md#table-p82-based-on-the-ppg-wave-22).
