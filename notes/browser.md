# The synths in a browser: two halves and their messages

For whoever changes the browser version or puts it on the website. How to build and test it: [web/README.md](../web/README.md).
[Interactive diagram](browser-flow.html) of the paths below (download it and open it in a browser).

## Decision

A page has each synth twice, as two WebAssembly modules from the same crate. One draws the panel on the page; the other makes the sound on the browser's audio thread. They exchange messages.

| Option | Panel and sound | Needs from the web server | Verdict |
|---|---|---|---|
| **Two modules, messages between them** | both the plug-in's own code | nothing | chosen |
| One module, memory shared by both threads | the same | two headers (COOP and COEP), which GitHub Pages can't send; and a Rust standard library built for threads | rejected |
| Panels written again for the web | a second copy of 23 panels to keep in step | nothing | rejected |

What the panel and the engine share in a plug-in is already in few places, all made of atomic numbers. So the browser needs only to send those that change.

## Messages

`crates/synth-plugin/src/apart.rs` has both halves and knows nothing of browsers.

| From | To | What | When |
|---|---|---|---|
| panel | engine | parameters, MIDI, and the mouse on keys, pads, wheels and the ribbon | after each picture, and at once for a key |
| engine | panel | a report: sounding keys, meters, lights, the screen, wheels | about every 16 ms |
| both | both | the cells that changed of the cables, the sequence and the sampler's sounds | with the above |

- **Cells, not texts:** a project keeps these three as text, but a text that arrives is a load, and a load ends the notes that play. As cells (`crates/synth-surface/src/mirror.rs`) an edit arrives as that edit; a load arrives as one because the counter of loads is a cell too.
- **Knobs on a keyboard:** the panel's half knows what they are bound to. It sends on the parameter that a knob moved, not the knob.
- **A quick click** puts a key down and up within one picture. The engine takes one such change in each block, so that it notices both.
- **No engine:** before the first click, or while the system has silenced the page, notes are dropped. Knobs, wheels and pedals keep their last place.
- **A new engine** hears everything from the panel first. So one that has failed can be replaced at the next click.
- **Both change the same cell** within one trip of the messages: each then has the other's value until the next change. It needs a drag of the very note that Desk-E71 is recording.

## What it costs

Measured on an M5 Pro on 30 December 2026 with `web/cost.mjs`, in Node, with eight keys held and the first patch: the engines take 0.5 to 11 % of a core, Frankensynth-26 and Twin-Y77 the most. A slower computer or a phone isn't measured.
A synth is 0.2 to 0.35 MB of engine and about 2.2 MB of panel to download, compressed. The panel's part is nearly the same in each.

## What is left

| | Size | Needs |
|---|---|---|
| Put it on the website | S | a build in the website's workflow; one shared panel download would spare visitors 2.2 MB for each further synth |
| Keep patches and bindings when the page is closed | S | the browser's storage |
| Files into Digi-Y83 and Sample-F83 | M | a file button on the page, and reading without paths or threads |
| Sound input, for the synths that take some | M | the microphone's permission, and a second input to the engine |
| Panels for a phone | M | they are made for a wide screen: a phone has to zoom in, and nobody has tried a real one |
| A web panel inside a plug-in | L | a web view in the plug-in's window, with the plug-in's own engine behind the same messages |
