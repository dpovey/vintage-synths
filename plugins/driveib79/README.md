# Drive-Ib79

An overdrive pedal for any track: a soft distortion of the middle that leaves the attack of each note and most of the bass clean. It is based on the Ibanez Tube Screamer of 1979, [known from](https://en.wikipedia.org/wiki/Ibanez_Tube_Screamer) Stevie Ray Vaughan. VERSION chooses between it, its successor of 1982 and another maker's pedal of 1981 with the same circuit, the Boss SD-1.

![Drive-Ib79's panel: a green steel box with three knobs in a row, a switch with three positions, a lamp and a foot switch](../../demo/driveib79.png)

[demo/driveib79-guitar.m4a](../../demo/driveib79-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with DRIVE at 40 %, through a clean amplifier; then a lead without it and with 70 %, through an overdriven one.
[demo/driveib79-settings.m4a](../../demo/driveib79-settings.m4a) has a plucked string as it is, with DRIVE at 30 and 100 %, and at 60 % through the 1982 and the Uneven version; then three chords as they are, and with DRIVE at 20 %.
Not tried in Logic yet.

## Controls

- **DRIVE:** how much the sound is amplified before it is clipped. Even at 0 a loud sound is distorted. Low notes are amplified less than high ones, so they stay clearer.
- **TONE:** dark to the left, bright to the right.
- **LEVEL:** all the way up is the pedal's full output. At 85 %, where it starts, music at an ordinary level comes out about as loud as it went in; softer sounds come up.
- **VERSION:**
  - **1979:** the first model.
  - **1982:** its successor, which differs in two resistors at the output. It is 0.1 dB louder; you won't hear a difference.
  - **Uneven:** the other maker's of 1981. It clips one half of the wave later than the other, which adds even harmonics. From DRIVE 50 % up it amplifies more, and it has less bass.
- **ON** is the foot switch. Off, the sound goes through unchanged.

You can change VERSION while it plays: the new one fades in within a tenth of a second.

**Things to know:**

- **Before an amplifier that distorts already,** turn DRIVE down and LEVEL up: the pedal then takes bass away and pushes the amplifier harder.
- **It thins the bass** against the middle, more so the further you turn DRIVE up. On a bass or a full mix, blend it with the dry sound.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, with the values of its makers' own diagrams or of a trace of a real one. Where those and other drawings differ, [the design note says what decided](../../notes/drive-ib79.md#where-the-sources-differ-and-what-decided).
Five guitar notes [recorded through a real Tube Screamer Mini](https://egfxset.github.io/) differ from our 1979 version, with its level matched, by 0.5 to 0.9 dB on average, over all pitches and moments; the dry sound differs by 10 to 12. The Mini is a later, smaller model, and it was recorded at one setting: DRIVE full, TONE and LEVEL at half. No such recording of the Uneven version was found, so that one was only checked against its circuit.

- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself.
- No original has a VERSION switch.
- In the original, turning DRIVE moves a steady voltage by about a hundredth of a volt. Ours leaves that out, as a host can move a knob much faster than a hand and would make it click.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- Sounds over twice that, 6 dB above full scale, would run into the original's supply. Ours goes on without that.
- It takes 8 to 10 % of one core of an M5 Pro while something plays, and up to 16 % for loud noise. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/drive-ib79.md).
