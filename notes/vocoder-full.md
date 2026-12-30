# Talk-E76: a vocoder based on the full-size EMS Vocoder

For whoever changes it. [Interactive diagram](vocoder-full-flow.html) of the signal's path (download it and open it in a browser). How to
play it is in [its manual](../plugins/talke76/README.md). What a vocoder is, and why there are two Audio Units in one bundle, is in
[Talk-E77's note](vocoder.md#shape-two-audio-units-in-one-bundle): here they are **Talk-E76** (`aumf Tk76`) and **Talk-E76 Insert** (`aufx Ti76`).

EMS sold this machine from 1976 as "the EMS Vocoder"; it is known as the 5000, next to the smaller 2000. No circuit diagram or service manual was found. So every part below
says where it comes from: the maker's figures, the panel of a real unit, the 2000's circuit, or us.

## Sources

| Short name | Source |
|---|---|
| Brochure | EMS's sales brochure, 1976. [Text copy](https://www.synthforbreakfast.nl/ems-vocoder-brochure/). Page numbers are the printed original's |
| Film | [EMS Vocoder 5000 Repair](https://www.youtube.com/watch?v=5aARpl_RzgM), Really Nice Audio: the front, the back and the card frame of unit 8. No filter, follower or shifter card is taken out |
| Review | R. Condron and M. Ford, [Studio Sound, July 1977](https://www.worldradiohistory.com/Archive-All-Audio/Archive-Studio-Sound/70s/Studio-Sound-1977-07.pdf), pp. 96 to 98: measurements of a prototype |
| Demo tape | [EMS's list of what is on its demonstration tape](http://web.archive.org/web/20110528053514/http://www.strings.ph.qmw.ac.uk:80/~thomas/synthdiy/EMS%20VOCODER%205000.htm), 14 Oct 1976 |
| 2000 manual | [Vocoder 2000 service manual](https://archive.org/details/ems_VOCODER-2000_SERVICE_MANUAL), May 1977 |

## Specified: the maker's figures and the real panel

| What | Figure | Source | Ours, measured |
|---|---|---|---|
| Bands | 22: a low-pass, 20 band-passes, a high-pass | Brochure p. 4 | the same |
| Centres | 205 Hz to 7888 Hz, about a quarter of an octave apart | Brochure p. 4; the 19th, 6519 Hz, is missing there and is read from the front in the film | within 0.5 % |
| At the neighbour's centre | 16 dB down | Brochure p. 4 | 14.9 to 16.1 dB |
| Slope | 24 dB an octave | Brochure p. 4 | 23.5 to 25.4 dB |
| Tolerance of a centre | 3 % | Brochure p. 4 | BANDS at WITHIN 3 %, one fixed draw |
| All bands open | no figure | | level within 1.9 dB from 260 Hz to 6.2 kHz, 3.7 dB from 60 Hz to 14 kHz; 11.4 dB from 260 Hz to 7.5 kHz with WITHIN 3 % |
| Leakage past the bands | speech 50 dB down, excitation 60 dB, both 70 dB with the squelch | Brochure p. 4 | the same, set as levels |
| Pitch extractor | 50 to 1000 Hz, after a low-pass of 100 to 1000 Hz that QUALITY sets | Brochure p. 4; which end is which, film | within 5 cents over that range for a steady buzz, with the low-pass at 1.4 times its pitch; on the test voice, as the plug-in opens, 5 % of the time it reads more than 0.7 octave from the voice's middle |
| Full PITCH knob | 2.2 octaves for each octave of the voice: 1.1 V against 0.5 V an octave | Brochure p. 4 | the same |
| Shifter | 0.05 Hz to 1 kHz, up and down at once, with a place switch A to D | Brochure pp. 2 to 4, film | 0 to 1 kHz; see [the shifter](#the-shifter) |
| The shifter's carrier | under -60 dB | Brochure p. 4 | -155 dB |
| Oscillators | 1 Hz to 10 kHz, ramp and square, PITCH from -5 to +5 | film | the same |
| Meters | three peak programme meters, 1 to 7; 10 ms up, 2.5 s down | film; Review | the same |
| Gates | V, off and on; V, on and UV; on, off and UV | film | the same |
| Patchboard | 22 by 22, many pins | Brochure p. 2 | the same |
| Level knobs | 22, which also make a quarter-octave equaliser | Brochure p. 2 | the same, with a switch in place of the socket on the back |

The review's prototype had notches of 5 to 25 dB between its bands from 1.6 to 8 kHz with all of them open. The bands here add up flatter than that, and WITHIN 3 % makes some of
those notches. Which is closer to a unit as sold isn't known.

## Borrowed from the Vocoder 2000

- **Lift of the treble** by 20 dB before both banks, and its removal after them.
- **Followers:** a full-wave rectifier and a smoothing filter, slower for low bands. The time to halfway is 50 ms at 205 Hz and 2 ms at 7.9 kHz.
- **Slew and freeze:** a current-limited stage for each band.
- **Voiced or unvoiced:** the low bands against the high ones, with a memory for the last decision. The bands nearest in frequency to the 2000's are compared.

## Ours

- **How the filters are built:** four equal sections of two poles with a Q of 3.13. It gives the brochure's figures; other alignments would too.
- **The corners** of the lowest band (176 Hz) and the highest (9.5 kHz) and the resonances of both, chosen for the flattest sum with their neighbours.
- **All bands the same way up.** The 2000 and EMS's octave filter bank of 1971 turn every other band over; with these filters the sum is flatter without.
- **Pins in one column add up.** The brochure allows several pins, and doesn't say what they do together.
- **The balance of the bands:** higher bands are turned down by 3 dB an octave, and the highest by 6 dB more, so that the test voice comes out about as bright as it went in.
- **The threshold** between voiced and unvoiced, set on the test voice.
- **The shifter's method,** the range of its squelch, and a 12 ms fade when it is moved.
- **How the pitch extractor counts** cycles, and QUALITY at 150 Hz as the plug-in opens, which suits a low voice.
- **COLOUR:** one pole down from 100 Hz to 16 kHz. The brochure says a low-pass of low Q, which may have two.
- **The levels** of the oscillators, the noise and the vocoder, the knobs' law, and 4 on a meter at 18 dB below full scale.
- **Keys:** eight notes at once, KEYS or DRONE for each oscillator, bend and glide. KEY SPREAD is the original's PITCH SPREAD with a range of our own.
- **The mod wheel** in place of the external control voltages: up to two octaves up for an oscillator or the shift, and SLEW down to a freeze.
- **Excitation B is the voice.** The original has two inputs for other sounds; an Audio Unit in Logic has one side chain.
- **SPEECH PATH:** the equaliser goes into the mixer; the original has a socket for it.
- **Left out:** the spectrum display, the sockets and voltage inputs, and the pitch extractor's own output with its scaling.

## The shifter

`synth_dsp::freq_shift` turns the sound by a quarter of a cycle against itself with two chains of all-pass filters, and multiplies both by a sine and a cosine. The sum is the
shift down and the difference the shift up. Measured from 20 Hz to 20 kHz, with shifts of 7, 100 and 1000 Hz at 44.1, 48 and 96 kHz:

| What should not be there | At most |
|---|---|
| the other side: the shift down in the output for up | -92 dB |
| the sound itself, not shifted | -92 dB |
| the carrier | -155 dB |

The brochure gives a figure only for the carrier, under -60 dB. An analogue shifter of 1976 would let more of the first two through.

## Checks

- **Intelligibility:** how well the rise and fall of each band survives, with [the measure and the voice of Talk-E77](vocoder.md#checks), in its 16 bands. 1 is the same.

  | Excitation | Talk-E76 | Talk-E77 |
  |---|---|---|
  | chord of ramps (Talk-E77: saws) | 0.95 | 0.96 |
  | chord of squares (Talk-E77: pulses) | 0.95 | 0.95 |
  | noise | 0.97 | 0.97 |
  | one low note | 0.83 | 0.87 |

  Narrower bands ring for longer, and with one low note some of them have no harmonic to open. Nobody has listened to it yet.
- **Tests:** the filters against the brochure, followers, pitch reader, shifter, pins, the shifter's four places, block sizes, clicks, extreme settings, and no allocation while it plays.
- **Not tried:** Logic, MainStage, and a comparison with a real unit.
