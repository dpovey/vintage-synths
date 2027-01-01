# Drive-Pc79

A distortion pedal for any track. It goes from slight grit to a thick wall that is nearly a fuzz, and one FILTER knob takes the edge off. It is based on the ProCo Rat, first sold in 1979 and [known from](https://en.wikipedia.org/wiki/Pro_Co_RAT) Jeff Beck, Kurt Cobain and Graham Coxon.

![Drive-Pc79's panel: a black steel box with three knobs in a row, a button that opens its circuit, a lamp and a foot switch](../../demo/drivepc79.png)

[demo/drivepc79-guitar.m4a](../../demo/drivepc79-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with DISTORTION at 15 %; then a lead without it and with 75 %. The amplifier after the pedal stays clean.
[demo/drivepc79-settings.m4a](../../demo/drivepc79-settings.m4a) has a plucked string as it is, with DISTORTION at 10, 40 and 100 %, and at 100 % with the FILTER all the way up; then three chords as they are, and with DISTORTION at 10 %. The parts are about as loud as each other.
Not tried in Logic yet.

## Controls

- **DISTORTION:** how much the sound is amplified before two diodes clip it. At 0 only loud sounds get dirty; from about 50 % nearly every note clips, and turning further adds sustain and bass more than dirt.
- **FILTER** works backwards, as on the original: **up is darker.** At 0 nothing is taken away, at 50 % what is above 2.9 kHz, at 100 % what is above 475 Hz.
- **VOLUME:** all the way up is the pedal's full output. At 70 %, where it starts, music at an ordinary level comes out about as loud as it went in with DISTORTION at 50 %.
- **ON** is the foot switch. Off, the sound goes through unchanged.
- **CIRCUIT** opens [the pedal's circuit](#change-its-circuit). When it isn't the original, the pedal shows MODIFIED; one click there brings the original back.

**Things to know:**

- **Soft sounds come up a lot.** With DISTORTION at half, a sound 20 dB softer comes out nearly as loud. Hiss and hum come up with it.
- **How loud the track is decides how dirty it gets,** most of all with DISTORTION low. Turn the track down before the pedal for less.
- **Chords get rough quickly:** the notes make new ones between them. Try DISTORTION at 10 to 20 %, or play two notes.
- **On a synth,** it suits a bass or a lead of one note. A little FILTER takes the fizz off a bright saw.

## Change its circuit

CIRCUIT shows the drawing that the sound is calculated from. Every change is heard within a moment, while the sound goes on.

![The circuit as a drawing, with two red LEDs as its diodes in amber, and beside it what can be done with the chosen one](../../demo/drivepc79-circuit.png)

- **Try a known change:** eight are listed at the side, such as the red LEDs of the Turbo RAT and the germanium diodes of the You Dirty RAT. TRY puts one in and TAKE OUT takes it out again. Click its name for why it works.
- **Change a part:** click it. Drag its value, or click the number and type, such as `4k7`, `4,7k` or `47n`. Diodes, the transistor and the chip have other types to choose from.
- **Take it out, or bridge it** with a wire. PUT BACK undoes either.
- **Add a part:** in line with the chosen one or beside it. Or click a wire, choose the part, and click the wire that it is to go to.
- **UNDO and REDO** go through your changes, and STOCK CIRCUIT removes them all.
- **EQUAL LOUDNESS** makes each change as loud as the original, so that louder isn't taken for better. It is off at first.

Scroll over the drawing to come nearer, and drag the paper to move it. What you changed is amber. What can't be played, such as a short circuit, is refused with a reason, and the sound goes on as before.
Your changes are saved with the project. If a project has some that can't be played, as from a later version, the editor names them and the project keeps them until you change those parts or choose STOCK CIRCUIT. They can't be automated, and your music software's own undo doesn't know them.

A circuit with a diode added takes about two and a half times as much of the computer; a resistor beside another part takes nothing more. If one turns out to be too much while you play, the circuit from before comes back and the editor says so; the project keeps your change, and the next change or a new start tries it again. Nothing louder than 20 volts leaves it, so turn VOLUME down before you try what is much louder: without diodes the pedal is 13 dB louder.

[How it works](../../notes/live-circuits.md).

## What differs from the original

The sound goes through the original's circuit, calculated part by part, so it clips as those parts do. Its amplifier chip is a simpler model, set by its maker's data sheet.
Five guitar notes [recorded through a real one](https://egfxset.github.io/) of 2010 differ from ours by 1.4 to 2.4 dB on average, over all pitches and moments; the clean notes differ from it by 13 to 18.

- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- The recorded pedal has a later chip than ours, which has the original's LM308. The difference is small: a little treble.
- It doesn't hiss or hum by itself.
- FILTER got its name and its direction in 1981; the first ones had a TONE knob that turned the other way.
- The lamp is ours.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes about 8 % of one core of an M5 Pro for a guitar, because clipping needs very fine steps, and up to 28 % for loud noise. At rest it takes nothing.

[Where each value is from, and how well it fits](../../notes/drive-pc79.md).
