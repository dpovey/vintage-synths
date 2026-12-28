# Synths against recordings of the originals

What recordings of real units say about our synths, what was corrected, and what no recording could tell. For whoever changes a synth's sound or finds a better recording.
The numbers are findings in [findings.md](findings.md); this page has the overview, the method and the sources. Mono-70, Poly-82, Quad-78, String-74, Chorus-82 and
Ensemble-74 were compared earlier, and only findings.md has theirs.

| Synth | Compared | Agreement | Corrected | Still unknown |
|---|---|---|---|---|
| [Mono-78](#mono-78-and-the-ms-20) | waves, glide | square, PW range | narrow pulse 12 → 7 %; triangle rounded at one tip; glide in volts, with an even fall | filter slope and peak, envelopes, drift |
| [Bass-81](#bass-81-and-the-tb-303) | square, filter, accents, gate | square's width and tone, filter with and without resonance, accent's height, gate | shortest decay 68 → 90 ms, which is also every accent's | saw, slide, the square at other pitches, how the knobs turn |

## Method

`scripts/against_recording.py` measures a file in the same way whether it is a recording or a render of ours through the offline host.

- **Waves:** each is divided by a saw recorded through the same path, which takes the filter, the output and the recorder out of both. A pulse's width is where its harmonics vanish.
- **Glides:** the pitch every 5 ms, fitted with a move in hertz and one in semitones.
- **Decays:** where the resonant filter peaks, every half cycle, fitted with an exponential. It reads a synthetic decay within 15 %, and Bass-81's 68 ms as 82 and 90 as 91.

`against_recording.py self-test` measures sounds with known settings: widths come back within 0.4 points, heights within 4 % and times within 10 %. A synth is corrected only where the difference is clearly
beyond that and, where there are two recordings or units, beyond the difference between them. No recording is in this repository.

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
| Loudness of an accent, a plain note being 1, after 20, 74 and 136 ms | 2.5, 1.8, 1.3 | 2.9, 1.6, 1.0 | not measured the same way |
| Shortest decay | 100 to 120 ms from an accent's loudness; service notes 87 | 68 ms | 90 ms |

The recording alone would ask for more than 90 ms. It is one unit, 45 years old, so the correction stops between it and the service notes.

## Sources

Downloaded on 29 December 2026 without an account. "SHA-256" is the first 16 digits.

| Recording | From | Terms | Files used, SHA-256 |
|---|---|---|---|
| MS-20 and MS-20 mini, uncompressed | [polynominal.com, MS-20 against mini](https://www.polynominal.com/Korg-mini-ms-20/korg-ms-20-vs-mini.htm) | its owner's copyright | `trims20.wav` 177a0db5cc152bd7, `sawms20.wav` 5b751be9fed122cb, `trimini.wav` 733a0bee67ecab0d, `sawmini.wav` 1775589ba1e3acc7 |
| MS-20 module by module, MP3 | [polynominal.com, MS-20](https://www.polynominal.com/site/studio/gear/synth/korg_ms20/index.html) | its owner's copyright | `XP-osc1waves.mp3` 0700a26f301761a5, `XP-osc2-waves.mp3` dd475a6bd93e1405, `xp-portamento.mp3` 266809b700e8bcfd |
| TB-303 beside a TT-303, MP3 | [polynominal.com, TT-303](https://www.polynominal.com/Cyclone-Analogic-TT303-Bass-Bot.html/index.html) | its owner's copyright | `vs-accent.mp3` cf93a1ab571e1ce7, `vs-resonance.mp3` 5dee5635e986e04f |
