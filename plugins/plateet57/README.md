# Plate-Et57

A plate reverb: dense from the first moment, smooth, and bright at its start. It is based on the EMT 140, a steel sheet of two square metres in a box, which studios used from 1957 on.

![Plate-Et57's panel: a window in which the damper stands beside the plate, a large DECAY knob with a scale in seconds, two small knobs, and two rows of keys](../../demo/plateet57.png)

[demo/plateet57-settings.m4a](../../demo/plateet57-settings.m4a), 6.6 seconds each: a plucked string as it is, at 2 s with BRIGHT and with DARK; three chords as they are, at 1 s and at 4.5 s; then only the reverb, at 2.5 s.
[demo/plateet57-low-and-backwards.m4a](../../demo/plateet57-low-and-backwards.m4a), 6 seconds each: a bass phrase as it is, with the plate at 2.5 s, and with BASS CUT at 3; then a note turned round, as it is and into the plate.
Not tried in Logic yet.

## Controls

- **DECAY** is how long a sound of 500 Hz takes to fall by 60 dB, from 0.8 to 4.5 seconds. As on the original, it moves a damper to and from the plate, which shortens the bass more than the treble. You can move it while the plate sounds.
- **PRE-DELAY** is how much later the reverb comes, up to 250 ms.
- **MIX** goes from the sound as it came to the reverb alone. On a send, set it to 100 %.
- **BASS CUT** takes bass out of what goes into the plate: 6, 11 or 16 dB at 50 Hz.
- **PLATE** is which one. BRIGHT follows the curves that EMT printed. DARK follows recordings of a used one, whose treble dies away sooner: at 4 kHz in 1.3 seconds instead of 2.2, with DECAY at 2.

## Settings to start from

| For | DECAY | PRE-DELAY | BASS CUT | PLATE | MIX |
|---|---|---|---|---|---|
| a voice or a lead | 2.0 s | 40 ms | 1 | BRIGHT | 25 % |
| a snare drum | 1.0 s | 0 | 2 | BRIGHT | 30 % |
| a low bass that stays clear | 2.5 s | 40 ms | 3 | BRIGHT | 20 % |
| a send with a used plate's darker sound | 2.5 s | 0 | 0 | DARK | 100 % |
| a long, slow pad | 4.5 s | 0 | 1 | DARK | 50 % |
| a note played backwards, swelling into its tail | 2.5 s | 0 | 0 | BRIGHT | 50 to 100 % |

**Things to know:**

- **With DARK the longest is 3.9 seconds,** whatever DECAY says above that: the damper is then as far away as it goes.
- **Low sounds ring longest with the damper far away:** at 4.5 s, 100 Hz takes 11 and 40 Hz 23. Use BASS CUT there. A bounce waits for them: it may be up to 32 seconds longer than the song.
- **Some low notes are louder than others.** A real plate has few resonances down there too. Held at a DECAY of 4.5 s, 41 Hz comes back almost as loud as it went in, and 49 Hz 30 dB quieter.
- **The reverb gets louder as DECAY goes up:** with pink noise by about 5 dB from 1 to 4 seconds. At 2 seconds and MIX at 100 % it is about 1.4 dB quieter than what goes in.
- **Left and right go in as one,** as on the original, and come back as two different sides.

## What differs from the original

- It has been compared with EMT's printed curves, and its decay with recordings of one real unit. Nobody has compared the two by ear.
- It doesn't distort or hiss. EMT promised less than 1 % of distortion.
- Its amplifier is the valve one. The later transistor amplifier, with its compressor, is left out.
- The original has no pre-delay and no mix: studios used a tape machine and the mixing desk.
- It takes 3 to 4 % of one core of an M5 Pro at 48 kHz, 4 to 6 % at 96 kHz and 8 to 11 % at 192. At 192 kHz with a buffer of 32 samples don't put more than two on one track: four on one core can take three quarters of a buffer's time and sometimes all of it.

[Where it all comes from, and how well it fits](../../notes/plate-et57.md).
