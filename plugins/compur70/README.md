# Comp-Ur70

A limiter that turns loud sounds down within a tenth of a millisecond, for drums, voices, basses and whole tracks. It is based on the UREI 1176LN of 1970, where one transistor turns the sound down, and where pressing all four ratio buttons in at once became a sound of its own.

![Comp-Ur70's panel: a black plate with large INPUT and OUTPUT knobs, small ATTACK and RELEASE knobs, four ratio buttons, a lit needle meter and its buttons](../../demo/compur70.png)

[demo/compur70-settings.m4a](../../demo/compur70-settings.m4a) has a drum pattern as it is, at 4:1, and with all buttons in; then a voice as it is and at 4:1. The parts are about as loud as each other.
Not tried in Logic yet.

## Start here

1. Turn **INPUT** up until the needle falls by 4 to 8 dB in the loud parts.
2. Turn **OUTPUT** until it is as loud as before. The red OFF button lets you compare.
3. Move **ATTACK** and **RELEASE** by ear. To the right is faster, on both.

## Controls

- **INPUT** is also the threshold: the louder the sound goes in, the more is turned down. Its marks are the dB that it takes away.
- **OUTPUT** comes after it and changes only the loudness.
- **ATTACK:** from 3 (slower) to 7 (faster), all of them fast: a jump is most of the way down within 0.1 to 2.4 ms. To let a drum's first stroke through, turn it to the left. All the way to the left, at OFF, nothing is turned down, and the sound only gets the amplifiers.
- **RELEASE:** from 1 (about a second) to 7 (a twentieth of a second).
- **RATIO:** how firmly it holds. 4 is a compressor, 20 a limiter. A higher ratio also starts later, at a louder level.
- **ALL** presses all four buttons in. It starts later still, clamps down harder, and distorts bass most.
- **METER:** GR shows by how much the sound is turned down, from 0 leftwards. +8 and +4 show how loud it comes out; 0 is then −14 or −18 dB in your music software.
- **OFF:** pressed in, the sound goes through unchanged. Press it again to switch on.
- **STEREO:** LINK turns both sides down together, so that the stereo picture stays still. APART makes two units of it.

**Things to know:**

- **Fast settings bend the bass.** With RELEASE near 7 the gain follows the waves of a low note themselves, most of all with ALL. Turn RELEASE to the left if you don't want that.
- **How fast it lets go depends on what came before.** After a long loud passage it takes longer than after one stroke.
- **Changing RATIO during a sound can jump.** From 20 to 4 a steady tone gets up to 11 dB louder for about a third of a second, as in the original circuit. Change it in a pause.
- **It adds up to 46 dB.** With INPUT and OUTPUT far to the right it gets loud.

## What differs from the original

- It is calculated from the maker's drawing of revision D. It agrees with a circuit simulator to within 0.1 dB in how far it turns a tone down.
- It begins to turn down 4 to 5 dB higher than the manual prints, −25 dBm for 4:1 instead of −30. That manual is for a later revision, and says that the threshold was lowered by 6 dB before it.
- Against [recordings of a real one](https://zenodo.org/records/10798151), a later unit to nearly the same circuit, with all buttons in and both times at their slowest: in four passages of guitar and bass the loudness moves alike within 0.7 to 1 dB. On bass the real one is dirtier: around 1 kHz it has 2 to 4 dB more. No recordings of other settings were found.
- The transistor that turns the sound down was picked by hand at the factory. Ours has the numbers that give the curves printed in the manual. Real units differ.
- The original has no ALL button: one pressed all four at once. Two units were linked by an adapter at the back.
- It doesn't hum or hiss, and its transformers don't distort in the bass.
- Driven far into clipping, above full scale, it comes out up to 3.6 dB softer than the circuit would.
- **Don't mix it with the dry sound at 44.1 or 48 kHz:** it comes out about 4 samples late, 0.09 ms, and your music software isn't told. Half and half, 5 kHz drops by 14 dB at 48 kHz and by 23 at 44.1, while 1 kHz and 10 kHz stay. At 96 kHz nothing is lost.
- How loud a sound the original gets is up to the studio. Ours takes −18 dB in your music software as its usual level, +4 dBu.
- It takes 4 to 6 % of one core of an M5 Pro for music in stereo at 48 or 96 kHz, and 9 to 16 % for loud noise.

[Where each value is from, and how well it fits](../../notes/comp-ur70.md).
