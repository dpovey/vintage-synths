# Rotor-Le63

An organ's rotating loudspeaker for any track: guitars, synths, voices, or an organ without one of its own. It is based on the Leslie 122, a wooden cabinet in which a horn turns above and a drum below.

![Rotor-Le63's panel: a walnut case with slots, a window from above into the cabinet with its horn, drum and two microphones, a lever for the speed and five knobs](../../demo/rotorle63.png)

[demo/rotorle63-guitar.m4a](../../demo/rotorle63-guitar.m4a), 8 seconds each: a clean guitar as it is, then through the cabinet at SLOW, at FAST, and at SLOW with DRIVE at 90 %.
[demo/rotorle63-speeds.m4a](../../demo/rotorle63-speeds.m4a), 12 seconds each: a chord as it is; with FAST after 2 seconds and SLOW after 7; the same between STOP and FAST.
Not tried in Logic yet.

It is the same cabinet that [Organ-H55](../organh55/README.md) plays through, with the same sound. An Organ-H55 with its own CABINET on doesn't need it.

## Controls

- **SPEED** is the switch beside an organist's hand. At SLOW the sound sways, at FAST it trembles, and at STOP it stands still wherever the horn came to rest. The way between them is half the effect: the light horn gets to FAST in about two seconds and the heavy drum in about ten. Automate it in your host.
- **DRIVE** turns up the valve amplifier inside the cabinet, from clean to a growl. A sound of ordinary loudness stays about as loud whatever it is at; a soft one gets up to 4 dB louder on the way up, and a loud one up to 6 dB softer.
- **DISTANCE** is how far the two microphones are from the middle of the cabinet, from 30 cm to 3 m. Near, the horn swings deeper.
- **WIDTH** is how far they are apart: 0° has both in one place and is mono, 180° has one on either side.
- **BALANCE** goes from the drum alone to the horn alone. In the middle both are as loud as in Organ-H55's cabinet.
- **LEVEL** is the loudness after everything.

The window shows the cabinet from above with the front towards you. The bright bell is the one that sounds.

## Settings to start from

| For | SPEED | DRIVE | DISTANCE | WIDTH | BALANCE |
|---|---|---|---|---|---|
| an organ, or a synth that wants to be one | SLOW, and FAST for the last chord of a phrase | 40 % | 0.95 m | 90° | even |
| a clean guitar that shimmers | FAST | 20 % | 1.5 m | 120° | horn 20 |
| a guitar lead | SLOW | 90 % | 0.6 m | 60° | even |
| a voice from another room | SLOW | 30 % | 3 m | 90° | horn 60 |
| a wide pad | SLOW | 10 % | 0.3 m | 180° | even |
| an electric bass or a low synth | SLOW | 50 % | 0.95 m | 0° | drum 40 |

**Things to know:**

- **Left and right go in as one,** as the cabinet has one amplifier. What comes out is stereo, from the microphones.
- **All of the sound goes through it.** For some of the dry sound as well, put it on a send.
- **The motors never wait for the sound.** Horn and drum go on turning in a pause. From a host's new start they already turn at the speed that SPEED says, so a bounce comes out the same each time.
- **How hard it is driven depends on your level too:** a soft track needs more DRIVE for the same growl. Digital full scale stands for 40 V on the cabinet's line; a real organ gives up to some 20.

## What differs from the original

- **Checked:** the amplifier against a circuit simulator, the horn against published measurements of one, and how both speed up and slow down against a recording of a cabinet. Nobody has compared the whole by ear with a real one.
- **Assumed,** as no source we found says it: how deep the drum's tremolo is, how loud the horn is against the drum, the crossover's exact shape, how the cabinet's walls reflect, and the amplifier's output transformer. [The list](../../notes/rotor-le63.md#assumed).
- **Left out:** the motors' and the wind's noise, the room, and any microphone's own colour.
- **Ours:** BALANCE, the microphones, and that the loudness is held as DRIVE goes up.
- At a host rate of 44.1 kHz and DRIVE 100 %, a tone of 16 kHz at full scale by itself brings a false low tone as loud as itself. At DRIVE 40 % and half of full scale that is 38 dB softer than the tone, at worst.
- It takes about 4 % of one core of an M5 Pro at 48 kHz for a guitar, up to 13 % for the loudest noise, and 0.1 % in silence. At 192 kHz it takes about twice as much.

[How it is made](../../notes/rotor-le63.md).
