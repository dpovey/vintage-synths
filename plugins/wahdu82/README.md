# Wah-Du82

A wah for any track: press the treadle down and one narrow peak moves up through the sound, so a guitar or a synth seems to say its name. It is based on the Dunlop Cry Baby GCB-95 of about 1982.

![Wah-Du82's panel: a black treadle seen from above, with a switch and a lamp beside it](../../demo/wahdu82.png)

[demo/wahdu82-guitar.m4a](../../demo/wahdu82-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with it, the foot going down and up once a beat; then an overdriven lead the same way, once in two beats. The amplifier comes after the pedal.
[demo/wahdu82-foot.m4a](../../demo/wahdu82-foot.m4a) has a plucked string as it is, with the pedal rocked slowly, rocked twice a second, and left at 45 %; then three chords as they are, and with the pedal rocked slowly.
Not tried in Logic yet.

## Move the pedal

It does little until something moves it. There are three ways:

- **Drag the treadle:** up is toe down. Double-click it for the middle.
- **Automate Pedal** in your music software, or record a drag as automation.
- **A foot pedal over MIDI:** it follows controllers 4 (foot) and 11 (expression) on any channel, at once and without learning. Your music software has to send MIDI to an effect for that. As far as we know, Logic Pro sends none to an ordinary effect: give the pedal the parameter **Pedal** there, with a controller assignment.

The host's automation and a real pedal can take turns: whichever moved last is heard.

## Controls

- **PEDAL:** the peak goes from 414 Hz at the heel to 2.2 kHz at the toe, at about 740 Hz in the middle, and is about 18 dB above what goes in. It moves fastest near the toe, and gets broader there.
- **ON** is the switch under the original's toe. Off, the sound goes through unchanged.
- **LEVEL** is ours, −24 to +6 dB; double-click it for 0. The toe is louder than the heel: pink noise comes out 1 dB louder at the heel and 6 dB louder at the toe. Turn it down if chords clip.

Left still, it is a filter with a tone of its own: try the pedal at 30 to 60 % before a distortion. Sounds with many harmonics show it best; a sine or a soft bass has little for the peak to find.

## What differs from the original

The sound goes through the original's circuit, calculated part by part, so it distorts as those parts do. Its loudness from 20 Hz to 20 kHz agrees with [a pedal that was measured in 2011](https://www.dafx.de/paper-archive/details/fXaFOgrmG4Fm3OHNSlHn6g) within 0.5 dB on average, and 2.2 dB at worst, beside the peak at one position.

- Ours is stereo, with both sides under the same foot. The original is mono.
- How far the peak has moved at each point of the pedal's travel is our choice, after two descriptions of the original's pot. No measurement of one was found.
- A jump in automation glides, in about a twentieth of a second. A foot doesn't jump.
- It doesn't hiss, and has none of the scratching of a worn pot.
- Older ones have no buffer at their input, and weigh on a guitar's pickups. Ours is the later kind.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes 5 to 8 % of one core of an M5 Pro for a chord, and up to 10 % for a loud one while the pedal moves.

[Where each value is from, and how well it fits](../../notes/wah-du82.md).
