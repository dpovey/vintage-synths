# Phase-Mx75

A phaser with one knob, milder and cleaner than [Phase-Mx74](../phasemx74/README.md): one notch moves up and down through the sound, where that one has two. It is based on the MXR Phase 45, the Phase 90's small brother of the mid-1970s.

![Phase-Mx75's panel: a light orange steel box with one knob and a foot switch](../../demo/phasemx75.png)

[demo/phasemx75-guitar.m4a](../../demo/phasemx75-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with it at 0.6 Hz; then an overdriven lead the same way. The amplifier comes after the pedal.
[demo/phasemx75-settings.m4a](../../demo/phasemx75-settings.m4a) has a plucked string as it is, at 0.6 Hz and at 4 Hz; then three chords as they are, at 0.2 Hz and at 0.6 Hz.
Not tried in Logic yet.

## Controls

- **SPEED** goes from one turn in 7 seconds to nearly 8 a second. The faster it turns, the less far the notch moves, as on the original.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**Things to know:**

- **It works in the lower middle.** The notch moves between about 170 Hz and 1.5 kHz. Guitars, electric pianos and organs show it; hi-hats hardly do.
- **For a stronger sweep** use [Phase-Mx74](../phasemx74/README.md), or two of these in a row.
- **It bends loud sounds much less than Phase-Mx74 does.** The original's circuit has parts that cancel most of it.

## What differs from the original

The sound and the sweep both come from the original's circuit, calculated part by part. Units differ from each other: their transistors vary, and a small trimmer inside sets how low the sweep goes. We set both by recordings of one real pedal, built in 1980, from [EGFxSet](https://egfxset.github.io/) (Pedroza, Meza-de la Rosa, Roman and others, 2022; CC BY 4.0). Eight guitar notes recorded through it differ from ours by 0.6 to 1.7 dB on average; five of the eight set it.

- Those recordings have one speed and no word on how loud the guitar was, so other speeds and the way loud sounds bend rest on the circuit alone.
- Ours is stereo, with both sides in the same sweep. The original is mono.
- It doesn't hiss, and it doesn't tick when the sweep turns round, as the original can.
- The original has no lamp.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- Switched off, the sweep goes back to where it starts. While the plug-in is on it goes on through rests, as the original's does, unless your music software stops a plug-in that has nothing to play.
- It takes about 1.5 % of one core of an M5 Pro for a guitar, and up to 2.5 % for loud noise.

[Where each value is from, and how well it fits](../../notes/phase-mx75.md).
