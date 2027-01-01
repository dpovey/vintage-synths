# Schematics drawn from the code

For whoever gives another sound its schematic. The first is [Drum-R80's snare drum](drumr80-snare-schematic.html) (download it and open it in a browser):
select a part to read what it does and to try another value, turn the knobs, zoom in, and watch the voltages during a strike.

[Octa-R81's filter](octar81-filter-schematic.html) has a page of another kind: [below](#a-circuit-with-a-loop).

## One description, two uses

A circuit is written once, as blocks: parts in a row, beside each other, across an amplifier. The same blocks

- **sound:** `Block::wire` puts them into a `Circuit`, which calculates the voice;
- **are drawn:** `synth_schematic::Sheet` lays them out and `page` makes the page.

So a value that changes in the code changes in the drawing. Parts that a linear circuit can't hold (the charging diode, the transistor that chops, LEVEL's
amplifier) are blocks too, but only drawn. The voice adds the transistor to the circuit itself, with the block's values (`Chopper::chop`), and calculates the other two, with the same values where they are constants of the block.

## Draw another circuit

1. Write its blocks with `synth_dsp::schematic`, and implement `Schematic` for each module that is used twice or has a name.
   [`snare.rs`](../plugins/drumr80/src/kit/snare.rs) is the example. `Block::Tap` names a node, for the voice and for the drawing. Give each part's `origin`: without one the page says that it isn't recorded.
   Check what you write about a part by changing its value on the page.
2. Have the voice build its filters from them with `wire`, in place of its calls to `c.resistor(...)`.
3. Add it to the plug-in's `schematics()`, then run `cargo run -p drumr80 --example schematics`. It writes the page and lists faults in the drawing.
4. Copy the tests in [`snare/tests.rs`](../plugins/drumr80/src/kit/snare/tests.rs): no faults, the page in `notes/` is up to date, what is drawn is what sounds, and the page calculates
   what the plug-in does (on a Mac).

## Colours

Each `Block::Titled` is a section: it gets a colour, and a button that zooms to it. A wire has the colour of the section that drives it, and is grey if several do or it is in none.
So give a title to each way that the signal takes through the circuit. The first eight get a colour. "Colour by voltage" shows above and below 0 V instead.

## The layout

There is no search for where wires go: each kind of block has a shape, and only needs places for the shapes inside it.

| Block | Shape |
|---|---|
| `Row` | left to right, each as near as it fits; what hangs to ground may lie under the next part |
| `Beside` | the last on the line, the others lifted above it until they are clear |
| `Amplifier` | its feedback above the triangle |
| `Balance` | two ways, one above the other, to the ends of a knob |
| `Sum` | the first way on the line; the second below, coming back to the sum with as many of its last parts as make the drawing narrowest |

`Sheet::faults` then looks for wires of different nets that touch, nets in pieces, pins that go nowhere, wires across a part's leads, and text or symbols on top of each other.

## Limits

- `Sum` takes two ways. A third would have to cross one.
- The page's own calculation is a copy of the plug-in's in JavaScript. It knows the snare drum's devices: `Source`, `Charge`, `Chopper`, `Level` and `Balance`. Another kind of device needs its
  code there as well as in Rust.
- Synths whose filters are formulas instead of parts, such as Mono-R82, have no parts to draw.

## A circuit that is a list

A circuit that the player may change is [a list of named parts between named nets](live-circuits.md#the-circuit-is-a-list), not blocks, because transistors and a chip's two ways back don't fit into blocks.
Its drawing says only which part comes next and which way it goes: `Item::On` the line, `Down` to ground, `Up` to a supply, a `Chip` with what lies across it, a `Follower`, and `Turn` for the next line. [Drive-Pc79's](../plugins/drivepc79/src/circuit.rs) takes ten lines.
Values, ends and nets come from the list, so `Sheet::listed` fails where a part isn't at the net that the line has reached, `Sheet::missing` names those that aren't drawn, and `Sheet::faults` looks at the lines as above.

- `Drawn::strokes` has the symbols as lines, for a window that draws them itself.
- `Sheet::added` finds a free place for parts that the player adds, and the leads to it. The drawing itself never moves.

## A circuit with a loop

The blocks can't draw a way back round four stages, so Octa-R81's filter is a list of parts instead: `PARTS` in [`jet_filter.rs`](../crates/synth-dsp/src/jet_filter.rs), each with its number, value and two ends.
The synth's circuit is made from that list, and so is the page's. Where each part is drawn is set by hand, in [`page.html`](../plugins/octar81/src/drawing/page.html).

- **What a part does** is said in [`drawing.rs`](../plugins/octar81/src/drawing.rs), and every number there is calculated by a test.
- **The drawing** is checked by the page's own `faults()`: each part lies between the ends that the list gives it, and no wire touches another's.
- **The curves** are for quiet sounds, for which the transistors are straight. A test compares them with the same equations in Rust, and those with the filter that plays.
- To write the page: `cargo run -p octar81 --example schematic`.
