# Phase-Cm74

A phaser that follows the sound instead of sweeping by itself: the louder it gets, the shorter the delay. Mixed with the dry sound,
the delay cuts three notches 1.9 octaves apart, which slide down together as each note fades. The panel is the block diagram, as on the original, the Countryman 968.

Its FIREWORKS knob recreates the fault of one unit in particular: the BBC Radiophonic Workshop's 968, which had "gone wrong" and gave the explosion of the Doctor Who theme its "fireworks". It is
built on evidence from a 1982 BBC film, in which that unit is heard and its knobs are seen.

![Phase-Cm74's panel, drawn as a block diagram](../../demo/phasecm74.png)

[demo/phasecm74-explosion.m4a](../../demo/phasecm74-explosion.m4a) has a noise explosion from Duo-A78 three times: dry, through the unit, and
with FIREWORKS at 100 %.

## Controls

- **DELAY BIAS** sets the delay of a silent input, 0.1 to 30 ms. Towards + is shorter. Automate it for a sweep by hand.
- **CONTROL SENSITIVITY** sets how far the level moves it. At ZERO it stays where DELAY BIAS puts it. At MAX a loud sound holds it at its shortest, and
  the notches only move once the sound has faded.
- **The switch:** DIRECT SIGNAL passes the sound unchanged; BOTH is the phaser; DELAYED SIGNAL is the delay alone, which wavers in pitch as the delay moves.
- **FIREWORKS** (Fault in the host's list of parameters) makes the short whistles of the Workshop's unit, measured in the film. They start as a sound dies away, not while it is loud. A few
  come at 25 %; 100 % is about as many as in the film, or more as the last of the sound goes, with pauses between spells. After silence they start over, so a bounce comes out the same each time. The original has its
  battery switch there.

To set it as in the film: DELAY BIAS at 1.5 ms, CONTROL SENSITIVITY at MAX, the switch at BOTH, FIREWORKS at 100 %, and a loud sound that dies away.

## What differs from the original

The stages, the level follower and the way the control bends follow [the maker's drawing of the circuit](https://www.nicolascollins.com/texts/peasouphistoryOLD.pdf#page=19), and
the speed of the light sensors its data sheet. The sensors were made to order and nobody has published their curve. The original's DELAY BIAS reaches four times as far as ours either way, and it takes a
control signal from outside; ours has no such input. Nobody knows what was wrong with the Workshop's unit: FIREWORKS recreates what is heard, not what had failed.
[Where each value is from](../../notes/phase-unit.md).
