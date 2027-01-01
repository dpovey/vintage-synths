# Rotor-Le63: how it is made

An effect plug-in based on the Leslie 122, the rotating loudspeaker that Hammond organs are played through. How to use it is in the [manual](../plugins/rotorle63/README.md).
The name: Le for Leslie, 63 for the year from which the [usual list for dating these cabinets](https://www.tonewheelgeneral.com/pages/age-list) has the 122: late 1963. Its author warns that such codes give no exact date, and the [smem collection](https://www.smemmusic.ch/index.php/en/leslie-122-dual-speed-organ-speaker-cabinet) says 1964.
Diagram: [rotor-le63-flow.html](rotor-le63-flow.html); select a box for what the original does and what ours does.

**It is Organ-H55's cabinet.** Both plug-ins run the same code, [`rotary.rs`](../crates/synth-dsp/src/rotary.rs), so a change to one is a change to the other. Where its sources are, how it is fitted and what was checked of it is in [the organ's note](organ-h55.md#the-cabinet). Here is what the effect adds: [`turning.rs`](../crates/synth-dsp/src/fx/turning.rs).

## What was moved

- **The amplifier's parts** were typed into `rotary_circuit.rs`. They are now [a list](../circuits/rotorle63/amplifier.txt): 27 parts, the output transformer and an ohm that stands for the supply, with the names on Electro Music's drawing. For that the lists learned two kinds of part: `triode` and `pentode`.
- **The organ is the same to the last bit:** its opening sound and its 12 patches, each with its demo phrase, rendered by the plug-in from before and after the change, gave the same 13 digests (`scripts/same_sound.py`). That holds because the list's parts go on the board in the order they were typed in; the code says so where it matters.
- **BALANCE** is new in the cabinet. The organ leaves it in the middle, which multiplies by one.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Mono or stereo? | left and right go in as one, and two microphones come out | the original has one amplifier and one horn |
| Digital full scale is how loud? | 40 V across the line, an assumption | a real organ gives some 20 V with its pedal down. Twice that lets a guitar at −12 dB reach the growl, and DRIVE's range reaches down to clean for a sound at full scale |
| What does DRIVE turn? | the trimmer on the cabinet's chassis, R2, from 2 % to all of its 100 kΩ, by equal ratios | the original's control, set once with a screwdriver. Below 2 % nothing changes but the loudness |
| Does DRIVE make it louder? | no: the way out is turned down by as much as a sound of −18 dB is turned up | the tone should change, and not the mix. LEVEL is there for the rest |
| Where is STOP? | between SLOW and FAST | so one lever, or one line of automation, passes from either to the other |
| What turns when nothing sounds? | everything: the motors run on through silence | the original's do. Worked out without sound, so it costs next to nothing |
| And while it is switched off? | the same, on an effects board: the switch for the sound isn't the motors'. The plug-in itself has no such switch. A host that bypasses it may stop running it, and then it goes on from where it was | the original's cabinet does as its speed switch says |
| And at a host's new start? | both stand at the speed that SPEED says, at the same place each time | a bounce has to come out the same each time, and a song shouldn't begin with a run-up that nobody asked for |
| A mix knob? | no | nobody hears a cabinet's input beside it, and the amplifier and the way through the air would make a comb of the two. A send does it |
| How fast does the amplifier run? | at four times 44.1 or 48 kHz, and at twice a higher rate. In Organ-H55 it is twice at any | a guitar or a synth may be far brighter and louder than the organ. At twice 44.1 kHz a growl's folded tones came within 16 dB of the tone at DRIVE 40 %, and within 38 dB at four times |
| How many microphones? | two, which hear horn and drum alike | as in Organ-H55. BALANCE does what one microphone above and one below are mixed for |
| MIDI for the speed? | none | effects here have only a foot pedal's. A synth's mod wheel works the organ's own |
| On the effects board of every synth? | no, a plug-in only | as [Wah-Du82](wah-du82.md#decisions) |

## Assumed

Nobody has measured these on a 122 that we know of:

- **The output transformer:** 6.6 kΩ to 16 Ω, 20 H from plate to plate, 70 Ω of wire a side. The first gives the 40 W that it was sold for, the others 1 dB less at 30 Hz.
- **The drum's depth:** ±0.35 above 200 Hz, nothing below.
- **The horn's loudness against the drum's.** BALANCE's middle is our setting of the two, as in Organ-H55.
- **The crossover's shape:** two ideal filters of the second order at 800 Hz, without the coils' resistance or what the loudspeakers do to them. The frequency is the original's.
- **The walls:** each of four gives back 0.45 of the horn's sound. **The box** loses the bass below 50 Hz.
- **Full scale,** as above.

## What was checked

By the tests in `crates/synth-dsp/src/fx/turning_tests.rs` and the checks in `plugins/rotorle63/checks.sh`, besides [the cabinet's own](organ-h55.md#what-was-checked):

| What | Result |
|---|---|
| Organ-H55 before and after the move | the same to the last bit, in 13 renders |
| Third harmonic of a 250 Hz tone at DRIVE 0, 50 and 100 % | −52, −27 and −11 dB with a peak of 0.25; −28, −7 and −1 dB at full scale |
| Loudness of pink noise and of a chord over all of DRIVE, against what went in | at −18 dB: −0.9 to +1.0 dB at FAST, −1.0 to +2.4 at STOP. At FAST −3.6 to 0 dB for sounds at −12 dB, and −0.9 to +3.3 at −24. Against DRIVE 0, a sound with a peak of 0.01 gets up to 3.8 dB louder, and a tone with a peak of 0.5 up to 5.9 dB softer |
| Horn and drum 1.5 s after FAST, with a sound, in silence and switched off | the same speeds, and places within 0.002 of a turn |
| Host rates of 32 to 384 kHz against 48 kHz | within 0.04 dB at 100, 500 and 2000 Hz. The highest treble does depend on the rate: at FAST 15 kHz comes 7 to 9 dB softer at 44.1 and 48 kHz than at 192, as the way through the air is read between samples |
| Loud noise with every knob jumping, at 8 and 48 kHz | every sample solved; silent 0.13 s after it stops. The host is told 1 s |
| Folding: the worst of ten tones from 3 to 16 kHz, against the tone as the cabinet gives it back | at 44.1 kHz 38 dB below it at DRIVE 40 % and a peak of 0.5, 47 at 100 % and 0.25, and only 1 at 100 % and full scale: 16 kHz by itself, which the horn gives back very softly. At 48 kHz 49, 49 and 10; at 96 kHz 51, 51 and 13 |
| Swing of a 3 kHz tone at FAST | 22 dB from 0.3 m, 7 dB from 3 m |
| Render and bounce in the plug-in, while the speed changes | the same bits |
| The demos' loudness | −18.6 to −20.0 LUFS for a guitar of −19.2; −15.7 for a chord of −16.0 |
| One core of an M5 Pro at 48 kHz, by cycles at 4.5 GHz | in silence 0.1 %; a guitar 3.5 % at DRIVE 40 % and 4.0 at 100 %; full-scale noise 10.4 and 13.0 %. At 192 kHz 7.4 % for the guitar and 25 for the noise at 100 % |
| Blocks of 1, 7, 33 and 4800 samples against 480, with every knob moving | the same bits |
| A DRIVE that moves while a sound plays | ends 139 dB from one that always stood there |
| Planted faults | 30, one at a time, 11 of them a reviewer's; the tests notice each |

**Against recordings:** only how the horn and the drum speed up and slow down, as they were fitted to one (F-1647). We found no recording of a cabinet together with the dry sound that went into it, so the tone, the depth of the tremolo and the growl are unchecked.

## Next

- A dry and a recorded sound of one 122, at SLOW, at FAST and standing still, would settle the drum's depth, the walls and full scale.
