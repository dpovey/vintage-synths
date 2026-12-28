# vintage-synths

Software versions of classic synths as Audio Unit instruments for Logic Pro and MainStage, in Rust, with panels that
look and work like hardware. MIT licensed.

| Synth | In the style of | State |
|---|---|---|
| Mono-82 | early-80s Roland mono synths (SH-101 type) | plays; ranges and curves not yet matched to a real unit |

| Poly-78 | Prophet-5 | plays; several ranges set from the service manual, sound not yet compared with a real one |

![Mono-82](demo/mono82.png)
![Poly-78](demo/poly78.png)

## Layers

| Crate | Does | Depends on |
|---|---|---|
| `crates/synth-dsp` | oscillators (one with hard sync), four-pole OTA filter, envelope, LFO, mono and poly note handling, 2x oversampling | nothing |
| `crates/synth-surface` | hardware controllers: bindings, learn, pickup | nothing |
| `crates/synth-panel` | draws a panel from a description; mouse, presets, keyboard | nih-plug, egui |
| `crates/synth-plugin` | the plug-in itself: host, MIDI, controllers and editor, for any `Instrument` | all of the above |
| `plugins/<synth>` | parameters, panel layout, voice, presets | all of the above |

MIDI reaches the voice directly. A bound CC changes the sound at once; the open editor then passes the change to the
host, which moves the panel and records automation. A new synth
implements `Instrument` (parameters, panel, patch) and `Engine` (the sound) from `synth-plugin`.

## Build and check

macOS on Apple silicon, with Rust and the Xcode command line tools.

```sh
scripts/check.sh                      # tests, licence check, offline host checks (no sound, no Logic)
scripts/bundle.sh mono82 --install    # build and install; close Logic and MainStage first
auval -v aumu Mo82 Dpvy               # Apple's validator (Poly-78: poly78, Po78)
scripts/bundle.sh mono82 --uninstall
scripts/demo.sh                       # render every preset to a file (usage inside)
```

In Logic or MainStage: software instrument > AU Instruments > Dpvy > Mono-82.

## Controllers

- **Any controller:** right-click a control on the panel, then move a knob, fader or wheel. Shift-right-click removes
  the binding. Bindings are saved with the project. The sustain pedal can't be bound.
- **Pickup:** a hardware control does nothing until it reaches the panel's value, so the sound never jumps. An amber
  line shows where the hardware is.
- **Launchkey 61:** the CC numbers of its DAW mode are bound by default. Mono-82: faders to the mixer, envelope and
  volume; knobs to the filter, LFO, width and glide. Poly-78: faders to both envelopes and volume; knobs to the filter,
  mixer, LFO and poly-mod. In a host, the keyboard's custom modes send their own numbers: use learn.
- **Pitch and mod wheels, sustain:** pitch bend, vibrato and hold, unless the mod wheel is bound to something else.

Limit: a hardware move made while the editor is closed is heard but not saved until the editor is next opened.

## Licences

- Code and presets here: MIT.
- `vendor/` holds patched MIT and Apache-2.0 libraries with their licences (`vendor/README.md` lists the patches). The
  editor embeds egui's default fonts (OFL and Ubuntu font licence); a binary release must include those notices.
- nih-plug's `vst3` feature stays off: it brings in GPL code. `scripts/check.sh` fails if any GPL crate is linked.
- GPL synths are references to run and measure, never sources to copy. Their renders go in `reference/` (not in git).
