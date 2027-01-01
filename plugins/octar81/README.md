# Octa-R81

A synth with eight voices, and two patches at once if you like, based on the Roland Jupiter-8. Its filter is calculated from the parts in the original's circuit diagram.

![Octa-R81's dark panel between metal ends: sliders under orange headings, a row of coloured buttons, and the bender beside the keys](../../demo/octar81.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/octar81/), or [hear every patch](../../demo/octar81-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **ASSIGN MODE** shares out the voices. SOLO is one voice on the newest key. UNISON puts all eight on one key, and shares them evenly among more. POLY 1 takes the voices in turn, so a note rings on under the
  next. POLY 2 takes the first voice that is free.
- **ARPEGGIO** plays the keys you hold, over one to four octaves. Click the lit mode to turn it off. CLOCK at EXT follows the song, in the steps that EXT CLOCK shows: drag it.
- **Bender:** the sliders over it set how far it bends the oscillators and the filter, up to an octave each. The buttons beside them choose which of the two oscillators bend, and whether the filter does.
- **LFO MOD**, the red button, brings in the LFO by hand, over RISE TIME. The mod wheel does the same by degrees.
- **HOLD** keeps notes going after you let go. In a split, LOWER and UPPER each hold their own keys; otherwise either button holds them all.
- **VELOCITY** is ours: VCF lets harder keys open the filter further, VCA makes them louder. Both start off, as the original has neither.

## Two patches at once

KEY MODE at SPLIT plays one patch below SPLIT POINT and another from it up; at DUAL both play on every key. Each has four voices. At WHOLE, all eight play the patch you see.

- **PANEL MODE** chooses whose controls you see. The headings change colour with it, and a strip over the keys shows who plays where.
- **BALANCE** turns down one patch or the other. **OUTPUTS** at APART puts the lower one on the left and the upper one on the right. Neither does anything at WHOLE.
- **The arpeggio** belongs to the lower patch in a split. **PORTAMENTO** can be for the upper patch alone.
- **In a host** the upper patch's parameters are the ones that start with "Upper".

## The panel

- **CROSS MOD** lets VCO-2 move VCO-1's pitch as fast as it sounds: a little is a rough edge, more is bells and metal. With LOW FREQ, VCO-2 is three octaves lower and still follows the keys: on low ones it is slow enough to be a second LFO.
- **SYNC** restarts VCO-2 with each cycle of VCO-1. Then VCO-2's pitch changes its tone: move it with ENV-1 and FREQ MOD at 2, and turn SOURCE to VCO-2.
- **HPF** takes out bass, more of it the higher it is.
- **VCF:** RESONANCE at 10 rings after each note and dies away. It never whistles by itself: the original is trimmed so. The switch chooses 24 or 12 dB an octave.
- **ENV-1** moves the filter, pitch and pulse width, and the switch beside it turns it upside down. **ENV-2** moves the level, and the filter too if you say so. KEY FOLLOW makes higher notes shorter.
- **Sliders for depth** do nothing below about 1, as on the original, where a transistor has to begin to conduct.

## Patches to start from

| Patch | What it shows |
|---|---|
| Iron Filings, Glass Stairs | CROSS MOD, high and low |
| Torn Paper | SYNC, with ENV-1 on VCO-2 |
| Cliff Edge | UNISON |
| Signal Mast, Loose Change | the arpeggio |
| Pier and Promenade, Clockwork Garden | SPLIT |
| Frost and Thaw, Two Lanterns | DUAL |

## Launchkey 61

It stays with the lower patch. Faders: both envelopes and volume. Knobs: CUTOFF, RESONANCE, ENV MOD, CROSS MOD, PULSE WIDTH, the LFO's rate, SOURCE and HPF. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **From its parts:** the high-pass, the low-pass and the resonance. [Select a part of the circuit](../../notes/octar81-filter-schematic.html) to read what it does and to try another value (download the page and open it in a browser).
- **Formulas with the drawings' values:** the oscillators, the mixer, the envelopes and the last amplifier.
- **Estimates,** where the drawings don't say: the envelopes' curve, how far the LFO moves the filter, the depth of LFO MOD, RISE TIME, PORTAMENTO, the noise's level, and how far the voices are out of tune.
- **Left out:** the patch memory, the cassette and the foot pedals. The effects are ours.

The ranges are those of the later units, from serial number 0600. No recording of a single wave or a filter sweep was found, so its sound has not been compared with a real unit.
Where the numbers come from: [the plan and its measurements](../../notes/octar81.md) and [findings](../../notes/findings.md#octa-r81-based-on-the-roland-jupiter-8).
