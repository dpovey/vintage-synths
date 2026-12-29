# Sample-F83: the Fairlight CMI Series IIx

For whoever changes [Sample-F83](../plugins/samplef83/README.md) or the sample code. [Interactive diagram](samplef83-flow.html): each part beside the nearest one in our other synths (download it and open it in a browser).
What the original did, by source, and what is only our choice is in [the findings](findings.md#sample-f83-based-on-the-fairlight-cmi-series-iix).

## Targets, set before the engine was written

| What | Target | Measured |
|---|---|---|
| Pitch, against the original's own grid of pitches | within 0.1 cent; the grid itself is up to 0.9 cents off equal temperament | 0.01 cent |
| What our sampling rate adds to a voice (folding), below 20 kHz | 75 dB under the voice | 94 dB at 44.1 kHz, 99 at 48, 101 at 96 |
| The filter's -3 dB point, against the service manual's graph | within 0.5 dB at that frequency | 0.15 dB |
| Eight voices, engine only, at 48 kHz on an M5 Pro | 3 % of a core | 0.95 %, 1.9 % in the highest octaves |
| Memory of an instance over that of our other synths | 2 MB | 0.5 to 1.9 MB |
| Saved state with eight full sounds | 200 KB | 186 KB with noise, 243 bytes empty |
| Loading a file of 10 s at 96 kHz | 1 s, never on the audio thread | 31 ms, on a thread of its own |
| Page R's notes, against their place in the song | none was set | 1.5 samples |
| Patches | as [all of ours](levels.md): -15.5 to -19.5 LUFS, peaks under -1.5 dBTP | -17.1 to -20.3 LUFS, -2.1 dBTP. The quietest, Kitchen Orchestra, is held back by its peaks |

## Decisions

| Question | Decision | Why, and what it costs |
|---|---|---|
| How does a note get its pitch? | Each voice reads its memory at a rate of its own, on the original's grid of 1,024 steps an octave | A sound gets shorter, brighter and less grainy as it goes up. That is the instrument |
| Which false tones belong? | The images of the memory's own rate, which the filter only partly removes. What our sampling rate would add is taken out | Each step of the staircase is drawn without the parts above our range (`Stairs` in `synth-dsp`) |
| How does the filter follow the key? | By the octave, as the original's pitch register does. BY KEY in FILTER BY makes it smooth | Two keys on either side of an octave's edge can differ in tone |
| Where are the samples kept? | In the project, whole | The files aren't needed again. A project can grow by 186 KB |
| How do panel and engine share them? | A bank of atomic cells, copied by the engine between runs of 32 samples | A sound that is drawn on is heard at once, and nothing waits for anything |
| Can harmonics of a recording be edited? | Yes, after ANALYSE; COMPUTE then replaces its wave | A calculated wave has one cycle in a segment and loses the recording's phases and noise |
| Can it read the original's disks? | No | We found no public description of the disks' or voice files' bytes |
| Which sounds come with it? | 36 that we calculate, none recorded | The rights to the original's library are unclear |
| What does Page R play? | Eight lines of one note each: line 1 plays sound 1 on card 1, and so on | Keys take the cards of lines without notes in the pattern first. A pattern is one bar, as in the original |
| What does it follow? | The host's tempo and place in the song, found afresh for every tick; alone it runs from its start at the host's tempo | It can start anywhere, jump and cycle. SPEED and the original's tape sync aren't needed |
| Left out | Mode 1's profile of durations, voices with settings of their own, the disk pages, the composition language | One TIME for a sound does what the first is mostly used for. The rest needs more than one instrument in the host |

## The screen

Pages have the original's numbers. The mouse is the light pen.

| Page | For |
|---|---|
| 3 SOUNDS | the eight sounds, their keys, tuning, levels and pan; the sounds that come with it; what the voices play |
| 4 HARMONICS | one harmonic's loudness at 32 times, or that of the whole sound |
| 5 SPECTRUM | all 32 harmonics at one time |
| 6 DRAW | the 128 samples of a segment, and tools for one segment or all |
| 7 CONTROL | loop, filter, envelope, vibrato and touch of one sound |
| 8 SAMPLE | a file: the part to take, its note and its rate |
| D DISPLAY | the whole sound as a relief, with the voices moving through it |
| R COMPOSER | patterns on eight staves, and the song editor: which patterns and sections play when |

`crates/synth-panel/src/monitor.rs` has what they do and `draw/monitor.rs` how they look. Moving parts are looked at 25 times a second and no more.

## Page R

| Part | How |
|---|---|
| Pattern | up to 255, each a bar of 48 slots or fewer, with a time of its own up to 8/4 |
| Slot | 1/12 of a beat; 1/24 in a bar up to a half note, 1/6 in one longer than a whole note, as in the original |
| Note | key, velocity 1 to 8, length 0 to 48 slots. The next note on the line ends it; a long one goes on into the next pattern |
| Song | up to 255 steps, each a pattern or a section, 1 to 127 times or for ever |
| Section | A to Z, eight steps each, which may play other sections but not itself |
| Recording | keys go into the pattern that plays, on the nearest line of the grid, over what is there |
| The page | shows the pattern that plays. Opening another one while the song goes on turns FOLLOW off, so that edits go where the page is |

A tick is 1/24 of a beat. For each one the engine finds the pattern and its place in the song from the position alone (`Composer::at`), so nothing is counted that could drift.
`crates/synth-surface/src/composer.rs` has the memory and its text in a project, `plugins/samplef83/src/page_r.rs` the player.
Not taken over: comments, commands typed for a range of patterns, and files of songs, which the project replaces.

## Files

`crates/synth-samples` reads, converts, calculates and saves. It knows nothing of the plug-in, and reading stops at the first length or number that isn't true.

- **Reading:** WAV and AIFF, also AIFC without compression: 8 to 32 bits, whole numbers or floating point. A file over 64 MB is refused; of a long one the first 30 seconds count. Loop and note are taken from the file if it has them.
- **Converting:** the ends 48 dB under the peak come off. The rate is as near 14,080 Hz as lets whole cycles fit a segment, and higher or lower for a short or long sound, between 2,100 and 30,200 Hz; the lowest and highest notes, where no whole number of cycles gives such a rate, go beyond.
- **Text in a project:** `S1:` and base64 of the deflated sounds. Waves are saved as differences between neighbours, which halves most of them.
