# Phase-Mu75

Two phasers in one box. In a row they sweep six notches through a guitar or a keyboard, deeper and wider than one phaser does; side by side they move a sound between the loudspeakers. It is based on the Musitronics Mu-Tron Bi-Phase of 1975.

![Phase-Mu75's panel: a silver box with a blue field, on it two sweep generators above and two phasors below, each in its own frame; on the floor a foot controller with two switches and a pedal](../../demo/phasemu75.png)

[demo/phasemu75-guitar.m4a](../../demo/phasemu75-guitar.m4a) is an electric guitar, 8 seconds each: clean chords without the pedal and then with both phasors in a row at 0.27 Hz; then an overdriven lead the same way. The amplifier comes after the pedal.
[demo/phasemu75-settings.m4a](../../demo/phasemu75-settings.m4a) has a plucked string as it is, through phasor A alone, and through both in a row; then three chords as they are, in a row with FEEDBACK at 8, and side by side with SWEEP SYNC at REV.
Not tried in Logic yet.

## Controls

**What goes where**

- **PHASOR B INPUT** joins the two phasors:
  - **OUT A:** in a row. Both sides of your track go through A and then through B. It starts here.
  - **IN A:** side by side. A mix of both sides goes into both phasors; you hear A on the left and B on the right.
  - **IN B:** apart. The left side goes through A, the right through B.
- **A** and **B** on the foot controller switch each phasor on and off. With B off and OUT A chosen you hear A alone.

**What moves them**

- **RATE**, one for each sweep generator, goes from a turn in ten seconds to about twenty a second.
- **SHAPE:** SINE goes up and down evenly. SQUARE jumps between two places.
- **RATE CONTROL:** at PED the pedal sets generator 1's speed instead of its knob.
- **SWEEP** under each phasor says what moves it: generator 1, the pedal, or for B also generator 2. With B on generator 2 the two drift apart.
- **SWEEP SYNC:** at REV, B goes down while A goes up.
- **PEDAL** moves the notches by hand where a SWEEP is at PED. It follows a foot pedal over MIDI, controllers 4 and 11, in hosts that send MIDI to effects.

**How it sounds,** for each phasor

- **DEPTH:** how far the notches go. At 10 the sweep rests at the bottom for part of each turn; 8 is smoother.
- **FEEDBACK:** peaks between the notches, for a sharper and more vocal sound. Turned up it is louder.

**Things to know:**

- **For the widest sound** choose IN A and REV, and a mono sound to put in.
- **With a fast RATE the notches move less far,** because the light sensors can't keep up.

## What differs from the original

The sound goes through the original's circuit, calculated part by part from the maker's drawings, and so does what sweeps it. No recording of a real one that we may use was found, so it was only checked against its circuit.

- **The light sensors are an assumption.** The drawings name no type for the twelve in the phasors. Ours have the law of Filter-Mu72's, which the same maker used in the same years. How far up the notches go, and how fast they follow, hangs on that.
- **The trimmers inside** stand where the manual's figures and the sums put them. Two real ones differ by more than that.
- **In a row, both outputs carry both phasors.** The original has A at one output and A and B at the other.
- **It doesn't hiss,** and the switch before phasor B doesn't click.
- **With both foot switches off** the sound still goes through the circuit, as in the original. That changes it by less than one decibel between 30 Hz and 8 kHz. Use your music software's bypass to take it out.
- How loud a sound the original gets is up to the guitar. Ours takes the loudest that your music software can hold as 1 volt, a loud pickup's peak.
- It takes about 3.5 % of one core of an M5 Pro for a guitar, and 4 % for loud noise. At rest it takes next to nothing.

[Where each value is from, and how well it fits](../../notes/phase-mu75.md).
