# Grid-E71

A monophonic synth with a pin matrix, based on the EMS Synthi A with the AKS's keyboard and sequencer. Nothing inside it is connected until you push in a pin.

![Grid-E71's panel: a silver panel in a black case, a matrix with coloured pins in its middle, a joystick at the right and a blue keyboard below](../../demo/gride71.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/gride71/), or [hear every patch](../../demo/gride71-presets.m4a), [in this order](../../patches/README.md#grid-e71-1). Bindings, effects and scripts work [the same in every
synth](../../docs/using.md).

## Pins

The matrix has 16 rows and 16 columns. Each row is an output, each column an input. A pin joins them. Click a hole to put one in, and click it again to take it out.

- **Colours set the amount.** Click WHITE, RED or GREEN below the matrix first. White is the ordinary pin and up to 5 % off, differently in each hole. Red
  lets the same through, exactly.
  Green lets a fifth of it through.
- **Use red for pitch.** Through a white pin from KEYBOARD PITCH, an oscillator drifts out of tune along the keys, as on the original.
- **Several pins in a column add up,** and a row feeds as many columns as you like. Any output goes to any input, also back into its own module.
- **The level knobs belong to the outputs.** A pin from an output whose level is 0 does nothing.
- Pins are saved with the project and in patches. The host can't automate or undo them. Scripts put them in with `scripts/synth plug "osc1 > ring_a red"`.

A new instance starts with four pins: oscillator 1 to FILTER, filter to ENVELOPE, envelope signal to CHANNEL 1, and a red one from keyboard pitch to OSC. 1 FREQ.
Some to add:

| Pin | What it does |
|---|---|
| OSCILLATOR 3 saw to FILTER FREQ, green | a slow wah |
| TRAPEZOID to FILTER FREQ | closes the filter during the note: the trapezoid is upside down, as on the original |
| OSCILLATOR 1 to RING MOD. A, OSCILLATOR 2 to RING MOD. B, RING MODULATOR to ENVELOPE | bells; take the pin from the filter to the envelope out |
| STICK SIDEWAYS to FILTER FREQ | the stick opens the filter |
| FILTER to REVERB., REVERBERATION to FILTER | a loop that howls if FILTER LEVEL is high; turn the channel down first |

## When it sounds

**It stays silent until you play a key, press ATTACK or press PLAY.** Loading a patch or a project never starts it, and silences what the last one left
running unless you hold a key.

- **Drones:** Engine Room, Harbour at Six, Kettle Laboratory, Lost Signal, North Pier, Slow Siren, Spring Garden and Vortex Swirl go on after you let go.
  Telegraph Office and Walking Machine
  play their own sequence the same way.
- **To stop one,** load another patch, take out its pins to CHANNEL 1 and 2, or stop all notes in the host.

## The modules

- **OSCILLATORS 1 and 2** go from about 0.5 Hz to 17 kHz and **OSCILLATOR 3** from 0.015 to 500 Hz. SHAPE bends the sine, which
  gets quieter towards both ends, and leans the triangle until it is a saw: to the left it rises slowly, to the right it falls slowly. The rectangle is narrow at the left
  and wide at the right, and gone close to either end.
- **An oscillator that moves a frequency also shifts it,** up or down depending on SHAPE: most waves have their middle off 0 V, as in the original. Set that FREQUENCY again. The channels and the
  envelope shaper let no steady or very slow voltage through.
- **FILTER / OSCILLATOR** whistles by itself from about RESPONSE 5.7 on. It then has its own pitch, which KEYBOARD PITCH can play; low notes are sharp. Its FREQUENCY column follows slowly, as in the original: a quick
  envelope takes some 10 ms to open it, and a tone there hardly moves it.
- **ENVELOPE SHAPER:** the sound rises for ATTACK, stays for ON, falls for DECAY and waits for OFF. Then it starts again by itself. From OFF 8 up it waits
  for a key or the ATTACK button instead, and a held
  key keeps it on, and it stays for twice the ON time after you let go. Loudness follows it evenly, so a decay stays loud for long and ends suddenly. A signal goes in at the ENVELOPE column and comes out in the ENVELOPE SIGNAL row; TRAPEZOID is the envelope as a voltage.
- **REVERBERATION** is two springs. MIX goes from the dry sound at 2 to the springs alone at 6, and does nothing outside that. 1.6 V in its column are all of the way.
- **NOISE:** COLOUR takes the treble away to the left, down to a rumble, and the bass to the right. The two **output filters** do the same for the channels.
- **OUTPUT CHANNELS:** a voltage in CH. 1 or 2 LEVEL adds to the knob, as much loudness for each volt; 1 V is worth LEVEL at 6. For a sound that is shut until the voltage comes, turn LEVEL down to 0. Loud sounds still get through a little then, as in
  the original. The two CHANNEL rows of the matrix carry the sound behind the output filter.
- **KEYBOARD:** PITCH SPREAD at 5 gives oscillators 1 and 2 an octave for an octave. DYNAMICS is a voltage while a key is held, larger for harder keys. A pin
  from it to CH. 1 LEVEL plays the channel
  without the envelope.
- **The meter** shows the column METER, in volts or as a level. Without a pin there, and the switch at CONTROL VOLTAGES, it shows where the sequencer is.

## Joystick, wheels and keys

- **Joystick:** drag it. It stays where you leave it; a double click centres it. RANGE sets how much it gives. Right-click beside its middle to bind a
  controller to the sideways movement, above or
  below it for the other.
- **Pitch wheel:** moves the stick sideways if a pin is in that row, and otherwise bends the keyboard two semitones.
- **Mod wheel:** pushes the stick up.
- **RANDOM** plays a random key while you hold it.

## Sequencer

1. Press RECORD. It empties the last sequence and waits for your first note.
2. Play, one note at a time, in any rhythm. There is room for 256 notes, and for as long as LENGTH says (25 s at first):
   then it plays by itself.
3. Press PLAY. It goes round from the first note to where you pressed PLAY.

LENGTH changes the tempo afterwards. The sequence comes out of the STICK UP row, so give it a red pin to an oscillator's frequency. ENVELOPE BY chooses
whether the keys or the sequence start the envelope.
FIFTH, THIRD, TONE and SEMITONE raise the sequence while you hold them. It starts from the beginning when the host's song starts, but doesn't follow its tempo.

## Launchkey 61

Faders: the levels of oscillator 1's saw, oscillator 2's rectangle and oscillator 3's triangle, noise, ring modulator, trapezoid, envelope signal,
reverberation and channel 1. Knobs: the four frequencies, RESPONSE, ATTACK, DECAY
and reverberation MIX. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- **Left out:** the audio inputs, the external sockets and the speakers. The two INPUT LEVEL knobs became KEYBOARD PITCH SPREAD and DYNAMICS.
- **Pins add up.** In the original, each further pin in a column weakens the others, unless the matrix has been fitted with buffers.
- **Ours:** silence until the first touch, the held key that keeps the envelope on, velocity, and the sequence starting with the song.

Ranges and most levels are from the maker's handbook and service notes, and [the filter](../../notes/gride71.md#the-filter-part-by-part), [the ring modulator](../../notes/gride71.md#the-ring-modulator-part-by-part) [the oscillators' waves](../../notes/gride71.md#the-oscillators-part-by-part), [the noise's COLOUR](../../notes/gride71.md#the-noise), [the output channels](../../notes/gride71.md#the-output-channels-part-by-part) and [the envelope shaper's sound](../../notes/gride71.md#the-envelope-shaper-part-by-part) are calculated from the parts in its circuit diagrams. The ring modulator passes no steady voltages, so it can't turn a control voltage over. RESPONSE does most between 4 and 6.5, and from about 5.7 the filter sings by itself. It hasn't been
compared with a real unit, but for [a recording of a VCS3](../../notes/recordings.md#grid-e71-and-the-vcs3) whose settings aren't known: a ladder of diodes fits its slope. [How the matrix works](../../notes/matrix.md). [Desk-E71](../deske71/README.md) is the full Synthi 100. Where the numbers come from:
[findings](../../notes/findings.md#grid-e71-based-on-the-ems-synthi-a).
