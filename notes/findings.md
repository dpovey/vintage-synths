# Findings: vintage-synths

Current findings by area; superseded findings are under "History" at the end, unchanged.
Status: current | superseded by F-n (date) | retracted (date).
Strength: measured | estimate | unverified | negative.

## Plug-in route

- **F-22** (2026-12-28, measured) nih-plug (ISC) as CLAP, wrapped to AUv2 by clap-wrapper (MIT), works for an instrument:
  notes, CC, state and the egui editor all pass the offline host, with no GPL crate linked. Pitch bend arrives as a tuning
  event for all notes, not as pitch bend; until `synth-plugin` handled that, a keyboard's pitch wheel did nothing in any
  of the synths. Evidence: `scripts/check.sh` (the bender checks).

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

## Panels

- **F-21** (2026-12-28, measured) Mono-82's panel has the SH-101's sections and controls in the original's order, checked
  against a photo of a grey one from above (commons.wikimedia.org, `SH-101.jpg`) and the drawing in the owner's manual
  (page 3). It leaves out what the synth has no parameter for: the sequencer, the arpeggiator with hold and key transpose,
  the transpose switch, the bender's VCF and LFO MOD sliders, the LFO rate light, the power switch and the sockets. It
  adds a velocity slider, in VCA. The bender's VCO slider counts semitones, 0 to 12. Evidence: `demo/mono82.png`.

## Doctor Who theme (1980)

"Sourced" below means a cited source says it; nothing here has been compared with the record. Detail and links:
`notes/doctor-who-theme.md`.

- **F-13** (2026-12-28, unverified, sourced) Peter Howell says the CS-80 played only the bass, the ARP Odyssey the opening
  melody and the Jupiter-4 the middle eight. Mark Ayres agrees on those but also gives the CS-80 a share of the chords, so
  the chords are disputed. Evidence: the note's "Who played what in 1980". Affects: a cut-down CS-80 instead of a whole one.
- **F-14** (2026-12-28, unverified, sourced) The "gulp" before the bass notes is backwards reverb: the bass reversed, played
  into reverb, reversed again and set slightly early. It can be done in Logic, so it needs no new part.
- **F-15** (2026-12-28, unverified, sourced) Howell used a Synthi 100, but no source found says for what. "EMS Vocoder 500" is
  not in EMS's product list; the maker is confirmed, the model is not.
- **F-16** (2026-12-28, unverified) The faulty "phaser" is probably a Countryman 968 (a gear site's identification). Its
  brochure describes a 0.1 to 30 ms controllable delay with an envelope follower, which is a flanger. Whether it is on the
  record is disputed. Affects: one delay block could serve this and the Juno-60's chorus.
- **F-18** (2026-12-28, measured) Our plug-ins can't be effects yet: `synth-plugin` declares no audio input, the bundle is typed
  as an instrument, and the host's tempo isn't passed on. Evidence: `crates/synth-plugin/src/lib.rs`, `scripts/Info.plist.in`.
  Affects: a vocoder, a flanger, and an arpeggiator that follows the song.
- **F-19** (2026-12-28, estimate) Every piece of gear named for the 1980 theme can be built from public information, in seven
  builds: M for the Odyssey, Jupiter-4 and tape machine, S for the phase unit, L for the vocoder, XL for the CS-80 and
  Synthi 100. The goal is to show the gear, with the theme as the demo. Evidence: the note's gear table and build order.
- **F-20** (2026-12-28, measured) `synth-plugin` ignores key pressure, although nih-plug has an event for it, so a CS-80 can't yet
  respond to touch. Not tested: whether Logic and the Audio Unit wrapper pass it on. Evidence: the event match in
  `crates/synth-plugin/src/lib.rs`.

## History

- **F-17** (2026-12-28, estimate) A convincing version needs three new things: an Odyssey style synth, a one-voice CS-80 style
  bass and a modulated delay effect. Logic can stand in for the vocoder and the tape work. A mock-up should test this first.
  Superseded by F-19 (2026-12-28): the goal is to build and show all the gear, not to find the least that plays the theme.
- **F-1** (2026-12-28, measured) nih-plug (ISC) as CLAP, wrapped to AUv2 by clap-wrapper (MIT), works for an instrument:
  notes, CC, pitch bend, state and the egui editor all pass the offline host, with no GPL crate linked.
  Evidence: `scripts/check.sh`.
  Superseded by F-22 (2026-12-28): pitch bend had not been tested, and did not work.
