# Poly-R82

A synth for chords, with six voices and a stereo chorus, based on the Roland Juno-60.

![Poly-R82's black panel with coloured section headings, between wooden ends](../../demo/polyr82.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/polyr82/), or [hear every patch](../../demo/polyr82-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

## Playing

- **Voices:** six. With six keys down, a seventh takes over the one held longest.
- **Bender:** bends pitch and filter by the amounts set above it, and pushing it up brings in the LFO.
- **Mod wheel:** acts as the LFO TRIG button, by degrees. The LFO sliders in DCO and VCF set how much there is to bring in, so turn one up first. For vibrato from the
  wheel only, set TRIG MODE to MAN; at AUTO the LFO comes in by itself.
- **HOLD** keeps notes going after you let go, like a sustain pedal.
- **VELOCITY:** VCA sets how much louder harder keys sound, VCF how much more the envelope moves the filter, so ENV must be up. Both start at 0, where all notes are alike.

## The panel

- **DCO:** the pulse, saw and sub buttons add up. The sub needs both its button and its slider; the pulse and the saw have no level.
- **PWM** narrows the pulse. Its switch chooses whether the LFO, only the slider, or the envelope does it. Moved by the LFO, one oscillator sounds like several.
- **LFO:** at AUTO it fades in with the first key of a phrase, after DELAY TIME. At MAN it waits for LFO TRIG or the mod wheel. Pulse width doesn't
  wait for either.
- **HPF** has four positions. The lowest lets everything through; each further one takes out more bass, for thin strings and plucks.
- **VCF:** the switch turns the envelope upside down, so a note starts bright and the envelope closes it.
- **VCA** at GATE sounds evenly while a key is down, like an organ, and leaves the envelope to the filter. LEVEL goes up or down by 2 dB a mark.
- **CHORUS** I is slow and II faster; both together are a quick, shallow shimmer. The chorus is its own, apart from the one under EFFECTS, and also comes as
  an effect for other tracks: [Chorus-R82](../chorusr82/README.md).

## Patches to start from

| Patch | What it shows |
|---|---|
| Wide Strings | the LFO on the pulse's width, with chorus I |
| Slow Swell | a slow envelope, with chorus II |
| Glass Sweep | the envelope upside down, and on the pulse's width |
| Rotary Organ | the VCA at GATE, with both chorus buttons in |
| Rubber Bass | no chorus |

## Launchkey 61

Faders: the envelope, sub, noise, PWM, level and volume. Knobs: both filters, LFO rate and chorus. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the arpeggiator, key transpose and the tape controls.
- **Ours:** VELOCITY; the original's keys have none.
- All six voices are exactly alike, where a real unit's differ a little. The chorus is without the original's noise.

Ranges are set from the service notes and recordings of a real unit, and the chorus is matched to those recordings. Whole patches have not been compared
with a real unit. Where the numbers come from: [findings](../../notes/findings.md#poly-r82-based-on-the-juno-60).
