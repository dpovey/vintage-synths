# Typed blocks: parameters, units and smoothing that the compiler checks

For whoever changes one of the seven synths that are built this way (Mono-M70, Mono-K78, Mono-R82, Poly-S78, Poly-R82, Frankensynth-26 and Twin-Y77), or converts another.
The others work beside them, unchanged. [Interactive diagram](typed-blocks-flow.html) from a parameter to the sound (download it and open it in a browser).

| Piece | Where | What it gives |
|---|---|---|
| `settings!`, one table of parameters | `crates/synth-plugin/src/settings.rs` | an id, what its value means, name, default, range and texts on one line |
| `Hz`, `Semis`, `Octaves`, `Cents`, `Secs`, `Pitch` | `crates/synth-dsp/src/unit.rs` | a cutoff can't be given in semitones, and two pitches can't be added |
| `Rate<Host>`, `Rate<Twice>`, `Pair` | `crates/synth-dsp/src/unit.rs` | an oversampled filter can't be run at the host's rate |
| `smoothed!` | `crates/synth-dsp/src/smoothed.rs` | smoothed controls by name; one left out doesn't compile |
| `Coupling`, `Wander`, `Glide` | `crates/synth-dsp/src/around.rs` | the output capacitor, the slow drift, the slide between notes |

Levels, shares and knobs from 0 to 1 stay plain `f32`.

## To add a parameter

For one that belongs to each of Twin-Y77's layers, go to [controls that are there more than once](#controls-that-are-there-more-than-once).

1. **Add its line at the end of the synth's own table**, in `plugins/<synth>/src/lib.rs`. Projects, patches and learned knobs are saved by the id, so never change
   one that is there. The order is the one in which hosts list the parameters.

   ```rust
   /// What a reader of the voice has to know about it.
   air: f32 = amount("Air", 0.0),
   ```

   `air` is the id, `f32` what the value means, and `"Air"` the name hosts show. Old projects and patches get the default, so choose one that changes nothing.

2. **Use it in the voice** as `p.air`. In Mono-R82, Poly-S78, Poly-R82 and Twin-Y77 the table is the engine's `Patch`. Mono-M70, Mono-K78 and Frankensynth-26 work their
   `Patch` out from the table, so there it also needs a field in `Patch` and a line in `Instrument::patch`.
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

Twin-Y77 has the same sliders for each of two panels and four memories. They have one table, after the synth's own:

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

To add a slider to Twin-Y77's layers, in place of the steps above:

1. **Add its line at the end of `Tone`** in `plugins/twiny77/src/lib.rs`. It is then a parameter of every copy: `i_air`, `ii_air`, `m1_air` and so on. Hosts list the later
   copies one place further down, which changes nothing that is saved.

   ```rust
   /// 0 to 10, as all of them are; the voice takes a tenth of it.
   air: f32 = slider(layer, "Air", 0.0),
   ```

2. **Place it on the panel.** It has no `Ix`: its place in the table is its place in `COLUMNS` and `HEADINGS`, in the same file. A column is how far across it stands, its
   colour, what is printed at its ends, and its label below: `(1402.0, Some(GREY), TEN, "Air")`. The heading is `"Air"`.
3. **Give it a value in every tone,** at the end of the 22 rows in `tones.rs`, and its default at the end of `start` in the test `each_button_brings_its_own_tone` (`lib.rs`).
   For the entries of steps 2 and 3 the compiler asks, but not for the one in `start`: without it that test panics.
4. **Use it in the voice** as `t.air`, where `t` is a layer's `Tone`. To smooth it, add it at the end of the list `tone_goal` in `render`
   (`voice.rs`), and make the two lengths of 12 in that file 13. Some places in that list are read by number.
5. **Run `cargo test -p twiny77`,** and describe it in `plugins/twiny77/README.md`.

Two forms aren't covered: ids that end in a number, such as Bass-R81's `note_1`, and copies that come before the synth's own parameters, as in Digi-Y83 and
Table-P82. They use nih-plug's `#[nested(array)]`.

## To add a filter

1. **Put the circuit in `crates/synth-dsp/src`**, a file with its own tests and a `pub mod` in `lib.rs`: a struct with its state and no knowledge of any synth, here
   `FourPoles`. Solve a feedback loop as a whole, without a sample's delay, or it goes out of tune. Hold the cutoff below 0.45 of the rate: modulation asks for more. The next
   step calls these two:

   ```rust
   pub fn reset(&mut self)
   pub fn process(&mut self, x: f32, cutoff_hz: f32, feedback: f32, sample_rate: f32) -> f32
   ```

2. **Make it a part** in `crates/synth-parts/src/filter.rs`:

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

   `IN` is how hard one oscillator drives it, and dividing by it gives every filter the same level. `resonance` is 0 to 1. With 1 the filter must go on
   ringing by itself, and at `cutoff`. Four equal poles do that from a loop gain of 4, or about 4.2 if the loop clips. Other circuits need another factor, and some a
   corrected cutoff.

3. **Add its line at the end of `FILTERS`** in `crates/synth-parts/src/lists.rs`, and its id at the end of the list in the test `numbers_never_change` (`crates/synth-parts/src/tests.rs`):

   ```rust
   Info { id: "steep", from: "Steep", make: filter::made::<filter::Steep>, has: () },
   ```

   Frankensynth-26 then has it, on its panel too. Patches save a part by its place in this list, so it only grows at the end. A filter with a control that the
   others lack also needs that control: see `twiny77` in Frankensynth-26's `face.rs`.
4. **Run `cargo test -p synth-dsp -p synth-parts -p frankensynth26`.** They check its level alone and with every other part, that it rings at its cutoff with the
   resonance full, and that it can be swapped in while it sounds. Where one fails:

   - `every_filter_rings_at_its_cutoff_when_resonance_is_full`, with a level near 0: the ringing died away, so raise the factor of `resonance`; with a wrong frequency: correct
     the cutoff.
   - another one, over its level: change `IN`, or the level at which the circuit clips.

5. **Name it** in the [table of slots and parts](modular.md#slots-and-their-parts).

**In a synth of its own,** the voice holds a `filter::Steep` and calls `next` inside `rate.twice`:

```rust
use synth_parts::{Filter, filter};   // `next` is in the trait
// ...
let y = rate.twice(|fast, half| self.filter.next(mix[half], cutoff, k.resonance, fast));
let x = self.dec.halve(y);
```

To swap Mono-M70's filter, open `plugins/monom70/src/voice.rs`, change `use synth_parts::filter::MonoM70 as Ladder`, add the trait, and call `next` where it calls `run`. Its
tests of the sound, the cutoff's range, the aliases and the emphasis then fail, as they should. Only Mono-M70's and Poly-S78's filters have `run`. It takes the same
signal and gives it back at the level the synth has inside, `IN` times that of `next`, so another filter in its place is louder by that much. Those two synths use it because
dividing by `IN` and multiplying it back would change the last bits of their sound.

## To convert a synth

1. Keep what it is now. Build with `scripts/check.sh`, then:

   ```sh
   cp -R target/bundle before
   scripts/same_sound.py before sound-before.txt
   scripts/parameters.sh parameters-before.txt <synth>
   ```

2. Turn `params!`, `SynthParams`, its `Default` and `Instrument::patch` into one `settings!` table. Copy names, ranges and order exactly. If the voice wants its
   controls in groups, as Mono-K78 has two filters with the same four knobs, keep its `Patch` and fill it from the table.
3. Give the voice units, `rate.twice` and `smoothed!` where they make it easier to follow. Where a signal also goes somewhere else on its way, ordinary code reads
   better.
4. Build again, make both lists again, and `diff` them. They must be equal. `hz / rate * ratio` and `hz * ratio / rate` differ in the last bit, so
   keep the order of every sum.
5. Compare the CPU time: `scripts/cycles.py before target/bundle <synth>`.

## What still compiles and is wrong

- **Two plain amounts swapped:** the signal and the resonance, or two levels.
- **A `Rate<Twice>` used once a sample.** `Rate::doubled` gives one for coefficients worked out ahead.
- **A wrong unit in a scale of the synth's own,** where a `FloatParam` becomes a `Setting` through `.into()`.

The nine mistakes that must not compile are in `crates/synth-plugin/src/mistakes.rs`, each beside the same code without it. Stable Rust doesn't compare their error codes;
`RUSTC_BOOTSTRAP=1 cargo test -p synth-plugin --doc` does.

## Two things that cost CPU time

- **`twice` calls its closure from one place, in a loop.** Called from two, a big closure isn't inlined, and Frankensynth-26 took up to 23 % more cycles.
- **`Smoothed::next` is not inlined.** In the middle of Frankensynth-26's voice the compiler smoothed one field at a time, for 6 to 8 % more cycles.

## Why this way

Measured on the seven synths against `main` without it (a562194, for Mono-R82 6dde8f3), 29 December 2026:

| | Result |
|---|---|
| Sound | the same to the bit: 460 renders, every patch of every synth |
| Parameters | all 510 of the seven have the same id, place, group, name, default, range and texts |
| CPU, in instructions | Mono-K78 -6.8 %, Mono-M70 -1.7 %, Mono-R82 -0.3 %, Twin-Y77 -0.3 %, Poly-S78 -0.2 %, Frankensynth-26 +1.2 %, Poly-R82 +1.4 %; in cycles none is slower beyond the noise, about 2 % |
| Size of the plug-ins | Twin-Y77 -1.0 %, the others the same |
| Lines, without tests | the seven synths -786, the shared code +649: 137 fewer |

Twin-Y77 gained most: 228 lines fewer, because its layers' sliders were in four lists that had to agree. What it lost are some names: its voice now
says `p.trem_mode` where it said `trem_fast`, since a field is called what its id is.
Mono-K78 gained least, 49 lines: its voice reckons in volts, which have no type, so only its pitches, times and rates changed.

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
| String-A74 | S | nothing known: a flat list, and blocks that already have types |
| Octa-Ob80 | M | its lower half's parameters are among the synth's own, so its two halves need one `Half` read from two places |
| Duo-A78, Quad-R78, Grid-E71, Wire-Om75 | M each | glides of their own; Grid-E71's matrix takes plain amounts |
| Bass-R81, Table-P82, Digi-Y83 | M each | the two forms of copies that `settings!` lacks; Digi-Y83 runs at its chip's rate, which has no type |
| Drum-K79, Drum-R80, Desk-E71, Hybrid-R87, Talk-E77, Sample-F83, the effects | L | parameters made by hand, a chip's rate, or little to gain |

Until then some blocks have two ways in: `Vco::next` takes a plain number, and `Vco::run` a step that knows its rate. New code calls `run`.
