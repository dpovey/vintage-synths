# Fuzz-Ty75: how it is made

An effect plug-in based on the Tycobrahe Octavia, a fuzz pedal that folds the wave over, so that it sounds an octave up. A switch puts [the older pedal](#the-older-pedal) that it was made after in its place. How to use it is in the [manual](../plugins/fuzzty75/README.md).
Diagram: [fuzz-ty75-flow.html](fuzz-ty75-flow.html); select a box for what the original does and what ours does.

The name: Ty for Tycobrahe, 75 for the year that [the pedal shown by Google Arts & Culture](https://artsandculture.google.com/asset/tycobrahe-octavia-octave-effect-pedal-tycobrahe-sound-company/eAF8uc06YC105g) is dated. A dealer dates [another one](https://vintageandrare.com/showroom/product/Tycobrahe-Octavia-1976-2158) 1976 and has them made "in the mid 1970's". No advertisement or price list was found that gives the first year.

## Sources

| Source | Gives |
|---|---|
| WC6W's [page on the Octavia](https://qsl.net/wc6w/wc6wvint/fr411.html): "the maker's drawing" | Tycobrahe's own drawing, by hand, with four voltages; and the drawing that it was made after, traced from an older pedal that came to Tycobrahe for repair |
| David Morrin's [page on the Octavia](https://sites.google.com/site/davidmorrinoldsite/home/trouble/troubleeffects/roger-mayer-octavia) | who is said to have owned that older pedal: [three names](#whose-it-was) |
| Fuzz Central's [Octavia](https://fuzzcentral.ssguitar.com/octavia.php) | a redraw, and the change that switches the octave off |
| General Guitar Gadgets' [redraw](https://generalguitargadgets.com/pdf/ggg_toct_sc.pdf) and [instructions](https://generalguitargadgets.com/pdf/ggg_toct_instruct.pdf) | a second redraw; how to set it for the octave; volts of a copy |
| Two forum threads, at [diystompboxes.com](https://www.diystompboxes.com/smfforum/index.php?topic=39466.0) and [freestompboxes.org](https://www.freestompboxes.org/viewtopic.php?t=121&start=20), read only as a search engine quotes them | which way round the first transistor is in originals and in a later reissue |
| Comments at [Tagboard Effects](https://tagboardeffects.blogspot.com/2013/04/tycobrahe-octavia.html) | the volts of copies with the first transistor the other way round |
| National's [model of the MPSA18](https://techlib.com/misc/spice.htm) | its gain the wrong way round |
| Xicon's [data sheet of the 42TM series](https://static.chipdip.ru/lib/561/DOC012561984.pdf) | the transformer that copies use |
| Data sheets of the [MPS6519](https://static.chipdip.ru/lib/803/DOC030803381.pdf) and the [MPSA18](https://my.centralsemi.com/datasheets/MPSA18.PDF) | gain and capacitance of the transistors |

**Why this one and not the Foxx Tone Machine,** the other candidate: of the Tone Machine only redraws were found ([General Guitar Gadgets](https://generalguitargadgets.com/pdf/ggg_ftm_sc.pdf), [Fuzz Central](https://fuzzcentral.ssguitar.com/foxx.php)), and no recording of either that could decide. They share only the idea. The Tone Machine has no transformer: one transistor gives the sound twice from its collector and emitter, and two more stages come after the diodes. So they aren't one plug-in with a switch. [What it needs](#for-the-next-one) is below.

## The circuit

It is solved part by part, all in one piece with the guitar: [`octave_circuit.rs`](../crates/synth-dsp/src/fx/octave_circuit.rs), by [the circuit solver](circuit-solver.md). Its parts are in [one list](../circuits/fuzzty75/sound.txt). Ground is at the battery's plus, and the supply is −9 V.

| Part | Value |
|---|---|
| Into the first base | 0.1 µF; 150 pF from there to ground |
| First base's volts | 680 k to ground; 820 k and 180 k to the supply, with 33 µF between the two |
| First transistor, MPSA18, [the wrong way round](#the-first-transistor) | emitter 220 k to ground, beside it 220 Ω and 1 nF; collector 1 k to the feedback |
| Second, MPS6519, a follower | emitter 22 k to ground |
| Third, MPS6519 | emitter 470 Ω beside 220 µF; collector 1.2 k to the supply |
| Feedback | 47 k from the third collector; from there 100 µF and BOOST, 1 k, to ground |
| To the transformer | 33 µF |
| After it | a germanium diode at either end, both into VOLUME, 500 k audio; the middle is at ground |

**What makes it sound as it does:** the transformer gives the sound twice, once upside down, and the diodes let through whichever is above zero. A wave folded over like that repeats twice as often: an octave up. But a wave that the transistors have already squared off has nothing left to fold: both halves come out the same and make a steady voltage. What is left is their edges and how unequal the halves are. So the octave is there for soft playing and a low BOOST, and goes under in a loud fuzz:

| The octave against the note, BOOST half way | 196 Hz | 330 Hz | 660 Hz | 1,047 Hz |
|---|---|---|---|---|
| a soft note, 30 mV | +0.4 dB | +2.0 | +2.2 | +3.2 |
| with the guitar's tone at 0 | −0.1 | +2.3 | +2.7 | +14.4 |
| a loud note, 0.3 V | −32.0 | −13.1 | −6.8 | −5.2 |
| with the guitar's tone at 0 | −24.4 | −13.0 | −5.2 | −5.1 |

From ngspice, 0.4 s into a plain sine. So for these sines the tone knob helps high, soft notes only. General Guitar Gadgets' instructions say the same of loudness: turn the input and the boost down for the octave, as with both full it is lost. That is why BOOST starts at 20 %.

### Where the sources differ, and what decided

| Question | The sources | Ours | Why |
|---|---|---|---|
| The second and third transistor | the maker's drawing: MPS6519. Both redraws: 2N6519 | MPS6519 | a 2N6519 is another, high-voltage type. With gains of 100 in place of 350, full BOOST gives 1 to 7 dB less for small sounds; at 20 % single tones change by up to 1.5 dB |
| The diodes | the maker's drawing: 1N270. The redraws: 1N34A | germanium, one model for both | silicon ones would change the strongest harmonic by 3 % at most here |
| The boost pot | the maker's drawing: 1 k, reverse audio. The redraws: 1 k linear | reverse audio | it is the maker's |
| Which way round the first transistor is | the maker's drawing: emitter at the 220 k. Both redraws and the pedal that Tycobrahe traced: emitter at the 1 k | as the maker drew it | [below](#the-first-transistor) |

### The first transistor

**On the maker's drawing** the arrow that marks the emitter stands on the lead to the 220 k: on the best scan found, 600 pixels wide, that lead has a solid block at the transistor and the lead to the 1 k is a bare line. So there is no doubt which lead has it. Which way it points can't be seen; that it is an NPN is from the type, MPSA18. Wired like that, the transistor works the wrong way round, and amplifies little.

**His volts agree.** A transistor that amplifies little takes more current into its base, and that pulls the base's resistors down:

| Volts at | The maker's | Ours, gain backwards 12 | The other way round |
|---|---|---|---|
| the first base | −4.1 | −4.07 | −3.65 |
| the first emitter | −2.8 | −2.72 | −2.90 |
| the second emitter | −2.2 | −2.14 | −2.32 |
| the third emitter | −1.6 | −1.48 | −1.65 |

| Other evidence | Says |
|---|---|
| A forum's member who traced three originals; an owner of Chicago Iron's reissue, who measured it | emitter at the 220 k |
| Volts of copies with the emitter at the 1 k, turned to a supply below ground | the first base at −3.6, as ours would be. At 9.4 V General Guitar Gadgets' copy has 1.7 and 5.0 V at the third transistor's emitter and collector, and ngspice 1.73 and 4.97 |
| The pedal that Tycobrahe traced, whose transistors were taken out and measured | emitter at the 1 k. Its first base was at −4.3, which a transistor that amplifies 8 times would explain, [and other things too](#its-first-transistor) |

So the two drawings disagree about the arrow. In both pedals the first base is lower than an ordinary transistor would leave it, if nothing else is amiss.

**The gain backwards is fitted.** No data sheet has it. From 10 to 20 all four volts are within 0.2 V, and the first base, which depends on it most, asks for 11 to 12. National's model of the type has 5.8, which would put that base at −4.47.

**What it changes,** in ngspice at BOOST 20 % and 0.1 V, against the other way round: the octave stands 3 dB over the note at 330 Hz, not 8, and level with it at 1 kHz, not 19 dB over it. With BOOST full, small sounds are 3 dB softer at 1 kHz and 10 softer at 3 to 5 kHz. So builders who turn theirs round hear another pedal, and both ways have their friends.

**Its junction from base to emitter** now stands where a high voltage comes: up to 5.8 V backwards for a sound at full scale, and its sheet allows 6.5. A track more than about 3 dB over full scale would make a real one break down there. Ours doesn't.

### The transformer

What it was isn't printed anywhere that we found. The maker's drawing has two numbers beside it, which we read as 180 Ω and 1.6 k; the scan is coarse. Whether they are the coils' resistance or their impedance, both give the same number of turns, about 1 to 3, since either grows with the square of the turns in coils of one size. So ours has:

| | Ours | From |
|---|---|---|
| Turns | 1 to 3 in all, 1 to 1.5 for each half | the two numbers |
| Resistance | 180 Ω and 1.6 k | the two numbers, taken as what a meter shows |
| Inductance | 1 H on the transistor's side | **a guess.** In Xicon's table a 2 k coil has 155 Ω; a maker who promises −3 dB at 300 Hz for such a coil needs half a henry at least. If the 180 Ω were an impedance and not what a meter shows, the same sum gives 0.1 H |
| Field that the coils don't share, capacitance, a core that saturates | none | no data |

**The inductance decides how clear the octave is.** The octave against the note, in ngspice:

| Inductance | BOOST 20 %, 330 Hz at 0.1 V | 1 kHz at 0.1 V | 330 Hz at 10 mV | BOOST full, 330 Hz at 0.1 V |
|---|---|---|---|---|
| 0.1 H | −12.0 dB | −10.5 | +13.7 | not tried |
| 0.3 H | −4.3 | −2.5 | +37.5 | −11.8 |
| **1 H, ours** | **+2.8** | **+0.1** | **+55.0** | **−11.0** |
| 3 H | +6.2 | −1.2 | +56.7 | not tried |
| 10 H | +3.0 | −2.0 | +53.5 | not tried |

Only soft notes are an octave with any of them. Nothing on the maker's drawing favours a value: beside the two numbers it says nothing of the transformer, and all four of his volts are steady ones, which the coil doesn't touch. A recording of an original with its dry sound, or a meter on its transformer, would settle it.

The rest matters less, with BOOST full:

| Instead of ours | Changes |
|---|---|
| turns 1 to 1.725, as a copy's | 5 dB softer, next to no other change |
| no resistance in the coils | the strongest harmonic by up to 1.6 dB, others by up to 3 |
| 1 % of the field not shared; 300 pF across the coil | 1 dB at most |

**How loud it gets:** an ideal coil adds to the battery's swing. In ngspice the third transistor's collector goes down to −18 V on a supply of −9, and a tone at 110 Hz comes out with peaks of 11 V at BOOST 20 % and 22 V at full, from 0.1 V. The iron of a real one would probably saturate and limit that. Nothing is known to say where.

**No part of the solver is new for it.** Two coils that share all of their field are one coil and a source behind a resistance, and that source, which also draws its share from the first coil, can be written down as resistors, some of them below zero. ngspice has real coupled coils in their place, and both give the same, within 1 %.

### The older pedal

OLDER on the switch. It is the pedal that came to Tycobrahe for repair, and that Tycobrahe's own was made after: [`traced.txt`](../circuits/fuzzty75/traced.txt), from the tracing on [WC6W's page](https://qsl.net/wc6w/wc6wvint/fr411.html), drawn by hand with volts.

#### Whose it was

WC6W writes that a member of Jeff Beck's crew brought it, in a flimsy metal case with one 9 V battery, and that it went into the bin afterwards. [Others tell it otherwise](https://sites.google.com/site/davidmorrinoldsite/home/trouble/troubleeffects/roger-mayer-octavia): Roger Mayer says that it was Keith Relf's, and Tycobrahe's founder Jim Gamble that it was Noel Redding's. All take it for one of Mayer's, who made each of his a little different. The drawing names nobody. So ours is this one pedal as Tycobrahe drew it. It isn't "the" Octavia, and not Jimi Hendrix's.

#### What it has otherwise

| Part | The older one | Tycobrahe's |
|---|---|---|
| BOOST | 5 k, behind 125 µF | 1 k, behind 100 µF |
| A second way from the feedback to ground | 5 µF and 4.7 k | none |
| Behind the first base's 180 k | 16 µF | 33 µF |
| At the third emitter | 200 µF | 220 µF |
| Into the transformer | 25 µF | 33 µF |
| VOLUME | 400 k | 500 k |
| The first transistor | emitter at the 1 k, gain 8 | emitter at the 220 k, gain 12 that way round |

All the other values are the same.

**What you hear of it is BOOST.** Turned down, it leaves more ohms in the way, so the sound is amplified less and the octave is clearer. That holds for soft and medium notes; in loud ones the octave goes under in both. All the way up, the two are nearly one pedal. From ngspice, in volts of all that comes out and the octave against the note:

| BOOST | | 330 Hz, 30 mV | 330 Hz, 0.1 V | 330 Hz, 0.3 V | 1 kHz, 0.1 V |
|---|---|---|---|---|---|
| 0 | Tycobrahe's | 0.62 V, +55 dB | 1.57 V, +18 | 1.93 V, −5 | 1.49 V, +14 |
| | the older one | 0.26 V, +67 | 0.90 V, +55 | 1.71 V, +9 | 0.90 V, +43 |
| 20 % | Tycobrahe's | 1.20 V, +42 | 1.81 V, +3 | 2.07 V, −11 | 1.35 V, 0 |
| | the older one | 0.38 V, +62 | 1.29 V, +44 | 1.90 V, +2 | 1.29 V, +35 |
| 50 % | Tycobrahe's | 1.75 V, +2 | 2.06 V, −8 | 2.19 V, −13 | 1.48 V, −6 |
| | the older one | 1.11 V, +42 | 1.86 V, +3 | 2.19 V, −11 | 1.47 V, 0 |
| full | Tycobrahe's | 2.00 V, −4 | 2.14 V, −11 | 2.21 V, −13 | 1.56 V, −7 |
| | the older one | 2.10 V, −6 | 2.23 V, −12 | 2.34 V, −12 | 1.66 V, −7 |

**How clear the octave is falls fast as a note gets louder.** 330 Hz with BOOST at 20 %, the octave against the note:

| | 0.1 V | 0.15 V | 0.2 V | 0.3 V | 0.5 V | 1 V |
|---|---|---|---|---|---|---|
| Tycobrahe's | +3 dB | −3 | −7 | −11 | −12 | −10 |
| the older one | +44 | +19 | +10 | +2 | −6 | −11 |

**The +44 also needs a perfect transformer.** Its two halves are exactly alike here. With their turns 1 % apart it is +35 dB, at 3 % +28 and at 10 % +18. In all of these the octave is far louder than the note, so the other large figures say no more than that either.

**With BOOST and TONE at 0,** the manual's first setting, the older one's octave against the note:

| | 82 Hz | 110 Hz | 196 Hz | 330 Hz | 660 Hz | 1,046 Hz |
|---|---|---|---|---|---|---|
| 0.1 V | +8 dB | +14 | +43 | +48 | +45 | +55 |
| 0.2 V | +2 | +4 | +10 | +13 | +11 | +47 |
| 0.3 V | −1 | +1 | +3 | +5 | +3 | +38 |
| 0.5 V | −4 | −4 | −3 | −1 | −3 | +11 |
| 1 V | −12 | −12 | −11 | −8 | −4 | −1 |

**The levels aren't matched,** because loud notes need no matching: from BOOST at 20 % up, a note of 0.3 V is as loud from both within 1 dB. Softer ones come out of the older pedal up to 12 dB softer at the same BOOST. That is its own doing: it has more room before it clips. The plucked string and the lead guitar of the demo come out 2 dB softer where the knobs start.

#### The two readings

The tracing was read twice, the second time from pieces enlarged six times, and typed once for the plug-in and once more for ngspice. The scan is 600 pixels wide. What was in doubt:

| On the drawing | Could be | Taken | What decided |
|---|---|---|---|
| The resistor to the supply | 180 k or 190 k | 180 k | the same figure stands on the maker's drawing. 190 k changes no level by more than 0.1 dB |
| Volts behind it | −5 or −8 | −8 | the resistors give −8.15 |
| First emitter | −4.1, −4.4 or −4.9 | no help | the 1 k behind it carries hardly any current, so it has to be next to the −4.8 on its other side |
| First collector, and second base | −2.6 or −3.6, written over | −2.6 | the resistors: see below |
| Third base | −3.0, and something struck out beside it | the struck one | the same |
| Third emitter | −1.3 or −2.3, written over | −1.3 | −2.3 would be 4.9 mA through its 470 Ω, and so −3.1 at the collector, where −5.3 is written |
| The small capacitor at the first collector | 1000 pF, over something blotted out | 1 nF | Tycobrahe's has the same |
| The third collector | written over something that can't be read | −5.3 | the resistors give −5.42, and the −4.8 at the feedback goes with it |
| Which lead of the first transistor is the emitter | the upper one, to the 1 k, is thin and ends in a clear arrow. The lower one, to the 220 k, is thickened and ends in a block like an arrow | the upper one | not certain. At the other two transistors the blotted lead is the one that was replaced and the clear arrow the later one. At a gain of 8 it makes 0.5 dB at most |
| The second and third transistor's upper leads | arrows, blotted out | collectors | an open arrow is drawn at each lower lead instead. WC6W says that the changes are from measuring them |

Four of the volts are written over. In three of them both figures can be read, 1 V apart. Only the lower three go together with the other volts and the resistors:

| Volts at | The tracing | Ours | With an ordinary first transistor, gain 850 |
|---|---|---|---|
| behind the 180 k | −8 | −8.15 | −8.04 |
| the first base | −4.3 | −4.27 | −3.65 |
| behind the 1 k | −4.8 | −4.77 | −4.15 |
| the first collector | −2.6 (−3.6) | −2.64 | −2.90 |
| the third base | struck out (−3.0) | −2.07 | −2.32 |
| the third emitter | −1.3 (−2.3) | −1.40 | −1.65 |
| the third collector | −5.3 | −5.42 | −4.79 |

#### Its first transistor

**We gave it a gain of 8, which is one explanation of those volts, not the only one.** A base at −4.3 takes more current than an ordinary transistor would draw. The drawing doesn't say where it goes. These fit equally well:

| | First base | First collector | Third collector |
|---|---|---|---|
| The tracing | −4.3 | −2.6 | −5.3 |
| Gain 8, as built | −4.27 | −2.64 | −5.42 |
| Gain 850, and a leak of 300 k from base to emitter | −4.31 | −2.63 | −5.46 |
| Gain 850, and the 680 k aged to 910 k | −4.29 | −2.66 | −5.38 |
| Gain 6, and a meter of 10 MΩ that loads the base while it is read | −4.29 | −2.62 | −5.47 |

What the leaky and the aged one would sound like, against ours; the two are within 2 dB of each other:

- **BOOST up to half:** small sounds within 1.5 dB to 8 kHz. At 20 % and 0.1 V the octave of 1 kHz would be clearer, +41 to +42 dB and not +35, and a note of 330 Hz at 0.3 V about 2 dB softer.
- **BOOST full:** brighter. Small sounds are 2 to 3 dB louder at 1 kHz, 6 to 7 at 2 kHz and 10 to 12 at 3 to 4 kHz.

**Which way round it is** matters little at such a gain. Its emitter at the 1 k with a gain of 8, or at the 220 k with a gain backwards of 8, differ by 0.5 dB at most at any frequency or loudness tried. We have it as drawn.

With a gain of 850 instead, as a copy with a new transistor would have, the treble is louder with BOOST full, by 9 dB at 2 kHz and 14 at 4, and the octave is clearer: +47 dB and not +35 at 1 kHz with BOOST at 20 %.

#### What the tracing doesn't say

- **Types:** none for transistors or diodes. Ours are those that Tycobrahe then chose. The volts between base and emitter are those of silicon. A gain of 100 for the second and third takes 7 dB from small sounds with BOOST full, and with it at half or lower at most 1 dB from 100 Hz up.
- **The transformer:** no number at all. Ours is [the one guessed for Tycobrahe's](#the-transformer), and here too its inductance decides how clear the octave is. With BOOST at 20 % and 0.1 V at 330 Hz the octave is at −2 dB with 0.1 H, +7 with 0.3, +44 with 1 and +49 with 3.
- **Tapers:** the 5 k is only marked as variable. Ours are Tycobrahe's, reverse audio and audio.

No second source for this circuit was found: later drawings are of Tycobrahe's, and WC6W writes that none of them has the second way to ground. So its parts rest on one drawing.

#### The switch

Only the circuit that is heard runs. The other starts from rest, plays along unheard for 60 ms, and then the two cross over in 30 ms; so nothing clicks, and for 90 ms it costs both. A project that was saved without the switch has Tycobrahe's, which sounds as it did before, to the last bit.

### The guitar

The guitar before the pedal is [Fuzz-Da66's](fuzz-da66.md#the-guitar), now in a file of its own, [`guitar.rs`](../crates/synth-dsp/src/fx/guitar.rs), with a tone knob added: an audio pot of 250 k with 22 nF, both usual values, chosen by us. With GUITAR and TONE all the way up it changes nothing that the recording already has, within 0.01 dB.

At BOOST 20 % this pedal loads the guitar little. Compared with a source without a coil, small sounds lose 0.4 dB at 3 kHz and 3 to 4 at 4 to 8. With BOOST full the first transistor takes more: 2 dB at 1 kHz, 10 at 3 and 13 at 4. So there is no switch between LINE and PICKUP as on Fuzz-Da66. What matters here is how loud the guitar is and how dark, hence the two knobs.

## Decisions

| Question | Choice | Why |
|---|---|---|
| OCTAVE, which disconnects the second diode | added; on to begin with | builders' usual change, in both redraws' pages. It leaves only every other half of the wave, which still has some octave, 8 dB below the note |
| The pedal it was made after | a second circuit, on a switch: NEWER and OLDER. It starts with NEWER | [above](#the-older-pedal). Names of people or makers don't go on a panel, and it isn't known whose it was |
| Its loudness | not matched | [above](#what-it-has-otherwise) |
| How fine are the steps? | 4 a sample at 44.1 and 48 kHz, 2 at 88.2 and 96, 1 above | [the table below](#cost-and-folding) |
| Mono or stereo? | two circuits with the same knobs | a wide sound stays wide |
| Digital full scale is how loud? | 1 V at the jack, an assumption | as [Phase-Se68](phase-se68.md#decisions) |
| The circuit gives many volts, 12 V at the peaks of the demo's guitar with BOOST at 20 % and 18 at full | it comes out 22 dB lower | so that a loud track stays under full scale where VOLUME starts |
| The steady voltage of a folded wave | taken off, from 7 Hz down | the next unit's input capacitor does that |
| On the effects board of every synth? | no, a plug-in only | another effect [wouldn't fit](pitch-shifter.md#decisions) |

### Cost and folding

Percent of one core of an M5 Pro, in stereo, for the circuit with its change of rate, by the test `what_it_costs_at_each_rate`. The Mac was busy, so each block of 256 samples was played five times and the fastest taken:

| From a host at | | 48 kHz | 96 | 192 |
|---|---|---|---|---|
| The demo's guitar | mean, BOOST 20 % to full | 5 to 6 | 5 to 6 | 10 |
| | 99 of 100 blocks are under | 7 | 7 | 12 |
| White noise at full scale | mean, BOOST 20 % to full | 14 to 16 | 23 to 29 | 35 to 45 |
| | 99 of 100 blocks are under | 24 | 50 | 72 |

These are for the dearer of the two circuits; the older one costs the same or a little less. A guitar is within the 10 % that we aim for, and noise at full scale isn't at any rate. Noise costs more at 96 and 192 kHz because it then has sound far above hearing, which the circuit follows. It goes on for 3 s of silence, and costs next to nothing after that.

Folding is the loudest tone that isn't in the sound, against the louder of the tone and its octave. With BOOST all the way up, which is the worst:

| Steps a sample at 48 kHz | In | 442 Hz | 1.1 kHz | 3.1 kHz | 5 kHz |
|---|---|---|---|---|---|
| 2 | 0.1 V | −61 dB | −39 | −16 | −12 |
| | 1 V | −49 | −34 | −25 | −21 |
| **4** | 0.1 V | **−58** | **−52** | **−33** | **−26** |
| | 1 V | **−65** | **−47** | **−33** | **−27** |
| 8 | 0.1 V | −74 | −72 | −60 | −41 |
| | 1 V | −65 | −63 | −43 | −39 |

Each step finer costs nearly twice as much. The highest fret of a guitar is a little over 1 kHz, and up to there four steps keep what folds back 47 dB down or more. A bright synth above 3 kHz isn't clean.

### After a loud sound

The first base's large capacitor, 33 µF behind 180 k, takes some 5 s to come back from a loud note, and the next note sounds a little different until then. An effect of ours stops calculating once it is silent, which would hold that up. So this one goes on for 3 s, and after 10 s more it starts from rest.

## What was checked

By the tests in `crates/synth-dsp/src/fx/octave_tests.rs`, `scripts/octave_circuit.py` and the checks in `plugins/fuzzty75/checks.sh`:

- **ngspice,** from a netlist typed from the drawing, with coupled coils for the transformer. Small sounds before the transformer are within 0.05 dB from 30 Hz to 8 kHz at seven settings of the knobs. Fourteen tones of 10 mV to 1 V, from 110 Hz to 5 kHz: the strongest harmonic within 0.3 %, and the first six within 0.5 dB or 0.9 % of the strongest. At 5 kHz that holds at four times the rate that the effect runs at; at its own, what folds back puts harmonics up to 2 dB off.
- **A steady state is none of these:** the tones are compared 0.4 s after they begin, in both, since a loud one goes on moving the circuit for seconds.
- **Parts:** the solver's netlist and the one typed for ngspice have the same parts at the same places, but for three resistors of 1 GΩ that the solver needs. There the transformer is written as resistors in both; with coupled coils in its place ngspice gives the same within 1 %.
- **The older pedal** passes the same tests: small sounds are within 0.06 dB of ngspice up to 8 kHz, which has its parts typed once more from the scan, and the strongest harmonic within 0.5 %. What folds back at 1.1 kHz is 43 dB down or more, against 47 for Tycobrahe's.
- **Before and after the switch came:** NEWER was compared with the effect as it was before, with noise, tones, rests and all knobs moving, at 44.1, 48, 96 and 192 kHz. Every sample is the same to the last bit. A test keeps it so, and a project saved before the switch loads as NEWER.
- **The octave:** with BOOST at 0 and a tone of 0.1 V it is 9 dB over the note at 196 Hz and 15 to 18 from 330 Hz to 1.3 kHz. With OCTAVE off it is 8 dB under it.
- **The guitar's jack** with nothing in it gives back what came in, within 0.01 dB from 30 Hz to 12 kHz.
- **Knobs** make no sound by themselves, and don't click when a host moves them in steps of 512 samples.
- **Rates** from 44.1 to 192 kHz: the octave is as loud within 0.1 dB.
- **What could throw it off:** noise ten times over full scale with the knobs jumping. Every sample was solved, and it came back to rest.
- **A microvolt** more or less at the input changes a clipped tone by less than 1 mV, of some 3 V.
- **Tail:** 3 s are reported; it is silent within one.

## Recordings

None of an original was found that may be used and says what went in, so nothing here compares ours with a real one: it agrees with the drawing and with ngspice, and no more is claimed. Looked at on 1 January 2027: Wikimedia Commons has fifteen recordings by Skimel, CC BY-SA 4.0, fourteen of them through a copy of the Roger Mayer Octavia, the Firetone by BO Effects, and one that names only a clone; and one recording of another copy, by TheVibratory, CC BY 3.0. [One of them](https://commons.wikimedia.org/wiki/File:Octavia_through_bluesbreaker_sim_(Zoom_G3)_drive_at_0.25.ogg) has the guitar without it and then with it, through a simulated amplifier. None has the dry sound beside it that could be lined up with it. They weren't measured.

Nobody has heard ours against a real one or tried it in Logic.

## For the next one

- **The Foxx Tone Machine,** of [1971](https://www.guitarplayer.com/gear/the-foxx-tone-machine-was-the-fuzz-of-choice-for-peter-frampton-billy-gibbons-and-adrian-belew): the two redraws are there, with a copy's voltages in the [instructions](https://generalguitargadgets.com/pdf/ggg_ftm_instruct.pdf). Four NPN transistors and four germanium diodes, nothing that we lack.
- **A transformer** is `transformer` in `octave_circuit.rs`. It works for coils that share all of their field and a core that doesn't saturate; an output or a line transformer needs more.
