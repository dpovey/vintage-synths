# Circuits that change while they sound

A player opens a pedal's circuit, gives a part another value or type, takes it out, bridges it or adds one, and hears it while the note goes on.
This is the plan for that, and the state of it: the engine is built and measured ([`breadboard`](../crates/synth-dsp/src/breadboard.rs)); the editor and the pages aren't.
[Interactive diagram](live-circuits-flow.html): every step, today against the proposal (download it and open it in a browser).

**Recommended:** build the editor inside Drive-Pc79 first, as a window that any plug-in with a parts list can open. Then let its "how it works" page use the same list and the same solver.

| Question | Answer | Measured |
|---|---|---|
| Does a change click? | No. Nothing in the sound moves faster than in one of the two circuits by itself; a plain exchange jumps by up to 0.76 V | 15 sorts of change, each in silence, on a clean note and on a distorted one |
| Is it the right circuit afterwards? | Yes: within 0.001 dB in level and 0.05 dB in harmonics | 13 changed circuits against ngspice, two tones each |
| How long does a change take? | 7 to 21 ms to build and try, away from the sound; then 25 ms to fade over | [below](#what-it-costs) |
| What does it cost to play? | Drive-Pc79's circuit in stereo, for a chord: 10 % of one core with another value or type or a part out, 22 to 25 % with a part added | [below](#what-it-costs) |
| Can it be broken? | Not by 336 changes by chance: nothing louder than 7.5 V came out, and the stock circuit was itself again afterwards | |

Nobody has listened to it yet.

## The circuit is a list

A `List` holds parts: a name, a kind with its value or type, and the net at each end. Nets have names too. Drive-Pc79's own circuit is now such a list ([`rat_circuit.rs`](../crates/synth-dsp/src/fx/rat_circuit.rs)), and plays the same to the bit as before.
Sound, drawing and page are made from it:

- **Sound:** `List::wired` makes the solver's circuit. It adds the board's leakage, 1 GΩ, to a net that nothing else holds, without which the solver has no answer.
- **Drawing:** a table beside the list with a place for each part, by name, and the wires. A test makes sure that the drawn wires join what the list joins.
- **Page:** a test writes list, drawing and ready-made changes to a JSON file, and fails when the file is old.

| Instead | Why not |
|---|---|
| The drawing is the source, and the list follows from where wires touch, as in the [articles](how-it-works.md) | a player's change would have to be drawn before it can be heard, and circuits without a drawing couldn't be changed. The check on the drawing gives the same safety |
| Rust calls, as other circuits have it | they have no names, so neither a player nor a saved project can point at a part |
| Blocks in series and side by side, as [`schematic`](schematics.md) has them | feedback around several parts doesn't fit, and a player can connect anything to anything |

**A changed circuit keeps the stock drawing.** It shows what a person with a soldering iron would leave: another value, a gap, a wire across, a lead that goes elsewhere, a new part on two leads. Nothing else moves.

**Types are named.** `1N914`, `red-LED`, `J201` stand in tables ([`types.rs`](../crates/synth-dsp/src/breadboard/types.rs)). A project keeps the name, so it gets a better model when there is one.
Only the Rat's own types are checked against anything. The germanium diode, the LED, the other transistors and chips are typical values, to be set from data sheets before the editor offers them.

## What a change does

A change is one line of text, and a circuit's changes are such lines:

```text
D1 = red-LED
C3 out
C5 bridged
R4.2 > ground
X1 + capacitor 47n clipped ground
```

1. **Look.** Unknown names, impossible values, and wires that short a supply are refused at once.
2. **Rest.** The new circuit's resting point is solved. Each capacitor then gets that, plus as many volts as the old one was away from its own rest: found by the part's name, never by its position.
3. **Try.** 44 ms that nobody hears: a note, noise far too loud, silence. It gives the cost, the loudness, whether each sample has an answer, and whether the circuit goes on by itself.
4. **Hand over.** The sound takes the circuit before its next block, without waiting, and neither takes nor frees memory. The new one runs 5 ms unheard, then fades in over 20 ms.

| Instead of step 2 | Why not |
|---|---|
| Keep the capacitors' volts as they are | right for a value, wrong where the resting point moves: another transistor then jumps by 0.76 V in silence, and a bridged capacitor by 0.12 V |
| Start the new circuit at rest | the note's volts are lost, and the fade is between two different moments of it |
| Fade only | the thump of the new circuit is still there after 20 ms, as large capacitors take seconds |

**A removed part keeps its place** in the solver's sums, with next to nothing in it, and a bridged one gets a wire beside it. So the [code written for the stock circuit](circuit-solver.md#while-it-runs) still fits every change of a value or type and every part that is out or bridged.
Only an added part or a moved end goes by the slower lists.

## When it goes wrong

| The circuit | What happens |
|---|---|
| can't be connected so, shorts a supply, or puts a junction straight across one | refused by looking; the old one goes on, and the part is named |
| has no answer, or misses more than one sample in a thousand of the trial | refused by the trial. The part at fault is found by leaving out one change after another until it plays |
| takes more than the limit | refused the same way, by the number of sums it needs. A clock would allow on one computer what it refuses on another |
| fails later, while it plays | the circuit before comes back within 2 ms, and the editor is told. No player waits for a circuit: a sample gets a fixed number of rounds and then goes on |
| is silent, or sings by itself | it plays, because that is its true answer. The editor says so, with the pitch, and undo is one click |
| is much louder | what leaves the circuit stops at 20 V, and VOLUME comes after it. A switch brings every change to the stock circuit's loudness, so that louder isn't taken for better |

Refusals are rare. Of 200 with up to four parts added by chance, some between supplies, the trial refused three, and six were refused by looking because a junction would lie straight across a supply.

Not covered: a part that gets too hot. Only a junction straight across a supply is refused; with a resistor of 1 Ω before it, it plays. The editor could show watts beside each part, as a later step.

## Where it is kept

**In the project,** as the lines above, in the plug-in's state beside the window's size. No change writes nothing, so old projects are untouched. A line that a version doesn't know is told and left out.
A circuit isn't a parameter, so a host can't automate it, and the host's undo doesn't know it: the editor has its own.
When a project opens, the circuit has to be built before the first block, or a render would begin with the stock one.

**In patches** of a synth, the same lines. **Ready-made changes** are the same text again, with what it does, why, and a source. The text can be copied from one project to another.

The texts have to come from the circuit, not from what is said about it. Unequal diodes are said to make a pedal clip unevenly. In this circuit the 4.7 µF before them charges until both conduct equally:
with one red LED the tone is halfway between two silicon diodes and two LEDs (0.68, 1.28 and 1.86 V), and its second harmonic stays 18 dB down. With one diode taken out it is as loud as with none (3.00 V, F-1042).

## Inside each plug-in

| | For | Against |
|---|---|---|
| **An editor that any circuit plug-in opens: recommended** | a project keeps its pedal, knobs and name; a learner starts from a sound that is known; the unit supplies only its list, drawing and texts | each unit has to get its list first |
| One plug-in that opens any of our circuits | one place to learn | a circuit's knobs, inputs and voices differ, so its parameters would have no fixed meaning, and a saved project would depend on which circuit is open. Pedals and polyphonic synths don't fit one shape |

The second can come later at little cost, as a bench for circuits of one's own: it would open the same editor on an empty list.

## The pages

**The Rust solver should make the live sound on the pages, under the tutorial's `live.js`.** The page's own solver stays for every calculated number and every check.

| One circuit, for a chord, in Node | The page's solver | The plug-ins', as WebAssembly |
|---|---|---|
| The Rat at 8 steps a sample | 76 %, in mono, with a simpler chip | 32 % in stereo by lists, 17 % by written code |
| The TB-303's filter, mono, 2 steps | 104 %: too slow to play | 39 % |
| The same at 4 steps | 202 % | 68 % |

Percent of one core of an M5 Pro. The WebAssembly is 136 KB compressed, with all the lists and types.
Both give the same answer: for two tones through the TB-303's filter they are 98 dB apart, from 2 steps a sample on. For sawtooth waves at 2 and 4 steps they are only 24 and 27 dB apart, because each takes a jump between two steps in its own way. A live source with jumps has to be rounded off first, as the plug-ins' oscillators are.

- **`Voice` in `live.js` stays what a figure talks to.** `job.parts` and `set({values, at, closed})` go on working. A circuit that can be rewired says so in its job, and `Voice` then asks the plug-ins' solver. `set({changes})` takes the text above.
- **What a figure carries from one circuit to the next goes by name.** `state` and `resume` now go by position, which a new part would shift. `Player` already does it by name.
- **The guide's oscillators stay with the page's solver.** `timed` finds the moment at which an inverter turns over; ours has no inverter, NAND gate, comparator or switch as a part of a list, and no pot with a wiper. Those kinds come when a page needs them.
- **No article's number moves,** because `solver.js` isn't touched: `claims.mjs`, `against_ngspice.mjs` and `guide.mjs` run as they are. One check is added, which plays the same parts through both solvers and ngspice.
- **The sound thread doesn't build.** It has 2.7 ms for a block, and building takes 2.4 ms there without the trial and 10 to 33 with it. So the page builds and tries in a worker, and sends the finished lists as bytes, which the sound thread only has to unpack. That packing is to be written.
- **A slow computer goes at 4 steps** instead of 8, which halves the cost and lets more fold back: at worst 50 dB below the tone instead of 62 (F-812).

| Instead | Why not |
|---|---|
| One solver for everything, ours | the page's is the only check on ours besides ngspice, and all three articles' numbers would have to be made again |
| The page's solver for live circuits too | a TB-303's filter can't be played with it, and the page and the plug-in would differ |

Not measured: a real browser, and one that is slowed down.

## What it costs

Percent of one core of an M5 Pro for Drive-Pc79's circuit in stereo at 48 kHz: the circuit alone, without its oversampling filters. The Mac was busy, so these are from the quarter of the blocks that ran least disturbed.

| | At rest | A chord | White noise at full scale |
|---|---|---|---|
| Written code, 8 steps a sample: stock, or a value, a type, a part out or bridged | 8 | 10 to 11 | 26 to 32 |
| Lists, 8 steps: a part added or an end moved | 16 to 20 | 18 to 25 | 45 to 65 |
| Lists, 4 steps | 8 to 9 | 12 to 15 | 28 to 39 |

**Lists take about twice as long as the written code here,** not four times as with other circuits. While one circuit fades into the other both are solved, so for 25 ms it is the sum of two lines: 35 % at most for a chord.

**That is affordable at 8 steps,** and nothing has to change for it. If a circuit grows too dear, in this order:

1. **A limit.** The trial counts a circuit's sums: 215 a step for the Rat, 238 with another diode. Proposed: up to 450, about 45 % of a core for a chord, and above it the part is refused by name.
2. **4 steps a sample,** as a choice in the editor for a slow computer.
3. **Code written for the ready-made changes** that add a part. The test that writes the stock circuit's code can write theirs.

Machine code made while the plug-in runs would be faster still, but hosts and systems may forbid it, and a browser would need a second kind.

Building takes 7 to 21 ms, nearly all of it the trial; lists and resting point take 0.6 to 2.3. Taking the circuit over costs the sound thread about 1 µs. On a loaded computer single builds took up to 49 ms, which delays the change and not the sound.

## Order

Sizes are relative to each other.

| Step | What | Size | What could go wrong |
|---|---|---|---|
| done | the engine: lists, changes, trial, hand-over; the Rat as a list | M | |
| 1 | Drive-Pc79's drawing, editor, saving, and its ready-made changes with sources; types from data sheets | L | a drawing that is clear at the window's size; drags that work in every host; screen readers |
| 2 | The Rat's page, with the same list and the solver as WebAssembly | M | the sound thread of a slow computer; pages opened from a file |
| 3 | Wah-Du82: a coil and three transistors | S | its pot has a wiper, which a list can't say yet |
| 4 | Bass-R81's filter, for the TB-303's capacitors | M | `Loaded` drives its ladder's pairs from outside, sample by sample, and combines parts. A list needs a kind for that, and voices that are exchanged together |
| 5 | Phase-Se68, Drum-R80, String-A74, Desk-E71, a unit at a time | S to M each | several circuits in one plug-in: which one is open |

The Rat first because its modifications are famous, its circuit is checked against ngspice and it has 25 parts. The TB-303's capacitors come after it, since its circuit is the harder one to make a list of.

## Not decided

- Whether the switch for equal loudness is on at first. Proposed: off, as a real pedal has none.
- Whether a changed circuit shows on the panel when the editor is shut. Proposed: yes, a small mark, or a project sounds unlike its pedal for no visible reason.
- Where values can go: any value, or the standard ones that shops sell. Proposed: standard ones on the slider, any by typing.

## Using it

```rust
let (mut board, mut player) = Board::<2>::new(rat::parts(), &[0.15, 0.15], rate, Some(rat::WRITTEN), false)?;
// away from the audio thread: takes milliseconds and memory
let report = board.change("D1", Change::Be(Kind::read("diode", "red-LED").unwrap()));   // Err names the part
// on the audio thread
player.begin();                      // before each block
let out = player.process([left, right]);   // for each step of the solver
```

`Board::fell_back` has to be asked now and then: it tells of a circuit that failed later, and frees what the player is done with. A slider that is dragged should build only its latest value.
`scripts/rat_circuit.py changed` gives the numbers from ngspice that the test holds; `cargo run --release -p synth-dsp --example breadboard` measures the cost, and `scripts/breadboard_web.mjs` the same in WebAssembly.
