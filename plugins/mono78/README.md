# Mono-78

Two oscillators through a high-pass and then a low-pass, which both whistle by themselves at a high PEAK, with a patch panel. For one note at a time. Based
on the Korg MS-20.

![Mono-78's black panel with a patch panel at the right, three cables in it](../../demo/mono78.png)

[Hear every patch](../../demo/mono78-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## The panel

- **FILTER TYPE** is ours: EARLY is the circuit of the first units, whose diodes bend everything loud that passes; LATE, that of the later ones, bends
  mostly the resonance and is cleaner.
- **RING** on VCO 2 multiplies both oscillators' pulses, so PW changes it too.
- **EG 1** starts after DELAY TIME, rises and falls. **EG 2** keeps its note for HOLD TIME after you let go.
- **Keys:** the highest key held plays, and its envelopes start again only after you let go of all keys. The wheel beside the keys bends the pitch two
  semitones either way
  until you plug a cable into its jack; on the panel it stays where you leave it. The mod wheel adds vibrato.

## Patch cables

Drag from a jack to another to plug a cable; the jacks that can take it light up. Drag a plug out of an input to move it, or let it go over nothing to take it out.

- **A cable goes from an output to an input.** An input takes one, and a second takes its place. An output feeds as many as you like.
- **With no cable, an input has the connection printed on the panel**: the modulation generator goes to TOTAL, envelope 1 to FREQ, envelope 2 to both cutoffs.
- **A cable sets where a signal goes, and the knob how much.** At the filters' CUTOFF FREQ, for example, that is the EG 2/EXT knob.
- **Loops are allowed.** SIGNAL OUT into EXT SIGNAL IN is the classic one. Turn VOLUME down first.
- **A cable in TRIG IN or INITIAL GAIN can hold a note without a key.** It starts with the next key you play. Pull the cable, or stop all notes in the host,
  to end it.
- Cables are saved with the project and in patches. The host can't automate or undo them. A few to try:

| Cables | What it does |
|---|---|
| MG triangle to the modulation amplifier's IN, its OUT to TOTAL | vibrato that arrives after EG 1's DELAY TIME |
| WHITE to SAMPLE & HOLD IN, MG rectangle to CLOCK, OUT to the low-pass's CUTOFF FREQ | a new random brightness at each step |
| the wheel's jack to the low-pass's CUTOFF FREQ | the wheel opens the filter |

[How the cables work](../../notes/cables.md).

## Launchkey 61

Faders: the mixer, frequency modulation, envelope 2 and volume. Knobs: both filters' cutoff and peak, the low-pass's two modulation amounts, MG frequency
and VCO 2's pitch.

## What differs from the original

- **Left out:** the external signal processor, which needs sound coming in, and the headphone socket.
- Ranges are from the owner's and service manuals, filters from published circuit analyses. Its sound has not been compared with a real unit. Where the
  numbers come from: [findings](../../notes/findings.md#mono-78-based-on-the-korg-ms-20).
