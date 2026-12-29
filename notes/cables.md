# Patch cables: Mono-K78 and Frankensynth-26

For whoever changes the cables or brings them to another synth. This describes Mono-K78's;
[Frankensynth-26's](modular.md#cables) follow the same rules but for [these](#what-frankensynth-26-does-differently). [Interactive diagram](cables-flow.html) of a cable's way
from the mouse to the sound (download it and open it in a browser). How to use them is in [Mono-K78's manual](../plugins/monok78/README.md#patch-cables).

## Decision

A cable is one number: for each input jack, which output it is plugged into, or none.

| Option | For | Against | Verdict |
|---|---|---|---|
| **One source for each input, beside the parameters** | the audio thread reads one atomic byte for each input; no cable can be half there; a patch is a short list | the host can't automate a cable | chosen |
| A parameter for each input | the host saves, automates and undoes it | 14 switches of 15 positions in every host's list; renumbered when a jack is added; automation would click | rejected |
| A graph of modules that is sorted and run in that order | loops are found, and modules could be added freely | the sort and the memory have to be handed to the audio thread safely; a fixed panel gains nothing | only if modules can be added |

## What a jack is

- Each has a **name** used in files and by scripts (`mg_tri`), a **label** on the panel, a direction and a place. A synth
  lists them in `Instrument::JACKS`; for a synth without a patch panel the list is empty.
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
choosing a patch starts a drone. In Mono-K78 Insert the track's sound wakes it as a key does, and half a second after the track has gone quiet no cable keeps it going.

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
no fixed limit there. [Grid-E71's note](matrix.md) covers strengths, sums and loops in volts.

A jack also says which of two matrices it is on (`Jack.board`; `out2` and `input2` make those of the second). They share one board and one list in
files, and a pin from one to the other is refused. [Desk-E71](deske71.md) uses both.

## What Frankensynth-26 does differently

It uses the same board, text form, saving, scripts and dragging. [Its note](modular.md#cables) has its jacks and rules. The differences:

- **Up to eight voices**, so a cable runs once for each, and shared modules need a rule for adding them up.
- **Plain numbers, not volts,** as its parts use them.
- **A plug fades in** over 10 ms, because its cables can be changed under a held chord without the thump of a real jack.
- **No sound without a key,** whatever is plugged, so nothing has to wait for the first one.
