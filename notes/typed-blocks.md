# Typed blocks: parameters, units and smoothing that the compiler checks

For whoever changes Mono-70, Poly-78, Frankensynth-26 or Twin-77, which are built this way, or converts another synth. The others work beside
them, unchanged. [Interactive diagram](typed-blocks-flow.html) from a parameter to the sound (download it and open it in a browser).

| Piece | Where | What it gives |
|---|---|---|
| `settings!`, one table of parameters | `synth-plugin/src/settings.rs` | an id, what its value means, name, default, range and texts on one line |
| `Hz`, `Semis`, `Octaves`, `Cents`, `Secs`, `Pitch` | `synth-dsp/src/unit.rs` | a cutoff can't be given in semitones, and two pitches can't be added |
| `Rate<Host>`, `Rate<Twice>`, `Pair` | `synth-dsp/src/unit.rs` | an oversampled filter can't be run at the host's rate |
| `smoothed!` | `synth-dsp/src/smoothed.rs` | smoothed controls by name; one left out doesn't compile |
| `Coupling`, `Wander`, `Glide` | `synth-dsp/src/around.rs` | the output capacitor, the slow drift, the slide between notes |

Levels, shares and knobs from 0 to 1 stay plain `f32`.

## To add a parameter

1. **Add its line at the end of the synth's own table**, in `plugins/<synth>/src/lib.rs`. Projects, patches and learned knobs are saved by the id, so never change
   one that is there. The order is the one in which hosts list the parameters.

   ```rust
   /// What a reader of the voice has to know about it.
   air: f32 = amount("Air", 0.0),
   ```

   `air` is the id, `f32` what the value means, and `"Air"` the name hosts show. Old projects and patches get the default, so choose one that changes nothing.

2. **Use it in the voice** as `p.air`. In Poly-78 and Twin-77 the table is the engine's `Patch`. Mono-70 and Frankensynth-26 work their `Patch` out from
   the table, so there it also needs a field in `Patch` and a line in `Instrument::patch`.
3. **Put it on the panel:** `c(Ix::air, "Air", Knob)` in a section of `Instrument::panel`.
4. **Run `cargo test -p <synth>`.** A test that spells out a whole `Patch` doesn't compile until it has the new field, and one fails while the parameter is
   missing from the panel.
5. **Describe it** in the synth's manual, `plugins/<synth>/README.md`.

| For | Write | Value |
|---|---|---|
| a level, a depth | `amount(name, default)`, `percent(name, default)` | `f32` |
| a time, a frequency | `time` or `hertz` `(name, default, min, max, power)` | `Secs`, `Hz` |
| a tuning | `cents(name, max)`, `semitones(name, default, min, max)` | `Cents`, `Semis` |
| an on/off button | `button(name, on)` | `bool` |
| a switch with two other names | `either(name, second, &["White", "Pink"])` | `bool`, true for the second |
| a switch for an enum | `choice(name, default, NAMES)`, with `Position` implemented for the enum | the enum |
| a place in a list | `pick(name, default, NAMES)` | `usize` |
| a scale of the synth's own | a function that ends its `FloatParam` or `IntParam` with `.into()` | what the function says; nothing checks it |

### Controls that are there more than once

Twin-77 has 26 sliders for each of two panels and four memories. They have one table, after the synth's own:

```rust
synth_plugin::settings! {
    pub struct Patch {
        // ...
        tone_1: usize = pick("Tone I", 13, TONES_1),
    }
    with {
        tones: [Tone; 2] = chosen,
    }
    for { i: "I" in "Panel I", ii: "II" in "Panel II", m1: "M1" in "Memory 1" /* ... */ }
    pub struct Tone(layer) {
        lpf: f32 = slider_as(layer, "LPF", 5.0, lpf_hz, "Hz"),
        // ...
    }
}
```

- **`for`** lists the copies: how their ids start (`m1_lpf`), what `layer` stands for in the names (`M1 LPF`), and the host's name for the group.
- **`with`** adds fields that a function works out. `chosen` looks at the tone selector and reads only the copy it points at, with `Tone::of(|i| read(Tone::at(copy, i)))`.
  Without such a function nothing reads the copies.
- **A new line in the copies' table** is a new parameter in every copy, and the voice reads it as `p.tones[0].air`. It has no `Ix`, so the panel places it by its position:
  in Twin-77 it needs an entry in `COLUMNS` and `HEADINGS`, and a value in all 22 rows of `tones.rs`. The compiler asks for each. Hosts then list the later copies
  one place further down, which changes nothing that is saved.

Two forms aren't covered: ids that end in a number, such as Bass-81's `note_1`, and copies that come before the synth's own parameters, as in Digi-83 and
Table-82. They use nih-plug's `#[nested(array)]`.

## To add a filter

1. **Put the circuit in `synth-dsp`**, a file with its own tests and a `pub mod` in `lib.rs`: a struct with its state, cutoff in Hz, no knowledge of any synth. Solve a feedback loop as a whole,
   without a sample's delay, or it goes out of tune.
2. **Make it a part** in `synth-parts/src/filter.rs`:

   ```rust
   #[derive(Default)]
   pub struct Steep(FourPoles);
   impl Part for Steep {
       fn clear(&mut self) { self.0.reset(); }
   }
   impl Filter for Steep {
       #[inline]
       fn next(&mut self, x: f32, cutoff: Hz, resonance: f32, rate: Rate<Twice>) -> f32 {
           const IN: f32 = 0.5;
           self.0.process(IN * x, cutoff.0, resonance * 4.0, rate.hz()) / IN
       }
   }
   ```

   `IN` is how hard one oscillator drives it, and dividing by it gives every filter the same level. `resonance` is 0 to 1. With 1 the filter must ring, and at
   `cutoff`: four equal poles do that at a loop gain of 4, other circuits need another factor, and some a corrected cutoff.

3. **Add its line at the end of `FILTERS`** in `synth-parts/src/lists.rs`, and its id at the end of the list in the test `numbers_never_change` (`synth-parts/src/tests.rs`):

   ```rust
   Info { id: "steep", from: "Steep", make: filter::made::<filter::Steep>, has: () },
   ```

   Frankensynth-26 then has it, on its panel too. Patches save a part by its place in this list, so it only grows at the end. A filter with a control that the
   others lack also needs that control: see `twin77` in Frankensynth-26's `face.rs`.
4. **Run `cargo test -p synth-dsp -p synth-parts -p frankensynth26`.** They check its level alone and with every other part, that it rings at its cutoff with the
   resonance full, and that it can be swapped in while it sounds. If only the level is out, change `IN` or the level at which the circuit clips.
5. **Name it** in the [table of slots and parts](modular.md#slots-and-their-parts).

**In a synth of its own,** the voice holds a `filter::Steep` and calls `next` inside `rate.twice`:

```rust
use synth_parts::{Filter, filter};   // `next` is in the trait
// ...
let y = rate.twice(|fast, half| self.filter.next(mix[half], cutoff, k.resonance, fast));
let x = self.dec.halve(y);
```

To swap Mono-70's filter, change its `use synth_parts::filter::Mono70 as Ladder`, add the trait, and call `next` where it calls `run`. Only Mono-70's and Poly-78's filters
have `run`. It takes the same signal and gives it back at the level the synth has inside, `IN` times that of `next`, so another filter in its place is louder by that much.
Those two synths use it because dividing by `IN` and multiplying it back would change the last bits of their sound.

## To convert a synth

1. Keep a list of the sound as it is: build with `scripts/check.sh`, then `scripts/same_sound.py target/bundle before.txt`.
2. Turn `params!`, `SynthParams`, its `Default` and `Instrument::patch` into one `settings!` table. Copy names, ranges and order exactly.
3. Give the voice units, `rate.twice` and `smoothed!` where they make it easier to follow. Where a signal also goes somewhere else on its way, ordinary code reads better.
4. Build again, list the sound again, and `diff` the two. They must be equal. `hz / rate * ratio` and `hz * ratio / rate` differ in the last bit, so
   keep the order of every sum.

## What still compiles and is wrong

- **Two plain amounts swapped:** the signal and the resonance, or two levels.
- **A `Rate<Twice>` used once a sample.** `Rate::doubled` gives one for coefficients worked out ahead.
- **A wrong unit in a scale of the synth's own,** where a `FloatParam` becomes a `Setting` through `.into()`.

The nine mistakes that must not compile are in `synth-plugin/src/mistakes.rs`, each beside the same code without it. Stable Rust doesn't compare their error codes;
`RUSTC_BOOTSTRAP=1 cargo test -p synth-plugin --doc` does.

## Two things that cost CPU time

- **`twice` calls its closure from one place, in a loop.** Called from two, a big closure isn't inlined, and Frankensynth-26 took up to 23 % more cycles.
- **`Smoothed::next` is not inlined.** In the middle of Frankensynth-26's voice the compiler smoothed one field at a time, for 6 to 8 % more cycles.

## Why this way

Measured on the four synths against the same `main` without it (a562194, 29 December 2026):

| | Result |
|---|---|
| Sound | the same to the bit: 460 renders, every patch of every synth |
| Parameters | all 403 of the four have the same id, place, group, name, default, range and texts |
| CPU, in instructions | Mono-70 -1.7 %, Poly-78 -0.2 %, Twin-77 -0.3 %, Frankensynth-26 +1.2 %; in cycles all are within the noise, about 2 % |
| Size of the plug-ins | Twin-77 -1.0 %, the others the same |
| Lines, without tests | the four synths -583, the shared code +636 |

Twin-77 gained most: 228 lines fewer, because its layers' sliders were in four lists that had to agree. What it lost are some names: its voice now
says `p.trem_mode` where it said `trem_fast`, since a field is called what its id is.

| Left out | Why |
|---|---|
| A list of what an engine can do (cables, pressure) | forgetting to list one is silent |
| Types for the nodes and values of a circuit in `circuit.rs` | they would stop one circuit's node being used in another, but no function has two at hand; and `c.resistor(a, b, 22e3)` already says which value is the resistor's |
| A trait for `run` | two filters have it, and nothing takes either |
| One `Block` trait for everything | nothing takes just any block |
| A voice built from type parameters, or an operator to chain blocks | a voice's wiring is its character, and in most a signal goes to more than one place |
| A type for levels and knobs | most sums mix them |
| Units in Frankensynth-26's matrix | every destination takes the same plain amount |

## Next

| Synths | Size | What could make it bigger |
|---|---|---|
| Mono-82, Poly-82, Mono-78, String-74 | S each | nothing known: flat lists, and blocks that already have types |
| Octa-80 | M | its lower half's parameters are among the synth's own, so its two halves need one `Half` read from two places |
| Duo-78, Quad-78, Grid-71, Wire-75 | M each | glides of their own; Grid-71's matrix takes plain amounts |
| Bass-81, Table-82, Digi-83 | M each | the two forms of copies that `settings!` lacks; Digi-83 runs at its chip's rate, which has no type |
| Drum-80, Desk-71, Hybrid-87, Talk-77, Sample-83, the effects | L | parameters made by hand, a chip's rate, or little to gain |

Until then some blocks have two ways in: `Vco::next` takes a plain number, and `Vco::run` a step that knows its rate. New code calls `run`.
