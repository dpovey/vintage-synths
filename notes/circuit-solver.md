# Circuits from their parts, in linked modules

For whoever gives a synth's circuit its parts back, so that one can be changed. The first is Bass-R81's filter: its circuit matches a transistor-by-transistor
simulation 12 to 34 dB more closely than the formula it replaced (F-689). The rest of that synth followed: [bassr81.md](bassr81.md).
[Interactive diagram](circuit-solver-flow.html): each module today and as a circuit (download it and open it in a browser).

| Piece | Where | Does |
|---|---|---|
| `Circuit` | `crates/synth-dsp/src/circuit.rs` | the parts list: resistors, capacitors, op-amps, transistors at a fixed current |
| `Circuit::pair`, `diode`, `npn`, `swept` | `crates/synth-dsp/src/solver.rs` | parts that bend: two transistors that share a current, a diode, a whole transistor that saturates, a resistor that moves |
| `Circuit::soft_p_channel`, `zener` | `crates/synth-dsp/src/solver.rs` | a field-effect transistor that opens softly, for a compressor that holds it there; a diode that holds its volts |
| `Circuit::triode`, `pentode` | `crates/synth-dsp/src/solver/valves.rs` | valves, fitted to data sheets: 12AX7A, 12BH7A, 12AU7A (and 6C4), 6AQ5A, 6AU6A and 6550 |
| `Chop` | `crates/synth-dsp/src/chop.rs` | the transistor that chops an envelope with a sound, for any circuit: Drum-R80's noises and its rim shot |
| `Module` | the same | one circuit, solved at each sample |
| `Links` | the same | joins modules, with the same answer as one circuit |
| `Steps` | `crates/synth-dsp/src/steps.rs` | a whole circuit for several voices at once, from a list of steps that is made while the plug-in runs |
| `Tangent` | `crates/synth-dsp/src/tangent.rs` | a valve amplifier that stays near its rest, for one voice: [below](#amplifiers-with-valves) |
| `Board` | `crates/synth-dsp/src/board.rs` | a circuit written down by the names of its nodes, then switched on and brought to rest, for `Steps`: Bass-R81, and Drum-R80's bass drum and metal |
| `Parts` | `crates/synth-dsp/src/parts.rs` | reads a circuit's list of parts and puts it on a `Board` |
| `Linked`, `Whole`, `Together` | `crates/synth-dsp/src/bass_filter.rs` | the example: three modules, the same in one piece to test them against, and as `Steps`; `Loaded` is what Bass-R81 plays |
| `List`, `Board`, `Player` | `crates/synth-dsp/src/breadboard.rs` | a circuit as data, whose parts are changed while it sounds: [the design](live-circuits.md) |
| `Circuit::inductor` | `circuit.rs` | a coil, without its wire's resistance and without a core that saturates |
| `Circuit::netlist`, `code_is_current`, `harmonics` | `crates/synth-dsp/src/bench.rs` | for tests: the circuit for ngspice, whether its generated code is current, and a tone's harmonics |

## Give a circuit its parts

1. **Get the drawing**, with values, and write its parts as a list in [`circuits`](../circuits/README.md), the one place for them. Note where each is from, as in [schematics](schematics.md). `Parts::place` puts the list on a `Board`, and the parts that the sound simplifies or leaves out are named in the code: see `bass` in [`drawn.rs`](../plugins/drumr80/src/kit/drawn.rs).
2. **Cut it into modules** where few wires cross. After an op-amp's output, or a follower's that is hardly loaded, one link goes on. Where the next module loads this one, a second link
   takes the current back. A circuit that is the same on two sides needs only the difference: see the top of `bass_filter.rs`.
3. **Make a knob's part move, not the circuit.** A current is the `size` of a pair, a resistance is `swept`. Building a `Module` allocates, so never while it plays.
4. **Keep transistors as transistors inside a feedback loop.** Followers taken as perfect lose 1 to 2 % too little. Near ringing, that alone put the
   filter 3.5 dB off. Give the ones that amplify their Early effect too, a resistor from collector to emitter of the Early voltage over the current: without it this filter rings by itself, as a stock TB-303 doesn't (F-603).
   Where nothing is near ringing but the transistors shut or run out of volts, leave it out: that resistor goes on conducting then, and made the Uni-Vibe's stages clip 0.4 dB too soon (F-658).
5. **Test it** against the circuit in one piece, against the formula, and against a simulation that shares no code with it, as
   [`bass_filter_circuit.py`](../scripts/bass_filter_circuit.py) is. `scripts/spice.py` says which parts differ from the drawing's: [how to use it](building-an-effect.md#4-the-two-compared).
6. **Say what is emptied within a sample** (`Circuit::emptied`): a capacitor that a transistor shorts. Otherwise its voltage swings from sample to sample and hard strokes sound different (F-621). To find such a place, add a microvolt to the input:
   what comes out must hardly change, as in `a_microvolt_is_not_heard`.
   The same goes for a capacitor that a diode or transistor fills within about a sample, as a pulse does: it is left with more than the pulse had, 22 V from 14 in the worst case (F-746).
   If a coil rings on through such a capacitor, say `Circuit::damped` instead, which neither swings nor ends the ring. And let a test change the input by a billionth: what differs should stay that small (F-2020).
7. **Let a pair that turns over within a sample charge its capacitor with the mean** (`Circuit::switched`, for `Steps`): a comparator, or an input pair with much gain in its loop. Solved only at the end of each sample, high notes lock to whole samples (F-664).
   Only the capacitor's charge is a mean. What the bases take pulls at the feedback at once, so it is an ordinary `pair` beside it; averaged too, high notes go sharp. Tell `switched` how many ohms that current goes through, because the bases' voltage then lingers while the pair turns over (F-697).
8. **Start it at its bias.** A circuit with a supply takes seconds to charge its large capacitors, and thumps. Solve the same circuit without the capacitors once, `charge` each to the volts it would have, and call `begins_here`, so that `settle` goes back there. `Steps::at_rest` does all of it for a circuit that rests in one place, as in `Eight` in [`voicing.rs`](../plugins/stringa74/src/voicing.rs).
9. **Cut an op-amp off where nothing comes back.** Its output doesn't feel what hangs on it, so what follows is a circuit of its own. With Desk-E71's high-pass filters that saved a fifth of the rounds. Give a stage that runs out of volts `Circuit::limited`, not a diode to each supply: with diodes a quarter of the samples of loud noise weren't solved (F-672). Don't call its capacitor `emptied`, though it is far faster than a sample: that takes the treble away (F-673).
10. **Give a node that hangs only on transistors its few picofarads.** When all of them shut, nothing else holds it, and its samples are missed. Desk-E71's ring modulators lost a third of loud noise so, and none with 6 pF and `Steps::opens_at` (F-675).
11. **Solve once what remembers nothing.** Without a capacitor that is heard, the output depends only on the input and the knob. A test solves the circuit for a grid of both and writes a table, as [`shapes.rs`](../plugins/deske71/src/circuits/shapes.rs) does for Desk-E71's wave shapers; playing it costs a few nanoseconds a sample. Take a corner out of the table and keep its place,
    so that it can be put between two samples. Large capacitors that only hold a steady voltage become sources, at the volts where as much flows in as out over a cycle; far below their corner the table is wrong (F-678). Put in what the output drives: one trimmer on the next board moved a corner here from 14 to 19 kHz.
12. **Solve a slow circuit slowly.** Bass-R81's envelopes, with 14 transistors, go at the host's rate and hand two currents on, with every capacitor `all_emptied`; only what makes sound goes faster.
13. **Switch too fast to follow? Take its law from ngspice.** The TB-303's oscillator resets by two transistors that switch each other on, and samples were missed there. [`tb303.py`](../scripts/tb303.py) solves it once, and the plug-in goes by what it finds.

## What it costs

Whole plug-ins as they open, at 48 kHz, for a second of sound. Compare the millions of instructions: they repeat to half a percent. The share of one core of an M5 Pro, in brackets, varies by 8 % and is from a busy Mac, whose cores ran at about 2.3 GHz.
"Before" is main at a878e362, with the first solver (Fuzz-Eh70: 6ad4b5ae). "0.4.0" is main at 29099b2e, just before that release, with the cheaper rounds (F-1021, F-1025). "Now" has written code for the whole sample, and shorter chains of sums (F-1033 to F-1037).

| | Before, music | 0.4.0, music | Now, music | Now, everything at once | Now, silent after a note |
|---|---|---|---|---|---|
| Drive-Pc79 | 1,825 | 977 | 811 (8.0 %) | 2,301 (24.9 %) | 17 (0.1 %) |
| Fuzz-Eh70 | 1,488 | 619 | 538 (5.2 %) | 1,251 (11.4 %) | 17 (0.1 %) |
| Fuzz-Da66 |  | 480 | 371 (4.0 %) | 770 (10.7 %) | 17 (0.1 %) |
| Fuzz-Se73 |  |  | 337 (4.1 %) | 548 (7.9 %) | 17 (0.1 %) |
| Fuzz-Ty75 |  |  | 634 (6.4 %) | 2,097 (21.8 %) | 17 (0.1 %) |
| Fuzz-If75 |  |  | 496 (4.6 %) | 1,504 (12.4 %) | 20 (0.1 %) |
| Drive-Ib79 |  | 832 | 548 (5.4 %) | 889 (13.7 %) | 17 (0.1 %) |
| Phase-Se68 | 1,325 | 580 | 577 (4.7 %) | 2,438 (19.1 %) | 48 (0.4 %) |
| Phase-Mx74 |  | 292 | 244 (2.1 %) | 603 (5.5 %) | 25 (0.2 %) |
| Phase-Mx75 |  | 190 | 147 (1.4 %) | 218 (2.5 %) | 26 (0.2 %) |
| Filter-Ma74 |  | 253 | 214 (1.8 %) | 387 (3.9 %) | 18 (0.1 %) |
| Filter-Sy75 |  |  | 397 (2.9 %) | 720 (5.2 %) | 21 (0.1 %) |
| Flange-Eh78, which has no part that bends |  | 279 | 279 (2.1 %) | 292 (2.2 %) | 20 (0.2 %) |
| Wah-Du82 | 543 | 233 | 206 (1.8 %) | 496 (4.9 %) | 17 (0.1 %) |
| Bass-R81 | 1,415 | 975 | 694 (6.2 %) | 761 (6.9 %) | 182 (1.3 %) |
| Octa-R81 | 1,264 | 715 | 578 (4.7 %) | 1,258 (10.5 %) | 70 (0.5 %) |
| String-A74, whose circuit grew in between | 886 | 516 | 420 (3.1 %) | 546 (4.2 %) | 10 (0.1 %) |
| Desk-E71 | 1,139 | 707 | 580 (4.6 %) | 601 (4.7 %) | 581 (4.6 %) |
| Grid-E71, whose oscillators and output channels also changed | 1,166 | 743 | 633 (6.7 %) | 655 (6.6 %) | 656 (6.8 %) |
| Drum-K66 |  |  | 1,035 (8.3 %) | 2,028 (15.8 %) | 30 (0.2 %) |
| Drum-K79 | 450 | 403 | 330 (3.2 %) | 1,491 (14.6 %) | 72 (0.5 %) |
| Drum-R80 | 56 | 56 | 56 (0.4 %) | 3,433 (31.7 %) | 55 (0.3 %) |
| Drum-R78 |  |  | 444 (4.4 %) | 1,951 (20.4 %) | 60 (0.4 %) |
| Drum-R83 |  | 87 | 84 (0.6 %) | 2,269 (20.9 %) | 82 (0.6 %) |
| Drum-R81 |  |  | 31 (0.2 %) | 3,039 (21.9 %) | 30 (0.2 %) |
| Comp-Te62 |  | 298 | 269 (3.1 %) | 406 (5.1 %) | 181 (1.9 %) |

Drum-R80, Drum-R81 and Drum-R83 open with an empty pattern, so their everything counts: 4,059 and 2,973 for the first and the last in 0.4.0. The sweeps of the phasers and the flanger go on at rest.

Desk-E71 and Grid-E71 go on at full cost once a key has been touched, because their circuits are never off (F-1029). Desk-E71's dearest patch among those measured, Far Carriage, takes 1,755 all the time, 15 % of a core.

## While it runs

`Module` multiplies whole matrices, and its size is fixed when the plug-in is compiled. `Steps::new` takes any `Circuit` instead, and works out which sums it needs: what is zero is left out, what never changes is worked out once, and only what a bending part
touches is done in every round. For Bass-R81's filter that is 76 steps a round, made in 0.5 ms. Each step is done for all voices together. No machine code is made, so it works in any host and in a browser.

| | Use it for | Eight voices, `Module` = 1 | Can change while the plug-in runs |
|---|---|---|---|
| `Module`, `Links` | one voice; a circuit in linked pieces | 1 | values that are a part's `size` |
| `Steps` | several voices; a circuit that is rewired | 0.4 to 0.45 | anything |
| `Steps::by`, from code written before | a stock circuit, if `Steps` is too slow | about 0.1 | values, and with a `List` also types, and parts that are out or bridged |
| `Tangent` | one voice of an amplifier with valves, none of which switches | not compared | inputs; a part's size, which costs a new matrix |

**A stock circuit that is too slow as lists** can go by code: `Steps::write` puts its sums into a Rust file, and `Steps::by` takes that file, if it still fits the circuit, or else the lists. The answers are the same, and it takes about a quarter of the time.
Phase-Se68 (`throb_written.rs`, 570 sums a round) and Desk-E71's filters and ring modulators (`low_pass_code.rs`, `high_pass_code.rs`, `ring_code.rs`) and all of Bass-R81's circuits do this; so do Drum-R80's bass drum, cow bell, cymbal and hi-hats, Octa-R81's filter, String-A74's 8' filters and Drum-K79's snare drum and congas. A test of theirs makes the file and fails when it is old, or when it doesn't fit at a sample rate that hosts use. For a circuit that gets overdriven, `Steps::opens_at` lets a transistor that opens go there at once: in a trial there, a sixth as many samples of loud noise went the slow way. The answers are the same where both find one; in one test it found a sample that was missed without it.

### Amplifiers with valves

`Tangent` works a circuit out around its rest. There every valve is a slope, so the circuit is linear and a sample of it is one matrix. What a valve carries beyond its slope comes from a table of 512 places, and Newton's method solves only those currents.
The answer is the same as `Steps` gives: Organ-H55's circuits agree to 128 dB below the sound or better, and took 2.3 to 2.7 times as long by `Steps`. Everything is counted from the rest, so supplies never appear.

- **Its valves must not switch,** and each needs a grid that holds no steady volts of its own: a part that changes may not carry a steady current, or the rest would move. `Tangent::new` says so if it does.
- **It is for one voice.** For several, or for parts that switch, use `Steps`.
- **Where a sample jumps too far** for Newton's method, it is looked for again from up to 50 other places, spread over the voltages that the parts can have (F-1969). Full-scale noise needs this.
- **`hush` leaves out what can't be heard:** below the current that it is given, a valve counts as its slope alone.
- **Test it against `Steps`** with the same circuit, as `they_are_as_the_solver` in [`plugins/organh55`](../plugins/organh55/src/circuits/tests.rs) does.

**A square wave that switches a transistor** has edges within samples. `Steps::shared` solves such a sample once for each side of the edge and takes the mean by how long each lasts; one solution at the voltage in the middle is ten times further off (F-896). A circuit whose oscillators never stop needs them to have run a while, then `Steps::begins_here`, or its capacitors charge up during the first strokes.

To rewire while it plays, give the circuit as a `List` of named parts to `Board`, which builds and tries the new one, and hands it to its `Player`: [circuits that change while they sound](live-circuits.md). No plug-in offers that yet.
`Steps::new` gives `None` where a node's voltage isn't determined: each needs a way through fixed resistors or a capacitor, as diodes and moving resistors don't count. A `List` adds a leak of 1 GΩ there.

All voices go as many rounds as the slowest needs, but one that is done stays as it is, so the others don't change what it plays.

### What makes a round cheap

[Interactive diagram](solver-round-flow.html): one sample, before and now (download it and open it in a browser). Together these halve what the pedals cost for a guitar (F-1021), and the sound stays the same (F-1022).

- **A shut part asks for no second round.** The volts across a shut diode swing far without any current. If a part is shut before and after a round, so far that it moves no other by more than a nanovolt, it counts as settled (`Curve::still`).
- **The first guess follows a curve,** if that would have been closer in the last sample, and a straight line if not.
- **What a round needs of the parts lies side by side,** sorted by kind, four at a time, and each kind has a loop without a question inside.
- **Moving resistors go by written code too.**
- **Written code works out the whole sample,** not only the sums: every loop over parts, voices and capacitors then has a length that the compiler knows, and runs without asking (F-1033).
- **Few sums wait for each other.** A round takes as long as its longest chain of sums that each need the one before, rather than as long as there are sums. So a long sum is added in pairs, and the test that writes the code tries 300 orders of divisors and keeps the one with the shortest chain among those that are sound wherever a knob stands (F-1034, F-1037).
- **The same goes for what is round the circuit.** A filter that adds 47 products one after the other waits 47 times. The halving filters and the springs' all-passes took more of Desk-E71 and Grid-E71 than their circuits did (F-1035).

Not worth it: a looser limit (F-1023). Don't stop a filter while nobody hears it: the next note begins with a thump (F-1029).

### Add a new kind of part

A valve, for example. What it does is a `Curve` in `crates/synth-dsp/src/solver/curve.rs`. A part that is taken for another kind carries the wrong current and nothing says so, so every `match` on a `Curve` names all of them: the compiler asks for the new one in each place.

| Where | What it needs |
|---|---|
| `Curve::since` | the current and its slope at any voltage, for a size of 1. What is no number has to stay none |
| `Curve::step` | where to look next, if the straight line leads too far |
| `reach`, `near`, `volts`, `steep` | how far it goes in a sample, when two answers are the same, its scale in volts, its steepest slope |
| `Curve::gone` | the same kind, carrying nothing |
| `Curve::still` | the voltage below which it carries nothing that counts; minus infinity if there is none. If its size moves, `Steps::size` has to work that out again, as it does for diodes |
| `Kind::of` in `steps.rs` | a `Kind` of its own, unless its sums are exactly another's |
| `steps.rs`, where `slots` is filled | the new `Kind` at the end of the row, and where it ends in `kinds`. Left out, the circuit isn't made: a check counts the parts |
| `Steps::bend` | a loop over its bunches, behind a check that there are any: an empty one costs every other circuit 1 to 2 %. The one for `Kind::Mean` asks `Curve::since` part by part, which is right for every curve and slower. A build for tests checks each circuit's parts against `Curve::since`, as a part in another kind's loop carries the wrong current |
| `Steps::compare` | the jumps of its `step`, for the quick rounds |
| `a_bunch_of_parts_is_as_each_by_itself`, `a_still_part_conducts_next_to_nothing` | the new curve in their lists |

Then `scripts/written.py`: the code of every circuit says how many kinds there are.

### Keep the written code fitting

Code written at one sample rate has to fit at all of them, and with every value of the parts. So the lists may depend on how the parts are joined, never on what a number comes to. A 1 that stands in the equations, as an op-amp's do, needs no multiplication. A number that only comes out as 1 is multiplied like any other (F-1030).
To take a part out, leave its place: a resistor of 10^12 Ω, a capacitor of 10^-18 F, and `Curve::gone` with a size of 0 for a part that bends. Turned into another kind, it would get another place in the lists, and the code wouldn't fit.
**To write it anew,** after a change to a circuit or to the solver, or for code from an older branch: `scripts/written.py`, with the names of crates or without. Code that still fits its circuit stays as it is; for the rest it looks for an order of divisors and writes the code. `--new` searches all of them again. The search runs only in a build with debug assertions, so not with `--release`. The script ends with an error if a file stays empty or a test fails; the test that writes a file has to be named `the_code_is…`.
**Say how far a knob goes** where that isn't far: `Circuit::goes`. While written code plays, nothing looks at its divisors, so its test does: none may come under 10^-4 of the largest in its place, or change its sign, with everything that moves at either end. For a resistor without `goes` that is from 10^-12 to 10 siemens, and some circuits have no order that is sound all over that: Phase-Mx74's switch goes from 1 TΩ to 24 kΩ. A pair or chip whose current sets a filter's frequency has no such range by itself, so say it, from the clamp that holds the frequency; count what the step's length stretches it by. A build with debug assertions stops where a part goes further than was said, or where one that bends moves in written code and nothing was said.
**One file for several circuits,** whose parts only have other values: `bench::code_is_current_for` takes them all, and looks for an order that is sound in each.

Code also says which divisor to take next, and one that was large in the circuit as drawn may be next to nothing once a part is out. `Steps::by` then goes by the lists in the solver's own order: as exact, and slower (F-1031).

## Which synths can have it

A synth moves where its circuit is known, even if it then sounds the same: the aim is the original's circuit, and to learn from it. Sizes compare the rows with each other.

| Step | Synths | What changes | Size | Risk |
|---|---|---|---|---|
| done | Bass-R81 | [the whole voice](bassr81.md), from the gate to the socket. Only the saw's reset is a law, taken from ngspice | M | |
| 2 | Drum-R80, Drum-K79, String-A74 | their parts already sound through `Circuit`; diodes and choppers, joined by hand, become modules. Done in Drum-R80 ([F-890](findings.md#drum-r80-based-on-the-roland-tr-808)), and in Drum-K79 for the snare drum and the congas. Drum-K79's metal drums stay as they are: their transistors switch many times a sample, and each edge is worked out between samples; `Steps::shared` could now do that for a circuit too, which nobody has tried there. Done in String-A74 for the brass, the only part of its filters with transistors that amplify (F-649) | M | must stay the same to the ear; a drum's stroke is a sudden step, the hardest case |
| done | Mono-Ob74 | [the filter](mono-ob74.md#the-filter) with its two CA3080s, FETs and diodes; the other stages are formulas held to ngspice | S | |
| done | Desk-E71 | [filters 1 to 4](deske71.md#the-low-pass-filters-part-by-part) and [5 to 8](deske71.md#the-high-pass-filters-part-by-part); [ring modulators](deske71.md#the-ring-modulators-part-by-part); [wave shapers](deske71.md#the-wave-shapers-part-by-part), from a table, at hardly any cost | M | |
| 3 | Grid-E71 | done: [its filter](gride71.md#the-filter-part-by-part), and [its ring modulator](gride71.md#the-ring-modulator-part-by-part); [its oscillators' waves](gride71.md#the-oscillators-part-by-part), from a table, under 1 %; its noise's tone network; [its output channels](gride71.md#the-output-channels-part-by-part), worked out directly, as is [its envelope shaper's sound](gride71.md#the-envelope-shaper-part-by-part), and the gains of [its reverberation's mixer](gride71.md#the-reverberations-mixer) | M | its sound may change (decided 2026-12-31), so its patches are set again |
| 4 | Mono-K78, Wire-Om75 | the filters of the MS-20's service manual; the timbre boards | M | the MS-20's early filter is on Korg's own chip, whose inside isn't drawn |
| 5 | Duo-A78, Twin-Y77 | filters from their service manuals | L | potted or custom chips; Twin-Y77 has sixteen filters, so cost |
| 6 | Quad-R78, Octa-Ob80, Poly-R82, Mono-R82, Poly-S78, Table-P82, Mono-M70 | what is around the filter chip; the chip itself stays a formula, or a pair for each stage | L | polyphony, so cost; for four of them no schematic is among our sources yet: Mono-M70, Mono-R82, Poly-R82, Poly-S78 |
| done | Phase-Se68 | the whole sound path of the [Uni-Vibe](phase-se68.md), ten transistors, plays from its parts, and so do its oscillator and what drives the lamp; the lamp's wire and the light sensors are models | M | |
| done | Wah-Du82 | the whole sound path of the [Cry Baby](wah-du82.md), four transistors and a coil | S | |
| done | Drive-Pc79 | the whole sound path of the [Rat](drive-pc79.md), with a simpler model of its chip; 8 steps a sample | S | |
| done | Fuzz-Eh70 | the whole sound path of the [Big Muff](fuzz-eh70.md) in four versions, which share one list of steps; 4 steps a sample | S | |
| done | Filter-Ma74 | the whole sound path of the [Maestro FSH-1](filter-ma74.md), a follower and two CA3080s; its envelope follower, clock and sample-and-hold are formulas, worked out once a sample | S | |
| done | Filter-Sy75 | the whole sound path of the [Harmonic Energizer](filter-sy75.md), a follower and the four amplifiers of two TL022; 4 steps a sample | S | |
| done | Filter-Mu72 | the whole sound path of the [Mu-Tron III](filter-mu72.md), four op-amps; its envelope follower, lamp and light sensors are formulas, worked out once a sample | S | |
| done | Organ-Vo66 | the [Vox Continental's](organ-vo66.md) generator cards, 14 transistors each, solved beforehand at 8 million steps a second, and played from their harmonics; its preamplifiers and its vibrato as you play. | M | |
| done | Flange-Eh78 | the sound path of the [Deluxe Electric Mistress](flange-eh78.md) round its delay chip, which is a [block of its own](bucket-brigade.md); nothing in it bends, so it is a linear circuit | S | |
| done | Chorus-Bo85 | the sound path of the [Boss DC-2](chorus-bo85.md) round its two delay chips and its [compander](compander.md), both blocks of their own; the rest is linear | S | |
| done | Chorus-R79 | the sound path of the [Roland Dimension D](chorus-r79.md), both sides, round the same two blocks; the rest is linear | S | |
| done | Echo-Eh78 | the sound path of the [Deluxe Memory Man](echo-eh78.md) round the same two blocks, with feedback round both; its first amplifier, which cuts sounds off, is solved by hand and the rest is linear | S | |
| done | Echo-Bo81 | the sound path of the [Boss DM-2](echo-bo81.md) round the same two blocks, as four circuits with four transistors and two op-amps that stop at their supply; the foot switch's transistor is a resistance that moves | S | |
| done | Chorus-Bo79 | the sound path of the [Boss CE-2](chorus-bo79.md) round one delay chip, as four circuits with three transistors and two op-amps that stop at their supply; its triangle is solved for two capacitors | S | |
| done | Echo-R77 | the amplifiers, pots and tone controls of the [RE-301](echo-r77.md); the recording amplifier bends, the rest is linear. Tape, motor, delay chip and spring are models | M | |
| done | Fuzz-Da66 | the whole sound path of the [Fuzz Face and the Rangemaster](fuzz-da66.md), with the guitar's coil and volume pot before it; three fuzzes share one list of steps; 4 steps a sample | S | |
| done | Fuzz-Se73 | the whole sound path of the [FY-2](fuzz-se73.md), two transistors and a filter, with the guitar before it; 4 steps a sample | S | |
| done | Fuzz-Ty75 | the whole sound path of the [Octavia](fuzz-ty75.md), three transistors, a transformer as resistors round one coil, and two diodes, with the guitar before it; 4 steps a sample | S | |
| done | Fuzz-If75 | the whole sound path of the [Harmonic Percolator](fuzz-if75.md) in two sets of values, two transistors and two diodes, with the guitar before it; 4 steps a sample | S | |
| done | Phase-Mx74 | the whole sound path of the [Phase 90](phase-mx74.md), with ideal chips, and its oscillator | S | |
| done | Drive-Ib79 | the whole sound path of the [Tube Screamer](drive-ib79.md) in two versions and of the SD-1, cut at the chips' outputs into four circuits; 4 steps a sample | S | |
| done | Phase-Mx75 | the whole sound path of the [Phase 45](phase-mx75.md), with ideal chips in its stages, and its oscillator | S | |
| done | Phase-Mu75 | both sound paths of the [Bi-Phase](phase-mu75.md), twenty op-amps, worked out by hand from the same list of parts, as its ideal chips cut them into pieces of one sum each; the solver gives the same and is the test. The solver makes a table of what lights its LEDs; its sweep generators are formulas | M | |
| done | Comp-Ad72 | the transistor that turns the sound down in the [F760X](comp-ad72.md); what only bends round it is solved once, when the plug-in starts, and played as curves | S | |
| done | Comp-Ur70 | the transistor that turns the sound down in the [1176LN](comp-ur70.md) with the three of its preamplifier, as half of the sound goes back to its gate; the line amplifier as a curve, the side chain's capacitors by hand | S | |
| done | Phase-Eh74 | the whole sound path of the [Small Stone](phase-eh74.md), its four chips a [block of their own](../crates/synth-dsp/src/transconductance.rs); its sweep is the circuit's two turning points and the curve between, as formulas | S | |
| done | Flange-An79 | the whole sound path of the [A/DA Flanger](flange-an79.md) round its delay chip, and its threshold. Its sweep is formulas and a table | M | |
| done | Phase-Mx76 | the oscillator of the [Phase 100](phase-mx76.md) with the transistors that light its LEDs. Its sound path is formulas, one for each stage, held to the solver and to ngspice | S | |
| – | Phase-Cm74, Chorus-R82, Ensemble-A74, Talk-E76, Talk-E77 | not looked into yet | ? | |
| no | Digi-Y83, Hybrid-R87, Sample-F83, Drum-L82, Drum-Ob80, Pitch-Ev75, Tape-70 | digital or sampled, or a tape machine: the sound isn't in a circuit of parts | | |

Frankensynth-26 takes its parts from the others, and gets theirs.

## Noise

Every part's own noise is a small random current beside it, so the solver could take it in where it arises and the circuit would colour it. Nothing does yet. Calculated for this
filter, each source is 76 to 90 dB below the saw. That is where the trace now fed to other filters lies (-80 dB, F-554), so it
would start a filter ringing by itself, and hardly be heard otherwise. The hiss that people know from old machines comes from elsewhere: bucket-brigade delays,
amplifiers after the filter, supplies.

## Limits

- A module needs an answer of its own. An amplifier that is fed back exactly once, with its load in another module, has none and can't be cut there.
- A circuit with a memory, such as a flip-flop, has to keep the loop that remembers inside one module. Cut through it, 1 to 2 % of samples didn't settle in a trial.
- Bass-R81's amplifier Q21 is a pair, so it doesn't saturate at its loudest. `npn` would. Against ngspice, where it can, the loudest note is within what the transistors' spread does.
- A resistor or capacitor that isn't `swept` changes only by building the module again.
- `Steps` has no links: it takes a circuit in one piece.
- After 12 rounds without an answer, parts are held back and let go step by step until they settle on an answer that lasts. What then goes to and fro between two answers is held again after every 40 rounds (F-2006). `Steps::saves_rounds` has that way solve only for the parts that conduct, and once for sides that ask the same: for a circuit with many grids and rectifiers, whose dearest moments it nearly halved (F-2008). The breadboard doesn't use it: it judges a circuit's cost with both sides alike. A sample that doesn't settle within 100 more rounds is silent: 148 of 2.4 million in circuits put together by chance (F-605). With the pedal phaser and white noise at full scale it is 156 in 46 million (F-1022). After 256 of those in a row the voice's capacitors are emptied and it starts afresh. If many are that hard, they get about 16 rounds each on average, and up to 12 more that were tried the short way, so that the cost has a limit. In 200,000 samples of
  noise, 32 times the saw's level, with the knobs jumping, none was missed, and none needed more than 7 rounds.
