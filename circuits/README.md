# The circuits' parts

One file for each circuit, `circuits/<synth>/<circuit>.txt`. It is the only place where the circuit's values and connections are decided:

- **The plug-in** reads it with [`Parts`](../crates/synth-dsp/src/parts.rs) and makes its sound from it. Where it takes a part otherwise than as drawn, or leaves it out, it names the part and the reason in its code; a part that it forgets is simply placed.
- **The article's drawing** in `learn/<synth>/circuits.js` has the places of the parts, and `learn/checks/parts.mjs` fails if a part, a value or a connection in it differs from the file.

So to change a part: change it here, run `node learn/checks/parts.mjs` and change the drawing where it says, then make the article's numbers again (`node learn/<synth>/claims.mjs`).

## A line is a part

```text
R170 resistor 465k back mid printed 470k
```

Its name in the original's schematic, its kind, its value, and the nets at its ends. `printed` is the schematic's value where ours differs; why, says a line with `#` above it, and a note at the part in the drawing. Values end in `p`, `n`, `u`, `m`, `k`, `M` or nothing.

| Kind | Value | Ends |
|---|---|---|
| `resistor`, `capacitor` | ohms, farads | two |
| `pot` | ohms | top, wiper, bottom; or two, if it is wired as a resistor |
| `diode` | `small` | anode, cathode |
| `npn`, `pnp` | `small` | base, collector, emitter |
| `op-amp` | hertz at which it amplifies once | + input, − input, output |

`small` is the transistor or diode in [`board.rs`](../crates/synth-dsp/src/board.rs); the check holds the articles' solver to the same. `ground` and the supplies (`+15`, `-15`) are nets by these names; the others have any name.

A kind that isn't here yet is added to `parts.rs`, to `parts.mjs` and to this table.

## The rule

A circuit that is calculated from its parts has its list here, and nobody types its values a second time. [`to-do.txt`](to-do.txt) has those from before the rule. It only gets shorter: the check fails if an article gets a circuit that has no list, or if a file of a plug-in gets more parts typed into it than it had.
