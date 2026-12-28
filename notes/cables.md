# Patch cables: Mono-78 first, Graft-26 later

For whoever changes the cables or brings them to another synth. [Interactive diagram](cables-flow.html) of a cable's way
from the mouse to the sound (download it and open it in a browser). How to use them is in the [README](../README.md#patch-cables).

## Decision

A cable is one number: for each input jack, which output it is plugged into, or none.

| Option | For | Against | Verdict |
|---|---|---|---|
| **One source for each input, beside the parameters** | the audio thread reads one atomic byte for each input; no cable can be half there; a patch is a short list | the host can't automate a cable | chosen |
| A parameter for each input | the host saves, automates and undoes it | 14 switches of 15 positions in every host's list; renumbered when a jack is added; automation would click | rejected |
| A graph of modules that is sorted and run in that order | loops are found, and modules could be added freely | the sort and the memory have to be handed to the audio thread safely; a fixed panel gains nothing | only if modules can be added |

## What a jack is

- Each has a **name** used in files and by scripts (`mg_tri`), a **label** on the panel, a direction and a place. A synth
  lists them in `Instrument::JACKS`; for every other synth the list is empty.
- **An input takes one plug.** A second one replaces the first. **An output feeds any number of inputs.** On the real unit
  that takes a multiple; here it needs no extra part.
- **Every output may go to every input**, as on the original. An input deals with what it gets: a trigger input is on
  below 1 V, a gain input ignores what is below 0 V.
- **An empty input has its built-in connection**, as the switch in a real jack does. So a patch without cables plays as if there
  were no patch panel.
- **Signals are in volts,** the ones printed on the original's panel, so that its owner's manual and patch sheets apply.

## Loops

The engine runs its modules in one fixed order, twice for each sample of the host. An input whose source comes later in that
order gets the value from one step before, about 10 µs earlier at 48 kHz. That is all a loop needs to be computable.

Three things keep it bounded: each output is limited to the range its circuit has, each filter's own resonance path
saturates, and a value that isn't a finite number becomes 0. A loop can scream, as the real one does, but its level has a ceiling.

## Sound without a key

Two cables can open the amplifier with no key held: a trigger input fed by the modulation generator, or anything in INITIAL
GAIN. The original then sounds until it is switched off. Here the synth **stays silent until the next key** after a project
is loaded, playback is reset, the host sends "all notes off", or a cable goes into one of those two jacks with no key held. So neither opening a project nor
choosing a patch starts a drone.

## Saving

| Where | How | If it is damaged |
|---|---|---|
| Project | the text `mg_tri > vca_in, vca > total` in the field `cables`, next to the parameters | an entry with an unknown name, a wrong direction or a missing half is dropped; the last of two cables into one input counts |
| Project from before cables, or with a field that isn't text | read as no cables, so that those of the last project don't stay plugged in | |
| Patch file | `"cables": ["mg_tri > vca_in", "vca > total"]` | the synth's test fails on a name it doesn't know |
| Script | `scripts/synth cables`, `plug`, `unplug`, and `patch` and `save` with files | a request with a mistake changes nothing and says why |

The saved field and the running engine use the same atomics, so there is no second copy that could differ. The host only
notices parameters: after a cable changes, the panel sets a parameter to the value it already has, which marks the project as changed.

## On the panel

Drag from a jack to another. A free cable follows the mouse, and the jacks that can take it light up. Drag a plug out of
an input to move it, and let go anywhere else to remove it. A cable's colour comes from its output, so nothing about it needs saving.
Cables hang in front of the controls but don't catch the mouse; only jacks do.

## A matrix instead of jacks

An instrument with `MATRIX` has the same `Jack` list and saved text, but its board keeps a byte for every output and input pair, so an
input takes several outputs. Each is a pin with a colour, which the engine may read as a strength: `"osc1 > filter green"`; white is
the usual one and isn't written. The engine gets the board itself (`Engine::pins`). `Board::version` tells it that a pin has moved, and
`Board::loads` that a patch or project put them all in, so a load can't be mistaken for a player's hand. The number of jacks has
no fixed limit there.

## What Graft-26 could reuse

| Part | As it is | Needs work |
|---|---|---|
| `synth-surface::cables`: the board, its text form, dropping what is damaged | yes | up to 64 jacks; Graft-26's 13 matrix destinations and 12 sources fit |
| Saving, patch files, `scripts/synth`, the "project changed" nudge | yes: it only needs `Instrument::JACKS` | |
| Drawing and dragging cables | yes | places for the jacks. They could sit on each module's face, but a section that changes with the chosen part must keep its jacks still |
| Fixed order, with loops one step late | yes | Graft-26 has up to eight voices, so each cable runs once for every voice. Sources such as the LFO are shared |
| Volts | no | Graft-26's parts use plain numbers and octaves. Its matrix amounts already do the scaling, so a cable there would replace a matrix row's source rather than carry volts |
| Built-in connections given up by a plug | the rule, not the code | its slots have fixed connections in `voice.rs`; each needs its jack looked up first |

The smallest useful step there is the six matrix rows drawn as cables from sources to destinations. It changes no sound and no
saved patch, and it shows whether cables help before the slots' own connections are opened up.
