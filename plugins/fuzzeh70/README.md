# Fuzz-Eh70

A fuzz pedal for any track: thick, with a long, singing sustain. VERSION chooses between four of the pedals it is based on, the Electro-Harmonix Big Muff of about 1970, 1976, the later 1970s and the 1990s. The Big Muff is [known from](https://en.wikipedia.org/wiki/Big_Muff) Carlos Santana and David Gilmour, and from [J Mascis](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part2.html).

![Fuzz-Eh70's panel: a dark red steel box with three knobs in a row, a switch with four positions, a lamp and a foot switch](../../demo/fuzzeh70.png)

[demo/fuzzeh70-guitar.m4a](../../demo/fuzzeh70-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with SUSTAIN at 20 %, through a clean amplifier; then a lead without it and with 60 %, through an overdriven one.
[demo/fuzzeh70-settings.m4a](../../demo/fuzzeh70-settings.m4a) has a plucked string as it is and then through each of the four versions, with SUSTAIN at half; then three chords as they are, and with SUSTAIN at 0.
Not tried in Logic yet.

## Controls

- **VOLUME:** all the way up is the pedal's full output, which is much louder than what goes in. At 40 %, where it starts, music at an ordinary level comes out about as loud as it went in with SUSTAIN at 50 %.
- **TONE:** dark to the left, bright to the right. In the middle, the range around 1 kHz is held back, which is part of the Big Muff's sound.
- **SUSTAIN:** how much the sound is amplified before it is clipped. Even at 0 an ordinary sound is distorted; turning it up makes notes last longer more than it makes them dirtier.
- **VERSION:**
  - **Triangle:** as made in 1972, named after how its knobs stood. The loudest, about 6 dB above the Ram's Head.
  - **Ram's Head:** as made in 1976, named after the face printed on it.
  - **Late 1970s:** the black and red one. Close to the Ram's Head, and amplifies a little more.
  - **Green Russian:** as made in Russia in the 1990s. Amplifies least, but comes out about 4 dB louder than the two before it.
- **ON** is the foot switch. Off, the sound goes through unchanged.

You can change VERSION while it plays: the new one fades in within a tenth of a second.

**Things to know:**

- **Soft sounds come up a lot,** and hiss and hum with them. With SUSTAIN at half, a sound 20 dB softer comes out only 1 to 5 dB softer.
- **Chords get rough quickly:** the notes make new ones between them. Turn SUSTAIN down, or play two notes.
- **In a full mix** it can disappear, since TONE holds the middle back. Turn TONE up or down from the middle, or boost around 1 kHz after it.
- **On a synth,** it suits a bass or a lead of one note.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, with the values that were read from real pedals of each period.
A guitar and a bass [recorded through a real one](https://zenodo.org/records/10891515) of a version that isn't named differ from our Ram's Head and Late 1970s by 2.0 to 2.4 dB on average, over all pitches and moments, once some bass is taken from ours; the dry sound differs by 17 to 24. That is with TONE all the way up. No such recording of a Triangle or a Green Russian was found, so those two were only checked against their circuits.

- Big Muffs of one version differ among themselves, in their values and their transistors. Ours is one of each.
- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself.
- Turning TONE quickly makes the original thump. Ours leaves that out, as a host can move a knob much faster than a hand.
- No original has a VERSION switch. The lamp is ours too.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak. A guitar connected straight to the original also loses 1 to 2 dB in its first stage, which ours leaves out.
- It takes 12 to 15 % of one core of an M5 Pro while something plays, because clipping needs fine steps, and up to 25 % for loud noise. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/fuzz-eh70.md).
