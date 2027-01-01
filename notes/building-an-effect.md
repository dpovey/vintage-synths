# Building an effect from its circuit

For whoever builds the next effect in [the list](next-effects.md): the order that worked for [Phase-Se68](phase-se68.md) and the filters of [Desk-E71](deske71.md), and what each step has ready.
The commands of `scripts/fxmatch.py`, with what each can't tell, are in [fxmatch](fxmatch.md).
How to cut a circuit up and what the solver can and can't do is in [Circuits from their parts](circuit-solver.md); where a new plug-in has to be entered is in [CONTRIBUTING](../CONTRIBUTING.md#to-add-a-synth-or-an-effect).

| Step | Ready to use | Done when |
|---|---|---|
| 1. Collect the sources | [the list's links](next-effects.md#pedals), [the rules for them](next-effects.md#rules-for-these-sources), `fxmatch.py fetch` for notes of EGFxSet, `fxmatch.py sheet` to read a scan | each part has a value, and each conflict between sources is written down |
| 2. Write the drawing's parts as [a list](../circuits/README.md), and type it as a netlist | `scripts/spice.py`; copy the head of `scripts/vibe_circuit.py`; `fxmatch.py readings` where two people typed it | ngspice gives what was measured on a real one, or it is known why not |
| 3. Build the circuit for the solver | `Circuit`, `Steps::at_rest` | the plug-in's circuit runs and rests |
| 4. Compare the two | `Circuit::netlist`, `bench::hand_over`, `spice.compare`; `fxmatch.py curve` | only parts that are meant to differ do, and small sounds are as loud in both |
| 5. Compare loud sounds | `fxmatch.py drive`, `bench::harmonics` | a test holds ngspice's numbers |
| 6. Make it quick | `bench::code_is_current`, `Steps::by` | the cost is known at rest, with a chord and with loud noise |
| 7. Fit what no drawing says | `fxmatch.py fit` for what shows in a curve; `lamp.rs` for lamps and light sensors | what wasn't fitted agrees too |
| 8. Make the plug-in | Phase-Se68's crate, `plugins/phasese68`; `fxmatch.py pair` and `movement` against recordings, `hit` for a drum or a single note | `scripts/check.sh` passes, and someone else has read the drawing against the code |

## 1. The sources

- Look for a second drawing, or a clone's build document with its parts list and voltages. The Neo-Vibe's settled three questions about the Uni-Vibe.
- Look for a recording of an original too, and on Wikimedia Commons as well: the only one of a Uni-Vibe that we may use was there.
- Write each conflict into a table, with what decided it: [Phase-Se68's](phase-se68.md#where-the-sources-differ-and-what-decided).
- A graph in a PDF is often a vector drawing: its points can be read from the file itself, far closer than by eye. The wah's are in `scripts/measured/`.
- A paper may leave out a stage that it doesn't need, though its measurements went through it: the wah's input buffer, which it only names.
- A part may differ from the drawing where that brings a measured result. Say which, what the drawn one does, which others were tried, and that nobody has looked inside a unit, if so.

## 2. The drawing in ngspice

Do this before any Rust: a value takes seconds to change here.

```python
import spice

def net(gain=300, source="AC 1"):
    return f"""* the first stage
.model q npn(IS=1e-14 BF={gain} BR=4)
Vs vcc 0 9
Vi in 0 DC 0 {source}
R1 in b 68k
L1 b m 0.5
..."""

print(spice.run(net(), "ac dec 100 20 20k", "vm(o)"))                            # hertz and volts
print(spice.together(lambda gain: spice.run(net(gain), "op", "v(c)"), [(100,), (300,)]))   # six at a time
```

- **Compare the volts at rest first**, with those on the drawing or in a clone's build document. They show a wrong resistor sooner than the sound does.
- **Try each doubtful value at both ends of its range,** and write down what it changes. A transistor's gain mostly changes nothing.
- **Hold a chip against its data sheet first,** if it isn't ideal: gain by frequency, speed both ways, and how far its output goes with a load. Each is a plot that ngspice can repeat in a second. The Rat's was wrong in the last one, and that made the wrong harmonics (F-813).
- **Then try a simpler chip against the full one,** on clipped tones as well as soft ones, and report very loud tones apart: an average over both hid what each of them showed (F-811).
- **ngspice is at 27 °C and the solver at 26.8:** a sharp peak moves by a hair, and a tone on its flank by 1 %. Put `.options temp=26.826 tnom=26.826` in the netlist.
- **Let large capacitors settle:** some take seconds (F-679).
- **Don't fit with a simplified circuit** before it has been held against the whole one. A lamp driver with a perfect transistor was 5 % off, and moved the fit (F-668).

## 3. The circuit for the solver

Type it from the drawing again, not from the netlist: then step 4 finds a slip in either. `throb_circuit.rs` is the example.

```rust
let mut steps = Steps::<2>::at_rest(None, &c, &inputs, &outputs, rate, &[0.0, 9.0])?;   // sound, supply
steps.reset();                                                                         // back to rest, for the audio thread
```

- `at_rest` is for a circuit that rests. An oscillator is let run in longer steps first, as in `throb_oscillator.rs`; a filter whose knob moves its volts is charged for each setting, as in `low_pass.rs`.
- Coils: `Circuit::inductor`, with the wire's resistance in series. It doesn't saturate, so a coil or transformer that is driven hard needs more than this.
- Knobs are `swept` resistors, at double the host's rate or more if the circuit bends (`Doubled`).

## 4. The two compared

A test hands over what the solver plays, and the script reads it:

```rust
#[test]
fn netlist() { bench::hand_over(&c.netlist(&inputs, &outputs, &[0.0, 9.0])) }
```
```python
mine = spice.ours("synth-dsp", "fx::wah::tests::netlist")
spice.compare(net(), mine, ("v(o)", spice.outputs(mine)[0]), inputs=("in", "vcc"))   # the drawing's names for our first inputs
```

This is `scripts/vibe_circuit.py wiring` with a resistor at the wrong node and 330 nF for 330 pF, both put in on purpose:

```text
the parts differ:
  a node has R 1.2M, npn base, npn collector; only ours: R 1.2M
  a node has C 1u, R 1.2M, R 6.8k, npn emitter; only the drawing: R 1.2M
  a node has C 330p, R 47k, npn base, npn collector; only the drawing: C 330p; only ours: C 330n
```

- Our netlist has the solver's own curves, and ngspice solves it. If the two netlists agree and the plug-in still differs from them, the fault is in how it is solved: the step, a capacitor that should be `emptied`, a missed sample.
- Parts that only the solver needs, such as 10 pF at a node between two transistors, are listed each time. Expect them by name.
- Diodes and transistors are compared by IS, N and gain. Give the drawing's `.model` the ones that the solver has.
- **What it doesn't see:** op-amps, field-effect transistors and transistor pairs, and equal parts exchanged between like nodes, such as two inputs that lead to the same kind of transistor. The levels show some of it, but only for small sounds, and only of the first input. Loud tones at every input, in step 5, are the real test.
- Where a circuit is solved in pieces, only the piece is compared, and the rest is listed as missing.
- **It can't tell whether the drawing was read right,** if both were typed by the same reader. A second reader can, whose netlist `fxmatch.py readings` compares part by part, or a reviewer who starts from the drawing: in the ring modulators of Desk-E71 that found trimmers left in the middle.

**Then the curve,** at each setting of the knobs, and against the points of a paper's figure if there is one:

```text
$ scripts/fxmatch.py curve vibe bright
bright, dB
  ngspice:  dip 167.7 Hz -29.1 dB; peak 1375 Hz 5.0 dB Q 0.46; dip 9505 Hz -12.0 dB
  ours:     dip 167.6 Hz -29.9 dB; peak 1375 Hz 5.0 dB Q 0.46; dip 9212 Hz -11.8 dB
  ...
  ours is at most 1.42 dB from ngspice with the models that ours has, at 20000 Hz; in steps 4 times as fine 0.09
  what the drawing's models have besides (early) changes at most 0.81 dB, at 168 Hz
```

So here the solver plays the circuit it was given, its steps put the upper notch 3 % low, and leaving out the transistors' Early effect costs 0.8 dB in the depth of a notch.

It finds the unit by the `UNIT` at the end of its script, which says which knobs `net` has and which test plays ours:

```python
UNIT = spice.Unit(net=net, out="v(o)", settings={"heel": {"travel": 0}, "toe": {"travel": 1}},
                  plays=("synth-dsp", "fx::wah::tests::plays"), alike={"early": ""})   # alike: what gives ngspice the models that ours has
```
```rust
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::new(job.rate);
        path.travel(job.knob("travel"));
        move |volts| path.process(volts)
    })
}
```

Points read off a figure go in `scripts/measured/NAME.txt`: lines of hertz and dB, a line `# source: ...`, and `# level: relative` where the figure's 0 dB isn't volts out over volts in. Then `--measured scripts/measured/NAME.txt`. `--within 0.5` ends with an error if anything is further off than that.

It is about small sounds, and knobs that stand still. How to read it: [fxmatch](fxmatch.md#reading-the-results).

## 5 and 6. Loud sounds, and the cost

Every circuit so far has the same tests; copy them from [`throb_tests.rs`](../crates/synth-dsp/src/fx/throb_tests.rs):

- how loud small sounds come out, against ngspice: `bench::answers` plays all the tones at once, as a circuit that bends nothing does to each what it does to it alone;
- the harmonics of a tone at several levels, against ngspice: `scripts/fxmatch.py drive vibe mean` prints them as rows for the test, how far ours is off, and what folds back;
- a microvolt more at the input changes nothing that can be heard;
- noise far too loud, with the knobs jumping: no sample is missed, and it comes back to rest;
- silence stays silent while the knobs move;
- a clipper's folding, at each number of steps a sample: `bench::heard` tells how much there is of each of a thousand frequencies without working out a sine for each sample. A pedal that clips hard needs 8 at 48 kHz: `Raised` in [`oversample.rs`](../crates/synth-dsp/src/oversample.rs) does that (F-812);
- `code_is_current`, once the circuit stays as it is: `scripts/written.py synth-dsp` makes the file, once an empty one is there: copy `EMPTY` from that script, and name the test `the_code_is…`. It takes about a quarter of the time of the lists. If the test says that a divisor comes too near 0, [say how far the knobs go](circuit-solver.md#keep-the-written-code-fitting).

## 7. What no drawing says

Lamps, light sensors, a coil's core. Fit them to a measurement, from several starts, and keep some of the measurement out of the fit: if that agrees too, the model is more than a curve through points. Say which was fitted and which wasn't.

```sh
scripts/fxmatch.py fit wah heel=scripts/measured/wah-heel.txt --hold toe=scripts/measured/wah-toe.txt --free coil=0.3:0.8 loss=1e4:1e6
```

What may move is any argument of `net`. It says which of them the points don't settle.

## 8. The plug-in

Where there is a recording of a real one, hold it against that before its manual says how near it is: `fxmatch.py pair` for what differs by band, level and time, and `movement` for what moves by itself.

A pedal in a box can take the panel style `STOMP`: give it a colour, up to four knobs, a foot switch and, if it has one, a small switch with two positions or a row of push buttons.

**A delay chip** needs no circuit: [`bucket.rs`](bucket-brigade.md) has four, by their data sheets. What is round it is a circuit, and it gets the chip's output as a source.

Besides [what every plug-in needs](../CONTRIBUTING.md#to-add-a-synth-or-an-effect): its demo in `plugins/<id>/demo.sh` (a guitar pedal's has a real guitar, clean and overdriven, by the function `guitar` in `scripts/effect_demos.sh`), its checks in `plugins/<id>/checks.sh`, after [Phase-Se68's](../plugins/phasese68/checks.sh), its name in [names](names.md), its row in [the list](next-effects.md), and a line in the notes of the next release. In a demo, change a switch between two notes and not within one: it clips or clicks otherwise.

**What isn't a number never reaches an effect:** `door.rs` in `synth-dsp` makes silence of it, and of whatever is louder than 1,000 times full scale. An effect needs no guard, only the limit within which its circuit can be solved.

**A host's reset makes the effect as new.** `clear` forgets the sound; if something goes on without a sound, such as a sweep, write `renew` too, which also starts that from its beginning. `check_panel` compares it with a new one.

If a foot moves the original, name that parameter as the effect's `PEDAL`: it then follows a pedal over MIDI, in hosts that send MIDI to effects.

Move what the next effect will need too into `synth-dsp` when you build it: [what they share](next-effects.md#what-they-share).
