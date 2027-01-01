# The pedalboard: a program to play a guitar through our effects

A plan, for whoever builds or reviews it; not built yet on 1 January 2027. [Interactive diagram](pedalboard-flow.html) of the sound's way and of a change
to the board (download it and open it in a browser).

## Decision

A program of its own, beside the [synth app](app.md), hosts the effects' crates as the app hosts the synths, and draws their own panels as pedals on one board.
Both programs share the host code, moved into a crate `synth-host`. The synth app stays without a permission for the microphone.

| Question | Decision | Because |
|---|---|---|
| Panels | each drawn off screen by its own egui context, then shown as a picture on the board | a picture can be dragged, scaled and covered; an embedded view can't (F-1380) |
| Sound on a Mac | our own small Core Audio part: one callback with input and output together | `cpal` has no such call (F-1383) |
| Input and output on two devices | a private aggregate device, in which macOS follows the drift between their clocks | no queue and no resampler of ours (F-1382) |
| Changing the board | the pedal that changes is faded out and in; the others play on | see [Changes while playing](#changes-while-playing) |
| Direction | guitar at the right, amplifier at the left | real boards run that way, and the panels print IN at the right |
| The same effect twice | allowed | a second instance; nothing extra to build |
| Windows | not at first | needs `cpal` with two streams and a resampler that follows, and WASAPI's delay is longer |

## Which effects

Eleven: the pedals Wah-Du82, Fuzz-Eh70, Drive-Pc79, Phase-Mx74, Flange-Eh78 and Phase-Se68, and the studio units Chorus-R82, Ensemble-A74, Phase-Cm74, Pitch-Ev75 and Tape-70.

| Left out | Why |
|---|---|
| Talk-E76, Talk-E77 | a vocoder needs a voice and a synth, as a side chain or as notes |
| Mono-K78's insert | it is a synth's filter, opened by notes |

Tape-70 works as a looper. Its SONG key follows a host's song, and here there is none, so it does nothing.
The compressor, equaliser, echo and reverb inside our synths are not plug-ins and have no panels. A guitarist will miss echo and reverb first.

A new effect joins by one line in a list. A test compares the list with the effects in `plugins/` and fails if one is neither on it nor on the list of those left out.

## The board

- **Order:** the first pedal in the sound is at the right of the front row; a full row goes on in the one behind. The board shrinks its pedals to fit, down to
  a size where their knobs can still be used, then scrolls.
- **Drag:** a press on a knob, button or fader belongs to the pedal; a press anywhere else picks the pedal up. The others make room while it moves, and the cables follow.
- **Three different things:**

| | Where | In the sound | Settings |
|---|---|---|---|
| Footswitch | on the board | passed through unchanged | stay |
| Hide | in the drawer, marked, first | no | kept; it comes back to its place as it was |
| Add | from the drawer to the board | yes | a new pedal with its usual settings |

- **Units without a footswitch** (Chorus-R82, Ensemble-A74, Phase-Cm74, Pitch-Ev75, Tape-70, and Phase-Se68, whose CANCEL is a small button) stand on a strip with one, which is the board's.
- **Without the mouse:** the arrow keys select a pedal, with Shift they move it, Space is its footswitch, H hides it, A opens the drawer, 1 to 9 are the first nine footswitches.
  Each pedal also has buttons to move and hide it. Undo and redo cover order, add and hide.
- **MIDI:** note or controller messages from a foot controller learn onto footswitches with the app's MIDI code; a wah takes controllers 4 and 11 already.
- **Boards:** the last one comes back at the start, and named ones can be saved and opened. A board is a list of effects, places, switches and the state that each plug-in saves. A pedal
  that can't be read is left out with a message, and the damaged file is kept under another name.

## Changes while playing

A new chain can't be cross-faded with the old one, as first intended: both would need the same pedals. A pedal can't play in two places at once, because its circuits, delay lines and tape
carry on from one sample to the next. Copies would start with an empty tape and double the load just then.

So a change is made at one pedal, and the rest never stop:

| Change | What the audio thread does |
|---|---|
| Hide | fades that pedal from its sound to its input over 10 ms, takes it out, hands it back |
| Add | takes a pedal made and started elsewhere, lets it run 10 ms unheard, fades it in |
| Move | the first, then the second, at the new place: one pedal is out for about 30 ms |
| Open another board | fades the sound out over 10 ms, changes all pedals, fades in |

Pedals travel in boxes through queues of a fixed size, so the audio thread neither allocates, frees nor waits. The app's test that counts allocations covers it here too.

## Input level

The pedals calculate in volts: full scale is 1 V peak at the jack. An interface's instrument input is full at more than that, so what it sends must be raised:

| Interface, at its lowest gain | Loudest input | Volts, peak | Trim | Source |
|---|---|---|---|---|
| Focusrite Scarlett Solo and 2i2, 4th gen | +12 dBu | 4.36 | +12.8 dB | Focusrite: [Solo](https://us.focusrite.com/usb-audio-interfaces/scarlett-solo/specifications), [2i2](https://us.focusrite.com/usb-audio-interfaces/scarlett-2i2/specifications) |
| Universal Audio Volt 2, 2nd gen | +12.5 dBu | 4.62 | +13.3 dB | a shop's listing; not confirmed at the maker's |
| MOTU M2 | +16 dBu | 6.91 | +16.8 dB | a shop's listing; not confirmed at the maker's |

The player chooses the interface and tells the gain set on it; the trim is the interface's volts less that gain. The default is +12.8 dB. Under the choice stands what it means: "Its loudest input
stands for 4.36 volts at the first pedal". The meter shows the level before the trim, because that is where an interface clips, and the clip lamp stays on for three seconds.
Nothing clips after the trim: the pedals take more than 1 V.

## Delay

Two blocks, plus what both sides of the device add. Measured on a MacBook with an M5 Pro and macOS 27.2 at 48 kHz, no input opened (F-1381):

| Device | Its own delay | String to speaker at 64 samples | at 128 |
|---|---|---|---|
| An interface as quick as the best device tried (44.1 kHz: 2.7 ms in, 1.7 ms out) | 4.4 ms | 7.2 ms | 10.1 ms |
| Built-in microphone and headphone socket | 31.5 + 2.7 ms | 37 ms | 40 ms |
| Built-in microphone and speakers | 31.5 + 16.6 ms | 51 ms | 53 ms |

So under 10 ms needs an interface and 64 samples, which is the default. No setting of ours gets there through a MacBook's own speakers, which take 14 ms longer than its headphone socket.
The program shows the figure from the time stamps of the callback and the delays that the devices report, and what the pedals add, which is under 0.1 ms.
An interface's own report can be wrong by a few milliseconds; only a cable from its output to its input tells.

## Cost

Percent of one core of an M5 Pro in stereo, from each effect's note: Drive-Pc79 12 to 18, Fuzz-Eh70 6 to 14, Wah-Du82 5 to 8, Phase-Se68 6 to 8, Phase-Mx74 4 to 5, Flange-Eh78 2 to 4, the other five about 1 each.

- A usual board (wah, distortion, phaser, chorus) takes 22 to 32 %.
- All eleven take about 60 % at their dearest, by adding up. Two more distortions would be too many.
- Loud noise costs more: Drive-Pc79 up to 38, and Phase-Se68 up to 49 when it is driven 10 dB too hard. A distortion in front of Phase-Se68 may do that, so that order is measured first.
- A pedal that is off or hidden costs nothing.

The bar shows the slowest block of the last second against the time it has. The build measures the whole board in blocks of 64 samples, where a slow block counts and not the average.

If one core isn't enough, first calculate one side only as far as the first stereo effect: a guitar has the same sound on both, so this nearly halves a board of clippers. A second core would cost one more block of delay.

## When the sound stays off

| Case | What happens |
|---|---|
| First start | a page asks for input, output and interface; the sound comes on with a button, at −12 dB |
| The input is a built-in microphone | the sound is off at every start, and a line says why: through speakers it howls |
| The microphone is refused | a page says where in System Settings to allow it; the board can still be arranged |
| The interface is unplugged | silence and a line; the board waits and goes on when it is back |
| Another sample rate | a short fade, then the pedals are started again at the new rate |

macOS counts every sound input as a microphone. The program therefore needs `NSMicrophoneUsageDescription` and, under the hardened runtime, the entitlement `com.apple.security.device.audio-input`.

## Trials

| Question | Answer |
|---|---|
| Can several panels be drawn and used in one egui window? | Yes. Nine, two of them Drive-Pc79, were made in 60 ms. A knob of one was turned and a footswitch of another pressed, and only those two changed. A panel that changes takes 0.4 to 2.4 ms to draw, one that doesn't under 0.03 ms. One lay tilted over its neighbours. |
| Can the board tell a knob from bare metal? | Yes: the panel says whether the mouse has hold of a control. |
| What does `cpal` 0.18 give for input with output? | Two streams, each with its own callback. A queue between them adds delay, and nothing follows the drift between two devices. |
| Does Core Audio keep time at 64 samples? | Yes, with silence and other programs busy: the longest wait between callbacks was 1.37 ms for blocks of 1.33. |
| Can an aggregate device be made without the user? | Yes, in 9 ms, private to the program, with drift correction. It was not started, because that opens the microphone. |

## Risks

- Input was never opened in the trials. The aggregate device with a real input, and an interface being unplugged, are proven only when someone plays.
- Two host programs share the code of `synth-host`: moving it touches the synth app, whose tests must pass unchanged.
- Without a loudspeaker cabinet distortion sounds harsh in headphones or flat speakers. The manual says to play into a guitar amplifier, or to put a cabinet plug-in after the board.

## Steps

| Step | Size | Done when |
|---|---|---|
| `synth-host` out of the app; it takes audio in | M | the app's tests pass; every effect loads damaged states without stopping |
| The player: chain, fades, trim, meters | M | tests with a made-up device: every change without a click, an allocation or a lost block |
| Core Audio: duplex, aggregate, device changes | M | runs with a made-up device behind the same interface; permission page |
| The board: pictures, drag, drawer, undo, keys, saving | L | the clicks and keys of a tour through the window |
| Bundle, entitlement, manual, measurements | S | opens from a signed bundle; cost of all eleven in the note |

## Not in it

- **A tuner:** the input is there and a pitch finder is small, but it needs a place on the board and a mute. Next.
- **An amplifier and cabinet:** an amplifier's circuits suit our [solver](circuit-solver.md). A cabinet needs measured responses with a licence that lets us pass them on; none has been looked for.
- **Echo and reverb as pedals:** the synths' own, given panels.
