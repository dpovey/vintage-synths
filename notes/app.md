# The app: how it hosts the synths

For whoever changes the app or takes it to Windows. How to use it is in the [README](../README.md#play-without-a-daw).
[Interactive diagram](app-flow.html) of the paths below (download it and open it in a browser).

## Decision

The app links the synth crates and runs each one through nih-plug's own CLAP interface, inside the process. It is a small
CLAP host (`app/src/clap.rs`) whose plug-ins are compiled in. Checked 28 Dec 2026 against nih-plug `de42101`:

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
| `synths.rs` | the list of synths |
| `clap.rs` | hosts one synth: `Synth` belongs to the audio thread, `Face` to the main thread |
| `audio.rs` | the sound output, and the player it calls |
| `midi.rs`, `keys.rs` | MIDI keyboards, and the computer's keys |
| `rack.rs` | which synth is on; saves |
| `settings.rs` | the files |
| `window.rs` | the first page and the bar |
| `embed.rs` | the place in the window for the panel: the only code that differs by system |

- **Changing synth:** the audio thread fades the old synth out over 480 samples and hands it back through a queue. The
  main thread saves and drops it, then sends the next. Notes played in between go to the next synth.
- **No sound output:** a thread calls the player on time and discards the sound, so controls and saving still work.
- **Panel:** the plug-in's view sits inside a view of ours, which the window follows. On the first page it is moved out
  of sight, not hidden: a hidden panel stops passing hardware moves on, and they would not be saved.
- **Size on Windows:** the plug-in counts in pixels there, so the app tells it the screen's scale, or less if the panel wouldn't fit.
  It refuses a size the screen has no room for. If a panel changes shape, as when Digi-83's drawer opens, and that needs another scale,
  the app closes it and opens it again.
- **Drawing:** a panel makes its own OpenGL context current, and eframe doesn't notice. The app sets its own back after each
  frame.

## What Windows needs

It has run as a Windows program under Wine, which is not Windows: `scripts/winapp.c` clicks through two synths, resizes a panel and
plays a key; `--tour` opened them all. Moving the window to another screen is not tried, and one of
the same scale but smaller keeps the old screen's limit until the panel is next opened. [Packaging](packaging.md) has the plan for its installer and
signing.

- `synth-plugin`'s live control and `scripts/synth` use Unix sockets.
- `cpal`'s default there is WASAPI, with more delay than Core Audio. ASIO needs Steinberg's SDK, whose licence must be checked first.
- `app/tests/midi.rs` makes its own MIDI ports, which Windows' MIDI interface can't.
- An installer in place of `scripts/app.sh`.

A copy given to anyone else, on either system, also needs a Developer ID or Windows signature, an icon, and the notices of
the libraries and fonts it contains.
