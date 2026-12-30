# Talk-E77: a vocoder based on the EMS Vocoder 2000

For whoever changes it. [Interactive diagram](vocoder-flow.html) of the signal's path (download it and open it in a browser). How to
play it is in [its manual](../plugins/talke77/README.md).

A vocoder measures how loud a voice is in each of 16 frequency bands and sets the same bands of another sound, the excitation, to
those levels. The excitation then speaks.

## Shape: two Audio Units in one bundle

| Audio Unit | Goes on | Voice | Excitation | For |
|---|---|---|---|---|
| **Talk-E77** (`aumf Tk77`, a MIDI-controlled effect) | a software instrument track | chosen in the plug-in's Side Chain menu | its own oscillators, played from the keyboard, and noise | playing chords with a voice: the usual one |
| **Talk-E77 Insert** (`aufx Ti77`, an effect) | the voice's own track | the track | the Side Chain menu's track, such as another synth, with or without its own oscillator and noise | an external excitation |

Logic gives MIDI to instruments and to MIDI-controlled effects, not to ordinary effects, so one kind can't do both jobs. A
MIDI-controlled effect gets its audio only through Side Chain
([Native Instruments' instructions](https://support.native-instruments.com/hc/en-us/articles/69000879791)). MainStage documents the same
routing for its own vocoder: an instrument channel strip with a Side Chain menu
([Apple](https://support.apple.com/en-sg/guide/mainstage/lgsifc36886a/mac)). Both units have the same sound, panel and patches.

Rejected: an instrument (`aumu`) with a side chain. Logic's own does this, but no source says that a third party's gets one.

## What comes from the circuit

Values are from the [service manual](https://archive.org/details/ems_VOCODER-2000_SERVICE_MANUAL) (Tim Orr, May 1977). It draws the
circuit of each kind of channel once.

| Part | Built as | Basis |
|---|---|---|
| Lift before the bands, and its removal | shelves of +20 dB from 264 Hz to 2.7 kHz, and -12.5 dB from 251 Hz to 1.06 kHz | component values |
| Lowest and highest band | low-pass at 129 Hz, high-pass at 6 kHz | component values |
| 14 bands between | three stagger-tuned sections each, about 4.1 kHz for the 15th | that one channel's values |
| Where the other 13 bands sit | a third of an octave apart, down to 203 Hz | **estimate:** the manual does not give them. At this spacing the one known channel, moved, meets its neighbours at -3.5 dB, and 14 of them add up to within 1.6 dB |
| Followers | full-wave rectifier, a notch and a low-pass against ripple, from 0.6 ms at the top to 22 ms at the bottom | values of three channels; the others in proportion |
| Slew and freeze | a current-limited stage for each band; no current holds the level | the circuit; the knob's range is ours |
| Voiced or unvoiced | the low bands against the highest, with a memory for the last decision | the circuit; the threshold is ours, set on the test voice, where the original has a trimmer |
| Oscillator | a narrow pulse of fixed length (0.26 ms) | component values |

Odd bands are turned over in phase, as in the original, so that neighbours add up instead of cancelling.

## What comes from the Vocoder 5000

- **A level for each band**, and **a pin matrix** that chooses which band of the voice opens which band of the excitation. The
  original's has 22 by 22 holes and takes many pins. Ours has 16 by 16 and one pin for each band of the excitation, which keeps the panel
  readable and each column one parameter.
- **Left out, and not drawn:** the frequency shifter, the pitch extractor, the second oscillator and the spectrum display. All but the display are in
  [Talk-E76](vocoder-full.md).

## What is ours

- **Eight voices** on the keyboard, a saw as well as the pulse, a second detuned oscillator in each voice, and glide. The original has one
  oscillator and no keyboard.
- **KEYS or DRONE.** With DRONE the oscillator sounds all the time at the PITCH knob, as in the original, and a key moves it.
- **Less treble in the pulse and the noise,** by 12 dB. The circuit's lift suits a sound like a saw, whose harmonics fall away; a bare pulse
  or noise came out 20 to 30 dB too bright. What comes in at the side is left alone. The original may have been that bright.
- **The highest band is trimmed** by 8 dB, because it has no upper edge.
- **The mod wheel is the swell pedal** the original has a socket for: it fades from the output to the signal chosen by SWELL.

## Checks

- **Tests:** the bands' centres and slopes against the circuit, block sizes, clicks, extreme settings, and no allocation while it plays.
- **Intelligibility:** the envelope of each band is followed in the voice and in the output, and the two are correlated over time. A
  high value (1 is the same) says that the rise and fall of each band survives. Talk-E77 gets 0.95 with a chord of pulses, 0.96 with saws and 0.87 with one
  low note; the chord alone gets -0.04. It does not say that a listener understands the words: consonants are
  short and weigh little in it, and nobody has listened yet.
- **Test voice:** 13 s of [a LibriVox reading of The Time Machine](https://archive.org/details/thetimemachineversion_7_2105_librivox),
  in the public domain.
- **Not tried:** Logic, MainStage, and a comparison with a real unit.
