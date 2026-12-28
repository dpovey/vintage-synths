# Synths against recordings of the originals

What recordings of the originals say about our synths, what was corrected, and what no recording could tell. Two sources, for the SH-101 and the Odyssey, don't say outright that they are of hardware or which model. For whoever changes a synth's sound or finds a better recording.
The numbers are findings in [findings.md](findings.md); this page has the overview, the method and the sources. Mono-70, Poly-82, Quad-78, String-74, Chorus-82 and
Ensemble-74 were compared earlier, and only findings.md has theirs.

| Synth | Compared | Agreement | Corrected | Still unknown |
|---|---|---|---|---|
| [Mono-82](#mono-82-and-the-sh-101) | pulse width and its modulation, self-oscillation | pulse width; self-oscillation in one sample of two; its LFO goes faster | nothing | filter slope, envelopes, bass at high resonance |
| [Duo-78](#duo-78-and-the-odyssey) | how steeply the filter falls | four poles, as ours | nothing | waves, envelopes, resonance, ranges |
| [Mono-78](#mono-78-and-the-ms-20) | waves, glide | square, PW range | narrow pulse 12 → 7 %; triangle rounded at one tip; glide in volts, with an even fall | filter slope and peak, envelopes, drift |
| [Bass-81](#bass-81-and-the-tb-303) | square, filter, accents, gate | square's width and tone, filter with and without resonance, accent's height, gate | shortest decay 68 → 90 ms, which is also every accent's | saw, slide, the square at other pitches, how the knobs turn |
| Poly-78, Octa-80, Table-82 | nothing: [only MP3 demos of finished patches](#looked-at-and-not-used) | — | nothing | everything |
| Twin-77, Grid-71 | nothing: [no recording found that we may use](#looked-at-and-not-used) | — | nothing | everything |

The corrections changed 29 renders and no others: all 21 patches of Bass-81 and how it opens, by up to 0.7 LUFS, and on Mono-78 Cellar Kick, Clockwork Thrush, Hollow Reed, Kettle Choir,
Thumb Siren, Alpine Whistle and Yellow Nodder, by up to 0.2. No setting of a patch was changed.

## Method

`scripts/against_recording.py` measures a file in the same way whether it is a recording or a render of ours through the offline host.

- **Waves:** each is divided by a saw recorded through the same path, which takes the filter, the output and the recorder out of both. A pulse's width is where its harmonics vanish.
- **Glides:** the pitch every 5 ms, fitted with a move in hertz and one in semitones.
- **Decays:** where the resonant filter peaks, every half cycle, fitted with an exponential. It reads up to 20 % long: Bass-81's 68 ms as 82, its 90 as 91.
- **Accents:** harmonics 1, 3, 5 and 7 of an accented note against a plain one, at five moments; within 3 % on tones with a known ratio.

`against_recording.py self-test` measures sounds with known settings: widths come back within 0.4 points, heights within 4 %, glide times within 10 %, decays within 15 % (20 % in practice, as above). A synth is corrected only where the difference is clearly
beyond the larger figure and, where there are two recordings or units, beyond the difference between them. No recording is in this repository.

## Mono-82 and the SH-101

The samples are titled "Roland SH-101 synth samples" and come from a magazine's cover disc. The page doesn't say outright that they are of a hardware unit, and gives no settings.

| | SH-101 | Mono-82 |
|---|---|---|
| Pulse width as its modulation goes from end to end (FX 36, 149 Hz) | 51 to 4.3 % | 50 to 4.9 % |
| Fastest LFO heard | 39.6 Hz | 30 Hz, the manual's figure |
| Self-oscillation, 3rd harmonic below the 1st | −57 dB at 579 Hz (FX 30), −41 at 289 Hz (FX 20) | −57 dB at any pitch |

The LFO stays: one recording against the manual isn't enough to change it. Nor is one of two samples enough to make the filter's own tone less clean.

## Duo-78 and the Odyssey

Two collections, which don't say which model they sampled, hold finished patches: two oscillators, often synced, through a moving filter. The one thing that can be read
without knowing the settings is how steeply the filter falls above its cutoff: 24 to 30 dB an octave in both, a wave's own fall included. That is a four-pole filter, as in Duo-78 and the Odysseys
after the first, and not the first one's two-pole. A four-pole fit is off by 0.4 to 0.6 dB. Releases steepen towards their end in one collection, at every pitch alike, which may be a fade its makers added.

## Mono-78 and the MS-20

The unit is a 1978 MS-20 that its owner calls "fully working and calibrated". The page also has an MS-20 mini of 2013, recorded the same way; the module demos are MP3s of the same 1978 unit.

| | MS-20 | MS-20 mini | Mono-78 before | Mono-78 now |
|---|---|---|---|---|
| Narrow pulse at 131 Hz | 7.25 % | not recorded | 12.0 % | 7.0 % |
| Triangle, harmonics 2 to 5 against the 1st, at 131 Hz (the mini's at 65 Hz) | −25, −22, −32, −33 dB | −23, −23, −31, −35 dB | none, −19, none, −28 dB | −26, −22, −31, −33 dB |
| Glide down from 460 to 69 Hz at 16' | even to 124 Hz above, then settles; time constant 0.49 s | not recorded | an exponential in semitones, 0.44 s | even to 125 Hz above, then settles; 0.44 s |

## Bass-81 and the TB-303

One channel of a comparison is a real TB-303 (the other is a TT-303 clone, not used), playing C at 130 BPM as a square while its owner turns knobs. Only Bass-81's CUT OFF FREQ, RESONANCE, ENV MOD, DECAY and ACCENT were fitted.

| | TB-303 | Bass-81 before | Bass-81 now |
|---|---|---|---|
| Square's width at 64.7 Hz | 47.6 % | 48.1 % | the same |
| Accent over a plain note, at its start | 7.8 dB | up to 11, by the knob | the same |
| Loudness of an accent, a plain note being 1, after 45, 75, 105 and 135 ms | 2.1, 1.8, 1.6, 1.4 | 2.4, 1.8, 1.4, 1.1 | 2.4, 1.9, 1.6, 1.3 |
| Shortest decay | 100 to 120 ms from an accent's loudness; service notes 80 | 68 ms | 90 ms |

The recording alone would ask for more than 90 ms. It is one unit, 45 years old, so the correction stops between it and the service notes.

## Looked at and not used

- **Prophet-5 and OB-Xa** (Poly-78, Octa-80): [siliconbreakdown.com's demos](https://siliconbreakdown.com/prophet-5) ([OB-Xa](https://siliconbreakdown.com/ob-xa)) are low-rate MP3s of finished patches, with no settings or revision.
- **PPG Wave** (Table-82): the demos of the [2.0](https://archive.org/details/ppg_wave_2_0_demos) and [2.2](https://archive.org/details/ppg_wave_2_2_demos) are MP3s of finished sounds, with no settings.
- **CS-80** (Twin-77): sets of its raw waves and presets exist on Freesound, which needs an account, and on a Yamaha Facebook page. With an account, the Freesound set is the best next step.
- **EMS Synthi and VCS3** (Grid-71): one set's site is gone, one is sold, and Freesound's needs an account.
- **Odyssey**: [polynominal.com's demos](https://www.polynominal.com/site/studio/gear/synth/Arp_odyssey/index.html) contradict themselves about the model.
- **Left out for their source:** packs that don't name the instrument, or that sample software.

## Sources

Downloaded on 29 December 2026 without an account. "SHA-256" is the first 16 digits.

| Recording | From | Terms | Files used, SHA-256 |
|---|---|---|---|
| MS-20 and MS-20 mini, uncompressed | [polynominal.com, MS-20 against mini](https://www.polynominal.com/Korg-mini-ms-20/korg-ms-20-vs-mini.htm) | its owner's copyright | `trims20.wav` 177a0db5cc152bd7, `sawms20.wav` 5b751be9fed122cb, `trimini.wav` 733a0bee67ecab0d, `sawmini.wav` 1775589ba1e3acc7 |
| MS-20 module by module, MP3 | [polynominal.com, MS-20](https://www.polynominal.com/site/studio/gear/synth/korg_ms20/index.html) | its owner's copyright | `XP-osc1waves.mp3` 0700a26f301761a5, `XP-osc2-waves.mp3` dd475a6bd93e1405, `xp-portamento.mp3` 266809b700e8bcfd |
| TB-303 beside a TT-303, MP3 | [polynominal.com, TT-303](https://www.polynominal.com/Cyclone-Analogic-TT303-Bass-Bot.html/index.html) | its owner's copyright | `vs-accent.mp3` cf93a1ab571e1ce7, `vs-resonance.mp3` 5dee5635e986e04f |
| SH-101 samples, 24-bit | [MusicRadar, 123 SH-101 samples](https://www.musicradar.com/news/tech/sampleradar-123-free-roland-sh-101-synth-samples-529084) | free to use in music, not to pass on | `SH101 FX 20.wav` a547095e971a3671, `SH101 FX 30.wav` db1e83aa0ea6d12a, `SH101 FX 36.wav` f9e5e33e9a203a5e |
| Odyssey samples | [MusicRadar, 976 classic synth samples](https://www.musicradar.com/news/tech/sampleradar-976-free-classic-synth-samples-225241) | free to use in music, not to pass on | `Arp B A3.wav` de57229b77b742bc, `Arp B D3.wav` 02cdf1874972d091, `Arp B F3.wav` 2ad0655e1ff9d053 |
| Odyssey single notes | [archive.org, ArpOdysseySamples](https://archive.org/details/ArpOdysseySamples) | none stated | `ODY-BS03.WAV` 10e3f0d4b62c27cc |
