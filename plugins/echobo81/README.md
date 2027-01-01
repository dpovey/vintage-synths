# Echo-Bo81

A short, dark echo in a pedal. It is based on the Boss DM-2 Delay of 1981, in the version built from 1982 on: the sound goes through a model of its one delay chip.

![Echo-Bo81's panel: a magenta pedal with knobs for REPEAT RATE, ECHO, INTENSITY and SYNC in a row at the top, and a foot switch with a red lamp](../../demo/echobo81.png)

[demo/echobo81-guitar.m4a](../../demo/echobo81-guitar.m4a) is an electric guitar, 8 seconds each: chords without the echo and with it; then a lead without it and with it, into an overdriven amplifier.
[demo/echobo81-settings.m4a](../../demo/echobo81-settings.m4a) has a plucked string as it is, with a few echoes 250 ms apart, with one after 90 ms, and with many 120 ms apart; then three chords as they are, and with echoes 280 ms apart.
[demo/echobo81-runaway.m4a](../../demo/echobo81-runaway.m4a) is the string's echo as it runs away by itself while REPEAT RATE goes up and down; at the end INTENSITY lets it die.
Nobody has listened to it yet, neither alone nor beside a real one, and it hasn't been tried in Logic.

## Controls

- **REPEAT RATE:** the time between echoes, from 299 ms at the left to 18 ms at the right, as on the original. Most of the short times are near the right end. Type a number for an exact time. The echoes that are still on their way bend in pitch while you turn it.
- **ECHO:** how loud the echoes are. The dry sound stays as it is.
- **INTENSITY:** how many echoes. Far enough up they no longer die but go on by themselves; [the table](#when-it-runs-away) says from where.
- **SYNC:** sets the time from the song's tempo instead. A note that is too long or too short is halved or doubled until it fits.
- **ON** is the foot switch. Off, the echo ends at once, in about 35 ms, and you hear the dry sound alone.

## Settings to start from

| For | REPEAT RATE | INTENSITY | ECHO |
|---|---|---|---|
| A few echoes | 250 ms | 40 % | 80 % |
| One quick one | 90 ms | 0 | 100 % |
| Many | 120 ms | 50 % | 80 % |
| A thicker sound | 30 ms | 0 | 70 % |
| An echo that runs away | 250 ms | 100 %, then down | 50 % |

## When it runs away

| REPEAT RATE | goes on by itself from this much INTENSITY |
|---|---|
| 18 to 60 ms | 50 % |
| 120 ms | 67 % |
| 200 ms | 76 % |
| 298 ms | 89 % |

**It is loud then:** with ECHO all the way up it settles at about -3 to -10 dBFS, with peaks up to +2.6 dBFS, and up to +4.2 while you play. It gets no louder, however long it goes on. Keep ECHO or your track's fader down, and turn INTENSITY down to stop it; the foot switch stops it too.
**It also starts by itself:** with INTENSITY at 100 % and 120 ms of delay or less, a stopped song, or one just loaded, begins to howl within about 5 seconds, without any sound going in. With longer delays it may wait for the first note.

## Things to know

- **It is one pedal with one input, so left and right are added together.** The dry sound becomes mono too. To keep a stereo track wide, put the plug-in on a send; its dry sound then adds to the track's.
- **Longer delays sound darker,** as the chip then takes fewer samples of the sound. At 299 ms nothing above 3.4 kHz gets through cleanly.
- **The dry sound goes through the pedal as well.** It comes out half a decibel softer, and its treble starts to distort when the track peaks near 0 dBFS.

## What differs from the original

The sound goes through the original's circuit, calculated from its parts.

- The times in milliseconds and SYNC are ours.
- It doesn't hiss, and none of the chip's clock is in the sound.
- The first ones, before serial number 182000, have another delay chip, an MN3005. [Why ours is the later one](../../notes/echo-bo81.md#decisions).
- It uses 4.6 to 5.5 % of one core of an M5 Pro while something plays, up to 9 % for loud noise, and next to nothing at rest.

[Where each value is from, and how well it fits](../../notes/echo-bo81.md).
