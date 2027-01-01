# Echo-R77: how it is made

An effect plug-in based on the Roland RE-301 Chorus Echo: a loop of tape with three play heads, a chorus and a spring. How to use it is in the [manual](../plugins/echor77/README.md).
Diagram: [echo-r77-flow.html](echo-r77-flow.html); select a box for what the original does and what ours does.

The name: R for Roland, 77 for the year of the service notes' first edition, 30 June 1977.

## Sources

| Source | Gives |
|---|---|
| Roland, RE-301 service notes, second edition, 30 May 1979: [scan](https://archive.org/details/synthmanual-roland-re-301-service-notes), and a [sharper one](https://soundgas.com/blogs/resources/roland-tape-echo-service-manuals): "the notes" | every part of every board, the delays of each head, levels, waveforms, how each trimmer is set |
| Roland, [RE-201 service notes](https://archive.org/details/Roland_RE-101_RE-201_Service_Manual), 30 July 1978 | the same heads, motor and spring by their part numbers; tape speed, 12 to 40 cm/s |
| Tom Erbe, [impulse response of an RE-201](https://tre.ucsd.edu/wp7/?p=1099) | what one real machine's tape path does to each frequency. No licence is stated, so it was measured and isn't in the repository |
| Downing and Terjesen, [a model of an RE-201](https://hajim.rochester.edu/ece/sites/zduan/teaching/ece472/projects/2016/Downing_Terjesen_paper.pdf), 2016 | how long the motor takes from one end of its range to the other |

Not found: a recording of an RE-301 with its dry sound, a measurement of its tape, or a drawing by anybody but Roland.

## The machine

```text
input ─ mixer ─┬─ direct ─────────────────────────────┐
               ├─ recording amplifier ─ TAPE ─ heads ─┼─ tone ─ outputs A and B
               │        └──── INTENSITY ──────┘       │
               └─ limiter ─ chorus chip ──────────────┤
                  echo and chorus ─ spring ───────────┘
```

| Part | In the notes | Ours |
|---|---|---|
| Recording amplifier | IC5b, with a chip (IC7) in its feedback that lifts the treble more as the tape slows down | the circuit, solved at each step, with the chip's curve and the supply's limits |
| Bias | 60 kHz, 70 V at the erase head | not calculated. It is why tape bends a sound evenly and not at its crossing of zero; the curve below is a biased tape's |
| Tape | a loop of 4.5 m | [`tape_loop.rs`](../crates/synth-dsp/src/tape_loop.rs), [below](#the-tape-loop) |
| Heads | 40, 80 and 210 ms at the fastest; 130, 260 and 720 at the slowest | 16, 32 and 85.3 mm behind the recording head, which gives 39.4, 78.8 and 210 ms, and 135, 270 and 720 |
| Sound on sound | a fourth head before the erasing one, with an amplifier of its own to output B. What it plays isn't recorded again | the same: each sound comes back once, a round of 4.06 m later. That length is estimated from the notes' 10, 15 and 35 s |
| Head amplifiers, mixer of heads | a 2SK68A each, then IC13a | the circuit. Two or three heads share one resistor network, so each is softer: by 3.4 and 5.9 dB |
| INTENSITY, ECHO VOLUME, REVERB VOLUME | three pots on one wire | one circuit, as they load each other |
| Chorus | a limiter with a lamp and a light sensor, an MN3004 delay chip at 25 to 125 kHz, filters round it | the filters are the circuit; the chip is [`bucket.rs`](bucket-brigade.md); the limiter and the clock are formulas for their parts |
| Spring | a Z-3F tank, driven by a TA7200P | the springs of [`springs.rs`](../crates/synth-dsp/src/springs.rs), with this tank's times assumed; the amplifiers are the circuit |
| Noise gates | four transistors that shut the outputs in silence | their parts' formulas |
| Tone controls | IC16, two alike | the circuit |
| Motor | PHM-502E-B02, held to its speed by a generator | a lag of 0.15 s and a limit to how fast it speeds up and slows down, fitted to the measured times |

The circuits are in [`tape_echo/circuits.rs`](../crates/synth-dsp/src/tape_echo/circuits.rs), by [the circuit solver](circuit-solver.md); at 44.1 and 48 kHz they run at double rate.

**What makes it sound as it does:**

- **The tape's speed sets its treble.** A head loses by the wavelength on the tape. At 8 kHz ours loses 9 dB at 210 ms, 15 at 340 ms and 35 at 720 ms. The recording amplifier makes up for part of it: at 10 kHz it lifts by 11 dB at 210 ms and by 21 at 720.
- **Each repeat goes through all of it again,** so treble and low bass go first, and a loud sound is bent once more.
- **The heads' two edges hear a little too,** which makes ripples of up to 2 dB below 500 Hz. Their places move with the speed.
- **The speed changes what is played, not what was recorded.** When the motor slides, a sound is off pitch by the speed now over the speed when it was recorded.

## The tape loop

`tape_loop.rs` is a block of its own that knows nothing of this machine. It has the tape, the motor's lag, the heads' losses, and any number of heads at any distance. The caller has the amplifiers and says how fast the motor should go and how it wavers.

- **The tape is kept by time:** one value for each sample, and beside it how far the tape had gone by then, every 16 samples. A head looks for the moment when the tape stood its distance back. So the pitch bends by itself.
- **The losses** of gap, distance and edges follow the textbook's laws by wavelength. They are played by filters of ±1.5 ms, made in advance for 24 speeds.
- **The tape bends by x/√(1 + 2x²/15),** nearly the curve of magnetic particles that the bias has shaken loose. 1 % of third harmonic at 0 VU is assumed.

**For the next machines:**

| Machine | The block gives | Still needed |
|---|---|---|
| Binson Echorec | four heads, any mix of them, and a fixed speed | its steel drum: other losses, no splice, a round of its own length for what the eraser leaves; its valve amplifiers |
| Maestro Echoplex | one head at a distance that changes: `Heads::place_at` | its slider's range and feel, and its amplifier. `Heads` works out the place every 16 samples; a quick slide hasn't been tested |

**Why not what was there:** [`tape.rs`](tape-machine.md) plays a recorded phrase at any speed, with one head and no loss by wavelength; the echo that every synth has is a digital delay. Used as they were: `bucket.rs`, which got one new function to start again from the same state, the springs, `Doubled`, and the circuit solver.

## Fitted, set and assumed

**Fitted to the RE-201 of Tom Erbe:** the heads are 7.8 µm from the magnetic layer, which includes the layer's thickness, with a gap of 9 µm. The edges are 2.57 mm from the middle and pick up 21 %. With the 201's own circuit taken off, that is 0.24 dB rms from the measurement between 70 Hz and 12 kHz, and without the edges 0.50. It assumes that the recording was of head 3, which makes the speed 25 cm/s, and that its ECHO VOLUME stood in the middle.

**Set as the notes tell a technician to:**

| Trimmer | The notes | Ours |
|---|---|---|
| Each head's level | echo as loud as the direct sound | within 0.01 dB |
| Reverb | 80 mV where the direct sound is 88, so −0.83 dB | −0.84 dB, with a band of noise |
| VR18, INTENSITY | with MODE at 1, the echo runs away from 6 to 7 of 10 on | from 66 % at 320 ms. At 210 and 720 ms from 48 to 52 %, and with all heads from 44 % |
| Chorus | 65 mV, so −2.63 dB | −2.71 dB. **Nothing was set for this one:** it follows from the parts |

**Assumed, because no source found says:**

- how loud a sound overloads the tape: 1 % of third harmonic at 0 VU;
- wow and flutter of a machine in good order: four slow waves of 0.03 to 0.04 %, besides the sway that the notes draw, and eight times that with WEAR full up;
- the limiter's light sensor: a common one's law, 15 ms to grip and 80 ms to let go;
- 0.8 V to shut off a 2SK68A; 10 kΩ into the TA7200P and ±6 V out of it; 1.2 µs for the gates in the chorus's clock. With that the clock runs at 27 to 113 kHz where the drawing says 25 to 125;
- the MN3004 loses treble and bends like the MN3007, whose data sheet was fitted for [the chip block](bucket-brigade.md);
- the spring's times: 33 and 41 ms, and 2 s to fade;
- trimmers that the notes set by ear stand in the middle.

### Where the sources differ

| Question | The sources | Ours |
|---|---|---|
| Delays of heads 1 and 2 | the notes' table: 40 and 80 ms at 210, 130 and 260 at 720, so not the same ratio at each end | 3 : 6 : 16, which is its middle row, 60, 120 and 320 ms, and within 4 % of the others |
| How VR11, the recording treble, is set | the notes: treble at the middle speed equal to that at the slowest | its end stop. With these heads the two come nearest there, and never quite equal |

## Decisions

| Question | Choice | Why |
|---|---|---|
| RE-201 or RE-301? | the 301 | asked for; the 301's drawings were found, and it has the chorus and sound on sound besides |
| Mono or stereo? | one machine, fed with the sum of both sides | the original has one tape. Two would cost double |
| REPEAT TIME in what? | ms at head 3 | a song's echo is known in seconds. The original's knob has no scale |
| SYNC | sets the last head that plays | that is the one which is fed back last and carries the beat |
| How loud is 0 VU? | a sine with its peaks at −11 dBFS | leaves the tape 11 dB of headroom below full scale |
| The same sound each time | wow, flutter, hiss and the splice start from the same state at each start | so a bounce is what was heard. They depend on samples played and not on block sizes |
| Rest in silence? | no | a gap between repeats looks like silence, and the splice would lose its place |
| Noise of the machine | only the tape's hiss, with WEAR | hum and hiss of the amplifiers are left out |
| The input's three sensitivities | left out; LEVEL is in dB | they differ by gain alone |

## What the song needs

For the 1980 Doctor Who theme, with VOLUME at 50 %, measured with a soft tone of 600 Hz at 0 VU:

| Wanted | Settings | Repeats, in dB against the direct sound |
|---|---|---|
| one repeat after 0.317 s | MODE 3, REPEAT TIME 317 ms, SINGLE DELAY on | −6.5, then below −95 |
| about six, 0.288 s apart | MODE 3, REPEAT TIME 288 ms, INTENSITY 45 % | −6.4, −12.4, −18.5, −24.5, −30.5, −36.5, −42.5 |

What counts as audible depends on the mix: INTENSITY changes the steps, which are 6 dB at 45 %. Other tones die a little sooner or later than this one.

## What was checked

By the tests in `crates/synth-dsp/src/tape_echo/tests.rs` and `tape_loop_tests.rs`, and `plugins/echor77/checks.sh`:

- **ngspice,** a simulator that shares no code with ours, from drawings typed a second time in `scripts/tape_echo_circuit.py`: all curves within 0.4 dB from 30 Hz to 8 kHz. At 15 kHz within 1.9 dB; that is worst in the filters before the chorus chip, and comes from the step at 96 kHz. The recording amplifier's harmonics when it is driven: within 0.2 % and 0.1 dB.
- **The heads** against their laws at three speeds and four rates, 40 Hz to 11 kHz: within 0.25 dB, the worst at 40 Hz and the slowest speed.
- **Times:** each head plays within 5 µs of its place at any rate while the tape runs evenly. In the whole machine the sway moves a repeat by up to 0.6 ms.
- **The motor:** 3.9 s from the shortest time to the longest and 2.2 s back; measured on an RE-201: 3.8 and 2.1. A tone recorded before a slide plays at 923.7 Hz where the speeds say 923.9.
- **The same each time:** blocks of 1, 17, 64, 1000 and 1024 samples, and a new start after something else, give the same sound to the last bit at 44.1, 48 and 96 kHz. So do two runs in the test host, live and ahead of time.
- **Rates** from 44.1 to 192 kHz: each of four repeats as loud within 0.3 dB.
- **Gaps:** six repeats 720 ms apart come on time and aren't cut, also when the sound starts inside a block of 1024. A soft note after 14 s of digital silence is as loud as at the start, within 0.05 dB.
- **Runaway:** it settles in about half a minute at about −9 dB and stays there.
- **What could throw it off:** noise 30 times over full scale with all knobs jumping, and input that is no number. It stays finite and recovers.
- **A microvolt** more at the input changes the output by less than −130 dB. **Folding** of a loud 7.1 kHz tone: below −100 dB.
- **Cost:** 4.8 % of one core of an M5 Pro at rest, 5.0 with a guitar as it starts, 5.6 with everything on, 6.2 with loud noise. A second run gave 5.6 to 5.9 as it starts and 6.2 to 6.6 with everything on, and the silence after a sound cost no more than the sound. The slowest of 600 blocks of 256 samples took 7.7 % of its time.

**Not done:** it wasn't compared with a real RE-301, nobody has heard it, and it wasn't tried in Logic.
