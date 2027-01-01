# Fuzz-Ty75

A fuzz pedal for a guitar track that puts an octave on top of each note when you play softly or high on the neck, and is a dense fuzz when you play hard. Based on the Tycobrahe Octavia of the 1970s, which goes back to the [Octavia that Roger Mayer made](https://en.wikipedia.org/wiki/Octavia_(effects_pedal)) for Jimi Hendrix. A switch has the older pedal that the Tycobrahe was made after.

![Fuzz-Ty75's panel: a blue steel box with four knobs in a row, a switch for the older pedal, and a foot switch with a lamp each for the octave and for the pedal](../../demo/fuzzty75.png)

[demo/fuzzty75-guitar.m4a](../../demo/fuzzty75-guitar.m4a) is an electric guitar, 8 seconds each: chords without the pedal and then with it and GUITAR at 60 %, through a clean amplifier; then a lead without it and with it and TONE at 0, through an overdriven one.
[demo/fuzzty75-settings.m4a](../../demo/fuzzty75-settings.m4a) has a plucked string as it is, with the pedal as it starts, without the octave, with BOOST all the way up, and that with GUITAR at 30 %.
[demo/fuzzty75-older.m4a](../../demo/fuzzty75-older.m4a) has the same string with NEWER and with OLDER, and then the lead with each, always at the same knobs and without an amplifier.
Not tried in Logic yet.

## Controls

- **VOLUME:** how loud it comes out.
- **BOOST:** how much the sound is amplified before it is folded. Low, the octave is clear. High, it is a thick fuzz in which the octave all but disappears.
- **GUITAR:** the volume knob of the guitar. Turned down, it brings the octave out, as a lower BOOST does.
- **TONE:** the tone knob of the guitar. Turned down, high notes played softly get a clearer octave. For low notes it only takes off the edge.
- **OCTAVE:** off, one of the two diodes that make the octave is disconnected. What is left is a fuzz with the note itself on top.
- **NEWER / OLDER:** two pedals. NEWER is the Tycobrahe. OLDER is one that came to Tycobrahe for repair, and that its own was made after. Its BOOST goes down much further, so with BOOST low, soft and medium notes get a much clearer octave, low ones too. In notes played hard the octave goes under, as in NEWER. With BOOST all the way up the two sound nearly alike.
- **ON** is the foot switch. Off, the sound goes through unchanged.

**To get the octave:** play single notes high on the neck, with TONE down and BOOST at 20 % or less. If the track is loud, turn GUITAR down too.

**Two places to start with OLDER.** An effect of ours has no presets, so set these by hand:

| | BOOST | GUITAR | TONE | VOLUME | OCTAVE |
|---|---|---|---|---|---|
| Octave lead: play soft to medium, from the open A string up, and the octave is louder than the note. Played hard, the note is louder | 0 % | 100 % | 0 % | 80 % | on |
| Fuzz with an octave that comes as a note dies away | 50 % | 100 % | 100 % | 70 % | on |

**Things to know:**

- **Two notes at once** make new ones between them, so chords get rough. Play single notes, or turn GUITAR down.
- **Put it first:** it is made for a guitar recorded straight into an audio interface. A synth works too; turn GUITAR down if it is loud.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, with the values from its maker's drawing, and for OLDER from a drawing of that pedal. No usable recording of a real one was found, so it was only checked against its circuit.

- **How clear the octave is rests on a guess.** What transformer the original had isn't known. Ours has the number of turns that the drawing suggests, but its inductance is guessed, and that decides how clear the octave is for all but soft notes, also where the knobs start. For a note of medium loudness the octave is a little louder than the note with our guess; with a third of that inductance it would be clearly softer.
- The first transistor is the wrong way round, as on the maker's drawing. Most copies have it the other way, which gives a clearer octave up high.
- **OLDER is one pedal, as Tycobrahe drew it** when it was on the bench. Who owned it is told in three ways, and the pedal was thrown away. The drawing names no transistors, no diodes and no transformer, so those are the Tycobrahe's here too. Its voltages can be explained by a first transistor that amplifies little, and that is what we took. A leaky transistor or an aged resistor explains them as well. Either would sound nearly the same with BOOST up to half, and brighter above that.
- The original has two knobs, VOLUME and BOOST. OCTAVE is a change that builders make to it, and the switch between two pedals is ours. GUITAR and TONE stand for the guitar's own.
- Ours is stereo, with one circuit for each side and the same knobs for both. The original is mono, so a wide sound stays wide here.
- It doesn't hiss or hum by itself.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- With a guitar it takes 5 to 6 % of one core of an M5 Pro, and 10 % at 192 kHz. Loud noise takes three to five times as much, and a note that has died away goes on costing for 3 seconds.

[Where each value is from, and how well it fits](../../notes/fuzz-ty75.md).
