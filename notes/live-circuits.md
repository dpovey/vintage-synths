# Circuits that change while they sound

A player opens a pedal's circuit, gives a part another value or type, takes it out, bridges it or adds one, and hears it while the note goes on.
This is how it works, and the plan for the rest: the engine ([`breadboard`](../crates/synth-dsp/src/breadboard.rs)) and the editor ([`circuit`](../crates/synth-panel/src/circuit.rs)) are built, and Drive-Pc79 has them; the pages aren't.
[Interactive diagram](live-circuits-flow.html): every step, today against the proposal (download it and open it in a browser).

**Next:** Drive-Pc79's "how it works" page, with the same list and the same solver. To give another pedal the editor: [below](#give-another-unit-the-editor).

| Question | Answer | Measured |
|---|---|---|
| Does a change click? | It makes no jump, and silence stays silent. Some changes add a soft thump to a loud note, where the new circuit needs another balance; the worst is one diode out, 1 V | [below](#what-is-heard-of-a-change) |
| Is it the right circuit afterwards? | Yes: within 0.001 dB in level and 0.05 dB in harmonics | 13 changed circuits against ngspice, two tones each |
| How long does a change take? | 6 to 20 ms to build and try, away from the sound; then 25 ms to fade over | [below](#what-it-costs) |
| What does it cost to play? | Drive-Pc79's circuit in stereo, for a chord: 4 to 6 % of one core with another value or type or a part out, 12 to 21 % with a part added | [below](#what-it-costs) |
| Can it be broken? | Not by 336 changes by chance: nothing louder than 7.5 V came out, and the stock circuit was itself again afterwards | F-1046 |

Nobody has listened to it yet.

## The circuit is a list

A `List` holds parts: a name, a kind with its value or type, and the net at each end. Nets have names too. Drive-Pc79's own circuit is now such a list ([`sound.txt`](../circuits/drivepc79/sound.txt), in [the form that all circuits have](../circuits/README.md)), and is the same circuit to the last bit as before (F-1053).
The pedal begins up to 35 µV elsewhere than it did, 3.5e-5 of full scale, because where it rests is now worked out with its pots at 15 % of their ohms.
The sound is made from it, and the drawings are held against it:

- **Sound:** `List::wired` makes the solver's circuit. It adds the board's leakage, 1 GΩ, to a net that nothing else holds, without which the solver has no answer.
- **The plug-in's drawing:** a table beside the list with a place for each part, by name, and the wires. A test makes sure that the drawn wires join what the list joins.
- **The page:** a test writes list and ready-made changes to a JSON file, and fails when the file is old. The page has its own drawing, as every article has, and a check holds that against the file.

| Instead | Why not |
|---|---|
| The drawing is the source, and the list follows from where wires touch, as in the [articles](how-it-works.md) | a player's change would have to be drawn before it can be heard, and circuits without a drawing couldn't be changed. The check on the drawing gives the same safety |
| Rust calls, as other circuits have it | they have no names, so neither a player nor a saved project can point at a part |
| Blocks in series and side by side, as [`schematic`](schematics.md) has them | feedback around several parts doesn't fit, and a player can connect anything to anything |

**A changed circuit keeps the stock drawing.** It shows what a person with a soldering iron would leave: another value, a gap, a wire across, a lead that goes elsewhere, a new part on two leads. Nothing else moves.

**Types are named.** `1N914`, `red-LED`, `J201` stand in tables ([`types.rs`](../crates/synth-dsp/src/breadboard/types.rs)). A project keeps the name, so it gets a better model when there is one.
Only the Rat's own types are checked against anything. The others are typical ones, good enough to hear which way a change goes:

| Type | Ours | Its data sheet |
|---|---|---|
| OP07 | 0.6 MHz, 0.3 V/µs | [the same, typically](https://www.ti.com/lit/ds/symlink/op07.pdf) |
| 2N3819 | 10 mA, shut at −3 V | [the same, typically](https://www.farnell.com/datasheets/39764.pdf); up to 20 mA and −8 V |
| J201 | 0.6 mA, shut at −0.8 V | [0.2 to 1 mA, −0.3 to −1.5 V](https://my.centralsemi.com/datasheets/J201.PDF) |
| 1N34A | 0.25 V at 0.1 mA, 0.51 at 5 | [at most 1 V at 5 mA](https://intranet.ee.ucl.ac.uk/dept-facilites/teaching-lab/1n34a_germanium_diode.pdf), and no typical value |
| red LED, TL071, the three transistors | typical values | not compared |

## What a change does

A change is one line of text, and a circuit's changes are such lines:

```text
breadboard 1
D1 = red-LED
C3 out
C5 bridged
R4.2 > ground
X1 + capacitor 47n clipped ground
```

1. **Look.** Unknown names, impossible values, another kind of part, more than 40 added ones, and wires that short a supply are refused at once.
2. **Rest.** Two resting points are solved, with the knobs where the sound has them now: the new circuit's, and that of the one that sounds. Each capacitor gets the first, plus as many volts as it is away from the second. It is found by the part's name, never by its position.
3. **Try.** 48 ms that nobody hears: noise of half a volt, a note, noise far too loud, silence. It gives the cost, the loudness, the steady volts at the output, whether each sample has an answer, and whether the circuit goes on by itself, from 2 Hz up.
4. **Hand over.** The sound takes the circuit before its next block, without waiting, and neither takes nor frees memory. The new one runs 5 ms unheard, then fades in over 20 ms.

**A capacitor that was out or tiny** gets at most ten times the charge it had when it is put back. Otherwise a current through next to no farads is taken for tens of volts.

**What leaves a changed circuit goes through a capacitor,** 2 Hz, as into whatever a pedal is plugged into. `C10 bridged` would send the follower's 1.58 V out. The stock circuit has nothing after it, and is the same circuit to the last bit as before.

| Instead of step 2 | Why not |
|---|---|
| Keep the capacitors' volts as they are | right for a value, wrong where the resting point moves: another transistor then jumps by 0.76 V in silence, and a bridged capacitor by 0.12 V |
| Start the new circuit at rest | the note's volts are lost, and the fade is between two different moments of it |
| Take the rests from when each circuit was built | a knob that has moved the balance since makes the next change bang: 5.9 V from a fuzz with one transistor, in silence |
| Fade only | the thump of the new circuit is still there after 20 ms, as large capacitors take seconds |

**A removed part keeps its place** in the solver's sums, with next to nothing in it, and a bridged one gets a wire beside it. So the [code written for the stock circuit](circuit-solver.md#while-it-runs) still fits a change of a value or type and a part that is out or bridged.
An added part or a moved end goes by the slower lists. So does now and then a value that makes some sum come to exactly 1, since that sum is then left out.

### What is heard of a change

Three measures, because each misses something: how quickly the output bends, for clicks; the output less a perfect fade between the two circuits, below 60 Hz, for thumps; and its peak.

| | Result |
|---|---|
| Bends, 15 sorts of change, in silence, on a clean and on a distorted note | nowhere more quickly than in one of the two circuits by itself |
| Silence | less than 1e-4 V, also after a knob has moved the balance, and when the circuit before comes back |
| Added below 60 Hz, 13 changes and back, clean note of 0.05 V | at most 0.8 mV |
| The same, loud note of 0.66 V at full distortion | 1 to 80 mV; 170 mV when R1, which holds the chip's input at its volts, is put back |
| One diode out of that loud note, or back in | 1.0 and 1.2 V, and a peak of 4.0 V where the new circuit alone has 3.0. C7 has to charge until as much flows one way as the other, and a real one has to as well |

## When it goes wrong

| The circuit | What happens |
|---|---|
| can't be connected so, shorts a supply, or puts a junction straight across one | refused by looking; the old one goes on, and the part is named |
| has no answer, or misses more than one sample in a thousand of the trial | refused by the trial. The part at fault is the first with which the circuit no longer plays, found by halves |
| takes more than the limit on average, or twice the limit in the trial's first noise | refused by the number of sums it needs, before the trial if one round is already too many. A clock would allow on one computer what it refuses on another |
| fails later, while it plays, or then takes twice the limit | [a good one](#what-comes-back) comes back within 2 ms, and the editor is told. No player waits for a circuit: a sample gets a fixed number of rounds and then goes on |
| is silent, or sings by itself | it plays, because that is its true answer. The editor says so, with the pitch, and undo is one click |
| is much louder | what leaves the circuit stops at 20 V, and VOLUME comes after it. The filter back to the host's rate swings past what it is given, so a unit holds its own output to the same 20 V. A switch brings every change to the stock circuit's loudness, so that louder isn't taken for better |

Without that limit, refusals are rare. Of 200 with up to four parts added by chance, some between supplies, the trial refused three, and six were refused by looking because a junction would lie straight across a supply.

### What comes back

The player always holds the stock circuit, which has no limit, and beside it one that is good: the last that stood up to a quarter of a second of loud sound, or the one before if none has.
When the circuit that plays fails, the good one comes back, and if that fails too, the stock circuit. A copy of a circuit never takes the good one's place. A project's circuit has the same limit as one made by hand.
The board names the change without which loud noise costs least. If the circuit that came back costs nearly as much, its own changes are suspects too.

The trial can't refuse all that may fail later, because it would refuse too much: one circuit with a chip and a resistor added takes 382 sums in the trial, where 450 are allowed, and 1308 with noise and a tone of 1 V each in both channels, where 900 are.
Of 81 circuits by chance that pass the trial, 2 go over with a tone and noise of 0.3 V each, and 46 with 1 V of each (F-1050).

Not covered: a part that gets too hot. Only a junction straight across a supply is refused; with a resistor of 1 Ω before it, it plays. The editor could show watts beside each part, as a later step.

## Where it is kept

**In the project,** as the lines above, with the plug-in's saved parameters and not in the sound, so that they outlive the window and a new sample rate. No change writes nothing, so old projects are untouched.
Each line is held against the circuit by itself: one that doesn't fit is told and isn't played, and the others are.
A circuit isn't a parameter, so a host can't automate it, and the host's undo doesn't know it: the editor has its own.

**When a project opens,** the circuit is built with its changes before the first block, without a fade. So an offline render begins with the changed circuit. What can't be played of them is left out, and told until the player changes something.

- **Only a start judges a project.** A host may give a project to a plug-in that runs, and start it anew right after. What was read waits for that start, and the sound goes on as it was until then.
- **The project keeps what isn't played:** lines that this version can't read, its first line if a later version wrote that, and parts that are too dear with the knobs where they are. They are saved again as they were, and each start tries them again. The lines about a part go when the player changes that part, and all of them with STOCK CIRCUIT.

- **One line at fault takes no other with it.** Among wires and supplies it is the line without which the rest can be connected. Otherwise it is found by halves, as above, and the search goes on behind it.
- **A text can't hold the host up.** At most 300 lines are read, 40 parts added with 48 bends between them (a diode has one, a chip six), and 10 circuits tried. What wasn't reached by then is left out too, and told.
  Of thirty texts made to take long, the slowest took 0.41 s of processor time; of fifty others in the review, 0.74 s, which was 2.30 s by the clock on a busy Mac.
- **A later version's text** is read as far as it can be, and its first line is among those that are told.

**While it is edited,** a `Workbench` holds what the project keeps, what can be undone and the board's own thread, which isn't the panel's. A slider that is dragged gives it only the latest value. A plug-in whose circuit was never changed has no such thread, and it ends with the plug-in.

**After a reset by the host** (`Player::renew`) it sounds as if the project had just been opened, from the first sample and without a fade: with a circuit that nobody has heard yet, if one waits, and with the one that the project has, if that had fallen back. So a song sounds the same each time, with one exception: if a knob that moves the circuit's balance was turned just before the start, the first 0.2 to 0.3 s depend on where it was, by up to 0.19 of full scale.

- **It begins at rest, with the knobs as they are now.** A few times a second the thread asks the host's parameters where the knobs are, not the player, which hears of them only when it plays. When they have moved and stood still for two looks, it works out where each circuit rests (`Board::look`). The reset takes that first.
  Without it, a knob that has moved the balance makes a reset thump: 3.0 V in a Rat with 100 kΩ from the chip's input to ground and no diodes, 6.0 V in a fuzz with one transistor. 
  Within a third of a second of the turn nobody has worked out the new rest. Then it begins at the old one, and the knobs go from there to where they are in 0.2 s: 4 to 27 dB softer than the turn itself (F-1056). A change that is made meanwhile waits until they are there, and one made before the first sound is what it begins with. No knob moves the stock Rat's balance, so its plug-in has no such thread until something is changed.
- **A change at the same moment as a turn** is no louder than the turn by itself, but for two of the cases that were tried, by 1.6 and 3.9 dB (F-1058). The turn can be loud: without diodes and R2, with C5 bridged and VOLUME full, DISTORTION from 0.1 to full gives +14.7 dB over full scale whether anything is changed or not.
- **When the host plays to a file** no circuit is too dear, since nobody waits for it. One that can't be solved still gives way.

**What fell back stays in the project.** The editor shows its changes, and says that the circuit from before is heard, and why. The next change and the next start try them again.

**Names are a file format from now on.** The first line has the version of the form. A part or net of a stock circuit keeps its name; if one has to go, `List::old` says what it is called now. Names with X are for added parts, and no stock part gets one.
Nets have names that speak (`chip-out`, `clipped`, `filtered`), since the editor shows them.

**In patches** of a synth, the same lines. **Ready-made changes** are the same text again, with what it does, why, and a source. The text can be copied from one project to another.

The texts have to come from the circuit, not from what is said about it. Unequal diodes are said to make a pedal clip unevenly. In this circuit the 4.7 µF before them charges until both conduct equally:
with one red LED the tone is halfway between two silicon diodes and two LEDs (0.68, 1.28 and 1.86 V), and its second harmonic stays 18 dB down. With one diode taken out it is as loud as with none (3.00 V, F-1042).

## The editor

CIRCUIT on the pedal opens it, in the pedal's own window, which asks the host for 1120 × 740 points. If the host refuses, it works in the pedal's 560 × 500, with less room.

| Where | What is there |
|---|---|
| The drawing | every part with its value. Changed parts are amber, what is chosen is green, what couldn't be played is red. A part that is out is grey, a bridged one has a wire over it, and an added one hangs on bent leads |
| The side, nothing chosen | the ready-made changes: TRY puts one in, and a click on its card says why it works and who says so |
| The side, a part chosen | what it does; its value to drag or type, or its types; take out, bridge, put back; a new part in line with it or beside it; its ends, each of which can go to another wire |
| The side, a wire chosen | a new part from here to the wire that is clicked next, and what is on the wire |
| Under the drawing | what came of the last change: why it isn't possible, at what pitch it goes on by itself, how much steady voltage is held back |
| At the foot | the pedal's own knobs |
| At the top | undo, redo, equal loudness, and the stock circuit |

- **The left button does everything.** Scrolling comes nearer and turns knobs, Shift is for fine, and Return and Escape end what is typed. No other key does anything.
- **It knows only its own window.** Its state is in the window and in the plug-in, with nothing shared between plug-ins. So several panels can be shown at once: `Canvas::wants` says how much room one would like.
- **A change tells the host** that the project has changed, once a drag is over.
- **In line** takes two steps in one: the part's first end comes off its wire, and the new part goes between. When one of them is taken out again, the other goes back to its place.

## In Drive-Pc79

- **A small mark** on the panel when the circuit is changed, or a project would sound unlike its pedal for no visible reason. One click brings the stock circuit back.
- **Equal loudness is off** at first, as a real pedal has none. Switched on, it is measured at each change against the stock circuit with the knobs as they are then; the editor builds once more when a knob has come to rest.
- **Values:** standard ones on the slider, any by typing, also as `4k7`, `100K` or `4.7µ`.
- **One player** for the stock circuit and the changed ones.
- **The ready-made changes** say what is heard, and a test holds that against the circuit:

| Change | 1 kHz and 5 kHz, a soft note | A note of 0.2 V |
|---|---|---|
| R5 out, the "Ruetz mod" | −20 and −10 dB | −0.3 dB |
| two red LEDs, as in the Turbo RAT | the same | +8.7 dB |
| two germanium diodes, as in the You Dirty RAT | −0.6 and −0.6 | −2.5 dB, and soft notes distort |
| no diodes | the same | +12.8 dB |
| an OP07, the later chip | −0.9 and +3.4 | the same |
| one red LED | the same | +5.5 dB, and no more even harmonics than before |
| C6 ten times as large | 100 Hz: +14 dB | the same |
| C8 out | 0 and +2.4 | the same |

## Other plug-ins

| | For | Against |
|---|---|---|
| **An editor that any circuit plug-in opens: built** | a project keeps its pedal, knobs and name; a learner starts from a sound that is known; the unit supplies only its list, drawing and texts | each unit has to get its list first |
| One plug-in that opens any of our circuits | one place to learn | a circuit's knobs, inputs and voices differ, so its parameters would have no fixed meaning, and a saved project would depend on which circuit is open. Pedals and polyphonic synths don't fit one shape |

The second can come later at little cost, as a bench for circuits of one's own: it would open the same editor on an empty list.

### Give another unit the editor

1. **Its parts as a list,** and its sound from it with a `Player`, as [`rat.rs`](../crates/synth-dsp/src/fx/rat.rs) has it: `live` takes the `Workbench` in place of a fixed circuit.
2. **A `Wiring`** in the plug-in, as [`circuit.rs`](../plugins/drivepc79/src/circuit.rs): the list, [the drawing](schematics.md#a-circuit-that-is-a-list), which knob turns which pot, a sentence about each part, the ready-made changes, and where the panel has room for the button and the mark.
3. `const WIRING` of its `Effect`. The project, the window and the mark come with that.

The plug-in's `check_panel` then also tries the editor: every part and wire is drawn once, can be clicked and has its text, all words fit at three sizes of window, and each button does what it says. What the ready-made changes say is for a test of the unit's own.
So far only an `Effect` can have it, and the button is drawn for the look of a pedal (`STOMP`).

## The pages

**The Rust solver makes the live sound on the pages, under the tutorial's `live.js`.** The page's own solver stays for every calculated number and every check.
This comes after the branches of the tutorial and of the Solina's page, because both change `learn/engine`. Six conditions hold for it:

1. **One circuit is drawn and heard.** The Rat's page draws with `sheet()` like the others, and a check compares its netlist with the Rust list's JSON: parts, values, nets. The page has no second table for its drawing.
2. **Types mean the same in both solvers:** one table that both read, or only types that both know. The check, with both solvers and ngspice, covers every type on offer, in a changed circuit too.
3. **An added part or a moved lead also reaches `solver.js` and the drawing,** or the figure's curves are marked as the stock circuit's.
4. **Equal loudness is on at first,** and a line says so. After the page's volume comes a hard limit, for those with headphones.
5. **`Voice.state` by name** changes the tutorial's `live.js`, so it is done after that branch is merged, or on it.
6. **A page is one file without a server.** Only pages that use the 134 KB carry them. Worker and WebAssembly are tried first in a page opened by a double click and in a private artifact. Where they don't run, the page calculates first and then plays.

| One circuit, for a chord, in Node | The page's solver | The plug-ins', as WebAssembly |
|---|---|---|
| The Rat at 8 steps a sample | 79 %, in mono, with a simpler chip | 28 % in stereo by lists, 11 % by written code |
| The TB-303's filter, mono, 2 steps | 105 %: too slow to play | 37 % |
| The same at 4 steps | 196 % | 67 % |

Percent of one core of an M5 Pro. The WebAssembly is 134 KB compressed, with all the lists and types.
Both give the same answer: for two tones through the TB-303's filter they are 98 dB apart, from 2 steps a sample on. For sawtooth waves at 2 and 4 steps they are only 24 and 27 dB apart, because each takes a jump between two steps in its own way. A live source with jumps has to be rounded off first, as the plug-ins' oscillators are.

- **`Voice` in `live.js` stays what a figure talks to.** `job.parts` and `set({values, at, closed})` go on working. A circuit that can be rewired says so in its job, and `Voice` then asks the plug-ins' solver. `set({changes})` takes the text above.
- **What a figure carries from one circuit to the next goes by name.** `state` and `resume` now go by position, which a new part would shift. `Player` already does it by name.
- **The guide's oscillators stay with the page's solver.** `timed` finds the moment at which an inverter turns over; ours has no inverter, NAND gate, comparator or switch as a part of a list, and no pot with a wiper. Those kinds come when a page needs them.
- **No article's number moves,** because `solver.js` isn't touched: `claims.mjs`, `against_ngspice.mjs` and `guide.mjs` run as they are. One check is added, which plays the same parts through both solvers and ngspice.
- **The sound thread doesn't build.** It has 2.7 ms for a block, and building takes 8 ms there without the trial and 14 to 37 with it. So the page builds and tries in a worker, and sends the finished lists as bytes, which the sound thread only has to unpack. That packing is to be written.
- **A slow computer goes at 4 steps** instead of 8, which halves the cost and lets more fold back: at worst 50 dB below the tone instead of 62 (F-812).

| Instead | Why not |
|---|---|
| One solver for everything, ours | the page's is the only check on ours besides ngspice, and all three articles' numbers would have to be made again |
| The page's solver for live circuits too | a TB-303's filter can't be played with it, and the page and the plug-in would differ |

Not measured: a real browser, and one that is slowed down.

## What it costs

Percent of one core of an M5 Pro for Drive-Pc79's circuit in stereo at 48 kHz: the circuit alone, without its oversampling filters. The Mac was busy, so these are from the quarter of the blocks that ran least disturbed, in three measurements up to an hour apart: the same code took up to 1.5 times as long in one as in another.

| | At rest | A chord | White noise at full scale |
|---|---|---|---|
| Written code, 8 steps a sample: stock, or a value, a type, a part out or bridged, a resistor beside another part | 3 to 5 | 4 to 6 | 11 to 19 |
| Lists, 8 steps: a part added or an end moved | 11 to 18 | 12 to 21 | 28 to 56 |
| Lists, 4 steps | 6 to 9 | 7 to 13 | 17 to 35 |

**Lists take about three times as long as the written code here** (F-1038). While one circuit fades into the other both are solved, so for 25 ms it is the sum of two lines: under 45 % for a chord.

**That is affordable at 8 steps,** and nothing has to change for it. If a circuit grows too dear, in this order:

1. **A limit.** The trial counts a circuit's sums: 208 a step for the Rat, 231 with another diode. Up to 450 are allowed, which is a third to a half of a core, and above that the part is refused by name. While it plays twice that is allowed, for loud and bright sound: a whole core at the worst.
   A sum takes 1.9 to 3.1 ns in lists and 0.5 to 0.9 in written code, whatever the circuit, so written code counts as 0.31 (F-1038). A round that the solver has to go the slow way counts as 4 sums for each pair of bending parts.
2. **4 steps a sample,** as a choice in the editor for a slow computer.
3. **Code written for the ready-made changes** that add a part. The test that writes the stock circuit's code can write theirs.

Machine code made while the plug-in runs would be faster still, but hosts and systems may forbid it, and a browser would need a second kind.

Building and trying took 6 to 10 ms for what the written code fits, and 11 to 20 for what needs lists, half of the time; 24 at most in nineteen of twenty. That delays the change and not the sound. Without the trial it was 0.4 to 4 ms. Taking the circuit over costs the sound thread 1 to 2 µs.

One command measures all of this again, after a change to the solver: `cargo run --release -p synth-dsp --example breadboard`.

## Order

Sizes are relative to each other.

| Step | What | Size | What could go wrong |
|---|---|---|---|
| done | the engine: lists, changes, trial, hand-over; the Rat as a list | M | |
| done | Drive-Pc79's drawing, editor, saving, a thread for the board, and its ready-made changes with sources | L | |
| 2 | The Rat's page, with the same list and the solver as WebAssembly | M | the sound thread of a slow computer; pages opened from a file |
| 3 | Inputs, outputs and controls with names, in place of the one input and one output that `List` has | S | every user of `List` changes with it, so before the second unit |
| 4 | Wah-Du82: a coil and three transistors | S | its pot has a wiper |
| 5 | Bass-R81's filter, for the TB-303's capacitors | M | `Loaded` drives its ladder's pairs from outside, sample by sample, and combines parts. A list needs a kind for that, and voices that are exchanged together |
| 6 | Phase-Se68, Drum-R80, String-A74, Desk-E71, a unit at a time | S to M each | several circuits in one plug-in: which one is open |

The Rat first because its modifications are famous, its circuit is checked against ngspice and it has 25 parts. The TB-303's capacitors come after it, since its circuit is the harder one to make a list of.

What a list can't say yet, unit by unit:

| Unit | Lacks |
|---|---|
| Wah-Du82 | a pot with a wiper |
| Grid-E71, Bass-R81 | currents that are driven from outside, negative supplies, p-channel transistors |
| Drum-R80 | several blocks joined into one circuit (`Module`), ideal op-amps |

## Using it

```rust
let (changes, lost) = read_changes(saved, &rat::parts());   // `lost`: lines that say nothing here
let (mut board, mut player, left_out) = Board::<2>::new(rat::parts(), changes, &[0.15, 0.15], rate, Some(rat::WRITTEN), false)?;
// away from the audio thread: takes milliseconds and memory
let report = board.change("D1", Change::Be(Kind::read("diode", "red-LED").unwrap()));   // Err names the part
// on the audio thread
player.begin();                      // before each block
let out = player.process([left, right]);   // for each step of the solver
```

`Board::look` has to be called a few times a second, with the knobs as the host has them. It tells of a circuit that failed later, frees what the player is done with, and works out where the circuits rest when a knob has moved. A `Workbench` does it by itself.
`scripts/rat_circuit.py changed` gives the numbers from ngspice that the test holds; `cargo run --release -p synth-dsp --example breadboard` measures the cost, and `scripts/breadboard_web.mjs` the same in WebAssembly.
