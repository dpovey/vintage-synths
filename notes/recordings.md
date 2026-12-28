# Synths against recordings of the originals

What recordings of real units say about our synths, what was corrected, and what no recording could tell. For whoever changes a synth's sound or finds a better recording.
The numbers are findings in [findings.md](findings.md); this page has the overview, the method and the sources. Mono-70, Poly-82, Quad-78, String-74, Chorus-82 and
Ensemble-74 were compared earlier, and only findings.md has theirs.

| Synth | Compared | Agreement | Corrected | Still unknown |
|---|---|---|---|---|
| [Mono-78](#mono-78-and-the-ms-20) | waves, glide | square, PW range | narrow pulse 12 → 7 %; triangle rounded at one tip; glide in volts, with an even fall | filter slope and peak, envelopes, drift |

## Method

`scripts/against_recording.py` measures a file in the same way whether it is a recording or a render of ours through the offline host.

- **Waves:** each is divided by a saw recorded through the same path, which takes the filter, the output and the recorder out of both. A pulse's width is where its harmonics vanish.
- **Glides:** the pitch every 5 ms, fitted with a move in hertz and one in semitones.

`against_recording.py self-test` measures sounds with known settings: widths come back within 0.4 points, heights within 4 % and times within 10 %. A synth is corrected only where the difference is clearly
beyond that and, where there are two recordings or units, beyond the difference between them. No recording is in this repository.

## Mono-78 and the MS-20

The unit is a 1978 MS-20 that its owner calls "fully working and calibrated". The page also has an MS-20 mini of 2013, recorded the same way; the module demos are MP3s of the same 1978 unit.

| | MS-20 | MS-20 mini | Mono-78 before | Mono-78 now |
|---|---|---|---|---|
| Narrow pulse at 131 Hz | 7.25 % | not recorded | 12.0 % | 7.0 % |
| Triangle, harmonics 2 to 5 against the 1st, at 131 Hz (the mini's at 65 Hz) | −25, −22, −32, −33 dB | −23, −23, −31, −35 dB | none, −19, none, −28 dB | −26, −22, −31, −33 dB |
| Glide down from 460 to 69 Hz at 16' | even to 124 Hz above, then settles; time constant 0.49 s | not recorded | an exponential in semitones, 0.44 s | even to 125 Hz above, then settles; 0.44 s |

## Sources

Downloaded on 29 December 2026 without an account. "SHA-256" is the first 16 digits.

| Recording | From | Terms | Files used, SHA-256 |
|---|---|---|---|
| MS-20 and MS-20 mini, uncompressed | [polynominal.com, MS-20 against mini](https://www.polynominal.com/Korg-mini-ms-20/korg-ms-20-vs-mini.htm) | its owner's copyright | `trims20.wav` 177a0db5cc152bd7, `sawms20.wav` 5b751be9fed122cb, `trimini.wav` 733a0bee67ecab0d, `sawmini.wav` 1775589ba1e3acc7 |
| MS-20 module by module, MP3 | [polynominal.com, MS-20](https://www.polynominal.com/site/studio/gear/synth/korg_ms20/index.html) | its owner's copyright | `XP-osc1waves.mp3` 0700a26f301761a5, `XP-osc2-waves.mp3` dd475a6bd93e1405, `xp-portamento.mp3` 266809b700e8bcfd |
