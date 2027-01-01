# Phase-Mu75: how it is made

An effect plug-in based on the Musitronics Mu-Tron Bi-Phase: two phasers of six stages each, with two sweep generators and a pedal between them. How to use it is in the [manual](../plugins/phasemu75/README.md).
Diagram: [phase-mu75-flow.html](phase-mu75-flow.html); select a box for what the original does and what ours does.

The name: Mu for Musitronics, 75 for 1975. [Its maker](https://mu-tron.com/vintage-musitronics/mu-tron-prototypes/) dates the two prototypes 1974/75, and gave one to Mick Jagger during the Rolling Stones' tour of 1975. Dealers date the first ones sold 1974 or 1975; the first advertisement we found is from 1976.

## Sources

| Source | Gives |
|---|---|
| ARP Instruments' drawings of its boards, on [Bareille's page](http://m.bareille.free.fr/biphase/the_vintage.htm): 77204 (board 1), a second whose title is cut off (board 2) and 77206, dated 1/11/79 (the supply). "The drawings" | every part with its value, but for two at the bottom of board 2, which the scan cuts off |
| [The owner's manual](https://mu-tron.com/wp-content/uploads/2017/12/Bi-Phase-Owners-Manual-Complete.pdf) | the controls, 0.1 to 18 Hz, less than 1 dB lost, how loud a sound it takes |
| [PedalPCB's Duophase](https://docs.pedalpcb.com/project/DuoPhase.pdf), a clone's parts list | both halves alike; FEEDBACK's 10 k logarithmic pot |
| [A photo of a unit](https://commons.wikimedia.org/wiki/File:Mu-Tron_Bi-Phase.jpg) on Wikimedia Commons | the panel |
| [Polyphony, February 1978](https://www.muzines.co.uk/articles/modifying-the-mu-tron-bi-phase/12300), and [the maker's page on its C-100 controller](https://mu-tron.com/vintage-musitronics/mu-tron-c-100-opti-pot-control-pedal/) | the pedal's volts: 0 to 5 and 0 to 10 |

No recording of a real one that we may use was found, so ours is held against ngspice alone.

## The circuit

The sound path is [`twofold_circuit.rs`](../crates/synth-dsp/src/fx/twofold_circuit.rs), what moves it [`twofold_sweep.rs`](../crates/synth-dsp/src/fx/twofold_sweep.rs). Their parts are in [`circuits/phasemu75`](../circuits/phasemu75/phasor.txt).

| Part | Values | Ours |
|---|---|---|
| Input | 47 nF and 390 k, then 3.9 k and 30 pF, into half a 4558 as a follower | the circuit, but for the 30 pF, which only work above 1 MHz |
| Turning over, and FEEDBACK | half a 4558 with 4.7 k and 4.7 k; what comes back from the last stage goes through a 10 k pot and 6.2 k to its other input, with 4.7 k and 3.3 nF to ground | the circuit |
| Six stages | each half a 4558 with 4.7 k and 4.7 k, 6.8 nF, and 220 k beside a light sensor to ground | the circuit |
| Mixer | the turned sound through 0.47 µF, half a 4558, the foot switch's light sensor, a trimmer, 150 nF and 4.7 k; the sound as it came through 12 k; 470 pF; a follower | the circuit |
| Output | 560 Ω, 10 µF | no part: nothing of it is heard into an ordinary input |
| Generator 1 | the RATE pot or the pedal makes a current; four diodes steer it, by a comparator, into 0.47 µF | sums from the parts |
| Generator 2 | the RATE pot takes a share of a comparator's square into an integrator of 39 k and 0.47 µF | sums from the parts |
| SHAPE | the triangle, or the square through a resistor and a capacitor: 120 k and 0.47 µF, or 10 k and 2.2 µF | sums from the parts |
| DEPTH, SWEEP SYNC | a 10 k pot with 560 Ω below it; half a 4558 that turns the sweep over | sums from the parts |
| LED driver | half a 4558 and a transistor, 220 Ω and a 1 k trimmer under the LED | the circuit, solved once at 257 voltages |
| Light sensors | six round one LED | a law, [Filter-Mu72's](filter-mu72.md) |
| Supply | ±15 V | ±15 V; the chips stop at 13.3 V |

**How a step is worked out.** The op-amps cut a phasor into pieces that each do one sum, and FEEDBACK is the only way round them. So a step needs no search: the last stage's volts are six equal sums in a row, and the loop is one division. Only when a chip is asked for more than its 13.3 V is one number looked for. What the chip that feeds the stages is asked for rises by at most 0.86 of what it gives, so there always is an answer, and only one.

**What makes it sound as it does:**

- **Three notches each, six in a row.** With the sensors at 7 kΩ and no FEEDBACK they are at 968, 3377 and 10,679 Hz, by ngspice. They keep their distance as they move.
- **FEEDBACK makes peaks between the notches,** up to 11.7 dB high, and the notches shallower, to 13 dB.
- **The LED goes out.** DEPTH at 10 takes the sweep from darkness, where a stage turns at 107 Hz, to 9.2 kHz. It spends much of its way low down.
- **Its "sine" is a triangle.** The switch has a sine drawn beside it, but no part of the circuit rounds the wave. What the LED and the sensors make of it does.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The second phasor's LED driver | the scan of board 2 cuts off R116 and the trimmer R132; R117 reads 220 Ω at the cut | 68 k and 1 k, as in phasor A | the list on the drawing ends with R132; the clone has both halves alike |
| R113, in the second driver | 3.6 k, its twin 3.9 k | 3.9 k | the clone has 3.9 k in both |
| R2, before the first chip | reads 39 k, its twin 3.9 k | 3.9 k | no difference in the sound: nothing flows there |
| SHAPE of generator 1 | its two contacts are named the other way round from how they are wired | by the wiring | generator 2 is named as it is wired, and the capacitor that rounds the square is at the contact called SINE |
| Which sweep goes to which phasor | the pins of boards 1 and 2 would swap them | as on the panel | the manual |
| The pedal's volts | 0 to 5; 0 to 10 | 0 to 10 | at 10 V generator 1 gets to 22.3 turns a second, as with its own pot, which gives 21.9 |
| The slowest speed | the manual: 0.1 Hz; a trimmer, R126 | the trimmer at 0.49 | that gives 0.1 Hz |

**What isn't known, and is an assumption here:**

- **The light sensors.** The drawings show six round one LED for each phasor without a type. The foot switch's are marked P873-12. Ours have the law of Filter-Mu72's P873-13, from the same makers and years, with its speed. By that law the foot switch's sensor comes to 4.9 kΩ, and then its trimmer, a 10 k, balances both sounds at a quarter of its way, which speaks for it. If they had a tenth less resistance, the notches would lie a tenth higher.
- **The trimmers.** No procedure for them was found but one that is for sale. Ours stand:
  - for the middle of the sweep, where the LED just goes out with DEPTH at 10; the manual calls the sweep smoothest at about 8;
  - for its brightness, in the middle;
  - for generator 2's swing, where both generators sweep phasor B equally far with DEPTH at 10;
  - for how the sounds mix, where both have 12 kΩ on their way, so that the notches are deepest.
- **The taper of FEEDBACK:** logarithmic, as the clone's.
- **The 4558s** have no limit to their speed. In ngspice chips of 3 MHz change a phasor's curve by 0.7 dB at most, and of 2 MHz by 1.
- **Their supply.** Z12, Z13 and Z14, the chips of the two generators, get 0.6 V less on the upper side, through CR6 and CR7. Ours have the same 13.3 V both ways. By the sums, the triangles of the original end 4.5 % sooner on one side.
- **When the chip that turns the sound back over clips,** with square waves of 10 to 13 V at the jack, its input no longer stays at ground. Ours takes it to stay there, and is then 41 to 49 dB below the sound away from the solver.

## Decisions

| Question | Choice | Why |
|---|---|---|
| Stereo | in a row, both sides go through A and then B. With INPUT B at IN A both sides go into A and B together, A to the left and B to the right; at IN B the left goes through A and the right through B | the original has two inputs and two outputs, and its manual uses them so. In a row its second output alone carries both; a track has two sides |
| Where it starts | in a row, both swept by generator 1 at 0.3 Hz | the sound it is known for |
| Foot switches | each puts out the light that lets its phasor's turned sound through | as the original's. So with both off the sound still goes through the circuit, which changes it little |
| The pedal | a knob, 0 to 1 for 0 to 10 V, that follows a foot pedal over MIDI | the original's is a box of its own |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions): what a loud pickup gives at its peaks |
| How often is the sweep worked out? | about 6000 times a second; the light goes on in a straight line between | at 0.3 turns a second the notches are within a hundredth of a semitone of where eight times as often puts them, at 22 within half a semitone |
| The switch before phasor B | glides over in some hundredths of a second | the original's clicks |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

## What was checked

By the tests in `crates/synth-dsp/src/fx/twofold_tests.rs`, `scripts/biphase_circuit.py` and the checks in `plugins/phasemu75/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, from parts that were typed a second time:
  - **The sound path, soft:** within 0.19 dB from 30 Hz to 8 kHz in six settings of the sensors and FEEDBACK.
  - **Loud:** seven tones of 1 to 15 V are within 0.04 dB, and the harmonics that are above −60 dB within 0.13 dB. ngspice had fast chips that stop at the same volts as ours.
  - **The LED's current:** within 0.2 % at twelve voltages.
  - **The sweep:** the lowest and highest volts at both drivers are within 0.02 V in seven settings, with both shapes, REV and the pedal; the speeds, which are set to ngspice's at the ends of RATE, agree.
  - ngspice has our law for the sensors, so this says nothing about that law.
- **The circuit solver** with the same list of parts: soft sounds are within 1e-12 V of ours while the light moves over its whole range, and with chips that run out of supply within 51 dB below the loudest, where the solver's chips stop a little less sharply.
- **Parts:** the netlists made from our lists and the ones typed for ngspice have the same parts at the same places.
- **Howling:** after a click, a burst and noise at up to three times full scale, each followed by silence and by hiss at −90 dB, at 44.1, 48, 88.2, 96 and 192 kHz, over the switches, DEPTH, FEEDBACK and the pedal: nothing howls. The loudest left is 0.00016 of full scale, which is the hiss.
- **What could throw it off:** noise thirty times over full scale with all knobs jumping, at 8, 48 and 384 kHz. It stayed within its supply, and came back to rest.
- **Rates** from 44.1 to 192 kHz: as loud in each twentieth of a second within 0.03 dB.
- **Folding** at 48 kHz, for tones of 442 to 3110 Hz up to ten times full scale: 77 dB or more below the loudest harmonic.
- **A microvolt** more or less at the input changes the output by less than a microvolt.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples. SHAPE at SQUARE and SYNC are as quick as the light lets them be.
- **Loudness** with pink noise: 4.3 dB quieter as it starts, as six notches take their share, and 3.8 dB louder with both FEEDBACKs full up. With both foot switches off it changes a sound by less than 1 dB between 30 Hz and 8 kHz.
- **The light** follows every switch, DEPTH, the pedal and the foot switches within 71 cents of a sum that was written a second time, and goes on in silence.
- **Tail:** a second after a loud note nothing is left.
- **Cost:** 3.4 % of one core of an M5 Pro for both phasors in stereo with a guitar or a chord, 4 % for noise at ten times full scale, 0.2 % in silence. Written code isn't needed.

**Not done:** no recording of a real one that we may use was found, so nothing here says how near it is to one. Nobody has heard it, or tried it in Logic.
