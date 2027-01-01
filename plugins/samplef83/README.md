# Sample-F83

Eight voices that play 8-bit samples of 16 KB each, a screen to draw and edit them on with the mouse, and Page R, a pattern sequencer. Based on the Fairlight CMI Series IIx.
Its 36 sounds are calculated and its patches are ours: nothing comes from the original's library.

![Sample-F83's cream case: a large green screen with a sound drawn as a range of hills, above a keyboard](../../demo/samplef83.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/samplef83/), or [hear every patch](../../demo/samplef83-presets.m4a), [in this order](../../patches/README.md#sample-f83-1). Bindings, effects and scripts work [the same in every
synth](../../docs/using.md).

## Use a sample of your own

1. Choose one of the eight sounds with the numbers at the top of the screen.
2. Drop a WAV or AIFF file on the screen, or press LOAD FILE on page 8. On Windows only dropping works.
3. Play. The note, the rate and the silent ends are found for you.

| To | Do this |
|---|---|
| take another part of the file | drag the two marks on page 8; WHOLE FILE goes back |
| put it in tune | set its note on page 8, or TUNE and FINE on page 3 |
| get more treble, or more seconds | set a higher or lower rate on page 8. At the usual 14 kHz a sound lasts 1.2 seconds |
| hold it for as long as a key | turn LOOP on, on page 7, and drag the loop's ends in the picture |
| stop a loop from clicking | BLEND LOOP on page 7 |

- **The file isn't needed again.** The converted sound is saved in the project. Page 8's marks, note and rate need it, so set them before you close the window or load
  another file.
- **Files:** WAV and uncompressed AIFF, 8 to 32 bits, any rate, up to 64 MB. Only the first 30 seconds are read. A damaged file is refused, and the screen says why.
- A loop and a note stored in the file are used.

## The pages

![Page 3: a table of the eight sounds, the list of sounds that come with it, and the voices](../../demo/samplef83-sounds.png)

| Page | What it is for |
|---|---|
| 3 SOUNDS | level, keys, tuning and pan of the eight sounds. Click one of the 36 in the list to put it into the chosen sound |
| 4 HARMONICS | draw how loud one of 32 harmonics is over the whole sound, or how loud all of it is |
| 5 SPECTRUM | draw all harmonics at one of 32 moments |
| 6 DRAW | draw the wave itself, one of 128 segments at a time; the tools work on one segment or on all |
| 7 CONTROL | filter, attack, damping, loop, vibrato and what touch does, for the chosen sound |
| 8 SAMPLE | a file |
| D DISPLAY | the sound as a relief from start to end; bright lines are the voices going through it |
| R COMPOSER | patterns and songs |

![Page 4: the curves of a sound's harmonics](../../demo/samplef83-harmonics.png)

**To make a sound from harmonics,** draw on page 4 or 5 and press COMPUTE. After that you hear what you draw at once. For a sample, press ANALYSE first; COMPUTE then replaces it with a
calculated wave, which loses its noise.

UNDO takes back the last change to a sound, and a second press puts it back.

## Play it

- **KEYBOARD** on page 3: ONE SOUND plays the chosen one on every key. BY KEY plays each sound on the keys FROM and TO give it, several at once where they overlap.
- **High notes are short.** A voice plays its memory faster for a higher note, as the original does: an octave up takes half the time and is brighter. PLAYED: TIMED on page 7 makes every
  key last as long as TIME says.
- **FILTER** 1 to 15; 15 is open. It follows the keyboard in steps of an octave, as the original's does. FILTER BY: KEY on page 3 makes that smooth.
- **DAMPING** is the time a note takes to die after you let go. **SUSTAIN** lets it play to its end instead: use it for drums.
- **SLUR:** a note played while another is held starts inside the loop, without its attack. With GLIDE it slides.
- **Eight voices for everything.** Two sounds on a key take two, and each line of Page R that has notes takes one.

## Page R

![Page R: eight staves with a bar of notes, one for each sound](../../demo/samplef83-composer.png)

A pattern is a bar with a line for each of the eight sounds, one note at a time. There can be 255, linked into a song.

- **It plays when your song plays,** at its tempo and from its place, also when you jump or cycle. PLAY at the top runs it without the song. WITH THE HOST turned off leaves
  only PLAY.
- **Write:** click a staff for a note. Drag up or down for its key, along for its length. LINE UP WITH sets the grid.
- **Record:** press RECORD, start the song and play. Notes go to the chosen sound's line, or with BY KEY to the lines of the sounds that a key plays, over what is there.
- **Copy:** COPY LINE or COPY BAR, go to another line or pattern, PASTE. Choose a pattern by dragging PATTERN.
- **Song:** press SONG. Drag a step up or down to choose its pattern, and set how often it plays. Letters are sections: up to eight steps that a song calls as one.
  Set PLAYS to SONG to hear it.
- **FOLLOW** shows the pattern that plays. It turns off when you open another one meanwhile.

From a shell, `scripts/synth sequence` prints and sets all of it as text, and `scripts/synth sound 2 door.wav` loads a sound.

## Launchkey 61

Faders: the levels of the eight sounds, and volume. Knobs: all filters, then sound 1's filter, attack, damping, first loop segment, loop length and start, and glide speed. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn Page R's PLAY on and off.

## What differs from the original

- **It doesn't read the original's disks or voice files.** We found no public description of their format.
- **Left out:** the disk pages, the composition language, tape synchronisation, and a profile of durations over a sound, for which there is one TIME.
- **Ours:** pan, key ranges, touch on the filter and attack, a filter that follows every key, BLEND LOOP, UNDO, and the size of LEVEL's and touch's steps, damping's curve and the
  vibrato's range, which the manuals don't give.
- The screens are our own drawings in the original's manner.

Rates, filter and memory come from the service manual. One low note recorded from a real unit agrees with the rate and the staircase; nothing else has been compared. Where the numbers come from:
[findings](../../notes/findings.md#sample-f83-based-on-the-fairlight-cmi-series-iix). [How it is built](../../notes/samplef83.md).
