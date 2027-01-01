# Organ-H55: how it is made

A tonewheel organ based on the Hammond B-3 and C-3, with a rotating loudspeaker based on the Leslie 122. How to use it is in the [manual](../plugins/organh55/README.md).
The name: H for Hammond, 55 for the year in which both were first built: Hammond's own specification sheets say "in production January 1955". Diagram: [organ-h55-flow.html](organ-h55-flow.html); select a box for what the original does and what ours does.

**No recording of a real one's dry tone was found,** so the tone rests on drawings, data sheets, others' measurements and ngspice: [what was looked for](#recordings).

## Sources

| Source | Gives |
|---|---|
| Hammond's [service manual](https://archive.org/details/HSM4952016), HO-495: "the manual" | figure 24, the drawing of the B-3 and C-3; volts at rest and gains; gears and teeth; which wheels share a compartment; the vibrato's switch; what one wheel at a time gives on a drawbar |
| Hammond's [wiring chart of 1965 and the AO-28's drawing](https://hammond-leslie.info/DeansSchematics/Hammond/) | which wheel each of the 549 contacts has, and its resistance wire |
| Kon Zissis, [generator and tapering data](https://hammond-leslie.info/KonsTGandTaperingData/) | every wheel's volts on many organs. Ours are the medians of ten B-3s with new capacitors |
| HammondWiki on [the AO-28's response](http://www.dairiki.org/HammondWiki/AO-28FrequencyResponse) | four measured curves, by the expression pedal |
| Werner, Dunkel and Germain, [the vibrato's line](http://dafx16.vutbr.cz/dafxpapers/38-DAFx-16_paper_54-PN.pdf), DAFx-16 | its parts and taps, the same as in the drawing; 500 mH for the coils, which the drawing leaves out |
| Electro Music's [drawing of the 122](https://hammond-leslie.info/DeansSchematics/Leslie/) | the cabinet's amplifier and volts |
| Hammond's [guide to its Sk organs](https://hammondorganco.com/wp-content/uploads/2015/06/03-DRAWBARS-PERCUSSION-corrected.pdf), page 60 | how far percussion at NORMAL lowers the original's drawbars: 3 dB |
| Smith, Serafin, Abel and Berners, [Doppler simulation and the Leslie](https://ccrma.stanford.edu/~jos/doppler/) | the horn's sound all round, every 15° |
| Two [recordings of a cabinet](https://commons.wikimedia.org/wiki/File:LeslieCabinetSlowFastSlow.ogg), public domain | how the horn and the drum speed up and slow down |
| Data sheets of General Electric and Tung-Sol | the valves: [`valves.rs`](../crates/synth-dsp/src/solver/valves.rs) names each |

## From wheel to loudspeaker

Everything up to the cabinet's amplifier runs at twice the host's rate. Where one circuit drives the next and feels nothing of it, they are solved apart, by [the circuit solver](circuit-solver.md).

| Part | The original | Ours |
|---|---|---|
| Wheels | 91 steel wheels on twelve pairs of gears, each with a magnet, a coil and, from number 49 up, a tuned filter | 91 sines at the speeds that the gears give. The twelve lowest have flat sides, and so odd harmonics as well: [`wheels.rs`](../plugins/organh55/src/wheels.rs) |
| Keys | nine contacts each, through resistance wires of 10 to 100 Ω to nine busbars | the same wires and wheels. What all closed contacts bring to the transformer is worked out exactly when one moves: [`wiring.rs`](../plugins/organh55/src/wiring.rs) |
| Drawbars | each connects its busbar to one of eight taps of a transformer, at 6, 8, 11, 16, 22, 32, 45 and 64 turns | the same turns |
| Two mixing channels | a transformer for each manual, a 6AU6, and half a 12AX7 in which everything meets | solved part by part: [`mixer.rs`](../plugins/organh55/src/circuits/mixer.rs) |
| Vibrato | a 6AU6 and half a 12BH7 drive a line of 18 coils; a scanner with 16 plates goes to and fro over it 412 times a minute | the valves and the line solved; the scanner fades from plate to plate: [`vibrato.rs`](../plugins/organh55/src/circuits/vibrato.rs) |
| Percussion | a 6C4, two transformers, and two halves of a 12AU7 that shut as one capacitor loses its charge | solved part by part: [`percussion.rs`](../plugins/organh55/src/circuits/percussion.rs) |
| Expression pedal and output | a capacitor with a plate that turns, half a 12AX7, half a 12BH7 and a transformer | solved part by part: [`output.rs`](../plugins/organh55/src/circuits/output.rs) |
| Cabinet's amplifier | a 12AU7 and two 6550s, 40 W | solved part by part: [`rotary_circuit.rs`](../crates/synth-dsp/src/rotary_circuit.rs) |
| Horn and drum | a crossover at 800 Hz, a horn that turns above a loudspeaker with a drum below it | [the cabinet](#the-cabinet) |

**Why many keys don't add up:** each closed contact leads its busbar's current back into every other wheel that is connected. With ten keys down and all drawbars out, each note is softer than alone. A mixer that adds sines misses that.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The gears of E | 69 to 67 teeth, or 103 to 100 | 69 to 67 | in a CC0 recording of an M-100, E over C is 5.040088: 0.04 cents from the first and 0.29 from the second |
| Pedal wiring | changed at serial number 56000 | the later one | it is the one that the manual gives in full |
| The percussion's output transformer | no ratio is printed. The drawing has V7 amplify 5.5 times at 25 V; the manual says FAST is "about 50 %" louder | 1.5 to 1 | 5.6 times, and FAST louder by 30 % at NORMAL and by 67 % at SOFT. 1 to 1 gives 4.4, and 53 % at NORMAL |
| How far the drawbars drop with percussion at NORMAL | the manual: enough to balance with the lower manual, no figure. [HammondWiki](https://www.dairiki.org/HammondWiki/EliminatingThePercussionVolumeDrop): "substantially". Hammond's guide to the Sk organs: −3 dB "replicates the original"; the one to the B-3 mk2 offers −3 and −5 | 3 dB for a chord in the middle, more below | R1 is 3.9 MΩ in the drawing and, by HammondWiki, in the organs. Alone it would take 15 dB or more, so what lies across it decides: [assumed](#assumed) |
| The coils of the vibrato's line | not printed; builders measure 440 to 500 mH, one 340 to 350 | 500 mH, 435 Ω | most measurements, and the paper's value |
| The cabinet's fast speed | drum 342 turns a minute by one owner's 147; 395 and 396 by two others | 395 | in the recording the drum still speeds up at 366 |
| The horn's directivity | the paper measured a Leslie 600's horn | the same | its authors say that all models have that horn |

### Assumed

No source says these. Each is the first thing to change when one does.

| What | Ours | What it does |
|---|---|---|
| When a key's nine contacts close | one after another within 1.5 ms for a fast key and 21.5 ms for a slow one; 5 ms to open | the key click. The paper that measured them, Moro and others in the JASA of 2017, couldn't be obtained. Contacts don't bounce in ours |
| The scanner's capacitance | 30 pF | makes the organ as loud with vibrato as without at 500 Hz |
| Stray capacitance across R1, which percussion puts in the drawbars' way | 2 nF | makes them drop by 3 dB, as Hammond says. In the drawing a shielded lead goes from there to the tablets and back; lead and winding together may have 0.5 to 1.5 nF by our estimate. With 1 nF a chord in the middle would drop by about 5 dB, with 3 nF by 2. No measurement of an original was found |
| The expression capacitor's size | 200 pF in all | only its shares could be fitted |
| The choke in the pedals' wiring | 14 mH | takes the harmonics from the lowest pedal tones |
| The pedals' resistance wires | 24 Ω | the manual says "similar to those used in the manual" |
| The cabinet's output transformer | 6.6 kΩ to 16 Ω | gives the 40 W that it was sold for |
| The drum's depth, the walls, the box's bass | ±0.35 above 200 Hz; 0.45 of the sound comes back from four walls; 50 Hz | how deep the slow throb is, and how wide the picture |

## Decisions

| Question | Choice | Why |
|---|---|---|
| A plug-in or two? | the organ has its cabinet inside, and [Rotor-Le63](rotor-le63.md) is the same cabinet for any other track. Both run one block of `synth-dsp` | without it few would know the organ |
| Mono or stereo? | the organ is mono, as it is; the two microphones make it stereo | |
| How many manuals? | one, and an octave of pedals below it | a host plays one keyboard. A second Organ-H55 is the other manual |
| The pedals' keys | MIDI notes 24 to 35 | where they lie on a long keyboard; drawn with the colours the wrong way round, as the original's preset keys there are |
| Keys above the original's | go on by its own rule: the octave repeats | |
| The mod wheel | switches the rotor between slow and fast | the original's half-moon switch is under the left hand |
| Where the knobs are | everything that was a tablet or a knob is one; TONE is inside the original, on the amplifier | |

## The cabinet

[`rotary.rs`](../crates/synth-dsp/src/rotary.rs) has the amplifier, the crossover and what turns. The amplifier's parts are in [a list](../circuits/rotorle63/amplifier.txt), which [Rotor-Le63](rotor-le63.md) shares.

- **The horn** has its measured loudness by angle in three bands, from the 25 curves of the paper's figure 7, and its mean response. The fit is 1.9 dB rms from 500 Hz to 6.3 kHz.
- **Doppler:** the way from the horn's mouth, 18 cm from the axis, to each microphone gets longer and shorter, so the pitch goes up and down. So do four ways off the walls.
- **The drum** turns only what is above 200 Hz: below, a wave is longer than the cabinet.
- **Speeds:** the horn 48 and 400 turns a minute, the drum 40 and 395, against each other.

Turns a second after the switch, in the recording of a cabinet and in ours:

| Horn, to FAST | 0.75 s | 1 s | 1.5 s | 2.5 s | Horn, to SLOW | 0.4 s | 0.9 s | 1.4 s | 1.65 s |
|---|---|---|---|---|---|---|---|---|---|
| recorded | 3.8 | 5.0 | 6.05 | 6.6 | | 4.5 | 3.2 | 1.55 | 1.2 |
| ours | 4.1 | 5.1 | 6.1 | 6.6 | | 5.1 | 3.2 | 1.7 | 1.35 |

| Drum, to FAST | 1.5 s | 3.5 s | 5.5 s | 9.5 s | Drum, to SLOW | 1.65 s | 4.65 s | 7.65 s | 10.65 s |
|---|---|---|---|---|---|---|---|---|---|
| recorded | 1.2 | 2.6 | 4.3 | 6.1 | | 4.7 | 3.0 | 1.5 | 0.85 |
| ours | 1.3 | 2.6 | 4.3 | 6.0 | | 5.0 | 3.0 | 1.5 | 0.95 |

## What was checked

By the tests of [`plugins/organh55`](../plugins/organh55/src), [`rotary_tests.rs`](../crates/synth-dsp/src/rotary_tests.rs) and [`tangent_tests.rs`](../crates/synth-dsp/src/tangent_tests.rs). ngspice had a [netlist of its own](../scripts/tonewheel_circuit.py), typed from the drawings.

| What | Result |
|---|---|
| The organ from contacts to line, against ngspice, pedal down or half down | within 0.6 dB at 34 Hz, 0.25 dB from 66 Hz to 3 kHz, 0.4 with the chorus, and 0.45 dB at 6 kHz; the same with percussion at NORMAL |
| Below all tones, at 3 and 10 Hz | within 0.3 dB |
| The same with the pedal up | within 0.9 dB: our network of the pedal is worked out for the middle of its way |
| The vibrato's line alone, at six places | within 0.15 dB up to 3 kHz, 0.9 dB at 6 kHz |
| The cabinet's amplifier, up to 30 V in | level within 0.1 dB, harmonics 3 and 5 within 0.3 dB |
| Played [from its tangent](circuit-solver.md#amplifiers-with-valves), against the circuit solver | the same to 125 dB below the sound or better; no sample missed, also with 10 kV of noise |
| The shops' rule: key 25 with four drawbars gives 3 to 5 V on the line | 4.48 V |
| Folding, for the worst of the loud notes tried | 76 dB below the sound on the line, 71 from the cabinet |
| All 73 keys, all drawbars, the cabinet at full | peak 2.2 at LEVEL 1; no key takes another's place |
| Blocks of any size | the same within a millionth |
| 44.1, 96 and 192 kHz | three tones of a key within 0.01 dB |
| A reset | as a new one |

**Faults put in on purpose:** 31, one at a time, such as a wrong wheel, a reversed switch or a part ten times too large. Each made at least one test fail.

**Switching while keys are held:** no tablet makes the sound louder than the louder of its two settings. PERCUSSION gives the loudest click: 0.15 from one sample to the next, in a chord that peaks at 0.54 and moves by 0.007 a sample. It comes from the circuit, where the switch moves a valve's rest, so we left it in. Whether a real B-3 clicks as loudly isn't known. V-3 clicks by 0.06, the others by 0.024 or less.

**Left out:** with PERCUSSION on, the original takes the chosen harmonic for its strike and gives it back to its drawbar by way of V5, a third winding of T5 and R50. Ours leads the contacts to that drawbar directly. V5's stage is flat within 0.1 dB over all pitches that percussion uses, and its harmonics lie 70 dB or more below the tone. How loud the winding gives it back isn't printed; R50 is about as large as a key's wire, so we took it to be as loud as before.

## How it stays quick

The valves never switch, they bend a little around one place, so each circuit is [played from its tangent there](circuit-solver.md#amplifiers-with-valves). The circuits of the organ took 2.3 to 2.7 times as long by the solver. An input transformer is drawn as a winding that holds no steady volts, or the load of the contacts would move the valves' rest.

What it costs in the plug-in at 48 kHz, in % of one core of an M5 Pro. Counted in the processor's cycles, at 4.5 GHz:

| What plays | Cost |
|---|---|
| nothing | 0.2 |
| one key, with the cabinet | 5 to 6 |
| ten keys, without it | 4 |
| ten keys, with it | 6; 8 with all drawbars out |
| ten keys, the cabinet and the chorus | 9; 12 with all drawbars out |
| all 73 keys, all drawbars, chorus, percussion, the cabinet at full | 15 |

Without "all drawbars out" it is as the plug-in opens. Percussion adds 0.3.

One key costs nearly as much as ten: all wheels turn in any case, and the valves and the cabinet take the rest.

## Recordings

Looked for in Freesound and Wikimedia Commons on 1 January 2027, with licences that allow use: single drawbars of a B-3, C-3 or A-100 without a loudspeaker. None was found. What there is:

| Recording | Used for |
|---|---|
| An [M-100's line output](https://freesound.org/people/Olichite/sounds/244711/), CC0, one registration, treated against noise | the gears of E; how much leaks from wheel to wheel: about −50 dB from those of the same note, −64 from others, less below 800 Hz |
| Two of a [cabinet](https://commons.wikimedia.org/wiki/File:LeslieCabinetSlowFastSlow.ogg) with an organ, public domain | how the speeds change |
| [Eleven phrases](https://freesound.org/people/hammondman/packs/18844/) through a slow rotor, CC0 | nothing: what is played isn't known |

**Not done:** nobody has heard it beside a real one, and it hasn't been tried in Logic.
