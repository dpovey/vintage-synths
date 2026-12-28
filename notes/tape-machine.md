# Tape-70: a tape recorder you play

An effect plug-in that records a phrase, then plays it backwards or at any speed. It is for the tape work in the 1980 Doctor Who theme: the
backwards-reverb "gulp" in the bass, the machine still running up to speed, and loops through echo
([study](doctor-who-theme.md), F-14 and F-15 in [findings.md](findings.md)). Built on 29 Dec 2026; how to use it is in the
[README](../README.md#tape-70). Diagram: [tape-machine-flow.html](tape-machine-flow.html); select a box for what was there before and what
Tape-70 does.

## Record, then play

A sound can't come out backwards before it has gone in, so the machine works in two steps, numbered on the panel: 1 RECORD, 2 PLAY. There are two ways
to run it.

- **By hand.** RECORD starts a new take, PLAY plays it from its start (from its end if REVERSE is on), STOP lets the reels slow down. The keys
  can be automated, but a host applies that to the nearest block, so use SONG when timing matters.
- **SONG.** The host's transport runs the machine: record from this bar, for this many bars, play from that bar. The place on the tape
  follows from the song's position, so a bounce is the same every time and playing from the middle picks up where the tape would be.

## Decisions

| Question | Choice | Why |
|---|---|---|
| How long can it record? | 60 s of stereo at any sample rate | 23 MB at 48 kHz, 92 MB at 192 kHz, set aside when the plug-in starts. Four bars at 60 bpm take 16 s |
| What does a project save? | the settings, not the audio | A minute of stereo is 23 MB in every save and undo step. In SONG the tape records itself again on each pass, so start a bounce before the record bar |
| What empties the tape? | a new take from its start, or a new sample rate | The host's stop and start leave it alone, so a phrase recorded by hand can be used in the song |
| How does the motor move? | one curve: 98 % of the way after the time on the MOTOR knob, through zero when it turns round | It has a formula, so the place on the tape can be worked out for any moment without playing up to it |
| Which speeds? | a quarter to four times, two octaves either way | Below that the sound is mostly gone; above it the 60 s are over fast |
| What is the tape's sound? | WOW, and DRIVE for saturation and a duller top | Both our own, set by ear and by measurement, not matched to a machine. At 0 they leave the sound alone |
| Is there hiss? | no | It would be in every bounce and stop nothing from sounding |
| Where is the echo? | after the machine, on everything it puts out | The study's swirl is a loop through echo. It is the same echo every synth has |
| What is heard of the input? | the INPUT knob, next to TAPE | 0 for a machine inside a chain, 100 % to hear the phrase and then its reverse |

## Measured

Numbers are F-148 and the assumptions F-149 in [findings.md](findings.md).

- Backwards twice gives the phrase back to within 0.00075 of full scale, and starting in the middle is the same to within a millionth.
- It uses under 1 % of one core at any setting.
- The gulp in `demo/tape70-gulp.m4a`, made by `scripts/effect_demos.sh`, swells up to each note and stops just before it.

## What could go wrong

| Risk | What we do |
|---|---|
| A jump on the tape clicks: a start, a cycle, the seam of a loop | the step is taken out and let back in over 3 ms; the seam is a 3 ms crossfade with what came before the phrase |
| Fast playback folds treble back down | the reader's filter falls with the speed |
| The sound depends on the host's block size | every event is placed on its sample; tests compare blocks of 1 to 1024 |
| A host puts the plug-in to sleep between the phrase and its reverse | it reports an endless tail while it has something to play or wait for |
| The audio thread allocates | the tape is made and touched when the plug-in starts; a test counts allocations |

Not covered: use in Logic itself, tempo changes inside the recorded bars (each pass still records and plays, but bars and tape drift apart), a change of time signature
before or inside the bars used (an Audio Unit host doesn't number its bars, so they are counted from the song's start in the signature of the moment),
and varispeed while
recording.
