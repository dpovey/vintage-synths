# Vintage Pedalboard

A Mac program to play an electric guitar through our [effects](../README.md), set up as pedals on a board: change their order, hide them, add more, while you play.

![The board: pedals in two rows with cables between them, the guitar at the right and the amplifier at the left](../demo/pedalboard.png)

You need an audio interface or a mixer with an instrument input, and an amplifier or something that sounds like one: see [What to listen through](#what-to-listen-through).

## Build it

It isn't in the installer yet. With the code and the tools from [Build and hear one](../README.md#build-and-hear-one):

```sh
scripts/pedalboard.sh
open "target/Vintage Pedalboard.app"
```

## Plug in

1. Plug the guitar into the interface's **instrument input**, marked INST or Hi-Z. A line or microphone input takes the treble and some of the level off a passive pickup. Without such an input, put a DI box between.
2. Choose where the guitar comes in and where the sound goes, on the same device if it has both. That is the quickest way.
3. Press **Let the guitar in**. macOS asks whether the program may use the microphone: to macOS every sound input is one.
4. Play, and choose the input whose level moves. Choose the interface by name and give the gain that is set on it.
5. Press **Turn the sound on**. The volume starts at −12 dB every time.

**Too loud: turn the gain down** lights at the right when the interface's own input is full. If its gain is at the lowest already, use the input's pad if it has one, or turn the guitar's own volume down a little.
After that only the output can clip: if the left meter gets to red, turn the volume down.

**If your interface isn't on the list,** choose "Mixer or other interface", press **Set it by playing** and play open chords as hard as you ever do for five seconds. Your loudest chord then counts as 0.85 volts, about what a hard open
chord gives at [a bridge pickup](https://sound-au.com/articles/guitar-voltage.htm). That measures how you play, not the interface, so a quiet pickup drives the pedals as hard as a loud one. You can also set the level by hand.

## With a mixer

- **The guitar's own channel, not the main mix.** The main mix has our sound in it: it would come back in and howl. Where the program knows the mixer, it marks those inputs as "the mixer's own output" and keeps the sound off.
- **Turn the guitar's fader down on the mixer,** or you hear the guitar twice: once dry, once through the pedals a moment later.

If our own sound comes back all the same and grows, the program turns itself off and says so. To find out, it goes silent for an eighth of a second; a long held note can set that off once.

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

## Change the board

The guitar comes in at the right and the sound runs to the left, as on a real board. A full row goes on in the one behind.

| | With the mouse | With the keys |
|---|---|---|
| On or off | the pedal's own switch, or the one under it | Space; 1 to 9 for the first nine |
| Move | take it by bare metal and drag; the others make room | Shift with ← or → |
| Hide | its Hide button, or drag it into the drawer | H |
| Add, or put back | a card in the drawer: click it or drag it out | A opens the drawer |
| Undo, redo | the buttons | ⌘Z, ⇧⌘Z |
| Size | −, Fit, + | −, 0, + |
| Sound on or off | the button under the volume | M |

- **Off** leaves a pedal on the board and lets the sound past it. **Hide** takes it off the board and keeps its settings; its card comes first in the drawer and puts it back where it was. **Add** brings a new one. You can have two of the same.
- **Undo** covers the order, adding and hiding, not the knobs.
- **Boards:** the last one comes back when you start the program. The menu at the top left saves boards with names and opens them.
- **Pedals with your feet:** right-click a pedal, choose "Learn a MIDI switch" and step on a switch of a MIDI foot controller. Wah-Du82's treadle follows an expression pedal on controllers 4 and 11.
- **Fuzz-Da66** belongs first, right after the guitar: it is calculated together with the pickup. Leave the guitar's own volume up and turn the pedal's GUITAR knob instead, which clears the sound up as the guitar's volume does with the original. Behind another pedal, set its switch to LINE.
- **Tape-70** works as a looper: RECORD, play, then PLAY. Its SONG key does nothing here, nor does **Filter-Ma74**'s SONG SYNC, since there is no song.

A pedal fades in or out in a hundredth of a second and the others play on, so a change doesn't click.

## What to listen through

A distorted guitar straight into headphones or flat speakers sounds harsh and thin: a guitar amplifier's loudspeaker takes the top off, and a distortion pedal is made for that. Play into a guitar amplifier's clean channel, or send
the sound through an amplifier or cabinet plug-in in your music software. This program has neither.

## Delay

The bar shows how long the sound takes from string to speaker, by the device's own report. Under 10 ms feels immediate to most players.

- With an interface for both and blocks of 64 samples, expect 6 to 10 ms. A longer block crackles less and adds delay.
- A MacBook's own microphone and speakers take about 50 ms, whatever the block.
- If input and output are two devices, macOS keeps them in step.

**Load** is the slowest block of the last second against the time it has. Near 100 % it crackles: turn a pedal off, or take a longer block. Pedals that are off or hidden cost nothing. On an M5 Pro a usual board of four takes about a fifth of it. All the effects together take about 70 %, and up to 90 % with every distortion all the way up.

## When there is no sound

| The program says | Do |
|---|---|
| macOS keeps the guitar out | System Settings > Privacy & Security > Microphone: turn on Vintage Pedalboard |
| The input is this computer's own microphone | choose an interface, or put headphones on and press "I wear headphones" |
| Input 13 is the mixer's own output | choose the guitar's channel |
| The sound went off because our own sound was coming back | the same; with a microphone, turn the speakers down |
| The device has no input 5 now | its channels have changed: choose again |
| The device is gone | plug it in again; the board goes on by itself |

Settings and boards are in `~/Library/Application Support/vintage-synths/pedalboard`. A file that can't be read is kept under another name, and the program starts without it.
It records nothing but what you put on Tape-70, and sends nothing anywhere.

[How it is made](../notes/pedalboard.md).
