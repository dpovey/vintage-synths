# The circuits' parts

One file for each circuit, `circuits/<synth>/<circuit>.txt`. It is the only place where the circuit's values and connections are decided:

- **The plug-in** reads it with [`Parts`](../crates/synth-dsp/src/parts.rs) and makes its sound from it. Parts that it simplifies or leaves out are named in its code, with the reason.
- **The article's drawing** in `learn/<synth>/circuits.js` has the places of the parts, and `learn/checks/parts.mjs` fails if a part, a value or a connection in it differs from the file.

So to change a part: change it here, run `node learn/checks/parts.mjs` and change the drawing where it says, then make the article's numbers again (`node learn/<synth>/claims.mjs`).

## A line is a part

```text
R170 resistor 465k back mid printed 470k
```

Its name in the original's schematic, its kind, its value or type, and the nets at its ends. `printed` is the schematic's value where ours differs, or `nothing` where the schematic has none. A note at the part in the drawing gives the printed value too, and a line with `#` above the part says why ours is another and where it is from: a recording, a measured unit, another document. Values end in `p`, `n`, `u`, `m`, `k`, `M`, `G` or nothing.

| Kind | Value | Ends |
|---|---|---|
| `resistor`, `capacitor`, `coil` | ohms, farads, henries | two |
| `pot` | ohms and taper, as `500kB`: `A` logarithmic, `B` linear (also without a letter), `C` the reverse of `A` | top, wiper, bottom; or two, if it is wired as a resistor, and then `falls` after them if it gets less as the knob goes up. A trimmer: also `at` and where it stands, 0 to 1 |
| `transformer` | type | the first coil's two ends, the second's first end, tap and last end. Between two plates and a load, with a third coil: the load's two ends, then first end, tap and last end of the plates' coil and of the third. With six or seven ends, the coils one after the other, a tap between its coil's ends: what each name is stands in `circuits/types.txt` at the type |
| `diode` | type | anode, cathode |
| `npn`, `pnp` | type | base, collector, emitter |
| `triode` | type: one half, where a bottle has two | grid, plate, cathode |
| `pentode` | type | grid, screen, plate, cathode |
| `n-channel`, `p-channel` | type | gate, drain, source |
| `op-amp` | hertz at which it amplifies once | + input, − input, output |
| `chip` | type: an op-amp with its limits | + input, − input, output, supply; its other supply is ground |
| `ota` | the chip's name | + input, − input, control, output |
| `buffer` | the chip's name | input, output |
| `comparator` | the chip's name | + input, − input, output, which only pulls down |
| `inverter` | type | input, output |
| `nand`, `xor` | type | two inputs, output |
| `switch` | ohms when it is on | two sides, control |
| `light-sensor` | type; its numbers are in [`lamp.rs`](../crates/synth-dsp/src/lamp.rs) or [`led_cell.rs`](../crates/synth-dsp/src/led_cell.rs), and its LED is a `diode` of its own | two |
| `contact` | the switch and its position, as `RIM=claves` | two sides |
| `delay-line` | type | input, two clocks, output; or two outputs |
| `compander` | the chip's name | half of one: its averaging capacitor, the rectifier's input, the gain cell's, the amplifier's − input, the resistor to that, its output, and the trim for distortion |

`ground` and the supplies (`+15`, `-15`) are nets by these names; the others have any name. A supply whose name isn't its voltage has a line of its own, `supply +5.3 5.333`; the check allows a thousandth. Call the battery of a circuit that players can change `supply`, as in `supply supply 9`: they can change its volts, and then a name such as `+9` would be wrong. Where the original has two parts of one name, on two boards, the article's names keep them apart.

Name every net so that a reader knows the place, and don't rename parts or nets later without need: a circuit that players can change has these names in their saved projects. No part's name begins with `X`, which is for the parts that a player adds. The order of the lines counts too where a circuit's solver is written out as code: after a change of it, write that code anew.

A kind that isn't here yet is added to `parts.rs`, to `parts.mjs` and to this table.

**Where a signal comes in or goes out,** a line says so, with the net and what the drawing calls it there:

```text
input pulse T
output socket BD-OUT
```

The drawing's name is its tag, with `-` for a space. The check asks for a line if a tag stands once in the drawing, or in another drawing of the article too. A tag that stands twice in one drawing alone may only join two places of it; give it a line if something does come in there. The net's own name says what is there (`pulse`, `socket`), like any other's.

**Types** are in [`types.txt`](types.txt), with their numbers and where these are from. The plug-in takes them from there, and the check fails if the drawing's are others. `small` is any small silicon transistor or diode. Where two of one type have other numbers, as transistors picked by hand, each has a line with its name after a colon: `2N5163:Q10`.

**Versions** of one circuit share a list. Its first line names them, and a value that differs is given for each, `none` for a part that one hasn't got. `printed` may have one for each too. The drawing is the first, or the one that it names after it is made: `filter.version = 'block'`.

```text
versions script block
R24 resistor 22k/24k p4 half
```

**A circuit that no program can read,** because the plug-in plays it by a formula, has a line `article-only` with the reason.

To begin a list from a drawing that is there: `node learn/checks/parts.mjs --print monok78 low`. Name the nets that the plug-in's code needs, then hold the list against the schematic and against the plug-in.

## In the plug-in

[`bass` of Drum-R80](../plugins/drumr80/src/kit/drawn.rs) is an example. Every part goes one of three ways:

- **Taken** by its name, where the plug-in does something else with it than place it: a pot that a knob moves (`track`, `divider`), an op-amp or a buffer (`ideal`, `slow`), an output follower (`ideal_follower`, `real_follower`), an analogue switch (`switch`), an op-amp with its limits (`chip`), a contact that the code opens and shuts (`contact`), a capacitor whose charge the code sets (`numbered`), a resistor that is as good as a wire (`as_wire`, which comes before the others), or several resistors as one (`as_one`). A circuit solved only for what moves takes its resistors from a supply with `from_supply`, and one solved as the difference of two like sides takes a part of each with `both`. Anything else with `take`: what is then put on the board with its `number()` or `of_type(..)` doesn't count as typed.
- **Left out,** with the reason.
- **Placed** as it is drawn: all the others, by `place`, which comes last and stops if a part is left that it can't place.

`cut` divides a circuit into pieces that are solved one by one, and stops if a part is in none. `with` joins two lists: they meet at ground, at their supplies, and at inputs and outputs that both have, with the same net's name. What no drawing has, such as the small capacitor within a transistor, goes on the board with `stray` (100 pF at most) or `leak` (100 MΩ at least).

What goes over all the capacitors, such as `all_emptied`, comes after `place`: before it, it misses those not placed yet, and nothing tells.

A number that somebody worked out from the parts and typed, such as a stage's steady current, doesn't follow the list. Give it a test that works it out from the list: `its_steady_currents_are_those_of_the_parts` of Bass-R81's filter is one.

## What the check doesn't compare

- a knob's name, and where the article has it at first
- what works a contact (`by`)
- an op-amp's supplies and limits (`rails`, `limits`), and how the articles' solver treats a part: `cj`, `store`, `leak`, `breaks`, `dead`, `junction`, `ee`, `signs`, `edges`
- which parts a plug-in simplifies, and a part's value that it uses in a formula of its own
- connections that a plug-in's code has itself: where it `take`s a part and puts it somewhere, or solves `both` sides as one
- which way round a part with two like ends stands. So the code asks for the end it means, by its net: `other` of a part, and the plus side of `numbered`
- a value in a table that a loop goes through: the check counts the loop's call as one

A change to one of these is made in the plug-in and in the drawing separately.

## The rule

A circuit that is calculated from its parts has its list here, and nobody types its values a second time. [`to-do.txt`](to-do.txt) has what was made before the rule:

- `drawing`: an article's circuit without a list.
- `typed`: a file that calls for so many parts itself.
- `kept`: the same, but it stays so, with the reason.

The first two only get fewer. The check fails if an article gets a circuit without a list, or a file of a plug-in gets more parts typed into it than it had.
