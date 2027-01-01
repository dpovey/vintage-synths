# Drum-K66: how it is made

A drum machine based on the Korg Mini Pops 7 (MP-7) of 1966. Its fifteen voices, the noise and the preamplifier are solved from Korg's drawing; the rhythms are our own, in the styles that the original's keys name.
All voices but the two snares agree with the drawing in ngspice within 1 dB in loudness, and the snares within 1.3. **How long the voices ring is an assumption,** because no source gives the coils' losses, and no recording of this model was found.
How to use it is in the [manual](../plugins/drumk66/README.md).
Diagram: [drum-k66-flow.html](drum-k66-flow.html); select a box for what the original does there and what ours does.

## Sources

| Source | Gives |
|---|---|
| Korg, "MP-7 over-all circuit diagram", one sheet, [posted at electro-music.com](https://electro-music.com/forum/topic-35600.html) | every circuit. Read twice, independently: of 325 parts no value differed, and four other differences were settled from the print (F-1846) |
| Two owners of a Univox SR-95, which has the same board: [2009](https://electro-music.com/forum/post-254859.html), [2009 to 2020](https://electro-music.com/forum/post-324762.html) | the guiro's transistor and the rim shot's parts |
| [Sound on Sound's history of Korg](https://www.soundonsound.com/music-business/history-korg-part-1) | the year, 1966 |
| [Photographs and a list of the sounds](https://djjondent.blogspot.com/2015/03/korg-mini-pops-7.html) | the panel, and the full names of QUI (quijada), GUI (guiro), TAM (tambourine) and CO (conga) |

The only sounds found under this name are a synthesised pack. Nothing was compared with it, and nothing fitted to it.

## The voices

| Part | Voices | What is solved |
|---|---|---|
| Coil | bass drum, conga, both bongos, claves, rim shot, cow bell | a stroke pulls a charge into a coil with capacitors, which rings. In the conga and the cow bell a transistor gives back part of what the coil loses |
| Gate | hi-hat, both cymbals, both snares, tambourine, quijada | the stroke shuts a transistor for a moment, which lets a capacitor charge; then it runs down into the next transistor's base |
| Noise | the same seven | the transistor that the gate opens, with a coil behind it. All seven stand on the same two diodes, so they are one circuit, and what sounds together bends together |
| Scrapes | quijada, guiro | two transistors that switch each other: the quijada's always, 23 times a second, the guiro's as long as its stroke lasts, 56 times |
| Bus | all | every voice's last resistor and what is behind it, the three sliders, BALANCE, and the preamplifier's two transistors |

**Voices and bus are solved apart, and come to the same as one circuit:** a voice plays into ground through its last resistor, and that current goes into the bus, which has the same resistor with the capacitors behind it. With plain resistors in their place the bass drum was 4 to 10 dB too soft (F-1849).

**The guiro's fall is put in by hand.** When its pair switches on, a capacitor empties within nanoseconds, far within any step. `Guiro` finds the moment from the parts, moves the charges to where an ideal switch leaves them, and lets the two real transistors go on from there. Solved in steps, the capacitor went to -2 V where ngspice has +0.5, and the scrapes came every 26 ms, not 18 (F-1850).

## What the drawing doesn't settle

| Question | The sources | Ours | Why |
|---|---|---|---|
| How much do the coils lose? | no page says | 100 ohms for each henry, in all of them | one number for all. Beside the bass drum the sheet has a small sketch of its wave, whose second peak is 1.3 times the first. At 100 ohms it is 0.8 times, at 50 1.07 times, and the later peaks lie between the two. The sketch has no scale, so it says no more (F-1847) |
| The rim shot's pitch | the sheet prints 860 Hz, and parts that ring at about 1.55 kHz | the parts | 860 Hz is printed for the cow bell too. Two owners who refitted the rim shot used these parts |
| The snares' coils | the sheet prints 5.5 kHz, and parts that ring at about 3 kHz | the parts | both snares have the same plain values. It makes them darker than the print wants |
| The guiro's transistor | drawn as an NPN, with the double ring of the 2SA564, a PNP | a PNP | the table of symbols counts one, and as an NPN the pair doesn't fire |
| Gain of the transistors | types only: 2SC828, 2SC644, 2SA564 | 250, 250 and 120 | rank R of a later 2SC828 has 180 to 360; the 2SA564's is assumed |
| How loud does the junction hiss? | not printed | 45 mV after its amplifier, trimmer in the middle, up to 20 kHz | there the transistors behind it begin to bend, and the trimmer reaches from clean to rough (F-1851) |
| Where did the eleven trimmers stand? | not printed | in the middle, PREAMP at a tenth | further up, the preamplifier clips |

**The snares hang on what is inside their transistors.** Their coils are so large a load that the collector's own resistance and its 1.5 pF to the base count, so both are in the circuit, with the usual values of a small transistor (F-1852).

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

### Against ngspice

One stroke of each, from a netlist typed from the sheet apart from our lists, with a tone in place of the noise. The last column is the middle third of the sound, which shows how it dies away.

| | What differs, in dB below the sound | Louder by | In its middle third |
|---|---|---|---|
| Bass drum | 33.3 | -0.13 dB | -0.61 dB |
| Conga | 32.3 | +0.09 dB | +0.14 dB |
| Large bongo | 26.7 | +0.05 dB | -0.08 dB |
| Cymbal 1 | 24.7 | -0.09 dB | -0.42 dB |
| Cymbal 2 | 24.6 | 0.00 dB | -0.48 dB |
| Rim shot | 22.0 | -0.06 dB | -1.57 dB |
| Small bongo | 21.5 | +0.11 dB | -0.09 dB |
| Hi-hat | 20.2 | -0.85 dB | -3.50 dB |
| Tambourine | 19.3 | -0.37 dB | -0.48 dB |
| Claves | 11.9 | +0.28 dB | -0.45 dB |
| Cow bell | 9.7 | +0.16 dB | +0.13 dB |
| Snare 1 | — | -1.19 dB | -1.01 dB |
| Snare 2 | — | -0.99 dB | -1.28 dB |
| Quijada | — | +0.43 dB | +0.18 dB |
| Guiro | — | +0.23 dB | -0.11 dB |

- **Claves and cow bell:** every stroke comes 16 microseconds earlier here, because our transistors have no capacitance and ngspice's do. Moved by that, what differs in the two is 28 and 22.6 dB below the sound.
- **The last four** can't be laid wave on wave: a scrape or a snare's ring a quarter of a millisecond off is another wave, as loud. So only their loudness is compared. The guiro's scrapes come 17.9 ms apart, and 18.15 in ngspice.
- **The bus alone,** from CT, BT and PRE-IN to the preamplifier's output, is within 0.4 dB from 63 Hz to 8 kHz.

### Pitches, by ngspice

| | Korg prints, Hz | The drawing gives, Hz |
|---|---|---|
| Bass drum | 65 | 63 |
| Conga | 195 | 197 |
| Large bongo | 400 | 408 |
| Small bongo | 600 | 620 |
| Claves | 2200 | 2202 |
| Rim shot | 860 | **1548** |
| Snares | 5500 | **3017 to 3043** |

### What could throw it off

- **Strokes** of any strength and length after any other, knobs that jump, and noise from a microvolt to 30 V: every sample had an answer. From true rest a stroke is as loud as on a voice long awake, within 0.2 dB.
- **Hosts from 8 to 384 kHz:** from 44.1 kHz up each voice is as loud as at 48, within 1.5 dB; the cymbals are 1.2 and 1.5 dB softer at 384. At 8 and 11 kHz most of the noise is above what the host can carry.
- **Finer steps:** at 48 kHz the circuits are solved at 96, with FINE at 192. Against 384, no third of an octave within 25 dB of the loudest is off by more than 1 dB, or 0.2 with FINE. The exceptions are the snares with a steady tone, by 3.9 and 1.6 dB in one third; with noise they are within 0.4.
- **Not explained:** solved at 768 kHz, which only a host at 384 asks for, the snares' first 30 ms come out 0.8 dB louder.
- **All notes off** brings what sounds to half a percent within 20 ms, and the rhythm runs on.
- **In a browser** (Chromium, headless) it opens, a key sounds, and START starts and stops the rhythm.
- **BALANCE** moves the bass drum by +2.8 and -2.4 dB, and hi-hat and cymbals by 3.6 to 4 the other way.

### What it costs

In % of a core at 48 kHz: the least of three runs of the plug-in with `scripts/cost.py`, with millions of instructions a second behind it.

| Nothing sounding | The rhythm it opens with | Hot Preamp, the dearest patch | Every voice eight times a second |
|---|---|---|---|
| 0.3 (47) | 8.6 (1,063) | 11.5 (1,369) | 16.2 (2,070), or 17.8 (2,191) with Hot Preamp |

By the wall's clock (the test `cost`), two rhythms take 9.2 % and with FINE 16.8. The snares, the tambourine and the cymbals are the dearest voices, at 9 to 10 % for eight strokes a second; the seven that ring take under 2 each.

**Not done:** nobody has listened to it, and it hasn't been opened in Logic.
