# Chorus-R79

A studio chorus with four buttons and no knobs, for any track: it makes a sound wider and hardly seems to move it. It is based on the Roland Dimension D (SDD-320) of 1979. Each side has its own short delay. While one bends the pitch up the other bends it down, and each side is also heard on the other.

![Chorus-R79's panel: steel with wooden ends, five push buttons in a row marked OFF and 1 to 4, and two more, STEREO and MONO](../../demo/chorusr79.png)

[demo/chorusr79-guitar.m4a](../../demo/chorusr79-guitar.m4a) is an electric guitar through an amplifier, 8 seconds each: clean chords without the chorus and with button 3; then an overdriven lead without it and with button 4.
[demo/chorusr79-settings.m4a](../../demo/chorusr79-settings.m4a) has three synth chords as they are, with each of the four buttons, and with 2 and 4 together.
Nobody has compared it by ear with a real one, and it hasn't been tried in Logic yet.

## Controls

The buttons are MODE in your music software:

| MODE | Goes round once in | How far the delays move | |
|---|---|---|---|
| 1 | 3.8 s | 8.7 to 12 ms | long and slow |
| 2 | 3.8 s | 5 to 10 ms | the furthest |
| 3 | 1.8 s | 6 to 9.1 ms | quicker |
| 4 | 1.8 s | 6 to 9.1 ms | the widest: as 3, and each side takes away more of its own delayed sound |

- **Several buttons at once:** hold Shift and click. On the original you press them together. Two pairs give new sounds: 1+4 and 2+4 move as 1 or 2 and are as wide as 4. In any other set the lowest button counts.
- **OFF:** the sound goes through unchanged. It is about 2 dB louder than with a button in, as on the original.
- **STEREO / MONO:** with MONO both sides hear half the left input and half the right one, and the output is still stereo. Take it for a sound that is on one side only. That sound goes in 6 dB quieter, so turn it up before.

**Things to know:**

- **On one loudspeaker** the left and right delays' pitch nearly cancels, so chords and whole mixes waver in pitch far less than with a plain chorus. A single held note still wavers, mostly about half as much as with a plain one.
- **How loud:** full scale is the loudest that the original is made for, +14 dBm, and it takes that cleanly. Its usual level, +4 dBm, is 10 dB below.
- **Low notes** get some distortion in the delayed sound at any level, as in the original's circuit: 5 % at 110 Hz.
- **There is no level knob,** as on the original.

## What differs from the original

The sound goes through the original's circuit, calculated from its parts, with models of its two delay chips and of the chips that squeeze the sound before them and stretch it again after.

- It doesn't hiss. The original does, very little.
- MONO adds both sides. The original takes the right input alone.
- The output meter, the remote control for a foot switch and the balanced sockets are left out.
- It uses 4 to 5 % of one core of an M5 Pro while something plays, and up to 10 % with loud noise.

[Where each value is from, and how well it fits](../../notes/chorus-r79.md).
