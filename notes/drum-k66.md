# Drum-K66: how it is made

A drum machine based on the Korg Mini Pops 7 (MP-7) of 1966. Its fifteen voices, the noise and the preamplifier are solved from Korg's drawing; the rhythms are our own, in the styles that the original's keys name.
All voices agree with the drawing in ngspice within 1 dB in loudness, and those that hiss or scrape with a recording of one unit within 2 dB rms, over the thirds of an octave that are within 20 dB of the loudest; only the tambourine is further off, 3.3 dB. **How long the coils ring is fitted to that recording,** because the drawing doesn't give their losses.
How to use it is in the [manual](../plugins/drumk66/README.md).
Diagram: [drum-k66-flow.html](drum-k66-flow.html); select a box for what the original does there and what ours does.

## Sources

| Source | Gives |
|---|---|
| Korg, "MP-7 over-all circuit diagram", one sheet, [posted at electro-music.com](https://electro-music.com/forum/topic-35600.html) | every circuit. Read twice, independently: of 325 parts no value differed, and four other differences were settled from the print (F-1846) |
| Two owners of a Univox SR-95, which has the same board: [2009](https://electro-music.com/forum/post-254859.html), [2009 to 2020](https://electro-music.com/forum/post-324762.html) | the guiro's transistor and the rim shot's parts |
| [Sound on Sound's history of Korg](https://www.soundonsound.com/music-business/history-korg-part-1) | the year, 1966 |
| [Photographs and a list of the sounds](https://djjondent.blogspot.com/2015/03/korg-mini-pops-7.html) | the panel, and the full names of QUI (quijada), GUI (guiro), TAM (tambourine) and CO (conga) |
| [KB6's set "Korg MP-7"](http://samples.kb6.de/downloads_en.php), fifteen WAV files of 2005 | one unit's voices, one stroke each. Who recorded them, and how its trimmers stood, isn't said. No licence is given, so they were measured and nothing of them is here |

[Forgotten Keys](https://www.lootaudio.com/category/kontakt-instruments/forgotten-keys/oxypops-kontakt-drum-machine) sells samples of a Univox SR-95, which weren't bought.

## The voices

| Part | Voices | What is solved |
|---|---|---|
| Coil | bass drum, conga, both bongos, claves, rim shot, cow bell | a stroke pulls a charge into a coil with capacitors, which rings. In the conga and the cow bell a transistor gives back part of what the coil loses |
| Gate | hi-hat, both cymbals, both snares, tambourine, quijada | the stroke shuts a transistor for a moment, which lets a capacitor charge; then it runs down into the next transistor's base |
| Noise | the same seven | the transistor that the gate opens, with a coil behind it. All seven stand on the same two diodes, so they are one circuit, and what sounds together bends together |
| Scrapes | quijada, guiro | two transistors that switch each other: the quijada's always, 23 times a second, the guiro's as long as its stroke lasts, 65 times |
| Bus | all | every voice's last resistor and what is behind it, the three sliders, BALANCE, and the preamplifier's two transistors |

**Voices and bus are solved apart, and come to the same as one circuit:** a voice plays into ground through its last resistor, and that current goes into the bus, which has the same resistor with the capacitors behind it. With plain resistors in their place the bass drum was 4 to 10 dB too soft (F-1862).

**The guiro's fall is put in by hand.** When its pair switches on, a capacitor empties within nanoseconds, far within any step. `Guiro` finds the moment from the parts, moves the charges to where an ideal switch leaves them, and lets the two real transistors go on from there. Solved in steps, the capacitor went to -2 V where ngspice has +0.5, and the scrapes came every 26 ms, not 18 (F-1850).

## What the drawing doesn't settle

| Question | The sources | Ours | Why |
|---|---|---|---|
| How much do the coils lose? | the sheet doesn't say | 100 ohms for each henry; the bass drum 50, the small bongo 25 | the recording: [below](#against-a-recording). 100 is a middle: it leaves the conga 19 % too short, the large bongo 12, and the cow bell's two tones 36 and 81 % too long. The coils that the recording doesn't settle have it too. These numbers stand for everything that a voice loses, not for the wire alone: bass drum, conga, both bongos and rim shot are all drawn with a 4 H coil, which would be one part with one wire, and have 200, 400, 400, 100 and 400 ohms here (F-2021) |
| The snares' coils | the sheet prints 5.5 kHz, and 250 mH with 10 nF, which ring at 3.2 if nothing is lost. Only these two coils are drawn with the lines of a laminated core | the parts, and such a core | see below (F-1864) |
| The rim shot's pitch | the sheet prints 860 Hz, and parts that ring at about 1.55 kHz | the parts | the recorded unit has 1578 Hz. 860 is printed for the cow bell too, and two owners who refitted the rim shot used these parts |
| The guiro's transistor | drawn as an NPN, with the double ring of the 2SA564, a PNP | a PNP | the table of symbols counts one, and as an NPN the pair doesn't fire |
| Gain of the transistors | types only: 2SC828, 2SC644, 2SA564 | 250, 250 and 120 | rank R of a later 2SC828 has 180 to 360; the 2SA564's is assumed |
| How loud does the junction hiss? | not printed | 45 mV after its amplifier, trimmer in the middle, up to 20 kHz | there the transistors behind it begin to bend, and the trimmer reaches from clean to rough (F-1851) |
| Where did the eleven trimmers stand? | 65 Hz at the guiro and 25 at the quijada; nothing for the others | the guiro's at 0.65, which gives its 65; the rest in the middle, where the quijada has 23; PREAMP at a tenth | further up, the preamplifier clips |

**The snares' cores.** Currents in a core's iron sheets push the field out of them, the more the higher the pitch: the coil has less inductance, and loses more. In the theory of such a sheet that is a row of coils, with 8/π² of the inductance, a ninth of that, a 25th and so on, each with the same resistor across it.
So one number, that resistor, says it all. Fitted to the recordings it is 2 kilohms for either snare, and three things come out right at once: the noise is as broad as the recorded one, both snares fit, and with Korg's own 250 mH and 10 nF the middle moves from 3.2 to 4.4 kHz, towards the printed 5.5.
A plain resistor across the coil fits less well (2.8 and 2.2 dB off in each third of an octave, against 1.7 and 1.3 in the same sum), and a capacitor of 3.3 nF, which would give 5.5 kHz, has nothing but that number for it. Ours has the row's first coil, and the rest as a second, which is within 0.4 dB of the whole row from 1 to 15 kHz. Its peak is flat, so that little moves it: the whole row's is at 4.9 kHz, and ours at 4.4 (F-1864).
**Left open:** how thick the sheets are and of what iron, so 2 kilohms is a fit to one unit; and the way from the row's 4.9 kHz to Korg's 5.5.

**Left out:** the mains supply, whose volts are taken as printed (in ngspice, with every voice connected, they come within 2 %); the lamps and the foot switch; the jack LOW, which is HIGH divided by eleven; and the second pair of the guiro's gate, which does what the first does.

## The rhythms

Ours are our own, in the twenty styles that the keys name, in [`rhythms.txt`](../plugins/drumk66/src/rhythms.txt). Korg's are in the diodes of the sheet's matrix. Its rows were read for the parts that strike a voice; which diode sits where was not read, so how alike ours and Korg's are isn't known (F-1853).

## Where the code is

| Part | File |
|---|---|
| The parts | [`circuits/drumk66`](../circuits/drumk66), one list for each circuit |
| Voices, bus, preamplifier | [`kit.rs`](../plugins/drumk66/src/kit.rs) and the files in `kit/` |
| Rhythms and clock | [`beat.rs`](../plugins/drumk66/src/beat.rs) |
| Keys, strokes, the run key | [`voice.rs`](../plugins/drumk66/src/voice.rs) |
| Panel | [`slabs.rs`](../crates/synth-panel/src/slabs.rs) and its drawing |

`Drawn` and `Paced` in `kit/drawn.rs` are Drum-R78's with small changes.

## What was checked

By the tests in `plugins/drumk66/src`, `plugins/drumk66/checks.sh` and [`drumk66_circuits.py`](../scripts/drumk66_circuits.py).

### Against a recording

One unit's voices from KB6's set beside ours, each with a stroke of its own noise (`drumk66_circuits.py recording FOLDER`). Bass drum, small bongo and snares are fitted to these files; the others aren't.

| Rings | Recorded | Ours |
|---|---|---|
| Bass drum | 62 Hz, falls to a third in 25.1 ms | 64 Hz, 23.9 ms |
| Conga | 187 Hz, 33.0 ms | 197 Hz, 26.6 ms |
| Large bongo | 396 Hz, 14.9 ms | 408 Hz, 13.1 ms |
| Small bongo | 593 Hz, 11.2 ms | 620 Hz, 11.3 ms |
| Claves | 2170 Hz; how it falls can't be read, for a bongo sounds with it | 2202 Hz, 8.3 ms |
| Rim shot | 1578 Hz, 0.6 ms | 1566 Hz, 0.7 ms |
| Cow bell, low and high | 848 Hz, 34.7 ms, and 4704 Hz, 2.6 ms | 864 Hz, 47.2 ms, and 4736 Hz, 4.7 ms |

| Hisses or scrapes | Ours less the recorded, in the thirds of an octave from 1 to 12.7 kHz that are within 20 dB of the loudest | To 10 and 20 dB down, recorded | Ours |
|---|---|---|---|
| Snare 1 | 1.0 dB rms, 2 at most | 40 and 130 ms | 70 and 175 ms |
| Snare 2 | 1.8 dB, 5 at most | 25 and 80 ms | 45 and 125 ms |
| Cymbal 1 | 0.9 dB, 1 at most | 120 and 305 ms | 110 and 295 ms |
| Cymbal 2 | 0.9 dB, 2 at most | 65 and 120 ms | 65 and 130 ms |
| Hi-hat | 1.2 dB, 2 at most | 20 and 30 ms | 10 and 15 ms |
| Tambourine | 3.3 dB, 4 at most: ours is some 400 Hz higher | 15 and 35 ms | 75 and 105 ms; with another stretch of noise 40 and 70 |
| Quijada | 1.2 dB, 2 at most | each tooth 5 ms | 5 ms |
| Guiro | 0.5 dB, 1 at most | each scrape 5 ms | 5 ms |

How long the noises last, and how loud each voice is beside the others, hangs on trimmers that stood somewhere unknown in that unit, so neither is fitted. The pitches differ by 1 to 9 %, which usual tolerances of coils and capacitors explain.

### Against ngspice

One stroke of each, from a netlist typed from the sheet apart from our lists, with a tone in place of the noise. The last column is the middle third of the sound, which shows how it dies away.

| | What differs, in dB below the sound | Louder by | In its middle third |
|---|---|---|---|
| Conga | 32.3 | +0.09 dB | +0.14 dB |
| Bass drum | 29.0 | -0.22 dB | -0.71 dB |
| Large bongo | 26.7 | +0.05 dB | -0.08 dB |
| Cymbal 1 | 24.7 | -0.09 dB | -0.42 dB |
| Cymbal 2 | 24.6 | 0.00 dB | -0.48 dB |
| Rim shot | 22.0 | -0.06 dB | -0.54 dB |
| Small bongo | 21.8 | +0.11 dB | -0.09 dB |
| Tambourine | 21.0 | -0.27 dB | -0.47 dB |
| Hi-hat | 20.2 | -0.85 dB | too soft to count |
| Snare 1 | 20.0 | -0.83 dB | -0.95 dB |
| Snare 2 | 18.7 | -1.00 dB | -1.15 dB |
| Claves | 11.9 | +0.28 dB | -0.45 dB |
| Cow bell | 9.7 | +0.16 dB | +0.13 dB |
| Quijada | — | +0.43 dB | +0.18 dB |
| Guiro | — | +0.24 dB | -0.05 dB |

- **Claves and cow bell:** every stroke comes 16 microseconds earlier here, because our transistors have no capacitance and ngspice's do. Moved by that, what differs in the two is 28 and 22.6 dB below the sound.
- **The last two** can't be laid wave on wave: a scrape a quarter of a millisecond off is another wave, as loud. So only their loudness is compared. With its trimmer in the middle the guiro's scrapes come 17.9 ms apart, and 18.15 in ngspice.
- **The bus alone,** from CT, BT and PRE-IN to the preamplifier's output, is within 0.4 dB from 63 Hz to 8 kHz.

### Pitches, by ngspice

Where each coil gives the most volts for a small current into it, with all that hangs on it (`drumk66_circuits.py pitches`).

| | Korg prints, Hz | The drawing gives, Hz |
|---|---|---|
| Bass drum | 65 | 65 |
| Conga | 195 | 197 |
| Large bongo | 400 | 408 |
| Small bongo | 600 | 621 |
| Claves | 2200 | 2203 |
| Cow bell | 860 and 4600 | 864 and 4732 |
| Quijada | 2700 | 2691 |
| Guiro | 4100 | 4178 |
| Cymbals | 5600 | 6005, 7 % high |
| Tambourine | 4600 | 5000, 9 % high |
| Snares | 5500 | 4411, 20 % low, and broad: half as strong at 2 and 7.7 kHz |
| Rim shot | 860 | **1614** |

### What could throw it off

- **Strokes** of any strength and length after any other, knobs that jump, and noise from a microvolt to 30 V: every sample had an answer. From true rest a stroke is as loud as on a voice long awake, within 0.3 dB, wherever NOISE stands.
- **Hosts from 8 to 384 kHz:** from 44.1 kHz up each voice is as loud as at 48, within 1.5 dB; the cymbals are 1.2 and 1.5 dB softer at 384. At 8 and 11 kHz most of the noise is above what the host can carry.
- **Finer steps:** at 48 kHz the circuits are solved at 96, with FINE at 192. Against 384, no third of an octave within 25 dB of the loudest is off by more than 1 dB, or 0.2 with FINE.
- **Another computer:** kinds of processor differ in a number's last digit, about a part in 10^16. To see whether that can grow, the noise was made a billionth louder, ten million times as much. With the test's noise of sixty tones no voice, alone or with others, then changes by more than a 600,000th of its height. With the plug-in's own hiss a tenth of a second of the tambourine alone rarely changes more: at most by -102 dB at 88 and 96 kHz, -81 at 192, and -58 at 384, which only a bounce or a host at a high rate asks for. A last digit itself then stays near -200 dB, which nobody hears. Two voices need rules of their own in the solver for that, the tambourine and the quijada (F-2020).
- **The hi-hat's capacitor CHH5** keeps the trapezoidal rule, though its voice can grow as well: with the sixty tones at their loudest to -53 dB at 176.4 kHz. With the plug-in's own hiss it did so in none of 8,080 runs at 88.2 to 384 kHz, NOISE up to its top, and the rule that cures the tambourine would take 2.8 dB from the hi-hat at the top at 96 kHz, where now 0.95 are lost (F-2020).
- **Without noise** the tambourine's coil rings on alone for some 25 ms, at 96 kHz within 2.1 dB of 768 in each 5 ms.
- **A stroke softer than the original's** has a copy of the circuit for itself, turned down behind it; each circuit is there four times. With FINE in live playing, and from 88.2 kHz, at most 18 of them ring at once: then the weakest that rings in two copies or more gives way, never the stroke just played (F-2075). A voice of noise rests once its gate has let through less than a 2,000th of its loudest for 80 ms, and then gives nothing. The quijada rattles on for some 2 s after a stroke, 26 dB down after 0.9 s, as ngspice has it (F-2076). The original has one quijada that each stroke charges again; here strokes of different loudness each rattle on. Beside one that rings, its own voice or the other cymbal, 10 to 300 ms before, at velocities of 3 to 64, each is as loud as by itself within 0.3 dB, and what rings within 0.8 (F-2045).
  Strokes at 90 and above share one copy, as on the original. With all four ringing, the weakest gives way, but never a stroke that has just begun; on the cymbals a few strokes are then up to 8 dB off (F-2046).
- **The cymbals' tails** are the circuit's own, to their end: up to 5 dB louder than when a soft stroke was made by weighting the two, from about 400 ms after a stroke of cymbal 1 and 200 of cymbal 2.
- **The tambourine's end** is softer at 96 kHz than at 768: 1.3 dB at 75 ms and 2.7 at 85, over sixty strokes with noise of their own.
- **The snares at 768 kHz,** which only a host at 384 asks for: with noise 0.3 and 0.4 dB louder than at 96 in their first 30 ms, with a tone the same.
- **The trimmers:** each moves its own voice, up for louder or faster, and no other.
- **All notes off** brings what sounds to one percent within 20 ms, and the rhythm runs on.
- **In a browser** (Chromium, headless) it opens, a key sounds, and START starts and stops the rhythm.
- **BALANCE** moves the bass drum by +2.8 and -2.4 dB, and hi-hat and cymbals by 3.6 to 4 the other way.

### What it costs

In % of a core at 48 kHz: the least of three runs of the plug-in with `scripts/cost.py`, with millions of instructions a second behind it.

| Nothing sounding | The rhythm it opens with | Hot Preamp | Every voice eight times a second |
|---|---|---|---|
| 0.2 (30) | 8.3 (1,035) | 11.2 (1,343) | 15.8 (2,028), or 17.2 (2,139) with Hot Preamp |

Since its quijada rattles to the end (F-2076), the opening rhythm takes 1,078 million instructions, Hot Preamp 1,384 and Two at a Time, now the dearest, 1,477; every voice eight times a second 2,076 to 2,184.

Played by hand, where hardly two strokes are as loud, a beat on four voices takes 11 to 14 %, and every voice on every sixteenth at 120, which keeps all four copies of each circuit ringing, 29 to 53; with FINE 16, and 69 to 116 without a limit (F-2046). With the limit of 18 sounds the last is 39 on a quiet Mac, where it was 49 (F-2075).
By the wall's clock (the test `cost`), two rhythms take 8.7 to 12.1 % in two runs, and with FINE 15.5 to 19.3. The snares, the tambourine and the cymbals are the dearest voices, at 8 to 10 % for eight strokes a second; the seven that ring take about 2 each.

**Not done:** nobody has listened to it, and it hasn't been opened in Logic.
