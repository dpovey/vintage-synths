# Pitch-Ev75: a pitch shifter with its output sent round again

An effect plug-in with two pitch shifters, one for each side. Each has a delay and a feedback path, so a sound that moves a few cents goes round and moves
again: it shimmers, and what rings on climbs or sinks. Modelled on the Eventide H910 of 1975, the first pitch shifter studios could buy. How to use it is in the
[manual](../plugins/pitchev75/README.md). Diagram: [pitch-shifter-flow.html](pitch-shifter-flow.html); select a box for what the machine did and what
Pitch-Ev75 does.

## The machine

From its instruction and technical manual ([scan](https://www.manualslib.com/manual/1667328/Eventide-Harmonizer-H910.html), theory pages 21 to 27) unless another source is named.

| | |
|---|---|
| Converter | 33.5 kHz, 10 bits, with a 2:1 compressor before it and an expander after it. An Eventide engineer [says 11 bits](https://eventideaudio.com/a-signature-piece); the manual counts to 1024, so this has 10 |
| Bandwidth | 20 Hz to 12 kHz within 1 dB; a gentle filter of two poles before the converter |
| Pitch | The memory is read at another speed than it is written: 16.5 to 67 kHz, half to twice the pitch |
| Splice | The read point drifts through 1024 samples (31 ms), then jumps back. A copy of the output 512 samples later covers the jump: a straight fade to the main output and one back, 31 ms in all. It doesn't listen to the sound, so it is heard as a flutter |
| Delay | Up to 112.5 ms in steps of 7.5; up to 60 while it shifts pitch |
| Feedback | From the output to the input, past the point where it sustains itself |
| Anti-feedback | A small offset that swaps between sharp and flat, "several cents" at most, so that a room doesn't howl |

## Decisions

| Question | Choice | Why |
|---|---|---|
| One unit or two? | two, one for each side, with LINK to run the right from the left | The best known use is a pair, one a little sharp and one a little flat. A mono track feeds both |
| The machine's rough splice or a smooth one? | a switch: 1975 or CLEAN, 1975 at first | They sound different and both are wanted. CLEAN crossfades all the time, at full bandwidth and without the converter |
| How is a few cents set? | the MANUAL knob counts in cents, with most of its turn near 0 | The machine showed the ratio to three digits, too coarse for 3 cents |
| Which delays? | the machine's four buttons, all four also while it shifts, and FINE for the 7.5 ms between them | 65 ms is 60 + 5. The machine had no memory left for more than 60 |
| What is FEEDBACK's number? | how much of the sound comes back after one pass, 0 to 110 % | It can be set to a figure. Above 100 % it sustains itself, held in by the converter's limit |
| Does the effects board still fit? | yes, with slightly smaller knobs on the narrowest synths | Every pedal stays in view. A ninth would need arrows on the board to scroll through them |
| The keyboard remote? | not in this version | It needs notes, so a different kind of plug-in. PITCH SELECT has steps in semitones instead |
| What else is left out? | the second, delay-only output, the control voltage input, and the clock's drift | They were options, or need an extra output |
| How does a synth in the app get it? | as a pedal on its effects board, PITCH, with the clean sound | The app plays synths and has no sound input |

## What isn't known

The compressor's timing (10 ms here), the anti-feedback circuit's rate (it swaps here each time the delay has moved by half a millisecond) and the output filter are our own
choices. So is the level at which the converter clips: 6 dB above digital full scale at an INPUT LEVEL of 0.

## Measured

In the [findings](findings.md): how true the pitch is, how CLEAN compares with the same loop worked out offline, and the 1975 sound's treble and grain
(F-515); how long each sound rings on at the same FEEDBACK (F-516); which parts of 1975 are assumed (F-517).

## What could go wrong

| Risk | What we do |
|---|---|
| Feedback near 100 % runs away | the expander undoes the compressor sample by sample, the filters are fitted so that treble gains next to nothing, and 1975's loop loses 1.5 % more than FEEDBACK says; above 100 % the converter's limit holds it. Tested with noise and a click: up to 98.5 % both sounds die away in the time the host is told, at 22.05 to 192 kHz |
| A knob, a button or LINK clicks | pitch glides over 10 ms; a new delay or LINK is a crossfade |
| The sound depends on the host's block size | everything is counted in samples; tests compare blocks |
| The pitch is a little off, which a loop multiplies | one pass is measured at five sample rates; many passes in CLEAN are compared with the offline calculation, at 48 kHz |
| The shimmer differs from the way it was worked out offline | the plug-in's CLEAN sound is compared with that calculation, tail and all |
