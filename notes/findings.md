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

## Controllers

- **F-5** (2026-12-28, unverified) Launchkey default bindings come from Novation's programmer's guides (DAW mode, channel
  16; the MK4 encoder numbers conflict within the guide, so both sets are bound). Not tried on a keyboard.

## History

(none yet)
