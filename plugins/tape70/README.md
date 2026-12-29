# Tape-70

A tape recorder you play. A sound can't come out backwards before it has gone in, so it works in two steps: record, then play.
The tape holds 60 seconds of stereo. **A project saves the settings, not the tape.**

![Tape-70's panel: two reels and the keys RECORD, PLAY, STOP and SONG](../../demo/tape70.png)

## Record and play

By hand: press **1 RECORD**, play the phrase, then press **2 PLAY**. With REVERSE on it plays from the end. STOP lets the reels
slow down.

In a song, so that every bounce comes out the same:

1. Set RECORD FROM BAR, FOR BARS and PLAY FROM BAR. Playback must start after the recorded bars end.
2. Press **SONG**. The host's position now runs the machine.
3. Start playback or a bounce before the bar it records from, because a reopened project has an empty tape.

- **SPEED** runs from a quarter to four times, and pitch follows it.
- **MOTOR** is how long the reels take to reach speed, stop or turn round, and the pitch bends on the way.
- **WOW** wavers the pitch. **DRIVE** saturates the tape and dulls the treble. At 0 they leave the sound alone.
- **INPUT** and **TAPE** set how much you hear of each. Turn INPUT down to hear only the tape.
- **ECHO** comes after the machine and also repeats the input.

Automate the keys only when a few milliseconds don't matter: a host applies them to the nearest block. SONG is exact to the sample.
Keep the tempo steady across the recorded bars, or bars and tape drift apart. SONG counts bars from the song's start in one time signature,
so a change of signature before the last bar it uses puts it in the wrong place.

## The backwards-reverb gulp

**The backwards-reverb "gulp"** before each note, as in the 1980 Doctor Who bass: one Tape-70 turns the phrase round, a reverb after
it plays fully wet, and a second Tape-70 turns that round again. Set both to SONG and REVERSE with MOTOR, WOW, DRIVE and INPUT at 0. Record a bar or
two more on the second for the reverb's tail, then move the result slightly early against the dry bass.

## Hear it

- [demo/tape70-gulp.m4a](../../demo/tape70-gulp.m4a): a Mono-R82 bass phrase dry, its gulp alone, then both.
- [demo/tape70-motor.m4a](../../demo/tape70-motor.m4a): the phrase, then played from a standing start, turned round and stopped, with echo.

## What differs from the original

It is based on no single machine: a studio reel-to-reel recorder. Its tone was set by ear and measurement, not matched to a real machine.

[How it works, and why](../../notes/tape-machine.md).
