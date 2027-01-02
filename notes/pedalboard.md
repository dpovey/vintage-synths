# The pedalboard: a program to play a guitar through our effects

How [Vintage Pedalboard](../pedalboard/README.md) is built and why, for whoever changes or reviews it. [Interactive diagram](pedalboard-flow.html) of the sound's way and of a change
to the board (download it and open it in a browser).

## Decision

A program of its own, beside the [synth app](app.md), hosts the effects' crates as the app hosts the synths, and draws their own panels as pedals on one board.
Both programs share the host code, in the crate `synth-host`, and the sound devices, in `synth-io`. The synth app opens an input only for a vocoder.

| Question | Decision | Because |
|---|---|---|
| Panels | each drawn off screen by its own egui context, then shown as a picture on the board | a picture can be dragged, scaled and covered; an embedded view can't (F-1380) |
| Sound on a Mac | our own small Core Audio part: one callback with input and output together | `cpal` has no such call (F-1383) |
| Input and output on two devices | a private aggregate device, in which macOS follows the drift between their clocks | no queue and no resampler of ours (F-1382, F-2077) |
| Changing the board | the pedal that changes is faded out and in; the others play on | see [Changes while playing](#changes-while-playing) |
| Direction | guitar at the right, amplifier at the left | real boards run that way, and the panels print IN at the right |
| The same effect twice | allowed | a second instance; nothing extra to build |
| Sound on Windows | our own WASAPI part: one thread serves the input and the output, and reads the input a little quicker or slower to follow the output's clock | Windows has no call with both, and nothing that joins two clocks: [Windows](#windows) |

## Which effects

The pedals Fuzz-Da66, Fuzz-Se73, Fuzz-Ty75, Wah-Du82, Filter-Ma74, Filter-Mu72, Drive-Ib79, Drive-Pc79, Fuzz-Eh70, Phase-Mx74, Phase-Mx75, Phase-Mx76, Phase-Eh74, Flange-Eh78, Phase-Se68, Phase-Mu75, Chorus-Bo85, Echo-Eh78 and Echo-Bo81, and the studio units Comp-Te62, Comp-Ad72, Chorus-R79, Chorus-R82, Ensemble-A74, Rotor-Le63, Phase-Cm74, Pitch-Ev75,
Echo-R77, Plate-Et57 and Tape-70.

| Left out | Why |
|---|---|
| Talk-E76, Talk-E77 | a vocoder needs a voice and a synth, as a side chain or as notes; the synth app plays them |
| Mono-K78's insert | it is a synth's filter, opened by notes |
| Comp-Fa59 | our guard takes too long to cut a howl through it: 14.3 s of loud sound in the pedalboard's own test, which allows 10. Why, and what would help: [trials](guard-limiters.md) |

Tape-70 works as a looper. Its SONG key follows a host's song, and here there is none, so it does nothing. Filter-Ma74's SONG SYNC and Echo-Bo81's SYNC do nothing either.
Fuzz-Da66, Fuzz-Se73 and Fuzz-Ty75 are first in the drawer, as their place is right after the guitar: their circuits are calculated with the pickup and the guitar's volume knob, which is GUITAR on their panels. An interface's input keeps the guitar's own volume from loading the pedal as it does in the original.
The compressor and equaliser inside our synths are not plug-ins and have no panels.

**A new effect** joins by one line in `pedalboard/src/pedals.rs` and its crate in `pedalboard/Cargo.toml`. A test compares the list with `plugins/` and fails if an effect is neither on it nor on the list of those left out. The line holds its size on the board:

- a foot pedal whose panel is about 450 high: 1.0;
- any other: the largest size at which the whole panel is at most about 660 wide and 500 high, and no more than 0.94;
- then look at it between others: `--made-up --background --every --picture FILE --for 3`;
- `and rings` after the size, for an echo or a reverb without a footswitch of its own.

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
- **Without the mouse:** the arrow keys select a pedal, with Shift they move it, Space is its footswitch, H hides it, Enter shows it large and Esc puts it back, A opens the drawer, 1 to 9 are the first nine footswitches.
  Each pedal also has buttons to move, enlarge and hide it. Undo and redo cover order, add and hide.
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
| Another input or other outputs | fades out, switches when nothing is left, fades in |
| Another block length | the same; the device is opened again in between |
| Level, volume, sound on or off | glides, without a step |

A pedal's input fades with it: a sound that starts at full strength inside Pitch-Ev75's delay would click when it comes out 30 ms later (F-1386).

Pedals travel through queues of a fixed size, so the audio thread neither allocates, frees nor waits; a test counts its allocations during every kind of change.

**Tails.** What a footswitch does to an echo or a reverb: switched off, it gets no more sound and what is in it dies away; hidden, it fades in 10 ms. A plug-in with a footswitch of its own decides for itself, in its own circuit.
For one without, the board's switch does it if its line in `pedals.rs` ends in `and rings`. It is stopped, and costs nothing, once it has been silent for two seconds.

**What isn't a number** is made silence where the guitar comes in (`synth_dsp::door`). An effect does the same at its own input; if its own sound stops being one, it is silent for that block and starts as new.
The board takes a block of exact zeros in the middle of a sound for that, fades the pedal out from its last sample and in again, and names it.
**A pedal that fails,** by giving over 1000 V, is left out from that sample on. What it was away from its input dies away in 2 ms. Another with the same settings takes its place at once, and a line names it.
If that fails too within ten seconds, it stays out until somebody steps on it.

## Input level

The pedals calculate in volts: full scale is 1 V peak at the jack. An interface's instrument input is full at more than that, so what it sends must be raised:

| Interface, at its lowest gain | Loudest input | Volts, peak | Trim | Source |
|---|---|---|---|---|
| Focusrite Scarlett 2i2, 4th gen, INST on, gain at +7 dB | +12 dBu | 4.36 | +12.8 dB | [its guide](https://fael-downloads-prod.focusrite.com/customer/prod/downloads/scarlett_2i2_4th_gen_user_guide_v4-pdf-en.pdf): INST raises the lowest gain to +7 dB (page 15), and the input is full at 12 dBu at its lowest gain (page 43) |
| Focusrite Scarlett Solo, 4th gen | +12 dBu | 4.36 | +12.8 dB | [Focusrite](https://us.focusrite.com/usb-audio-interfaces/scarlett-solo/specifications); it doesn't say what its lowest gain is called |
| Universal Audio Volt 2, 2nd gen | +12.5 dBu | 4.62 | +13.3 dB | [Universal Audio](https://help.uaudio.com/hc/en-us/articles/4409522227092) |
| MOTU M2 | +16 dBu | 6.91 | +16.8 dB | a shop's listing; not confirmed at the maker's |
| Zoom LiveTrak L-12, Hi-Z on, GAIN at +6 dB | +10 dBu | 3.46 | +10.8 dB | worked out from the two gain ranges in [Zoom's manual](https://zoomcorp.com/documents/189/E_L-12.epub): 0 dBu at +16 dB, and Hi-Z reaches 10 dB lower |
| Zoom LiveTrak L12next, Hi-Z on, GAIN at 0 dB | +14 dBu | 5.49 | +14.8 dB | the same way from [its manual](https://zoomcorp.com/manuals/l12next-en/): −2 dBu at +16 dB, and Hi-Z reaches 16 dB lower |

The player chooses the interface and tells the gain that it shows; the trim is the interface's volts less what that is above its lowest. A device whose name gives one of these away is filled in; for any other the player has to choose. Under the choice stands what it means: "Its loudest input
stands for 4.36 volts at the first pedal".

**Any other interface** is set by playing: the loudest of five seconds of hard chords counts as 0.85 V, a hard open chord's peak at the bridge pickup in [Rod Elliott's table](https://sound-au.com/articles/guitar-voltage.htm).
That measures how somebody plays and not the circuit, and the page says so.

- The sound is off while it listens, so hum or a loop can't get louder by it. The five seconds start with the first sound above −30 dB of full scale.
- Less than that is no guitar played hard, and a full input has lost its peaks: both leave the level as it is, and the page says what to do. So the trim found is at most 28.6 dB.
- The player sees the result and takes it or leaves it. If it is more than 6 dB louder than before, the volume goes back to −12 dB.

The meter shows the level before the trim, because that is where an interface clips, and the clip lamp stays on for three seconds.
The pedals take more than 1 V, so nothing clips after the trim.

**At the output** a limiter holds both sides at 1 V, and the volume comes after it. So the volume is the loudest that can come out, at −12 dB a quarter of full scale. The bar says by how many dB it holds the sound down. Up to 1 V it changes nothing.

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

## Windows

`crates/synth-io/src/windows.rs` is the system's part, `follow.rs` what keeps the two sides in step.

**How a block is opened,** for each side by itself:

1. Through Windows' mixer, if it can mix in blocks no longer than the one asked for, or of 3 ms. Few drivers can: mostly Microsoft's own, down to about 128 samples. It asks for the sound as it is ("raw"), without the cleaning that Windows or the driver does for calls.
2. If not, and the block asked for is shorter than the mixer's 10 ms: the device alone ("exclusive"), in the shortest block that the driver allows, but at least 3 ms. A driver that offered 2 ms played some blocks twice.
3. If that is refused: the mixer's shortest block.

**The mixer's signals come unevenly,** and often before it has room. Left to the next signal, that block would be missing. So the program looks again every half millisecond. It also compares what the mixer has taken with the clock. If a block is missing, it keeps one more in the mixer's buffer: at once in the first second, later after every third time. With blocks of 10 ms there are two from the start.

**An input through the mixer comes unevenly too:** often two blocks of 10 ms at once, then nothing for 20 ms. If it is late while the mixer still has a whole block to play, the output waits for it, half a block at most. That adds no delay, and took the gaps from 2.3 to 0.5 in 20 s (F-2081).

**Two clocks.** An input and an output are two streams, and two devices differ by up to some hundred millionths. `follow.rs` works out from the times of the calls how far the input is, and reads it through a filter of 32 samples at a rate that moves by at most 0.3 %, while it settles. It keeps one block of the input, the filter's 16 samples and 0.5 ms in hand.
If that runs out, there is a gap, and it keeps 0.5 ms more from then on, up to 12. If one side misses a block, it catches up within about a second, at most 5 cents out of tune; if more than 3 ms and half a block are missing, it jumps. For its first second it is silent and only watches how unevenly the calls come, and takes in hand what that needs, so that the first notes have no gaps. Input and output may also have different sample rates; the pedals run at the output's.

**Delay:** two blocks of the output, one of the input, and 0.8 ms; more if the calls come unevenly. With 3 ms blocks that is about 10 ms, and what the device adds.

### ASIO

An interface's maker often gives a driver of this kind. Input and output come in one call, by one clock, so nothing has to be kept in step: the delay is two blocks and what the interface adds.

**No Steinberg kit.** Their SDK comes under an agreement of its own or the GPL, and this project takes no GPL code. A driver is a COM object that Windows loads into the program, so a description of its 21 calls is enough. `asio.rs` describes them in our own words, after [NAudio](https://github.com/naudio/NAudio) (MIT; its notice is in `THIRD-PARTY.txt`).
We found nothing that asks a licence for calling a driver without the kit, but didn't read Steinberg's agreement itself, and this isn't a lawyer's view.

- **The list comes from the registry** (`HKEY_LOCAL_MACHINE\SOFTWARE\ASIO`). To ask a driver for its channels is to load it, and some then take the interface or show a window. So a driver counts as one input and two outputs until it has been opened once.
- **One at a time.** A driver's calls don't say whose they are. Input and output are the same driver, and the choice of one brings the other along.
- **A thread of its own** loads the driver, and passes on the messages for its windows. The blocks come on the driver's thread.
- **The block** is the nearest that the driver allows. If it refuses that, it gets the one that it likes best.
- **When the driver asks for a new start** (another block or rate, chosen in its window), the board opens it again, but not while that window keeps the driver busy. A block that was chosen there then replaces ours. So does the driver's favourite if it objects within 2 seconds.
- **A driver that can't open** is tried once more by itself, then again when Windows says that a device has come or gone, or when the player presses "Try again". It is in the registry without its interface too, and may show a message each time.
- **A driver that crashes** takes the program down, as it runs inside it. So the program notes which driver it is loading. If that note is still there at the next start, it waits for the player.
- **A driver that hangs** keeps its thread. The window goes on and the board is taken from it; another ASIO driver then waits until it lets go.
- **The synth app** doesn't offer these drivers yet: its output is chosen apart from its input.

### What has been checked

| Checked | How |
|---|---|
| The following: clocks up to 500 millionths apart, 44.1 to 48 and 96 to 44.1 kHz, calls up to 4 ms late, gaps of 10 to 100 ms at either side, an input that stops for a while, a device that starts slowly | tests with made-up clocks; what isn't the tone is at least 66 dB below it |
| The window with 0.5.0's 30 pedals, and the list of devices | under Wine |
| Sound out and in again, and the tests of the Windows part | GitHub's Windows, through [VB-CABLE](https://vb-audio.com/Cable/), a virtual cable: `--cable` sends clicks and a tone. 12 of 15 recordings had no gap, in blocks of 96, 256 and 480; the other three had one or two (F-2065) |
| The program from the installer | the same computer and cable, asked for blocks of 64, 256 and 512, and through FlexASIO. The check allows two gaps in 20 s and a second try; the faults that it is for mostly made 11 and more |
| ASIO: every kind of number, the order of the calls, drivers that refuse, hang, ask for a new start, have their window open or call from another thread to the last moment | a made-up driver in `asio_tests.rs`, on a Mac and on Windows |
| ASIO: sound out and in again | GitHub's Windows, with [FlexASIO](https://github.com/dechamps/FlexASIO), a free driver that plays through Windows' own devices, over the same virtual cable: `--cable FlexASIO FlexASIO`. Every click and the tone came back in blocks of 128 to 1024, without a gap in 12 recordings of 15 s with the cable shared; taken alone, nine of 12 had one to three (F-2070) |
| Windows' refusal of the microphone: the message | the same computer, which refused it at first |
| **Not checked:** a real interface, by ASIO or without, a guitar, a device pulled out while playing, whether the delay it shows is right (the virtual cable adds 8 to 120 ms of its own, other ones each time), Windows 11 | needs somebody with a PC: [what to try](#what-to-try-with-a-guitar), steps 1 to 10 |

## Cost

Percent of one core of an M5 Pro, in blocks of 64 samples at 48 kHz, with the demos' guitar at 0.85 V (F-1907). The slowest block counts, for that is what crackles.

| Board | Mean | Slowest block |
|---|---|---|
| Wah, distortion, phaser, chorus | 9 | 15 |
| Drive-Pc79 into Phase-Se68 | 10 | 14 |
| the same, distortion and volumes all the way up | 13 | 18 |
| All 30 | 93 | 117: too much |
| All 30, distortions and volumes all the way up | 121 | 165: too much |
| All 30, off | 7 | 10 |
| All 30, hidden | 0.1 | 0.1 |

- Each alone, in its slowest block: Comp-Ad72 23, Rotor-Le63 14, Drive-Pc79 10, Fuzz-Ty75 9, Phase-Se68 and Chorus-R79 8, Fuzz-Eh70 7, Drive-Ib79, Echo-R77 and Fuzz-Se73 6, Fuzz-Da66, Phase-Mx76, Phase-Eh74, Flange-Eh78, Chorus-Bo85, Echo-Bo81 and Plate-Et57 5, Phase-Mu75 4, Echo-Eh78, Filter-Mu72, Filter-Ma74, Comp-Te62 and Phase-Mx74 3, Wah-Du82 and Phase-Mx75 2, the others under 1.
- On average Comp-Ad72 takes 7 and Rotor-Le63 6. Their dear blocks are rare: one in a hundred takes over 12 and over 10.
- Off, Echo-Bo81 costs 4 and Echo-Eh78 3, because the guitar still goes through them, and Filter-Mu72 0.3, because its lamp goes on following. The others cost nothing, also Rotor-Le63: on again, it turns at the speed it is set to, as its motors would have gone on.
- A distortion in front of Phase-Se68 doesn't drive it into the slow region that loud noise does.
- A slower Mac has less room; nobody has measured one.

Measured with `pedalboard/examples/cost.rs`, which plays each board three to eight times and takes each block's quickest time, since other programs were busy. So these are the pedals' own times; in the program another program can add to them.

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
| Another device for input or output | the sound is off until the player turns it on; with another output the volume is at −12 dB at most |
| The device stops calling | after three seconds silence and a line; it is opened again every few seconds, and changes to the board don't wait for it |
| The input is the mixer's own output | the sound stays off; the list of inputs marks those that a name or a known Zoom mixer gives away |
| Our own sound comes back and grows | the sound goes off and stays off, and a line says why |

**Against howling.** `guard.rs` listens to the input in steps of 20 ms, and to how near the output is to the loudest it can be. Pedals make a loop's level wobble, by 10 to 15 dB with a compressor or a board of four, but its output stays loud. So the guard gets suspicious when

| Sign | At first | In doubt | While it believes the player |
|---|---|---|---|
| the input rises by 6 dB without a step back | 0.2 s | 0.1 s | |
| the input is full | 0.1 s | 0.06 s | 2 s |
| the output is at its loudest and the input doesn't fall | 0.3 s | 0.16 s | 1 s |
| the input stays up without falling | 2 s | 0.8 s | 10 s |
| the output stays within 6 dB of its loudest, and no new note begins | 3 s | 1 s | 3 s |
| the output is within 12 dB of its loudest more often than not, whatever the input does | 4 s | 2 s | 6 s |

An input below −50 dB counts only if it makes the output loud, as a distortion all the way up does with a faint loop.

Played notes can look the same, so suspicion only starts a question, and a silence comes only after an answer.

1. **A dip.** The output goes down by 5 dB for 0.12 s, with edges of 9 ms. The guard keeps what it has sent and what the pedals have given. It looks for a delay, up to half a second, at which the input goes as the output went, and not just as the pedals did.
   It also counts if the input falls by 25 dB with the dip and comes back after it: some loops die down altogether. The mono sum is compared as well as each side.
2. **If that isn't clear,** two more dips follow, of 0.08 and 0.16 s. A player is seldom hit by chance twice.
3. **A full input** hides 5 dB, so there the dip is 18 dB deep. If the input stays full even then, and nobody is known to play, the silence of step 6 comes at once.
4. **The input didn't follow:** somebody seems to be playing. The guard believes them for 30 s, later for 2 minutes. From the third such answer on, the times in the last column double with each, up to 32 s (40 s for the fourth sign).
5. **Every third time a silence** instead of a dip, and after a dip that left the input full, the next time. A limiter or a compressor on the way back hides any dip, and so does a loop far beyond full; neither hides a silence. It begins only while the input is within 3 dB of its loudest of late, so that it doesn't fall between two chords and last until the next.
6. **It followed, or it is the third time:** the output is silent for 0.12 s, and for as much longer as the devices say, or the question found, that the sound is on its way, and while the input still falls by 1.7 dB or more in 20 ms, as in a room. If the input stays up, somebody is playing after all.
7. **It falls by 10 dB in the silence:** that was our own sound, or the player muted the strings just then. The output stays silent for up to 0.8 s more, and longer while a note swells; if the input comes up again, it was the player. If not, the sound returns, and for ten seconds of sound the guard is in doubt: the next sign brings the silence without a question.
8. **The same again:** it waits for 2 s, and the third time for 3 s. If nobody has played by then, the sound goes off and stays off. Most of the time that this takes is silent.

Another input, output, block length, level or more volume ends the belief at once. What it was suspicious of stays, so turning a knob doesn't hold it off.

A look during a question takes about 4 µs, 0.3 % of a block of 64 samples. It comes once in 20 ms and allocates nothing.

**What holds,** with a made-up device whose output comes back at its input, and noise at −70 dB as the only guitar (F-1906). "Loud" is over half of what the volume allows:

| In the loop | Loud before the sound stays off, at most | After a held note of 4 s |
|---|---|---|
| no pedals, 4 to 92 ms late | 1.4 s | 1.6 s |
| no pedals, 100 to 300 ms late, whether the device says so or not | 1.6 s | 2.4 s |
| no pedals, 4 to 50 ms late, 20 to 40 dB beyond full | 0.9 s | 2.8 s |
| a limiter or a compressor on the way back, with no pedals, Comp-Te62 or Fuzz-Se73 | 15.6 s | 13.6 s |
| each of the first 26 pedals alone at its usual setting | 5.4 s (Phase-Se68) | 8.4 s (Phase-Cm74) |
| wah, Drive-Ib79, phaser and chorus; or compressor, chorus and plate | 6.1 s | 5.4 s |
| Drive-Pc79 all the way up, a loop 46 to 54 dB down | 3.8 s | 4.8 s |
| no pedals, with chords played softly along | 0.6 s | 1.3 s |

720 loops of random kinds, with up to three pedals, were loud for 1 s on average. 13 of them, 12 after a held note and 12 with Phase-Se68, Filter-Ma74 or Fuzz-Ty75, were still on after 30 s and had been loud for 1.1 to 12.6 s.

**What doesn't hold:**

- **While somebody plays loudly,** a loop is hard to tell from them. It was still on after 30 s of loud chords, and went off 4 s after they ended. With drums, chords or a pad in the same input, 41 of 96 loops were loud and still on after 60 s.
- **A microphone that hears loudspeakers in a room:** the room still sounds when the silence is over. Of 90 loops in made-up rooms that ring for 0.25 to 0.65 s, 24 were loud and still on after 40 s, most of them with a gain 20 dB or more beyond where howling begins. A longer silence finds more of them, and everybody who plays would hear it.
- **Two ways back with different delays,** as from a mixer and a microphone: 75 of 120 loud and still on after 60 s. The guard looks for one delay.
- **A delay that swings quickly,** by 100 ms twice a second: still on after 60 s.
- A loop that falls silent again and again, up to eight times a second, as through an amplifier's tremolo, was still on after 20 s. So was one with somebody turning a fuzz's volume to and fro, after a held note.
- **Through what turns or switches quickly:** with Rotor-Le63 at FAST, 20 of 36 loops were still on after 60 s, loud for a fifth to half of that. At SLOW and STOP all 36 were cut, after 7 s at most. With Phase-Mu75 switching ten times a second and FEEDBACK all the way up, 7 of 18 were still on.
- **After long playing:** a loop through a limiter that began after a long stretch into a full input was loud for up to 88 s, one without a limiter for up to 23.
- A loop that never gets loud may go on. Fuzz-Eh70 all the way up, with a loop 54 dB down after a held note, was still on after 15 s, 5 of them loud.
- A loop that comes back later than half a second: still on after 60 s at 0.6 s.
- A player gets dips and short silences: see below.

Whether it could cut a howl through a limiter sooner, and for how many silences: [trials and advice](guard-limiters.md).

**What it costs a player** (F-1906): no "off" in 459 minutes of made-up playing: phrases, muted notes, palm mutes, tapping, swells, tremolo, chords into a full input, long fuzz notes, a magnetic bow, feedback and an echo that rings without end, with nothing on the board and with eleven boards of one or two pedals. Nor in 150 minutes of chords, held notes and phrases through Rotor-Le63, Phase-Mu75 and Echo-Bo81 as it runs away, each also after Fuzz-Eh70 (F-1908).

Two cases do turn it off:

- chords of 0.1 s into a full input with nothing on the board, in 3 of 132 runs. The guard counts a fall as "nobody played on" although the short chord had ended by itself; not counting those is for later;
- Echo-Bo81 running away while nobody plays, if it gets back into the input 50 dB down or louder, at its shortest delay 60. It is our own sound that comes back, though no loop. While somebody plays, it stays on up to 20 dB down.

| | How often | How deep | How long |
|---|---|---|---|
| dips | two a minute, most in the first | 5 dB | 0.08 to 0.16 s |
| deep dips, only while the input is full | one in four minutes | 18 dB | 0.08 to 0.16 s |
| silences | 0.8 a minute; up to four in the first minute, then at most about one a minute | | 0.14 s; if nobody plays on, up to 1.1 s the first time, 2.0 the second and 3.2 the third |

The edges of a dip make a click 64 dB or more below a steady low note.

**A mixer** sends many inputs and can take the sound back on any pair of channels. The page lists every input with its name, if the device gives one, and its level, and remembers the choice for each device.

macOS counts every sound input as a microphone. The program therefore needs `NSMicrophoneUsageDescription` and, under the hardened runtime, the entitlement `com.apple.security.device.audio-input`.

## Trials

| Question | Answer |
|---|---|
| Can several panels be drawn and used in one egui window? | Yes. Nine, two of them Drive-Pc79, were made in 60 ms. A knob of one was turned and a footswitch of another pressed, and only those two changed. A panel that changes takes 0.4 to 2.4 ms to draw, one that doesn't under 0.03 ms. One lay tilted over its neighbours. |
| Can the board tell a knob from bare metal? | Yes: the panel says whether the mouse has hold of a control. |
| What does `cpal` 0.18 give for input with output? | Two streams, each with its own callback. A queue between them adds delay, and nothing follows the drift between two devices. |
| Does Core Audio keep time at 64 samples? | Yes, with silence and other programs busy: the longest wait between callbacks was 1.37 ms for blocks of 1.33. |
| Can an aggregate device be made without the user? | Yes, in 9 ms, private to the program, and its input can be made to follow the output's clock (F-2077). It was not started, because that opens the microphone. |

## Checked, and not

| What | How |
|---|---|
| Each effect against the same one alone; every change while a tone plays, without a click or an allocation; a soft note after silence; a pedal that fails, or mends itself | tests with a made-up device behind the interface that Core Audio has here |
| The start, a board being opened, a device that goes, returns or stops calling, 44.1 kHz, a device with 28 inputs, strips and blocks of other sizes, loops of many kinds, setting the level by playing | the same |
| That the tests see a fault: 109 planted ones, each alone, in the sound, the guard, the routing, the files and the window | each makes a test fail |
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
8. Hold one note as long as it lasts, with the distortion high. *The note goes down a little for an eighth of a second, a few times, ever further apart. It never falls silent.*
9. With a mixer: choose its main mix as the input. *The sound stays off and says why.*
10. Quit and open it again. *The board is as it was, at −12 dB.*

## Not in it

- **A tuner:** a pitch finder is small, and the input is there. It needs a mute between the chain and the volume, and a place on the board. Next.
- **An amplifier and cabinet:** an amplifier's circuits suit our [solver](circuit-solver.md). A cabinet needs measured responses with a licence that lets us pass them on; none has been looked for. They would stand after the last pedal, and
  a guitar amplifier is mono, so the chain needs a point where its two sides become one.
- **Echo and reverb:** two effects that are being made, Echo-R77 (based on the Roland RE-301) and Plate-Et57 (based on the EMT 140), join the board like any other. What their footswitch does to the tail is under [Tails](#changes-while-playing).
- **The installer:** `scripts/release/mac.sh` doesn't bring the program yet. It needs the bundle as `scripts/pedalboard.sh` makes it, signed with `pedalboard/entitlements.plist` (without that entitlement macOS gives a notarised program silence), a choice in the installer, its line in `check-mac.sh`, and its crates in the licence notices.
  0.4.0 is without it. For the notes of the release that brings it: "A new Mac program, Vintage Pedalboard, to play a guitar through our effects, set up as pedals on a board. Drag them into another order, hide them and add more while you play. It needs an audio interface."
