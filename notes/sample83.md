# Sample-83: the Fairlight CMI Series IIx

For whoever changes Sample-83 or the sample code. It is being built in stages and is not in the app yet. [Interactive diagram](sample83-flow.html): each part beside the nearest one in our other synths (download it and open it in a browser).
What the original did, by source, and what is only our choice is in [the findings](findings.md#sample-83-based-on-the-fairlight-cmi-series-iix).

## Targets, set before the engine was written

| What | Target |
|---|---|
| Pitch, against the original's own grid of pitches | within 0.1 cent; the grid itself is up to 0.9 cents off equal temperament |
| What our sampling rate adds to a voice (folding), below 20 kHz | 75 dB under the voice |
| The filter's -3 dB point, against the service manual's graph | within 0.5 dB at that frequency |
| Eight voices, engine only, at 48 kHz on an M5 Pro | 3 % of a core |
| Memory of an instance over that of our other synths | 2 MB |
| Saved state with eight full sounds | 200 KB |
| Loading a file of 10 s at 96 kHz | 1 s, never on the audio thread |
| Patches | as [all of ours](levels.md): -15.5 to -19.5 LUFS, peaks under -1.5 dBTP |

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

`crates/synth-panel/src/monitor.rs` has what they do and `draw/monitor.rs` how they look. Moving parts are looked at 25 times a second and no more.

## Files

`crates/synth-samples` reads, converts, calculates and saves. It knows nothing of the plug-in, and reading stops at the first length or number that isn't true.

- **Reading:** WAV and AIFF, also AIFC without compression: 8 to 32 bits, whole numbers or floating point. A file over 64 MB is refused; of a long one the first 30 seconds count. Loop and note are taken from the file if it has them.
- **Converting:** the ends 48 dB under the peak come off. The rate is as near 14,080 Hz as lets whole cycles fit a segment, and higher or lower for a short or long sound, between 2,100 and 30,200 Hz.
- **Text in a project:** `S1:` and base64 of the deflated sounds. Waves are saved as differences between neighbours, which halves most of them.
