# The app: how it hosts the synths

For whoever changes the app or takes it to Windows. How to use it: [using the synths](../docs/using.md#the-app).
[Interactive diagram](app-flow.html) of the paths below (download it and open it in a browser).

## Decision

The app links the synth crates and runs each one through nih-plug's own CLAP interface, inside the process. It is a small
CLAP host (`crates/synth-host/src/clap.rs`) whose plug-ins are compiled in. Checked 28 Dec 2026 against nih-plug `de42101`:

| Option | Real-time safety | Panel | Devices and synths | Verdict |
|---|---|---|---|---|
| **Link the crates, host them through CLAP** | the audio thread is ours: no locks, no allocation | the plug-in's, opened as a DAW opens it | ours to change while running | chosen |
| nih-plug's standalone wrapper | its audio callback takes a mutex | the plug-in's | one synth per process; devices fixed by command-line flags; brings JACK | rejected |
| Load built `.clap` files | as chosen | as chosen | as chosen | rejected: the same host code, plus files to find, ship and keep in step |
| Call `Synth<I>` directly | ours | nih-plug keeps the constructors and parameter setters it needs private | ours | not possible without a patched nih-plug |

Because the host side is plain CLAP, loading synths from files later would change only where `create` in `Linked` comes from.

## Parts

| File in `app/src` | Does |
|---|---|
| `synths.rs` | the list of synths, with their types |
| `audio.rs` | the sound output, the voice for a vocoder, and the player they call |
| `keys.rs` | the computer's keys |
| `rack.rs` | which synth is on; saves |
| `settings.rs` | the files |
| `window.rs` | the first page and the bar |
| `menu.rs` | the menu of synths; differs by system |

What another program of ours needs too is in a crate of its own, `synth-host`:

| File in `crates/synth-host/src` | Does |
|---|---|
| `clap.rs` | hosts one plug-in: `Synth` belongs to the audio thread, `Face` to the main thread |
| `midi.rs` | MIDI keyboards |
| `embed.rs` | the place in the window for the panel; differs by system |
| `files.rs` | writes a file whole or not at all |
| `trials.rs` | damaged settings and wrong values, for the tests of every program that hosts plug-ins |

- **Changing synth:** the audio thread fades the old synth out over 480 samples and hands it back through a queue. The
  main thread saves and drops it, then sends the next. Notes played in between go to the next synth.
- **A voice for a vocoder:** `cpal` opens input and output as two streams, which would need a queue and a resampler between them. So while a vocoder is on, the app
  uses `synth-io`, the pedalboard's sound devices, which have both in one call and keep two devices in step. For every other synth it stays with `cpal` and no input is open, so
  macOS shows no microphone light and a player without a vocoder is never asked. If the input can't be used, the vocoder runs without a voice; the app says why and looks
  each second whether that has changed: the permission, the devices, or the system's output. Opening can take two seconds, in which the window stands still, so after a failure it
  tries twice more, after 2 and 4 seconds, and then waits for such a change or for **Try again**. An input lost three times within ten seconds of its start is left alone in the same way.
- **The computer's own microphone** hears the loudspeakers, so its sound is kept out until the player says that they wear headphones, each time the app runs.
  The answer is about the output in use: headphones that are unplugged move the sound to another output, and the app asks again, also if the sound comes back. Some Macs have one output for both, whose "data source" changes; that counts as a lost stream, after which
  the app asks too. The same on Windows, and loudspeakers on an interface's headphone output, can't be noticed. The pedalboard's guard against
  howling is not used here: it was made and tested for guitars.
- **No sound output:** a thread calls the player on time and discards the sound, so controls and saving still work.
- **Panel:** the plug-in's view sits inside a view of ours, which the window follows. On the first page it is moved out
  of sight, not hidden: a hidden panel stops passing hardware moves on, and they would not be saved.
- **Size on Windows:** the plug-in counts in pixels there, so the app tells it the screen's scale, or less if the panel wouldn't fit.
  It refuses a size the screen has no room for. If a panel changes shape, as when Digi-Y83's drawer opens, and that needs another scale,
  the app closes it and opens it again.
- **Drawing:** a panel makes its own OpenGL context current, and eframe doesn't notice. The app sets its own back after each
  frame. A panel must not touch the app's context either: one that closed used to delete the app's objects, and the bar stayed black
  (F-469). `--tour` changes synth with the app's context current, the case that fails, and looks for the bar's text each time.
  On a Mac it also looks for the panel in the system's own picture of the window, as eframe's leaves panels out. A coloured sign beside the panel's place tells a picture of this
  panel from a late one of the panel before. A panel's first picture used to be lost (F-2078).
- **Menu:** a panel is a view above the app's drawing, so egui's own menu would be hidden under it. The app uses the system's: an `NSMenu`, or a
  popup menu on Windows. It runs an event loop of its own until it closes. Sound and MIDI have their own threads and go on; so does the app's drawing on
  a Mac, because the menu opens after winit is done with the click. The panel's picture stands still. The computer's keys go to the menu, so the
  app first lets go of the notes they hold. Its first heading also says "Based on", over the originals' names.

## What Windows needs

It has run as a Windows program under Wine, which is not Windows: `scripts/winapp.c` clicks through two synths, resizes a panel and
plays a key; `--tour` opened them all. Moving the window to another screen is not tried, and one of
the same scale but smaller keeps the old screen's limit until the panel is next opened. [Packaging](packaging.md) covers its installer and
signing.

- The menu of synths stops the app's own drawing while it is open, and its timers: with `--for` the app doesn't quit until the menu has closed.
- Windows doesn't open a window in the middle of the screen, and lets it hang over the edges. The app learns the screen's size only after it
  has opened, and then takes another. So when the page or the synth changes, it also puts the window between the screen's edges and above the taskbar
  (`embed::desk`), but not when the player drags the panel to another size. The first page leaves room for the 16 points that Windows adds to a window's width.
- When the button comes up outside the window, Windows may say so and that the mouse has left between two looks of a panel. The panel then lets go of what it
  held all the same (`input` in `crates/synth-panel/src/lib.rs`). It once didn't: a key sounded on, and a dragged corner had no effect, until the mouse came back.
- `synth-plugin`'s live control and `scripts/synth` use Unix sockets.
- `cpal`'s default there is WASAPI, with more delay than Core Audio. ASIO needs Steinberg's SDK, whose licence must be checked first.
- `app/tests/midi.rs` makes its own MIDI ports, which Windows' MIDI interface can't.

Give others the app from an [installer](releasing.md), not from `scripts/app.sh`, whose copy is signed for the Mac that made it only.
