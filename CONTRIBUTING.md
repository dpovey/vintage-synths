# Working on vintage-synths

Reports and pull requests are welcome. For a fault, say which synth and version, which host and its version, your macOS version, and what you did. For a sound that is
wrong, a recording of the original and its settings help most. Before a large change, open an issue to agree on it.

**What you send** is under this project's [MIT licence](LICENSE), and must be yours to give:

- no code from GPL projects or from ones without a licence;
- no ROM data or samples of the originals, and no patch files, whether the maker's or somebody else's, copied or converted. A few patches here have settings
  typed in from a manual's printed sheet; ask before you add more;
- no recordings or notation of songs; a patch's demo phrase is your own.

GitHub runs every check on your pull request: [what it tests and what a result means](#checked-by-github). To find faults sooner, run `scripts/check.sh --changed` first. Its test windows stay out of sight
behind the desktop picture, and it makes no sound.

## Build and check

macOS on Apple silicon, with Rust and the Xcode command line tools.

```sh
scripts/check.sh                      # tests, licences, documents' links, offline host checks (no sound, no Logic). All of it is GitHub's work: below
scripts/check.sh phasese68 synth-dsp  # only these: a plug-in with its tests and checks, the tests of another crate, or one job of the script
scripts/check.sh --changed            # only what this branch can have changed since it left origin/main
scripts/bundle.sh monor82 --install    # build and install; close Logic and MainStage first
scripts/bundle.sh monor82 --uninstall
auval -v aumu Mo82 Dpvy               # Apple's validator, for a synth
auval -v aufx Ch82 Dpvy               # for an effect, and for the inserts of Talk-E76 (Ti76), Talk-E77 (Ti77) and Mono-K78 (Mi78)
auval -v aumf Tk77 Dpvy               # for Talk-E77 itself, and Talk-E76 (Tk76)
scripts/demo.py --reel polys78         # record a synth's patches into demo/; without a name, every synth's
scripts/effect_demos.sh wahdu82       # render an effect's, a vocoder's or Mono-K78 Insert's demos into demo/; without a name, all of them
scripts/guitar.py -h                  # the guitar and the amplifier in the pedals' demos
scripts/pictures.py polys78            # photograph a panel into demo/ and demo/small/; without a name, all of them
scripts/same_sound.py target/bundle OUT.txt   # a digest of every patch's sound: run before and after a change, and diff the two
scripts/cycles.py BEFORE target/bundle polys78 # CPU of a synth in two builds; BEFORE is a copy of target/bundle from before the change
scripts/cost.py target/bundle OUT.json # what every plug-in costs: fresh, silent after a note, with music and at most; --table compares two
scripts/fxmatch.py -h                 # an effect against its circuit in ngspice and against recordings of a real one: notes/fxmatch.md
scripts/parameters.sh OUT.txt polys78  # what projects save and hosts show of every parameter: run before and after a change, and diff the two
```

**Part of the checks:** while you work, name your plug-in; before you send it, `--changed`. That follows cargo's own list of which crate is built from which, so a line in
`synth-dsp` or `synth-panel` brings every plug-in with it, and a pedal only itself. `scripts/choose.py --changed` says what it would run, without running it. A part ends with
a list of what it left out, and never says that all checks passed. An effect's circuit and its tests are usually in `synth-dsp`, which the
plug-in's name doesn't bring: `cargo test -p synth-dsp fx::wah` runs them.

**All the checks** run [on GitHub](#checked-by-github), and a merge to `main` needs them. `scripts/check.sh` without a name does the same here, in some 40 minutes on a busy Mac where GitHub takes 12: only for a branch that can't be pushed.

**Tests** run with `cargo test`, not `cargo test --release`: they already optimise every crate here that makes sound, and `--release` compiles everything a second time. Only a
measurement of speed needs it. They are compiled without what a debugger needs; `CARGO_PROFILE_DEV_DEBUG=2` brings it back for one build.

**On a shared machine,** `SYNTH_CORES=4` holds `check.sh`, the tests and the Python scripts to four cores. `check.sh` also uses the job server of a `make` or a queue that
started it, so several cargos share one number of jobs. A test's time limit counts processor time, or is so long that only a hang reaches it, so a busy machine doesn't fail it. Keep new ones so.

To film a panel with its keys glowing, whatever this Mac's own setting is, set `VINTAGE_SYNTHS_GLOW=1` for the host's process (`0`: never). A host that doesn't draw in
real time also sets `VINTAGE_SYNTHS_CLOCK` to the film's time in seconds before each picture, as `film` in `scripts/auhost.m` does.

All from `demo.py` to `cost.py` use what `scripts/check.sh` has built, so run that first, with the names of the plug-ins you want. For `same_sound.py`, build again after the change, and give it the
patches from before as a third argument if they changed too.

The four letters `auval` wants are `SUBTYPE` in the plug-in's `bundle.env`.

Optional: `brew install node ngspice`, without which `check.sh` skips the articles in `learn`, or their comparison with ngspice. Also `cargo install kache --locked`. Every `cargo` in this repository then compiles through
[kache](https://github.com/kunobi-ninja/kache), so a second worktree reuses the first one's compiled crates.
`NO_KACHE=1` turns it off. Releases are compiled without it.

Installers for Mac and Windows: [making a release](notes/releasing.md), and [why they are made this way](notes/packaging.md).

The website: `site/build.py` makes it from the documents, pictures and recordings here ([how, and what to do when its check fails](notes/website.md)).

## Checked by GitHub

[The workflow Tests](.github/workflows/tests.yml) runs all of `scripts/check.sh`, in parts side by side on GitHub's computers: on each pull request into `main`, on each push to `main`, and by hand. It publishes nothing and has no access to
the signing keys.

**To merge a branch:**

1. Commit, then merge `main` into the branch: `git fetch && git merge origin/main`.
2. Look for what mustn't become public: `scripts/public.py` ([below](#before-a-push)).
3. Push the branch and open a pull request into `main`: `git push -u origin BRANCH`, then `gh pr create --draft`.
4. Read the result on the pull request's page, or with `gh pr checks BRANCH`. **Tests passed** is the one that counts: it is green only if every part ran and passed. To repeat a part that failed by accident:
   `gh run rerun RUN --failed`.
5. Run `scripts/check.sh --mac` on our Mac. It checks what GitHub's computers can't. At present that is nothing, and it says so.
6. Ask whether the green run still holds: `scripts/tested.py BRANCH`. It ends with `ok` only if GitHub tested the present branch together with the present `main`.
   If only documents changed, it also wants a green run of `main` itself.
7. Merge with a merge commit, not a squash, so that the branch's commits and the findings that name them stay: `gh pr ready BRANCH && gh pr merge BRANCH --merge --match-head-commit $(git rev-parse BRANCH)`. GitHub
   then refuses if somebody has pushed to the branch since.

**When `main` moves on after a green run,** the run stays green, but it tested the older `main`. GitHub starts no new run by itself, and repeating the old one tests the old commit again. Merge `main` into the branch and push: that starts a new
run and ends any older one of the same pull request.

**If no run starts,** the branch has a conflict with `main`: GitHub has nothing to test until you have merged `main` into it.

**On `main`** one run goes at a time and is never stopped. Only the newest push waits, and those between are skipped.

**If only documents changed** since the last green run, only the documents and the website's sources are checked.

**A branch without a pull request:** `gh workflow run tests.yml --ref BRANCH`. That tests the branch as it is, not merged with `main`. With `-f intel=true` the Mac parts run on Macs with Intel.

**One run for each batch of work or each decision,** not for each commit: a run takes all five Macs that GitHub gives us at a time, and the next one waits for them.

**The parts** are listed by `scripts/parts.py`, with the computer that each needs. New plug-ins, crates and articles find their part by themselves. Run one here with `scripts/check.sh --part NAME`. A job that GitHub can't do goes into `OURS`
in that file, with the reason: then it runs with `--mac`, and leaves GitHub. `scripts/choose_tests.py` fails if a check is in neither.

**The articles** in `learn` take the most processor time. A check of an article that has passed is left out while every file it reads and the programs that run it are the same, byte for byte; the output names what was skipped. A pull request
goes only by what `main` has passed, and `main` always works out everything. `SYNTH_AGAIN=1 scripts/check.sh learn` does that here.

### Before a push

The repository is public, and a pushed commit stays readable even if a later one takes something out. `scripts/public.py` goes through every commit that `origin/main` lacks, message and author included. It looks for keys and passwords, email and
network addresses, folders on somebody's computer, and your own list of private words. The list stays outside the repository; name it once:

```sh
git config synth.privateWords /WHERE/YOUR/LIST/IS   # one word or phrase on each line
scripts/public.py
```

It can miss things: text in compressed files or pictures, secrets in base64, a password in a sentence or after the plain word `pass`, one without quotes that has no digit and stands after a colon, the keys of services it doesn't know, a new picture beside similar ones, `10.x` addresses, `.local` names, and an address that begins with `git@`. Look at the diff yourself as well.

To have git do it at each push, also of a tag, copy `scripts/hooks/pre-push` into the folder that `git rev-parse --git-path hooks` names.

## Layers

| Crate | Does | Depends on |
|---|---|---|
| `crates/synth-dsp` | oscillators (one with hard sync), a wavetable oscillator with its tables (8 bits in steps, or clean), a divider that sounds every key from twelve clocks, waves played from a list of harmonics, four-pole OTA, transistor-ladder, diode-ladder and integrator-cascade low-pass filters, a two-pole one, a two-pole low- and high-pass pair in the two builds of the MS-20, one with low-, band- and high-pass outputs, a high-pass, filters worked out from a circuit's parts, a solver for circuits with parts that bend, a quicker one for valve amplifiers that stay near their rest, in [linked modules](notes/circuit-solver.md), ring modulator, sample-and-hold, a sixteen-step pattern player, a drum machine's bars of patterns and fills, a transistor that chops an envelope, a light bulb with the light sensors round it, ADSR and attack-release envelopes, one that starts below its resting level, LFOs, stereo chorus, three-line string ensemble, rotating-speaker chorus and tremolo, a cabinet with a horn and a drum that turn, with its valve amplifier, FM operators with their algorithms and four-rate envelopes (exact in the steps of 1980s chips, or clean), a hundred short calculated sounds, digital waves whose filter is part of the wave, five-stage envelopes, eight choruses and 32 reverb rooms for Hybrid-R87, resampling, effects (EQ, compressor, drive, phase, pitch shifter, chorus, echo, reverb), a steel plate as the sum of its resonances, a vocoder in parts, with 16 bands or 22, a frequency shifter, a reader of a voice's pitch, a reader for sound at any speed, two arpeggiators and a song clock, mono, two-note and poly note handling, 2x oversampling with linear phase or, with less delay, through all-pass filters, circuits as lists of parts that change while they sound ([design](notes/live-circuits.md)) | nothing |
| `crates/synth-parts` | the parts of the synths by kind (oscillators, filters, envelopes and so on), numbered for good, in slots that change part without a click | `synth-dsp` |
| `crates/synth-samples` | 8-bit sounds of 16 KB for a sampler: reading WAV and AIFF, converting, drawing and calculating them, a bank of eight that is changed while it plays, and its text for a project | `synth-dsp` |
| `crates/synth-schematic` | draws a circuit from the blocks that calculate it, checks the drawing, and makes an interactive page of it ([how](notes/schematics.md)); only tests and examples use it, no plug-in | `synth-dsp` |
| `crates/synth-surface` | hardware controllers: bindings, learn, pickup; patch cables | `synth-samples` |
| `crates/synth-panel` | draws a panel from a description; mouse, preset list, keyboard | nih-plug, egui |
| `crates/synth-plugin` | the plug-in itself: host, MIDI, controllers and editor, for any `Instrument`, or for an effect on its own (`outboard`); live control of synths from outside | all of the above |
| `web` | the synths in a browser ([how to build it](web/README.md), [design](notes/browser.md)) | every synth |
| `crates/synth-host` | hosts our plug-ins in a program without a DAW: their CLAP side, a place for a panel, MIDI keyboards ([design](notes/app.md)) | `synth-plugin` |
| `crates/synth-io` | sound in and out as one stream, for a program that hears something: Core Audio, WASAPI, and made-up devices for tests ([why](notes/pedalboard.md)) | nothing |
| `crates/synth-kit` | the voice of a sampled drum machine, from a list of its sounds and circuits; Drum-Ob80 and Drum-L82 are two such lists ([design](notes/sampled-drums.md)) | `synth-dsp`, `synth-plugin` |
| `circuits/<synth>` | the parts of each circuit, written once: the plug-in's sound is made from them, and the article's drawing is held to them ([the rule](circuits/README.md)) | nothing |
| `learn/<synth>` | an article on how the original works, with its circuits to try, and the program they share ([how](notes/how-it-works.md)) | nothing |
| `patches/<synth>` | the patch library, built into the synth ([how patches work](patches/README.md)) | nothing |
| `plugins/<synth>` | parameters, panel layout, voice | all of the above |
| `plugins/<effect>` | parameters, panel layout | all but `patches` |
| `app` | plays any of the synths without a DAW | all of the above |
| `pedalboard` | the effects as pedals on a board, to play a guitar through, on a Mac or Windows ([design](notes/pedalboard.md)) | `synth-host`, `synth-io`, every effect |

MIDI reaches the voice directly. A bound CC changes the sound at once; the open editor then passes the change to the
host, which moves the panel and records automation. A new synth
implements `Instrument` (parameters, panel, patch) and `Engine` (the sound) from `synth-plugin`, and exports itself with
`synth_plugin::export!`, which needs the `plugin` feature in its `Cargo.toml` (copy an existing synth's).
An engine has to have a `reset`: after it the next note is a new engine's first, and nothing is heard of what came before. Switches the player set, such as RECORD, stay.
What isn't a number is kept out by `crates/synth-dsp/src/door.rs`, so an engine or an effect needs no guard against it. `check_panel_and_presets` tests both.
It also plays the plug-in at 18 rates from 1.2 to 768 kHz, and with `EVERY_PATCH=1` every patch at each. A filter whose corner stays high while the rate falls runs off: limit it, as in `hz.min(0.45 * sr)`.

A host's block may end at any sample, and so may a run that `render` gets: what an engine does only now and then, such as a drift, goes by `synth_dsp::around::Pace`, not by the length of a run.
`export!` adds a test of that, and a long one with every patch: `cargo test -p <plugin> blocks_of_any_length -- --ignored`.

Parameters are declared once, in a `settings!` table with types for pitches, times and tunings: [how to add a parameter](notes/typed-blocks.md#to-add-a-parameter),
[add a filter](notes/typed-blocks.md#to-add-a-filter) or [convert a synth](notes/typed-blocks.md#to-convert-a-synth). Desk-E71, Hybrid-R87 and Sample-F83 have
[tables of their own](notes/typed-blocks.md#the-three-without-a-table).

A new effect plug-in implements `outboard::Effect` for an effect in `synth_dsp::fx`, exports itself with
`synth_plugin::export_effect!`, and has `KIND=effect` in its `bundle.env`. Chorus-R82 is the example to copy. An effect that a foot plays names a parameter as its `PEDAL`, which
then follows MIDI controllers 4 and 11; Wah-Du82 does.

An effect that also needs notes, a panel with keys or a side chain is an `Instrument` that says which `INPUTS` it has. Talk-E77 is the
example. It is also two Audio Units in one bundle, both made from one `Unit<INSERT>`, as are Mono-K78 and Talk-E76. A bundle's second unit
is always an ordinary effect, named by `SECOND` and `SECOND_SUBTYPE` in `bundle.env`.

## To add a synth or an effect

For an effect whose circuit is known, start with [Building an effect from its circuit](notes/building-an-effect.md).

**A circuit's parts are written once,** in [`circuits`](circuits/README.md), for the plug-in and its article. `scripts/check.sh` fails if a drawing differs from its list, or if values are typed into a program instead.

- **Naming:** its kind, its maker's letter and its year, as in Drum-L82: [the letters](notes/names.md). Descriptions say "based on the Juno-60". The original's name never goes in the synth's own name, on its
  panel or in a logo.
- **Look:** the panel follows the original's arrangement, case, controls and style of lettering, closely enough that its
  owner would know where everything is. Name, nameplate and artwork are ours; no logos or copied graphics.
- **Parts:** oscillators, filters, envelopes and effects go in `synth-dsp` as blocks that know nothing about the synth
  they came from, with cutoff in Hz, times in seconds and levels as plain numbers. Frankensynth-26 mixes parts from
  different ones, from `synth-parts`. Its lists can't grow now that it is released: [why](notes/modular.md#to-add-a-part). The plug-in holds only the wiring, the ranges and the panel.

Copy the crate of a similar one (Poly-S78 is the shortest with a table of parameters), set its names and an unused four-letter `SUBTYPE` in `bundle.env`. Cargo, `check.sh` and the scripts for pictures and demos find what is in its folder, so
none of them needs a line about it. It also needs:

1. **A manual** in `plugins/<id>/README.md`, in the form of [Grid-E71's](plugins/gride71/README.md), and a row in the [README's table](README.md).
2. **Its checks** in `plugins/<id>/checks.sh`: what `scripts/check.sh` tries on its panel and its sound, with the functions of that script (`use`, `host`, `expect`, `through`, and for a synth `has_effects`).
   They are the job `<id>`; a second file, `checks-midi.sh`, would be the job `<id>-midi`.
3. **A picture:** `plugins/<id>/pictures.json` names a patch and what is done before the shutter. `scripts/pictures.py` makes the large one for the manual and the small one for the README and the app.
4. **A place in the app** (synths only): a line in `app/src/synths.rs`, with its type, and its crate in `app/Cargo.toml`. `scripts/check.sh` fails until it is there.
   Effects and the vocoders are not in it: the app has no sound input. An effect gets a place on the pedalboard: a line in `pedalboard/src/pedals.rs`, with its size there, and its crate in `pedalboard/Cargo.toml`. A test fails until it is there.
   [How the app hosts the synths](notes/app.md) has the design, and what Windows still needs.
5. **Patches,** their volumes and their recording: [how patches work](patches/README.md#format). Demo audio is `.m4a`, never WAV.
6. **Sounds for the website** (effects only): `plugins/<id>/demo.sh`, which `scripts/effect_demos.sh` runs, and its recordings in `site/site.json`. A synth's come from its reel.

## Licences

- nih-plug's `vst3` feature stays off: it brings in GPL code. VST3 comes from clap-wrapper, with Steinberg's SDK, which is MIT. `scripts/check.sh` fails if any GPL crate is linked.
- GPL synths are references to run and measure, never sources to copy. Their renders go in `reference/` (not in git).
