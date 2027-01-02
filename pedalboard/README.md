# Vintage Pedalboard

A program for Mac and Windows to play an electric guitar through our [effects](../README.md), set up as pedals on a board: change their order, hide them, add more, while you play.

![The board: pedals in two rows with cables between them, the guitar at the right and the amplifier at the left](../demo/pedalboard.png)

You need an audio interface or a mixer with an instrument input, and an amplifier or something that sounds like one: see [What to listen through](#what-to-listen-through).

## Get it

The [installer](../README.md#download) for Mac or Windows puts it among your applications. The Windows one is newer: [what has been tried there](#on-windows). To build it on a Mac instead, with the code and the tools from [Build and hear one](../README.md#build-and-hear-one):

```sh
scripts/pedalboard.sh
open "target/Vintage Pedalboard.app"
```

## Plug in

1. Plug the guitar into the interface's **instrument input**, marked INST or Hi-Z. A line or microphone input takes the treble and some of the level off a passive pickup. Without such an input, put a DI box between.
2. Choose where the guitar comes in and where the sound goes, on the same device if it has both. That is the quickest way.
3. On a Mac, press **Let the guitar in**. macOS asks whether the program may use the microphone: to macOS every sound input is one. Windows doesn't ask.
4. Play, and choose the input whose level moves. Choose the interface by name and give the gain that is set on it, as it shows it. (A Scarlett 2i2's lowest gain with INST on is +7 dB.)
5. Use headphones the first time, or turn the loudspeakers down: see [If it howls](#if-it-howls). Press **Turn the sound on**. The volume starts at −12 dB every time.

**Too loud: turn the gain down** lights at the right when the interface's own input is full. If its gain is at the lowest already, use the input's pad if it has one, or turn the guitar's own volume down a little.
The output can't clip. **The volume is the loudest that can come out:** pedals that give more than that are held there, and the meter at the left says by how many dB.

**If your interface isn't on the list,** choose "Mixer or other interface", press **Set it by playing** and play open chords as hard as you ever do for five seconds. The sound is off meanwhile and then as it was. The page shows what it found, and nothing changes
until you press **Use it**. Your loudest chord then counts as 0.85 volts, about what a hard open chord gives at [a bridge pickup](https://sound-au.com/articles/guitar-voltage.htm). That measures how you play, not the interface,
so a quiet pickup drives the pedals as hard as a loud one. You can also set the level by hand.

**After you choose another device,** for the guitar or the sound, the sound is off until you turn it on, as at the first start.

## With a mixer

- **The guitar's own channel, not the main mix.** The main mix has our sound in it: it would come back in and howl. Where the program knows the mixer, it marks those inputs as "the mixer's own output" and keeps the sound off.
- **Turn the guitar's fader down on the mixer,** or you hear the guitar twice: once dry, once through the pedals a moment later.

### With a Zoom L-12

From Zoom's manual; not tried with a real one.

1. Connect it by USB with its mode switch at AUDIO INTERFACE, and install Zoom's driver for the Mac.
2. Plug the guitar into channel 1 or 2 and press **Hi-Z**.
3. Turn that channel's GAIN all the way down, to +6 dB, and its COMP knob to 0: the computer gets the sound after the compressor. If a loud pickup lights the clip lamp, turn the guitar's own volume knob down a little: these two channels have no PAD.
4. Turn that channel's fader down. The computer hears the guitar all the same.
5. In the program, choose the L-12 for both, **Zoom L-12** as the interface, and input 1 or 2. Inputs 13 and 14 are the mixer's own output.
6. Send the sound to outputs 1 and 2, light the USB button of channel 9/10 on the mixer, and bring up that fader. Outputs 3 and 4 come back on channel 11/12.

The list takes the L-12's Hi-Z input to be full at +10 dBu, worked out from the two gain ranges in Zoom's manual; Zoom doesn't say it. The **L12next** has its own row, worked out the same way, and needs no driver on a Mac.
In its "Stereo Mix" mode it sends only its main mix, so use the mode with separate channels.

**The first time:** pull the headphones off your ears, and turn the mixer's headphone knob and the faders of channels 9/10 and 11/12 all the way down. Turn the sound on, play, and bring fader 9/10 and then the knob up slowly.

## If it howls

**Use headphones, and keep the volume low until you know that nothing comes back.** The program listens for its own sound in the input and turns itself off when it finds it, but it can miss a loop. It needs some seconds for the others, and after long playing sometimes more than a minute. It doesn't protect your hearing.

It misses most of all a microphone that hears loudspeakers in a room, sound that comes back two ways at once, a loop behind loud playing, and one that swells and fades several times a second, as through a tremolo, Rotor-Le63 at FAST, or Phase-Mu75 with a fast square sweep. Turn the volume down if something rings that you don't play.

**What you may notice of it:** loud playing without rests, and a long or steady note, can look like a loop. The program then tests it:

- It turns the sound down a little for an eighth of a second and listens whether the guitar follows: about twice a minute, and more often at first. While the input is full, it turns it down a lot, so set the interface's gain low enough that the clip lamp stays off.
- Every third time it goes silent for that long instead, or a little longer with a slow device, such as Bluetooth headphones: up to four times in the first minute, then about once a minute. If you mute the strings at that moment, the silence lasts until you play again, or up to one second the first time, two the second and a little over three the third.

It turns itself off only if the input falls silent with it three times in a row and nobody plays on. If that was you, press **Turn the sound on**.

## Change the board

The guitar comes in at the right and the sound runs to the left, as on a real board. A full row goes on in the one behind.

| | With the mouse | With the keys |
|---|---|---|
| On or off | the pedal's own switch, or the one under it | Space; 1 to 9 for the first nine |
| Move | take it by bare metal and drag; the others make room | Shift with ← or → |
| See it large, to turn its knobs | click it on bare metal, or its Zoom button; **Close**, or a click beside it, goes back | Enter; Esc goes back; ← and → go to the next pedal |
| Hide | its Hide button, or drag it into the drawer | H |
| Add, or put back | a card in the drawer, which says what the pedal is based on: click it or drag it out | A opens the drawer |
| Undo, redo | the buttons | ⌘Z, ⇧⌘Z; on Windows Ctrl+Z, Ctrl+Shift+Z |
| Size | −, Fit, + | −, 0, + |
| Sound on or off | **Turn on** or **Turn off**, under the volume | M |

- **Off** leaves a pedal on the board and lets the sound past it. **Hide** takes it off the board and keeps its settings; its card comes first in the drawer and puts it back where it was. **Add** brings a new one. You can have two of the same.
- **Undo** covers the order, adding and hiding, not the knobs.
- **Boards:** the last one comes back when you start the program. The menu at the top left saves boards with names and opens them. A new board with the name of an old one replaces it, in capitals or not; the program warns you first.
- **Pedals with your feet:** right-click a pedal, choose "Learn a MIDI switch" and step on a switch of a MIDI foot controller. Wah-Du82's treadle and Phase-Mu75's PEDAL follow an expression pedal on controllers 4 and 11.
- **Fuzz-Da66, Fuzz-Se73 and Fuzz-Ty75** belong first, right after the guitar: they are calculated together with the pickup. Leave the guitar's own volume up and turn the pedal's GUITAR knob instead, which clears the sound up as the guitar's volume does with the original. Behind another pedal, set the switch of Fuzz-Da66 or Fuzz-Se73 to LINE.
- **Echo-R77, Plate-Et57 and Tape-70** ring out when you switch them off. When you hide them, they stop. **Echo-Eh78**'s foot switch, as the original's, takes only the echoes away: the guitar still goes through LEVEL. The echoes of **Echo-Bo81** and the chorus of **Chorus-Bo79** go the same way, and the guitar still goes through the pedal.
- **Echo-Bo81** rings by itself with INTENSITY far up, no louder than your volume allows. Its foot switch ends that. If some of it gets back into the input while nobody plays, the program takes it for a loop and turns the sound off.
- **Comp-Fa59** isn't here. Its slow limiting hides a howl from the program for too long. The other compressors are: Comp-Te62, Comp-Ur70 and Comp-Ad72.
- **Tape-70** works as a looper: RECORD, play, then PLAY. Its SONG key does nothing here, nor do **Filter-Ma74**'s SONG SYNC and **Echo-Bo81**'s SYNC, since there is no song.

A pedal fades in or out in a hundredth of a second and the others play on, so a change doesn't click.

## What to listen through

A distorted guitar straight into headphones or flat speakers sounds harsh and thin: a guitar amplifier's loudspeaker takes the top off, and a distortion pedal is made for that. Play into a guitar amplifier's clean channel, or send
the sound through an amplifier or cabinet plug-in in your music software. This program has neither.

## Delay

The bar shows how long the sound takes from string to speaker, by the device's own report. Under 10 ms feels immediate to most players.

- With an interface for both and blocks of 64 samples, expect 6 to 10 ms. A longer block crackles less and adds delay.
- A MacBook's own microphone and speakers take about 50 ms, whatever the block.
- If input and output are two devices, they are kept in step. If the system doesn't confirm that, the program says so and plays all the same.
- On Windows expect more: [the next section](#on-windows).

**Load** is the slowest block of the last second against the time it has. Near 100 % it crackles: turn a pedal off, or take a longer block. Pedals that are hidden cost nothing, nor do those that are off, except Echo-Eh78, Echo-Bo81, Chorus-Bo79 and, a little, Filter-Mu72. On an M5 Pro a usual board of four takes 15 % and most pedals under 9; Comp-Ad72 takes 23 now and then, and Rotor-Le63 14. All the effects at once are too much for it.

## On Windows

An interface shows up as two devices, its input and its output. Choose the input, and the program takes the output of the same interface with it.

**Short blocks take the device for this program alone.** Windows mixes the sound of all programs in blocks of 10 ms, too long to play through. So with shorter blocks the program asks for the device without that mixer, and other programs are silent on it meanwhile.
To play along with a song from a browser, take blocks of 10 ms or longer (512 samples at 48 kHz, 1024 at 96), or play the song on another device. If a device doesn't allow a short block, the program takes the shortest that it does allow; the bar shows the delay that results.

**Choose the interface's ASIO driver if it has one.** Many interfaces come with such a driver from their maker. It goes past Windows' sound system and is usually the quickest way in and out.
The list shows it as a device of its own, mostly with "ASIO" in its name.

- It is input and output in one: choose it for either, and the other follows.
- Its channels show once it is open.
- **Driver's settings** opens its maker's window. Some drivers take their block only from there.
- It may keep the interface from other programs while the pedalboard is open. Some interfaces allow both.
- If another music program has the driver, close that first.

ASIO is a registered trademark of Steinberg Media Technologies GmbH.

**Measure the real delay** with a cable from the interface's first output to its first input, and loudspeakers off. In a command window:

```bat
cd "C:\Program Files\Vintage Synths"
"Vintage Pedalboard.exe" --devices | more
"Vintage Pedalboard.exe" --cable "PART OF THE INPUT'S NAME" "PART OF THE OUTPUT'S NAME" | more
```

The sound starts about a second after you turn it on or change the device: the program first watches how evenly the device works.

**Not yet tried** with a real interface and a guitar on a Windows computer. [What has been checked](../notes/pedalboard.md#windows).

## When there is no sound

| The program says | Do |
|---|---|
| macOS keeps the guitar out | System Settings > Privacy & Security > Microphone: turn on Vintage Pedalboard |
| Windows keeps the guitar out | Settings > Privacy & security > Microphone: turn on "Microphone access" and "Let desktop apps access your microphone" |
| Another program has the device to itself | close that program, often music software |
| Its driver doesn't start | plug the interface in and switch it on, and close other music programs |
| The driver that was open before hasn't let go | close the driver's own window; if there is none, quit the program and start it again |
| The input is this computer's own microphone | choose an interface, or put headphones on and press "I wear headphones" |
| Input 13 is the mixer's own output | choose the guitar's channel |
| The sound went off because our own sound was coming back | the same; with a microphone, use headphones |
| The device has no input 5 now | its channels have changed: choose again |
| The device has stopped answering | it is tried again by itself; if that doesn't help, unplug it and plug it in |
| The device is gone | plug it in again; the board goes on by itself |

Settings and boards are in `~/Library/Application Support/vintage-synths/pedalboard`, on Windows in `%APPDATA%\vintage-synths\pedalboard`. A file that can't be read is kept under another name, and the program starts without it.
It records nothing but what you put on Tape-70, and sends nothing anywhere.

[How it is made](../notes/pedalboard.md).
