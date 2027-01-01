# Drum-K79

A rhythm box: ten drum sounds made by circuits, two of which are also congas, and 48 rhythms at the push of a button, each group with an intro and a fill. Based on the Korg KR-55. There are no recordings of drums in it,
and the rhythms are our own, not Korg's.

![Drum-K79's pale case: a dark face with sixteen black buttons and three coloured ones, and a lid with knobs for each drum](../../demo/drumk79.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/drumk79/), or [hear every patch](../../demo/drumk79-presets.m4a). Bindings, effects and scripts work [the same in every synth](../../docs/using.md).

## Play a rhythm

1. Press one of the sixteen buttons.
2. A, B and C choose between its three rhythms. Their names are printed above or below the button in the same colour.
3. START/STOP, or hold C0 (24) on a keyboard. The light above TEMPO blinks while it runs. About 0.12 s after a stop, what the rhythm struck falls silent, as on the original; drums played by keys ring on.

| Control | What it does |
|---|---|
| INTRO/FILL IN | while a rhythm plays, the fill takes over at once and lasts to the end of the bar; in the last two beats of the second bar it is the end of the intro instead. Then the rhythm starts again from the first of its two bars, or, while the song plays, goes on with the bar the song is at. C#0 (25) does the same |
| | while it is stopped, the button's light comes on and START begins with a bar of intro; in a playing song, with what is left of the song's bar |
| TEMPO | 40 to 300 beats a minute. While the song plays, its tempo counts |
| SWING BEAT | makes the steps in the first half of each beat longer than those in the second, up to 6 to 1. Rhythms with three steps to a beat stay straight. SWING ONLY: only the Swing button's rhythms (Small Band, Shuffle, Big Band) follow it; ALL RHYTHMS: every one, and your own steps |
| INSTRUMENTS VOLUME | the balance of six groups of drums |

The rhythms go by the song's position while it plays, so loops and jumps stay in the pattern. Slow Twelve, Soul Twelve and Big Ballad have three steps to a beat; Slow Three, Brushed Three
and Heavy Three are waltzes; Take Your Time, Five Alive and Five Palms are in 5/4.

The balance knobs start with the cymbal and the hi-hats lower than the rest, as in a KR-55 that was recorded. All the way up they are as loud as Korg's drawing makes them. Turning one knob also changes the others'
bass a little, as they share one capacitor there.

## Play the drums

From a keyboard, pads or an electronic kit, by General MIDI's drum notes:

| Sound | Notes (C1 is 36) | Sound | Notes |
|---|---|---|---|
| Bass drum | 35, **36** | Rim shot | **37** |
| Snare drum | **38**, 40 | Cow bell | **56** |
| Low tom | 41, 43, **45**, 58 | Claves | **75** |
| High tom | 47, **48**, 50 | Cymbal | **49**, 51, 52, 53, 55, 57, 59 |
| Low conga | **64** | Open hi-hat | 26, **46** |
| High conga | 62, **63** | Closed hi-hat | 22, **42**, 44 |

- **Every stroke is equally loud,** as on the original. With KEY TOUCH on, velocity 64 is as loud as a rhythm's stroke. Harder ones get louder by up to what ACCENT says, 6 dB at most, and softer ones quieter.
- **Hi-hats:** the closed one stops the open one. STOP stops it too if the rhythm struck it.
- **A tom and its conga** are one circuit, so the second takes over what still rings of the first.
- **Cymbal choke:** squeezing a cymbal pad that sends aftertouch for its note stops the cymbal or the open hi-hat.

Clicking a drum's name on the lid plays it too.

## What the lid adds

Apart from TIME, which the original does with two buttons, it has none of this.

| Control | What it does |
|---|---|
| TUNE | an octave down to an octave up; in the middle, as in the original. The cymbal's is the hi-hats' as well, as all three are cut from the same metal tones |
| DECAY | how long the drum rings: from about a quarter to about four times as long; in the middle, as in the original |
| LEVEL | from nothing to 6 dB louder than the original, in the middle as loud as there |
| PLAYS | a rhythm, or [your own steps](#write-your-own). While the steps play, the light in the chosen button is out and its rhythm's name is dim; the sixteen buttons, A, B, C and TIME change nothing you hear |
| TIME | plays any rhythm in 3/4, 12/8 or 5/4, by leaving out a beat, or for 5/4 adding one from the next bar, as the original does when two buttons are held in |
| AUTO FILL | makes the last of every 16, 8, 4 or 2 bars the fill |
| START BY | SONG: the rhythm also runs whenever the song plays |
| TOMS | whether the rhythms and your own steps strike toms or congas. AUTO leaves it to the rhythm; your own steps then have toms |
| OUTPUTS | see [separate outputs](#separate-outputs) |
| KEY TOUCH | ON: how hard you play counts |
| ACCENT | how much louder an accented step of your own, or the hardest key with KEY TOUCH on, is: up to 6 dB. The 48 rhythms have no accents |
| QUALITY | FINE: the circuits are calculated in finer steps, which comes a little closer to them and takes nearly twice the processor time. When a host says that it renders ahead of time, as for a bounce, the steps are finer still, whatever this says, so a bounce can differ very slightly from what you heard live. At 88.2 kHz and above FINE changes nothing, and from 176.4 kHz neither does a bounce. Changing it cuts short what still rings |

## Write your own

![Drum-K79 with its drawer open: a row of sixteen steps for each drum](../../demo/drumk79-steps.png)

STEPS opens the drawer. Click a cell to put a stroke in or take it out, and set PLAYS on the lid to STEPS to hear it. A click on a drum's name there plays it.

| Control | What it does |
|---|---|
| WRITE | which pattern you see: A, B or the fill |
| CLEAR | empties it, after a second press |
| PLAY | A, B, or both in turn, bar by bar |
| A STEP IS | how long a step is: 1/8T is an eighth triplet, 1/16T a sixteenth triplet, 1/16 a sixteenth, 1/32 a thirty-second |
| LAST STEP | how many steps a bar has: drag it, 1 to 16 |
| ACCENT row | every stroke on that step is louder, by as much as ACCENT says |

The steps are saved with the project and in patches. Loading a patch replaces them and stops the rhythm, but leaves START BY, OUTPUTS, KEY TOUCH and QUALITY where they are.

In a script a row is text, a letter for each step: `scripts/synth set plays=1 bd_1="x...x...x...x..." ch_1="x.x.x.x.x.x.x.x."`. `_1` is A, `_2` B and `_3` the fill.

## Separate outputs

Drum-K79 has a stereo output for the mix and one for each of its ten drums. In Logic, add it as a multi-output instrument, then set OUTPUTS to APART. Each drum then leaves the mix and goes to its own output, before
VOLUME and the effects.

**With an ordinary stereo instrument, or in the app, APART is silent**: nothing is connected to the other outputs. This has been tried in our test host, not yet in Logic.

## Launchkey 61

Faders: the six balance knobs from left to right, SWING BEAT, ACCENT; the ninth is VOLUME. Knobs: TUNE and DECAY of the bass drum, of the snare drum and of the cymbal, then DECAY of the open and the closed hi-hat. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).
The MK2's PLAY and STOP turn START/STOP on and off. Its loop button asks for a fill; REWIND and FAST FORWARD load the patch before and the next.

## What differs from the original

- **The rhythms.** Korg's are in a chip whose contents are not published. Ours are in the same kinds of style and run in the same way.
- **INTRO/FILL IN while stopped** waits for START; there it starts the machine at once.
- **A second stroke of the open hi-hat** starts it again even if no closed one came between; the original's goes on fading.
- **Left out:** the foot switch and the trigger output.
- VOLUME goes further up than on the original, so that a rhythm is about as loud as the other synths.
- Pitch wheel and mod wheel do nothing.
- Every sound is calculated from Korg's drawings, and the cymbal, the hi-hats and the congas have [some values](../../notes/drumk79.md#what-we-set-to-the-recording) set to a recorded KR-55. Pitches are within about 1 % of a separate calculation of the whole circuit, and most levels within 2 dB; the closed hi-hat
  is further off. [How each drum compares](../../notes/drumk79.md#how-it-came-out), also with a recorded KR-55.

How it works: [design](../../notes/drumk79.md). Where the numbers come from: [findings](../../notes/findings.md#drum-k79-based-on-the-korg-kr-55).
