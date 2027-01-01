# Mono-K78

Two oscillators through a high-pass and then a low-pass, which both whistle by themselves at a high PEAK, with a patch panel. For one note at a time. Based
on the Korg MS-20. It comes as two plug-ins in one file: Mono-K78 for the keys, and Mono-K78 Insert, which goes on an audio track and is
[played by its sound](#play-it-with-another-sound).

![Mono-K78's black panel with a patch panel at the right, three cables in it](../../demo/monok78.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/monok78/), or [hear every patch](../../demo/monok78-presets.m4a), or [a plucked string and drums playing Mono-K78 Insert](../../demo/monok78-external.m4a): first each
sound as it is, then the patches. Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## The panel

- **FILTER TYPE** is ours: EARLY is the circuit with Korg's own chip, whose diodes bend everything loud that passes. LATE is the other one, whose diodes
  bend only the resonance; it begins to whistle later on PEAK, and its amplifier is darker and limits two full oscillators.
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
| WHITE to SAMPLE & HOLD IN, MG rectangle to CLOCK, OUT to the low-pass's CUTOFF FREQ | a new random brightness at each step. It hisses while the clock is high; the MG's WAVE FORM nearer 10 makes that shorter |
| the wheel's jack to the low-pass's CUTOFF FREQ | the wheel opens the filter |

[How the cables work](../../notes/cables.md).

## Play it with another sound

The external signal processor, at the lower right, turns an outside sound into what the synth needs:

| Jack | What it gives |
|---|---|
| the first OUT | the sound, amplified by SIGNAL LEVEL; PEAK lights before it distorts. Plug it into EXT SIGNAL IN to send the sound through the filters |
| the second OUT | the same between LOW CUT and HIGH CUT, which is what the pitch is taken from |
| CV OUT | its pitch, for the oscillators; CV ADJUST at 10 is in tune |
| ENV OUT | its loudness, 0 to 5 V at a good level |
| TRIG OUT | a trigger while it is louder than THRESHOLD LEVEL asks; more to the right is easier |

![Mono-K78 Insert with the patch Second Player, a cable from ENV OUT to INITIAL GAIN](../../demo/monok78-insert.png)

**In Logic, with Mono-K78 Insert. These steps have not been tried in Logic or MainStage yet;** the plug-in passes the offline checks.

1. Put a guitar, a bass or a voice, one note at a time, on an audio track: a recording, or a live input with monitoring on.
2. In an Audio FX slot of that track choose Audio Units > Dpvy > Mono-K78 Insert, and the patch Second Player.
3. Turn SIGNAL LEVEL up until PEAK only flickers on the loudest notes.
4. Turn THRESHOLD LEVEL until the lamp at TRIG OUT lights for each note and goes out between them.
5. Set the pitch range. Start with LOW CUT FREQ at 0 and HIGH CUT FREQ at 2. If notes jump up an octave, turn HIGH CUT down. If high or thin notes drop out, turn it up.

No cables are needed for this: Logic sends no notes to a plug-in in that slot, so CV OUT and TRIG OUT play it where the keyboard would. A key on the panel takes over
while you hold it. The other patches work too, and all of them stop half a second after the track does. Only the synth is heard; to keep the track's own sound, plug the
first OUT into EXT SIGNAL IN, as Floor Below does.

**PITCH FOLLOW** is ours. COUNT, the start, is the original's circuit: it counts how often the sound crosses zero. Low notes wobble, a strong overtone makes it jump,
and the pitch falls as a note ends. HOLD times whole waves instead, so it is steady and keeps the last pitch. LOW CUT FREQ also sets how fast COUNT reacts: higher is
quicker and wobbles more.

**In Mono-K78 itself**, which has no audio input, SIGNAL IN takes a cable from any output. SIGNAL OUT into it lets the synth follow itself: the patch Own Shadow.

## Launchkey 61

Faders: the mixer, frequency modulation, envelope 2 and volume. Knobs: both filters' cutoff and peak, the low-pass's two modulation amounts, MG frequency
and VCO 2's pitch. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the headphone socket.
- **Ours:** the strip along the foot of the panel, and that Mono-K78 Insert is played by the track without cables. The original needs a cable each for pitch and trigger.
- Filters, amplifier and levels follow the original's circuit, calculated in [how the MS-20 works](../../learn/monok78/article.html), but by formulas, not part by part. The cutoffs reach
  further than Korg's printed 50 Hz to 15 kHz, as the circuit does and a recorded unit. The level at SIGNAL OUT is from Korg's manual and the same for both filter types; the circuit's later filters are some 13 dB louder.
  The triangle, the narrow pulse and the portamento's curve are [set from recordings](../../notes/recordings.md#mono-k78-and-the-ms-20) of a 1978 unit, whose low-pass the late filter was compared with. The early filters, envelopes and whole patches have not been compared with one. Where the
  numbers come from: [findings](../../notes/findings.md#mono-k78-based-on-the-korg-ms-20).
