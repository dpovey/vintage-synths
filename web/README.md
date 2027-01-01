# The synths in a browser

For whoever changes the browser version. A page has the same synth as the plug-in, twice: one half on the page shows the panel, the other on the browser's audio thread makes the sound.
They share no memory, because that would need headers that GitHub Pages can't send. [`apart.rs`](../crates/synth-plugin/src/apart.rs) has the messages between them, and [the design](../notes/browser.md) why it is made this way.

| File | Does |
|---|---|
| `engine/` | the half that sounds, as plain WebAssembly without imports |
| `panel/` | the half that is seen, drawn with egui's WebGL painter |
| `list.sh` | writes the page's list of what is built |
| `page/engine.js` | the audio thread's script |
| `page/synth.js` | puts a synth on a canvas: mouse, keys, MIDI, messages |
| `page/index.html` | the page that chooses one; on a phone it adds a keyboard to touch, and two fingers move and zoom the panel |

## Build and test

```sh
rustup target add wasm32-unknown-unknown
web/build.sh polys78        # or without a name: all of them, into target/web
python3 -m http.server -d target/web
PLAYWRIGHT=<folder with playwright-core> node web/test.mjs chromium    # or webkit; silent
PLAYWRIGHT=<the same> node web/phone.mjs target/web    # as an iPhone would show it; silent
node web/cost.mjs           # how much of a core each engine takes
```

The [website](../notes/website.md) has them at `play/`: its workflow builds them from `main` at each release.

## Limits

- Bindings, patches and settings aren't kept when the page is closed.
- Loading a file into a synth (Digi-Y83's and Digi-C84's voices, Sample-F83's sounds) doesn't work yet: a browser has no paths and no threads for it.
- No sound comes in yet, for the synths that take some.
- Safari has no Web MIDI.
