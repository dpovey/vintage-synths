# The pedalboard: a program to play a guitar through our effects

How [Vintage Pedalboard](../pedalboard/README.md) is built and why, for whoever changes or reviews it. [Interactive diagram](pedalboard-flow.html) of the sound's way and of a change
to the board (download it and open it in a browser).

## Decision

A program of its own, beside the [synth app](app.md), hosts the effects' crates as the app hosts the synths, and draws their own panels as pedals on one board.
Both programs share the host code, in the crate `synth-host`. The synth app stays without a permission for the microphone.

| Question | Decision | Because |
|---|---|---|
| Panels | each drawn off screen by its own egui context, then shown as a picture on the board | a picture can be dragged, scaled and covered; an embedded view can't (F-1380) |
| Sound on a Mac | our own small Core Audio part: one callback with input and output together | `cpal` has no such call (F-1383) |
| Input and output on two devices | a private aggregate device, in which macOS follows the drift between their clocks | no queue and no resampler of ours (F-1382) |
| Changing the board | the pedal that changes is faded out and in; the others play on | see [Changes while playing](#changes-while-playing) |
| Direction | guitar at the right, amplifier at the left | real boards run that way, and the panels print IN at the right |
| The same effect twice | allowed | a second instance; nothing extra to build |
| Windows | not yet | needs `cpal` with two streams and a resampler that follows, and WASAPI's delay is longer |

## Which effects

The pedals Fuzz-Da66, Wah-Du82, Filter-Ma74, Drive-Ib79, Drive-Pc79, Fuzz-Eh70, Phase-Mx74, Phase-Mx75, Flange-Eh78 and Phase-Se68, and the studio units Comp-Te62, Chorus-R82, Ensemble-A74, Phase-Cm74, Pitch-Ev75 and Tape-70.

| Left out | Why |
|---|---|
| Talk-E76, Talk-E77 | a vocoder needs a voice and a synth, as a side chain or as notes |
| Mono-K78's insert | it is a synth's filter, opened by notes |

Tape-70 works as a looper. Its SONG key follows a host's song, and here there is none, so it does nothing. Filter-Ma74's SONG SYNC does nothing either.
Fuzz-Da66 is first in the drawer, as its place is right after the guitar: its circuit is calculated with the pickup and the guitar's volume knob, which is GUITAR on its panel. An interface's input keeps the guitar's own volume from loading the pedal as it does in the original.
The compressor and equaliser inside our synths are not plug-ins and have no panels.

A new effect joins by one line in `pedalboard/src/pedals.rs`, with its size on the board, and its crate in `pedalboard/Cargo.toml`. A test compares the list with `plugins/` and fails if an effect is neither on it nor on the list of those left out.

## The board

- **Order:** the first pedal in the sound is at the right of the front row; a full row goes on in the one behind.
- **Places:** rows are packed as full as the width takes, and the scale and the number of rows are chosen together, so that the pedals come out as large as the window allows. Two low units share a place,
  one behind the other. Small changes of the window keep the rows; another order or a much better fit makes new ones. The size can also be set by hand, and then the board scrolls.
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
- **MIDI:** notes, controllers and program changes from a foot controller learn onto footswitches; a wah takes controllers 4 and 11 already.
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

A pedal's input fades with it: a sound that starts at full strength inside Pitch-Ev75's delay would click when it comes out 30 ms later (F-1386).

Pedals travel through queues of a fixed size, so the audio thread neither allocates, frees nor waits; a test counts its allocations during every kind of change.

**Tails.** What a footswitch does to an echo or a reverb: switched off, it gets no more sound and what is in it dies away; hidden, it fades in 10 ms. A plug-in with a footswitch of its own decides for itself, in its own circuit.
For one without, the board's switch does it if its line in `pedals.rs` ends in `and rings`. It is stopped, and costs nothing, once it has been silent for two seconds.

**What isn't a number** is made silence where the guitar comes in (`synth_dsp::door`). An effect does the same at its own input; if its own sound stops being one, it is silent for that block and starts as new, which the board doesn't see and doesn't name.
**A pedal that fails,** by giving over 1000 V, is left out from that sample on. What it was away from its input dies away in 2 ms. Another with the same settings takes its place at once, and a line names it.
If that fails too within ten seconds, it stays out until somebody steps on it.

## Input level

The pedals calculate in volts: full scale is 1 V peak at the jack. An interface's instrument input is full at more than that, so what it sends must be raised:

| Interface, at its lowest gain | Loudest input | Volts, peak | Trim | Source |
|---|---|---|---|---|
| Focusrite Scarlett Solo and 2i2, 4th gen | +12 dBu | 4.36 | +12.8 dB | Focusrite: [Solo](https://us.focusrite.com/usb-audio-interfaces/scarlett-solo/specifications), [2i2](https://us.focusrite.com/usb-audio-interfaces/scarlett-2i2/specifications) |
| Universal Audio Volt 2, 2nd gen | +12.5 dBu | 4.62 | +13.3 dB | a shop's listing; not confirmed at the maker's |
| MOTU M2 | +16 dBu | 6.91 | +16.8 dB | a shop's listing; not confirmed at the maker's |
| Zoom LiveTrak L-12, Hi-Z on, GAIN at +6 dB | +10 dBu | 3.46 | +10.8 dB | worked out from the two gain ranges in [Zoom's manual](https://zoomcorp.com/documents/189/E_L-12.epub): 0 dBu at +16 dB, and Hi-Z reaches 10 dB lower |
| Zoom LiveTrak L12next, Hi-Z on, GAIN at 0 dB | +14 dBu | 5.49 | +14.8 dB | the same way from [its manual](https://zoomcorp.com/manuals/l12next-en/): −2 dBu at +16 dB, and Hi-Z reaches 16 dB lower |

The player chooses the interface and tells the gain set on it; the trim is the interface's volts less that gain. The default is +12.8 dB. Under the choice stands what it means: "Its loudest input
stands for 4.36 volts at the first pedal".

**Any other interface** is set by playing: the loudest of five seconds of hard chords counts as 0.85 V, a hard open chord's peak at the bridge pickup in [Rod Elliott's table](https://sound-au.com/articles/guitar-voltage.htm).
That measures how somebody plays and not the circuit, and the page says so.

 The meter shows the level before the trim, because that is where an interface clips, and the clip lamp stays on for three seconds.
The pedals take more than 1 V, so after the trim only the output can clip.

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

Percent of one core of an M5 Pro, in blocks of 64 samples at 48 kHz, with the demos' guitar at 0.85 V (F-1390). The slowest block counts, for that is what crackles.

| Board | Mean | Slowest block |
|---|---|---|
| Wah, distortion, phaser, chorus | 14 | 18 |
| Drive-Pc79 into Phase-Se68 | 16 | 21 |
| the same, distortion and volumes all the way up | 17 | 22 |
| All sixteen | 61 | 72 |
| All sixteen, distortions and volumes all the way up | 68 | 89 |
| All sixteen, off | 0.3 | 0.4 |
| All sixteen, hidden | 0.1 | 0.1 |

- Distortions decide it: Drive-Pc79 alone takes 9, and 13 in its slowest block. A second one on a full board may be too many.
- A distortion in front of Phase-Se68 doesn't drive it into the slow region that loud noise does.
- A slower Mac has less room; nobody has measured one.

Measured with `pedalboard/examples/cost.rs`, which plays each board seven times and takes each block's quickest time, since other programs were busy. So these are the pedals' own times; in the program another program can add to them.

The bar shows the slowest block of the last second against the time it has. When blocks come too late and the load is over 70 %, a line says so and offers a longer block.

If one core isn't enough, first calculate one side only as far as the first stereo effect: a guitar has the same sound on both, so this nearly halves a board of clippers. A second core would cost one more block of delay.

## When the sound stays off

| Case | What happens |
|---|---|
| First start | a page asks for input, output and interface; the sound comes on with a button, at −12 dB |
| The input is a built-in microphone | the sound is off at every start, and a line says why: through speakers it howls |
| The microphone is refused | a page says where in System Settings to allow it; the board can still be arranged |
| The interface is unplugged | silence and a line; the board waits and goes on when it is back |
| Another sample rate | silence, then the pedals are started again at the new rate and the sound fades in |
| The chosen input is no longer there | the sound stays off, and a line says which input it was |
| The input is the mixer's own output | the sound stays off; the list of inputs marks those that a name or a known Zoom mixer gives away |
| Our own sound comes back and grows | the sound goes off and stays off, and a line says why |

**Against howling.** The guard looks for a level that keeps rising, stays up without falling, or sits at full scale. A held note can look the same, so it then makes the output silent for 0.12 s: if the input falls by 10 dB, it was our own sound, and the sound
stays off. If not, somebody is playing, and it asks again after 30 s at the earliest, each time four times later. It may also stop the sound for that moment in a long swell.

**A mixer** sends many inputs and can take the sound back on any pair of channels. The page lists every input with its name, if the device gives one, and its level, and remembers the choice for each device.

macOS counts every sound input as a microphone. The program therefore needs `NSMicrophoneUsageDescription` and, under the hardened runtime, the entitlement `com.apple.security.device.audio-input`.

## Trials

| Question | Answer |
|---|---|
| Can several panels be drawn and used in one egui window? | Yes. Nine, two of them Drive-Pc79, were made in 60 ms. A knob of one was turned and a footswitch of another pressed, and only those two changed. A panel that changes takes 0.4 to 2.4 ms to draw, one that doesn't under 0.03 ms. One lay tilted over its neighbours. |
| Can the board tell a knob from bare metal? | Yes: the panel says whether the mouse has hold of a control. |
| What does `cpal` 0.18 give for input with output? | Two streams, each with its own callback. A queue between them adds delay, and nothing follows the drift between two devices. |
| Does Core Audio keep time at 64 samples? | Yes, with silence and other programs busy: the longest wait between callbacks was 1.37 ms for blocks of 1.33. |
| Can an aggregate device be made without the user? | Yes, in 9 ms, private to the program, with drift correction. It was not started, because that opens the microphone. |

## Checked, and not

| What | How |
|---|---|
| Each effect against the same one alone; every change while a tone plays, without a click or an allocation; a soft note after silence; a pedal that fails | tests with a made-up device behind the interface that Core Audio has here |
| The start, a board being opened, a device that goes and returns, 44.1 kHz, a device with 28 inputs, howling through a loop | the same |
| The board's mouse, keys and pages | a tour that clicks and types through the window, without a screen |
| Core Audio's callback, and two devices joined | by hand, with silence, on devices that have no input |
| **Not checked:** a real input, the guitar's level against a real pedal, the delay by a cable, the interface pulled out while playing, macOS's question for permission | needs somebody with a guitar: [what to try](#what-to-try-with-a-guitar) |

## What to try with a guitar

Start with the amplifier or the headphones turned down.

1. Open the program and choose the interface. macOS asks for the microphone; say yes. *The input that moves when you play is the guitar's, and the meter at the right follows it.*
2. Turn the sound on with an empty board. *It starts quietly and sounds like the guitar.*
3. Play as hard as you ever do. *The clip lamp stays off with the interface's gain at its lowest.*
4. Add Drive-Pc79 with DISTORTION at a quarter. *Soft playing is nearly clean and hard playing breaks up, as with a real one.* If you have a distortion pedal, compare the two.
5. Hold a chord, and step pedals on and off, drag one to another place, hide it and undo. *No click, no gap.*
6. Look at the delay in the bar and play fast. *It feels immediate at 64 samples; try 32 and 128.*
7. Pull the interface's cable out while you play, and put it back. *Silence and a line, then the sound comes back by itself, without a bang.*
8. Hold one note as long as it lasts, with the distortion high. *At most one gap of an eighth of a second.*
9. With a mixer: choose its main mix as the input. *The sound stays off and says why.*
10. Quit and open it again. *The board is as it was, at −12 dB.*

## Not in it

- **A tuner:** a pitch finder is small, and the input is there. It needs a mute between the chain and the volume, and a place on the board. Next.
- **An amplifier and cabinet:** an amplifier's circuits suit our [solver](circuit-solver.md). A cabinet needs measured responses with a licence that lets us pass them on; none has been looked for. They would stand after the last pedal, and
  a guitar amplifier is mono, so the chain needs a point where its two sides become one.
- **Echo and reverb:** two effects that are being made, Echo-R77 (based on the Roland RE-301) and Plate-Et57 (based on the EMT 140), join the board like any other. What their footswitch does to the tail is under [Tails](#changes-while-playing).
- **The installer:** `scripts/release/mac.sh` doesn't bring the program yet. It needs the bundle as `scripts/pedalboard.sh` makes it, signed with `pedalboard/entitlements.plist` (without that entitlement macOS gives a notarised program silence), a choice in the installer, its line in `check-mac.sh`, and its crates in the licence notices.
  0.4.0 is without it. For the notes of the release that brings it: "A new Mac program, Vintage Pedalboard, to play a guitar through our effects, set up as pedals on a board. Drag them into another order, hide them and add more while you play. It needs an audio interface."
