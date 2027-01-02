# Vendored clap-wrapper 0.18.0, nih-plug, nih_plug_egui, egui-baseview and baseview (patched)

Some of the patches were first made for another plug-in, which their comments and function names call Rsup. It is not in this repo.

## clap-wrapper 0.18.0

Copied from crates.io `clap-wrapper` 0.18.0, built with its `auv2` and `vst3` features. `external/vst3sdk` is Steinberg's VST3 SDK
3.8.0 (MIT, `external/vst3sdk/LICENSE.txt`), the crate's own copy without the folders of `public.sdk/source/vst` that nothing here
compiles: `aaxwrapper`, `auv3wrapper`, `auwrapper`, `basewrapper`, `hosting`, `interappaudio`, `moduleinfo`, `testsuite` and
`utility/test`. Patches, in `clap-wrapper.patch`:

- `clap_proxy.cpp`: a plugin that lists its layouts only through `clap.audio-ports-config` (nih-plug does) gets a
  `clap.configurable-audio-ports` shim, so the AUv2 wrapper's layout probe sees every layout. Without it only the
  first layout (stereo) reached the AU, and Logic would not insert the plug-in on mono tracks. A plug-in with a side chain passes too,
  as long as the side chain has the same channels in every layout.
- `auv2_base_classes.h`: `SupportsTail()` returns true when the plugin has `clap.tail`, so the AU answers
  `kAudioUnitProperty_TailTime` (auval warned it was unsupported).
- `wrapasauv2.cpp`, `_registerWindow`: a second editor view on the same AU instance takes the GUI over: the earlier
  view's GUI is destroyed and its canary cleared first. Without it, closing the first view after the second hit
  `assert(canary == 0)` in `wrappedview.asinclude.mm` and aborted the host.
- A tail that changes while the plug-in runs. CLAP has the plug-in say so on the audio thread. For an Audio Unit (`wrapasauv2.cpp`) that now only sets a flag, and the idle tick tells
  the host, at most ten times a second and always of the last value; upstream ran the host's listeners on the audio thread. For a VST3 (`wrapasvst3.cpp`) it does nothing: VST3 has no
  message for it, and upstream's `kLatencyChanged` makes a host stop and start the plug-in. `scripts/formats.cpp` counts such requests.
- `wrappedview.asinclude.mm`, `viewDidMoveToWindow`: an Audio Unit's view that comes back to a window gets a new editor. Upstream closes the editor when the view leaves its window and never makes another, so
  the panel stayed empty (F-2079). The view may outlive the Audio Unit, whose functions it calls for this, so the two share a flag that says whether it is still there (`_alive`, in `auv2_shared.h`,
  `auv2_base_classes.h` and `wrapasauv2.cpp`). `scripts/panels.m` checks it.
- `wrapasauv2.cpp`, `Cleanup()`: an open editor stays open when a host uninitialises the Audio Unit, as it does to change the sample rate or the block size. Upstream closed it if that was on the main thread,
  and left it open on any other; the panel then stayed empty (F-2079). `scripts/panels.m` checks that too, and `closing` in `scripts/check.sh` that the panel works meanwhile and afterwards.
- `detail/auv2/process.cpp`, `transferGesturesTo()`: a control that is held while the Audio Unit stops or starts is let go for the host too (F-2079). Upstream keeps the list of held controls in an adapter that it makes
  anew each time, and drops the end of a gesture whose begin the new one doesn't know.
- `detail/vst3/plugview.cpp`, `removed()`: a VST3's editor closes when the host takes its view out of its parent, and `attached()` makes another. Upstream kept it in the old parent: put back elsewhere the panel
  was empty, and on a Mac it ended the host if that parent had been freed (F-2080). The view stays known to the wrapper and keeps its run loop on Linux until it is released, so `_everCreated` (in `plugview.h`) says
  whether there ever was an editor. `scripts/vst3view.cpp` checks it, on Windows too.

`build.rs` also links Windows' `uuid` library, which its VST3 part needs there, and compiles no C++ when
`CLAP_WRAPPER_NO_CPP` is set: `scripts/check.sh` sets it to check the Windows code on a computer without Windows' headers. Both are in
`clap-wrapper.patch`, whose paths start from `external/clap-wrapper/src`.

Its `build.rs` ends the names of the Audio Unit's two Objective-C classes in the time it was compiled. That time is the same for all our plug-ins,
and a host then gets no panel from the second one it loads, so `scripts/own_names.py` puts other digits there in each finished file.

To update clap-wrapper: copy the new version here the same way and re-apply the patch. `own_names.py` stops the build if those names have changed.

## nih_plug (nih-plug de421011)

Copied from nih-plug at rev de421011 (the plug-in's pinned rev): `src`, `Cargo.toml` and `LICENSE` (ISC), without the VST3 and
standalone wrappers, which stay switched off. It is used through the same `[patch]` in `../Cargo.toml` as nih_plug_egui. Patches, in
`nih_plug.patch`, in `src/plugin/clap.rs`, `src/wrapper/clap/wrapper.rs`, `src/wrapper/util/buffer_management.rs`, `src/wrapper/state.rs`, `src/context/process.rs`,
`src/wrapper/clap/context.rs` and `src/params/internals.rs`:

- Loading a state takes memory as the data arrives. Upstream set aside whatever length the data claimed, so a damaged project
  aborted the host.
- A parameter value that can't be read is left out of the state. Upstream refused the whole state.
- After a state is loaded the host is told that the values changed (`CLAP_PARAM_RESCAN_VALUES`), as CLAP asks. Without it a host
  could go on showing the old ones. The Audio Unit wrapper relies on this too.
- A host may leave out separate outputs, or give one without channels. Upstream then rendered nothing at all, the main output included, and compared the number of outputs so that it could read
  one past the end of the list. Now the ones left out are empty and the rest play. Drum-R80 needs this: a stereo track connects only its first output.
- A host may leave out the main input. Upstream then left in the main output whatever the host had there, and an effect took that for its input (F-1436). Now it is silence.
- A parameter value or modulation that isn't a number is ignored. Clamping lets it through, and an oscillator given one went on for ever.
- A plug-in can name the parameters it has got since its first release (`ClapPlugin::ADDED_PARAMETERS`, in `src/plugin/clap.rs`). clap-wrapper is told to list them last in an Audio
  Unit, through its extension `CLAP_PLUGIN_AUV2_PARAM_ORDERING`: Logic finds automation by a parameter's place.
- Main input and output are offered as sharing buffers only if they have as many channels. Chorus-R82 in mono to stereo has not.
- `ProcessContext::process_mode` says in every call whether the host renders ahead of time. Upstream says so only in `initialize`, and an Audio Unit host sets it around a bounce
  without starting the plug-in anew.
- A latency that changes while the plug-in runs is announced to the host, always from its main loop and never from inside `process`. Upstream asks for a restart, which clap-wrapper does inside an Audio Unit without telling the host of the new latency: Bass-R81's REPORT LATENCY needs this.
- A plug-in can say how long its tail is (`ClapPlugin::tail`), before the first block too, and the host is told when that changes, from inside `process`, where CLAP has it. Upstream says 0 s
  until the first block and never tells. Synths have no such tail: theirs comes and goes with each note, and the host is told nothing. clap-wrapper's part is above.
- `Transport::new` and `ParamPtr::set_normalized_value` are public. The browser version hosts a synth without a wrapper: `crates/synth-plugin/src/apart.rs`.
- `Wrapper::gui_context` and `Wrapper::with_plugin` are new: a program that hosts a plug-in and draws its panel itself, as the pedalboard does, moves the knobs through them.

`Cargo.toml` is changed to stand outside nih-plug's own workspace, and takes `nih_plug_derive` from git: raise its rev with the copy.

To update nih_plug: copy the new version here the same way and re-apply its patch.

## nih_plug_egui (nih-plug de421011)

Copied from nih-plug at rev de421011 (the plug-in's pinned rev), `nih_plug` pointed at the same git rev, and used
through `[patch."https://github.com/robbert-vdh/nih-plug.git"]` in `../Cargo.toml`. Patches, in
`nih_plug_egui.patch`:

- Resize order: the new size is stored before the host is asked (upstream cleared the request first, so the host
  was told the old size and a drag only converged by re-asking every frame, a frame late). `set_requested_size` is
  public so an editor can resize once, on release (resizing every frame of a drag made Logic's window bounce and flash).
- Resize on Retina: the egui window's physical size is the logical size times the pixels per point (upstream passed
  the logical size, so after a resize the content drew at half size).
- The editor follows the size the host actually gives its view (also when the host resizes it), so the drawing
  surface always matches the view.
- baseview's view and its NSOpenGLView are resized, and the GL context updated, before the frame renders, and the
  clear colour is the panel colour. One black frame (about 5-10 ms) can still show in the grown part of the window
  after a resize: the window server resizes an NSOpenGLView's surface asynchronously.
- No egui pass and no repaint while the editor's view is hidden, out of a window, or its window is fully covered
  (`NSWindow.occlusionState`). AUv2 hosts never call CLAP `hide` through clap-wrapper and upstream repainted every
  frame. `EguiState::is_visible()` exposes it (the display tap runs only while visible).
- No forced repaint every frame: the editor calls `request_repaint()` on the passes it draws, so a pass that draws
  nothing renders nothing.

- `Cargo.toml`: `serde` is a dependency on every system; under macOS only, Windows didn't compile.
- `src/fallback.rs`, used in `src/editor.rs`: on Windows a panic while the editor opens is caught and a message takes its place.
  baseview and egui-baseview panic when OpenGL 3.2 can't be had, which ended the host (F-132). `scripts/winhost.c` checks it.
- For WebAssembly it leaves out baseview, egui-baseview and its editor, and takes egui itself. `EguiState::set_open` is for a panel that is shown without that editor.

To update nih_plug_egui: copy the new version here the same way and re-apply its patch.

## egui-baseview (rev ec70c3fe, the rev nih_plug_egui pins)

Copied from the git checkout without examples, used through `[patch."https://github.com/BillyDM/egui-baseview.git"]`
in `../Cargo.toml`. Five patches, in `egui-baseview.patch`:

- A pass with no shapes and no texture changes is not presented. egui answers each `request_repaint()` with two
  repaints, so an editor that draws only some passes (at most 33 times a second in the case measured) presented
  an empty panel on the pass after each drawn one, at the full frame rate: 33.4 % of a core instead of 14.5 %, and
  a flicker.
- Key presses go to the host unless a text field has focus. egui-baseview reported every key as handled, so the
  plug-in window swallowed Logic's key commands (Space and the rest); now it takes keys only while a knob value is
  being typed.
- A drag that leaves the panel still ends when the button is let go. egui-baseview forgot where the mouse was and dropped the release, on a Mac
  only if nothing moved before it, so the control stayed held (F-135). `scripts/winapp.c` checks it on Windows and `scripts/panels.m` on a Mac.
- Files can be dragged onto an editor that asks for them, by setting egui's temporary value "takes files" to true. egui-baseview had
  the window refuse every file. All other editors still refuse them. `scripts/check.sh` drops a file on Mono-R82 to see it refused.
- Closing an editor deletes nothing of the host's drawing (F-469). egui-baseview deleted its OpenGL objects by number when its own context was
  no longer current; if the host's was, the host lost its objects with the same numbers. They now end with the editor's context.

To update: copy the new rev here the same way and re-apply the patch.

## baseview (rev 9a0b42c0, the rev egui-baseview pins)

Copied from the git checkout without examples (`Cargo.toml` no longer lists them), used through
`[patch."https://github.com/RustAudio/baseview.git"]` in `../Cargo.toml`. Five patches, in `baseview.patch`:

- On a Mac a closed panel leaves memory (F-476). baseview held two references to its OpenGL view and let go of one, so the view, its context and
  what it had drawn with stayed until the host quit. `scripts/check.sh` opens and closes a panel 24 times.
- A Mac without accelerated OpenGL, such as a virtual machine, draws panels with Apple's software renderer. baseview asked for acceleration only, and the panic
  that followed ended the host (F-1402). GitHub's Macs are such machines, and open every panel in [the tests](../.github/workflows/tests.yml).
- On a Mac a panel's first picture is always seen (F-2078). AppKit gives an OpenGL context its view only when it first displays it. baseview draws from a timer, often before
  that, and the picture was lost; a panel that stands still draws no second one. The context now gets its view before it draws. The app's `--tour` and `scripts/panels.m` look for each panel.
- On Windows closing a panel no longer reads memory that has just been freed. Destroying the window freed its state while its message
  handler still used it, and now and then this ended the host (F-360).
- On Windows a panel is closed before the call that closes it returns. baseview only posted a message to itself, so a host that unloaded the plug-in
  first would have been left with a window whose code was gone. `scripts/winhost.c` closes a panel and unloads the plug-in at once.
- On Windows a drag ends when something else takes the mouse, such as another program's dialog. baseview never heard of the button's release then, so the
  control stayed held until the next click. `scripts/winapp.c` checks it. Whether it covers a host's own dialogs too hasn't been tried.

To update: copy the new rev here the same way and re-apply the patches, or drop those upstream has made unnecessary.
