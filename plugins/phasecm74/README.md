# Phase-Cm74

A flanger that follows the sound instead of sweeping by itself: the louder it gets, the shorter the delay. Mixed with the dry sound,
the delay cuts a comb of notches, which slides down as each note fades. The panel is the block diagram, as on the original, the Countryman 968.

![Phase-Cm74's panel, drawn as a block diagram](../../demo/phasecm74.png)

[demo/phasecm74-explosion.m4a](../../demo/phasecm74-explosion.m4a) has a noise explosion from Duo-A78 three times: dry, through the unit, and
with FAULT at 70 %.

## Controls

- **DELAY BIAS** sets the delay of a silent input, 0.1 to 30 ms. Towards + is shorter. Automate it for a sweep by hand.
- **CONTROL SENSITIVITY** sets how far the level moves it. At ZERO it stays where DELAY BIAS puts it.
- **The switch:** DIRECT SIGNAL passes the sound unchanged; BOTH is the flanger; DELAYED SIGNAL is the delay alone, which bends the pitch.
- **FAULT is our guess,** and not on the original, which has its battery switch there. The BBC's unit "had gone wrong", and nobody has said how.
  Ours crackles, throwing the delay about, and leaks the delayed sound back in, which makes it whistle. After silence it starts over,
  so a bounce comes out the same each time.

## What differs from the original

The original's DELAY BIAS reaches four times as far as ours either way, to offset strong control signals, and it takes a control
signal from outside. Ours has no such input.

Delays, follower and slewing are from the maker's data sheet. It has not been compared with a real unit.
