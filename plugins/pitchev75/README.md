# Pitch-Ev75

Two pitch shifters, one for the left side and one for the right, each with a delay and a feedback path. A few cents of shift make a sound wide. With
feedback it shimmers, and what rings on climbs or sinks. Modelled on the Eventide H910 Harmonizer of 1975. It isn't in version 0.2.1; it comes with the next.

![Pitch-Ev75's panel: two black rack units with red digits, for the left and the right, over a narrow one with LINE, LINK, DRY and WET](../../demo/pitchev75.png)

## Start here

| For | Set |
|---|---|
| A wider guitar, voice or synth | the settings it opens with: left 9 cents flat, right 9 cents sharp and 7.5 ms later |
| A shimmer on a fast arpeggio | CLEAN. Left: MANUAL -3 ct, 60 and 30, FEEDBACK 84 %. Right: MANUAL +14 ct, 60, FINE DELAY 5 ms, FEEDBACK 88 %. DRY 60 %, WET 100 % |
| A ladder of notes | PITCH SELECT +7 or +12, FEEDBACK 60 %, 60 and 30 |
| A second part under a melody | LINK, PITCH SELECT -5, 1975 |

To enter an exact figure, type it in the host's own view of the parameters.

## The panel

Each side has its own unit. The left unit hears the left channel, the right unit the right one; a mono track feeds both.

- **INPUT LEVEL** is how strongly the sound goes in. LIMIT lights when the converter clips. DRY isn't affected.
- **FEEDBACK** is how much of the sound comes back after one pass. From 100 % on it doesn't end (102 % in 1975), and in a mix it builds up fast: **turn your speakers down first**.
- **MANUAL** shifts up to an octave either way. The middle of the knob is for cents: a third of the way from there to either end is 44.
- **ADD'L DELAY** adds up its buttons; 0 clears them. **FINE DELAY** adds up to 7.5 ms, so any delay to 120 ms can be set. Shifting itself takes about 12 ms more in CLEAN, and 15 to 46 in 1975.
- **PITCH SELECT:** MAN follows the MANUAL knob. A-F swaps between sharp and flat by the ANTI-FEEDBACK knob, so that a room with a microphone doesn't howl.
  The numbers are semitones.
- **PITCH RATIO** is the pitch as the machine shows it: 2.00 is an octave up. Three cents don't show.
- **LINE** out passes the track unchanged and empties the loop.
- **LINK** makes the right unit do as the left, and keeps the stereo picture still. The right unit's own controls wait, dimmed.
- **1975 or CLEAN** is the sound, below. Changing it starts with an empty loop, so what rings on is cut off.

## 1975 and CLEAN

A pitch shifter reads its memory at another speed than it writes it, so now and then it must jump back. How it hides the jump is most of its sound.

- **1975** does it as the machine did: a 31 ms fade to a copy and back, whatever the sound is doing, so held notes flutter. Its converter has 10 bits at 33.5 kHz between a
  compressor and an expander, and the treble ends about 12 kHz.
- **CLEAN** fades between two places all the time, has the full treble and no converter. The flutter becomes a soft pulse.

At the same FEEDBACK 1975 rings on for longer, since CLEAN's fades take a little off each pass. Start 3 to 6 % lower.

## Hear it

- [demo/pitchev75-shimmer.m4a](../../demo/pitchev75-shimmer.m4a): an arpeggio dry, then with the shimmer in CLEAN, then in 1975.
- [demo/pitchev75-settings.m4a](../../demo/pitchev75-settings.m4a): a plucked string dry, wide, with a fifth above in 1975 and in CLEAN, then as a ladder of fifths.

## What differs from the original

- It is two units, and all four delay buttons work while it shifts; the original had room for 60 ms then.
- MANUAL counts in cents. The original's knob went from half to twice the pitch with only three digits to set it by.
- The clean sound, FINE DELAY and the steps in semitones are ours.
- Left out: the keyboard remote, the second output with a delay of its own, the control voltage input, and the drift of its clock.
- Sample rate, bits, splice, delays and bandwidth come from the original's manual. The compressor's timing, the anti-feedback circuit's rate, the output filter and
  the level at which it clips are our own choices, because no source gives them. It hasn't been compared with a real one.

[How it works, and why](../../notes/pitch-shifter.md).
