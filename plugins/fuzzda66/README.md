# Fuzz-Da66

A fuzz pedal for a guitar track, rough and woolly, that cleans up when you turn the guitar down; and a treble booster. The fuzz is based on the Dallas Arbiter Fuzz Face, which is [known from](https://en.wikipedia.org/wiki/Fuzz_Face) Jimi Hendrix, and the booster on the Dallas Rangemaster, which is [known from](https://en.wikipedia.org/wiki/Dallas_Rangemaster_Treble_Booster) Tony Iommi and Brian May.

![Fuzz-Da66's panel: a grey-blue steel box with three knobs in a row, a switch for the pickup, one with four positions, a lamp and a foot switch](../../demo/fuzzda66.png)

[demo/fuzzda66-guitar.m4a](../../demo/fuzzda66-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with it and GUITAR at 40 %, through a clean amplifier; then a lead without it and with everything up, through an overdriven one.
[demo/fuzzda66-booster.m4a](../../demo/fuzzda66-booster.m4a) is the same guitar with the booster.
[demo/fuzzda66-settings.m4a](../../demo/fuzzda66-settings.m4a) has a plucked string as it is, through each of the four circuits, and through the first with GUITAR at 35 %.
Not tried in Logic yet.

## Controls

- **VOLUME:** how loud it comes out. At 70 %, where it starts, a guitar at an ordinary level comes out louder with FUZZ up, and a loud track softer.
- **FUZZ:** how much the sound is amplified before it is clipped. It starts all the way up; for less, try GUITAR first. It does nothing for the booster.
- **GUITAR:** the volume knob of the guitar. Turned down, it takes away the fuzz long before the loudness, and the sound gets clearer and brighter.
- **LINE and PICKUP:** what is plugged in.
  - **PICKUP,** where it starts, is for an electric guitar recorded straight into an audio interface. The pedal then loads the guitar as a real one does, which takes away treble and some of the fuzz.
  - **LINE** is for all else: a synth, drums, a guitar with an amplifier or another pedal before it. It is stronger and has more bass.
- **CIRCUIT:**
  - **Germanium:** the pedal of 1966, with a pair of transistors of ordinary gain that leak as many did.
  - **Unsorted:** the same with a poor pair, low in gain and leaky, as many were. Soft notes come out weaker, and with GUITAR at half the sound is about 7 dB softer than with the first.
  - **Silicon:** the later one. Brighter, about 3 dB softer at PICKUP and nearly 5 at LINE, and cleaner still with GUITAR down.
  - **Booster:** the treble booster. It leaves out the bass and makes the rest much louder, by up to 31 dB at 1 kHz. Put it before an amplifier that is overdriven already.
- **ON** is the foot switch. Off, the sound goes through unchanged.

You can change CIRCUIT while it plays: the new one fades in within a tenth of a second.

**Things to know:**

- **The booster is louder than the fuzz,** though we turned it down by 10 dB against it. At LINE, with a loud guitar, it can go over full scale: turn VOLUME down.
- **Booster and fuzz together:** load the plug-in twice, first the booster, then the fuzz at LINE.
- **Chords get rough quickly:** the notes make new ones between them. Turn GUITAR down, or play two notes.
- **High notes on Silicon at LINE** bring faint false tones with them, most of all from a bright synth. Germanium and PICKUP have much less of them.

## What differs from the original

The sound goes through the originals' circuits, calculated part by part, with the values from published drawings and transistors after measured ones. No usable recording of a real one was found, so it was only checked against its circuit.

- Real ones differ a lot from each other, since germanium transistors do. Germanium and Unsorted are two of many.
- The guitar that it is played with is a typical one: the pickup of a Stratocaster and a few metres of cable.
- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself, and warmth doesn't change it: it stays as at 27 °C. Germanium transistors do both.
- Turning FUZZ quickly makes the original thump. Ours leaves that out, as a host can move a knob much faster than a hand.
- No original has a CIRCUIT switch, a GUITAR knob or a lamp. The original booster has one knob, in another place in its circuit than our VOLUME.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes 5 to 9 % of one core of an M5 Pro while something plays, 12 % at moments; loud noise takes up to 16 % on average and 25 % at moments. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/fuzz-da66.md).
