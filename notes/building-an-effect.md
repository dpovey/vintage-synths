# Building an effect from its circuit

For whoever builds the next effect in [the list](next-effects.md): the order that worked for [Phase-Se68](phase-se68.md) and the filters of [Desk-E71](deske71.md), and what each step has ready.
How to cut a circuit up and what the solver can and can't do is in [Circuits from their parts](circuit-solver.md); where a new plug-in has to be entered is in [CONTRIBUTING](../CONTRIBUTING.md#to-add-a-synth-or-an-effect).

| Step | Ready to use | Done when |
|---|---|---|
| 1. Collect the sources | [the list's links](next-effects.md#pedals), [the rules for them](next-effects.md#rules-for-these-sources) | each part has a value, and each conflict between sources is written down |
| 2. Type the drawing as a netlist | `scripts/spice.py`; copy the head of `scripts/vibe_circuit.py` | ngspice gives what was measured on a real one, or it is known why not |
| 3. Build the circuit for the solver | `Circuit`, `Steps::at_rest` | the plug-in's circuit runs and rests |
| 4. Compare the two | `Circuit::netlist`, `bench::hand_over`, `spice.compare` | only parts that are meant to differ do, and small sounds are as loud in both |
| 5. Compare loud sounds | `bench::harmonics` | a test holds ngspice's numbers |
| 6. Make it quick | `bench::code_is_current`, `Steps::by` | the cost is known at rest, with a chord and with loud noise |
| 7. Fit what no drawing says | `lamp.rs` for lamps and light sensors | what wasn't fitted agrees too |
| 8. Make the plug-in | Phase-Se68's crate, `plugins/phasese68` | `scripts/check.sh` passes, and someone else has read the drawing against the code |

## 1. The sources

- Look for a second drawing, or a clone's build document with its parts list and voltages. The Neo-Vibe's settled three questions about the Uni-Vibe.
- Look for a recording of an original too, and on Wikimedia Commons as well: the only one of a Uni-Vibe that we may use was there.
- Write each conflict into a table, with what decided it: [Phase-Se68's](phase-se68.md#where-the-sources-differ-and-what-decided).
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
- **It can't tell whether the drawing was read right,** if both were typed by the same reader. A reviewer who starts from the drawing can: in the ring modulators of Desk-E71 that found trimmers left in the middle.

**Then the curve,** at each setting of the knobs, and against the points of a paper's figure if there is one:

```text
$ scripts/fxmatch.py curve vibe mean
mean, dB
  ngspice:  dip 24.05 Hz -12.5 dB Q 5.11; peak 76.97 Hz 5.1 dB Q 0.58; dip 437.6 Hz -11.7 dB Q 2.69
  ours:     dip 24.02 Hz -12.6 dB Q 5.20; peak 76.85 Hz 5.1 dB Q 0.58; dip 437.5 Hz -11.5 dB Q 2.63
  ...
  ours is at most 0.25 dB from ngspice, at 438 Hz
```

It finds the unit by the `UNIT` at the end of its script, which says which knobs `net` has and which test plays ours:

```python
UNIT = spice.Unit(net=net, out="v(o)", settings={"heel": {"travel": 0}, "toe": {"travel": 1}}, plays=("synth-dsp", "fx::wah::tests::plays"))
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

Points read off a figure go in `scripts/measured/NAME.txt`: lines of hertz and dB, a line `# source: ...`, and `# level: relative` where the figure's 0 dB isn't volts out over volts in. Then `--measured scripts/measured/NAME.txt`.

## 5 and 6. Loud sounds, and the cost

Every circuit so far has the same tests; copy them from [`throb_tests.rs`](../crates/synth-dsp/src/fx/throb_tests.rs):

- the harmonics of a tone at several levels, against ngspice;
- a microvolt more at the input changes nothing that can be heard;
- noise far too loud, with the knobs jumping: no sample is missed, and it comes back to rest;
- silence stays silent while the knobs move;
- `code_is_current`, once the circuit stays as it is: `WRITE=1` makes the file. It takes about a quarter of the time of the lists.

## 7. What no drawing says

Lamps, light sensors, a coil's core. Fit them to a measurement, from several starts, and keep some of the measurement out of the fit: if that agrees too, the model is more than a curve through points. Say which was fitted and which wasn't.

## 8. The plug-in

Besides [what every plug-in needs](../CONTRIBUTING.md#to-add-a-synth-or-an-effect): its demo in `scripts/effect_demos.sh`, its checks beside Phase-Se68's in `scripts/check.sh`, its name in [names](names.md), its row in [the list](next-effects.md), and a line in the notes of the next release. In a demo, change a switch between two notes and not within one: it clips or clicks otherwise.

Move what the next effect will need too into `synth-dsp` when you build it: [what they share](next-effects.md#what-they-share).
