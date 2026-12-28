# Findings: vintage-synths

Current findings by area; superseded findings are under "History" at the end, unchanged.
Status: current | superseded by F-n (date) | retracted (date).
Strength: measured | estimate | unverified | negative.

## Plug-in route

- **F-1** (2026-12-28, measured) nih-plug (ISC) as CLAP, wrapped to AUv2 by clap-wrapper (MIT), works for an instrument:
  notes, CC, pitch bend, state and the egui editor all pass the offline host, with no GPL crate linked.
  Evidence: `scripts/check.sh`.

## Sound

- **F-2** (2026-12-28, measured) A four-stage filter that saturates mostly in its stages oscillates flat, by 92 to 287
  cents across 55 Hz to 5 kHz at full resonance. With the limiting in the feedback path it stays within about 10 cents
  to 5 kHz and 20 at 12 kHz. Evidence: `cargo run --release -p synth-dsp --example filter_osc`.
- **F-3** (2026-12-28, unverified) Mono-82's control ranges, curves and drive levels are plausible, not measured from a
  real unit or a reference emulation. Affects: any claim that it sounds like an SH-101.
- **F-4** (2026-12-28, measured) Worst alias found on a C7 saw is 67 dB below the note, below 16 kHz, at 48 kHz.
  Evidence: the `aliases_stay_far_below_the_note` test.

- **F-6** (2026-12-28, measured) Ranges Poly-78 takes from the Prophet-5 service manual (Rev 3), checked by its tests:
  oscillator knobs four octaves in semitones, fine tune up one semitone; oscillator B in Lo Freq 0.1 to 40 Hz; cutoff at
  one octave a volt, with 440 Hz at 2.000 V plus the third A (we land 20 cents flat); self-oscillation starting between
  7 and 9.5 on the resonance dial; attack and decay about 1 s at 6. Evidence: the manual's sections 2-4 to 2-7, 4-1 to
  4-5 and 4-20 (medias.audiofanzine.com/files/sequentialcircuitsprophet-5servicemanual-text-470674.pdf);
  `plugins/poly78/src/voice/tests.rs`. The envelope times are set by the knob's scale and have no test.
- **F-7** (2026-12-28, measured) In the Prophet-5 only triangles modulate both ways; saw and pulse only push upwards,
  because the oscillator chip's outputs are positive (manual section 2-4). Poly-78 does the same.
- **F-8** (2026-12-28, unverified) Plausible, not sourced: Poly-78's modulation depths, filter envelope range (8 octaves),
  LFO range, drive into the filter, the ends of the envelope times, and how far Vintage spreads the voices.
  Affects: any claim that it sounds like a Prophet-5.
- **F-9** (2026-12-28, measured) Poly-78's worst alias on a C7: saw -64 dB, pulse -66, triangle -96, hard sync -59, below
  16 kHz at 48 kHz. A five-note chord takes about 2 % of one core. Evidence: `aliases_stay_far_below_the_note`,
  `scripts/check.sh`.

- **F-10** (2026-12-28, measured) Poly-78 set to the factory sheet for Sync II (3-2), the preset on The Cars' "Let's Go",
  sweeps oscillator A from 29 semitones above the key down to 8. A published by-ear recipe for the record has 28 and 9.
  This supports the poly-mod depth and envelope ranges at one setting only; it is not a comparison with a real unit.
  Evidence: `patches/poly78/songs/lets-go.json`, whose sources are the sheet and the recipe. Affects: F-8.
- **F-11** (2026-12-28, unverified) The song patches are as good as their sources: one from a factory sheet, three from
  published recipes (two of them for a Prophet T-8 part), one from a description, two guessed. None has been compared
  with its record. Evidence: `basis` and `notes` in `patches/poly78/songs/`.

## Controllers

- **F-5** (2026-12-28, unverified) Launchkey default bindings come from Novation's programmer's guides (DAW mode, channel
  16; the MK4 encoder numbers conflict within the guide, so both sets are bound). Not tried on a keyboard.

## Live control

- **F-12** (2026-12-28, measured) A synth can be set, played and read from another process over a Unix socket with the
  editor closed; changes reach the host's parameters once an editor is open. Tested in the offline host, not in Logic or
  MainStage. Neither app is sandboxed, so nothing is expected to block it there. Evidence: `scripts/check.sh`.

## History

(none yet)
