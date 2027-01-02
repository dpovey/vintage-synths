# Circuit synths to build next

Build the **Roland CR-78** first, then the **Vox Continental**, then the **Oberheim SEM**. All three have readable drawings made of transistors, op-amps and chips whose
insides are published. The CR-78 has the best licensed recordings, the Vox would be our first organ, and the SEM has the least to go wrong.

From a search for drawings and recordings on 1 January 2027. The Vox Continental is being built, and the SEM is: [Mono-Ob74](mono-ob74.md). "Seen" means the document was opened and is what it says; "listed" means a
catalogue or search names it. "Values read" means samples of the drawing were readable at the resolution offered, not that every value was checked. "Size" compares the rows with each other.
No recording has been listened to or compared.

## The order

| | Based on | Why | Manuals | To compare with | Size | Main risk |
|---|---|---|---|---|---|---|
| built | Roland CR-78 (1978): [Drum-R78](drum-r78.md) | coil and transistor percussion unlike our other drum machines | [service notes](https://archive.org/details/Roland_CR-78_service_notes_alt), seen, values read | [10 single hits](https://freesound.org/people/wikter/packs/40417/), CC0 | S-M | the coils' losses aren't given |
| 2 | Vox Continental V301H (1960s) | no organ of any kind is built | [three schematic sheets](https://combo-organ.com/Schematics/VoxContinentalV301H.zip), seen, values read | none found | S-M | nothing to compare with |
| 3 | Oberheim SEM 1A (1974) | a short, complete voice with a filter we only have as a formula | [schematics](https://archive.org/details/Oberheim_SEM_1A_Schematics), seen, values read | practically none | S | sounds close to what that formula already gives |
| built | Korg Mini Pops 7 (1966): [Drum-K66](drum-k66.md) | a complete all-transistor rhythm box on one sheet | [MP-7 circuit diagram](https://electro-music.com/forum/topic-35600.html), seen, values read | KB6's set of one unit, no licence: for measuring only | S-M | how long its coils ring is fitted to that recording |
| 5 | ARP 2600 (1971) | the best-known semi-modular not yet here | [service notes](https://archive.org/details/synthmanual-arp-2600-2606-service-notes) and [module circuits](https://till.com/arptech/modmain.htm), seen, values read | [a few clips](https://freesound.org/people/cms4f/packs/7629/), CC0 | L | several revisions with different circuits |
| built | Roland TR-606 (1981): [Drum-R81](drum-r81.md) | cheap, with sharp 600 dpi drawings | [service notes](https://archive.org/details/roland-tr-606-service-notes-jan.-6-1982-600-dpi), seen, values read | [one unit, sampled](https://aminet.net/package/mods/smpl/tr-606), no licence stated: for measuring only | S | how much a tick of the clock shortens the open hi-hat is calculated, and may be off by a factor of two |

## Later

| | Based on | Why | Size | Main risk |
|---|---|---|---|---|
| 7 | Moog Taurus I or Prodigy | a Moog ladder solved from its parts; the Taurus adds bass pedals | S-M | close to Mono-M70 by ear |
| 8 | EDP Gnat (or Wasp) | a filter made from logic inverters | M | needs a new transistor model in the solver |
| 9 | Boss DR-110 | a small analogue drum machine with shift-register noise | S | few people ask for it |
| 10 | Farfisa Combo Compact | a second organ, after the Vox | M | coils, and some sheets scanned at 72 dpi |
| 11 | Buchla 292 low-pass gate, as a module or effect | the Buchla "pluck", reusing the light-sensor model | S | only one board of an instrument |

## 1. Roland CR-78

| Voice | Circuit |
|---|---|
| Bass drum, low conga, low and high bongo | one-transistor phase-shift oscillator each (Q501–Q504), pitch and decay trimmers, struck through a diode |
| Claves, rim shot | coil-and-capacitor tanks (L1, L2) |
| Snare | transistor phase-shift body (Q505) plus a noise path (Q506, Q514) |
| Cymbal | gated noise into a 45 mH coil stage (L3, Q507) |
| Hi-hat, maracas | noise with diode and RC envelopes (Q515–Q517) |
| Guiro | two-transistor multivibrator (Q520, Q521) into a coil stage (L4, Q508) |
| Tambourine | Q522–Q524, coil L5, Q509 |
| Metallic beat | three oscillators of logic inverters gated into a coil (L6, Q510) |
| Cowbell | two phase-shift oscillators (Q529, Q530) into Q511 and coil L7 |
| Noise and output | selected 2SC828 (Q533) and Q525 with four feed trimmers; BA662B amplifier for fade; µPC4558 |

- **Chips:** BA662B, µPC4558, MC14069. The processor (µPD8048C) and its ROM only hold the patterns, so we write our own.
- **Sources:** Roland's 1979 service notes, 17 pages at 400 dpi. The voice board is page 13 (VG-11A). Page 15 gives frequency, decay and level for each voice, for
  example bass drum 62.5 Hz and 100 ms, snare body 340 Hz, claves 2630 Hz, cowbell 800 and 555 Hz, metallic beat 6170, 5620 and 4080 Hz.
- **Recordings:** the CC0 hits cover bass drum, snare, rim shot, hi-hat, cymbal, maracas, claves, both bongos and low conga; not cowbell, tambourine, guiro or
  metallic beat. A [second CC0 pack](https://freesound.org/people/oceansonmars/packs/39611/) has loops and hits, with no capture method stated.
- **Used by:** Phil Collins ("In the Air Tonight") and Blondie ("Heart of Glass") ([Wikipedia](https://en.wikipedia.org/wiki/Roland_CR-78)).
- **Reuse:** the frame of Drum-K79 and Drum-R80, `Circuit::inductor` from the wah, the BA662 handling from Bass-R81.
- **Check first:** which voice board the recorded unit has (serials from 780700 use VG-11A or VG-11); the drawing's hand alterations (C513, R521, R581).
- **Main risk:** the coils' series resistance sets how long claves, rim shot and cymbal ring. The notes give inductances for some and no resistance, so they would be
  fitted to the recordings.

## 2. Vox Continental V301H

| Stage | Circuit |
|---|---|
| Tone generators, 12 cards | per note of the octave: a master oscillator (Q1, Q2, tapped coil L1) and six transistor flip-flop dividers (Q3–Q14) |
| Drawbars | resistor ladders into 16′, 8′, 4′ and mixture lines |
| Tone and output | preamp (Q18), sine and sawtooth tone filters, preamp (Q19), swell pedal |
| Vibrato | phase-shift oscillator (Q17) with a follower (Q16), rate trimmed by R28 |

- **Chips:** none. The transistors are given by the organ maker's part numbers, so their types need identifying.
- **Sources:** three sheets from the Thomas Organ service manual, about 2000 × 3000 pixels each.
- **Recordings:** none found on Freesound or Wikimedia Commons under a usable licence.
- **Used by:** the Animals ("The House of the Rising Sun", Alan Price) and the Doors ("Light My Fire") ([Wikipedia](https://en.wikipedia.org/wiki/Vox_Continental)).
- **Reuse:** String-A74's divide-down layout and keying of many notes from one set of oscillators; the transistor stages of Drum-K79 and Drum-R80.
- **Check first:** the key contacts and bus wiring, which these sheets don't show; whether the British (JMI) version differs; the unit of L1's values.
- **Main risk:** without a recording, only ngspice can say we have it right. The 84 oscillator and divider stages are unlikely to fit in real time, so expect to solve
  one card and play its waveforms from that.

## 3. Oberheim SEM 1A

| Stage | Circuit |
|---|---|
| Oscillators 1 and 2 | exponential pair in a CA3086, 741 and 301A op-amps, field-effect-transistor (FET) followers, sync, sawtooth and pulse with width modulation |
| Filter | 301A summer and two CA3080 integrators with FET followers (300 pF); high-pass, band-pass and low-pass, resonance limited by diodes; notch knob on the output sheet |
| Amplifier | CA3080 |
| Envelopes (2) and LFO | discrete transistors; 741s and a CA3080 |

- **Chips:** CA3086, CA3080, 741, 301A, all published.
- **Sources:** 8 sheets at 100 to 350 dpi, with a notes page naming the transistors (2N5172, 2N3905, 2N4302) and diodes (1N4148).
- **Recordings:** one [CC0 clip](https://freesound.org/people/takecha/sounds/523842/) with no word on its source.
- **Used by:** Jan Hammer, Joe Zawinul and John Carpenter ([Vintage Synth Explorer](https://www.vintagesynth.com/oberheim/sem)). Oberheim's Four Voice and Eight Voice are
  several SEMs ([Wikipedia](https://en.wikipedia.org/wiki/Oberheim_Electronics)), so a polyphonic version can follow.
- **Reuse:** the way Twin-Y77 and Octa-Ob80 present their multimode filter; the solver's op-amps and pairs.
- **Check first:** whether a perfect follower is good enough for the FETs. The solver has a model of them (`Circuit::p_channel`, `n_channel`); Octa-R81 already treats its FET as perfect.
- **Main risk:** nothing to compare with, and the difference from the formula filter may be too small to hear.

## 4. Korg Mini Pops 7

| Voice (label on the drawing) | Circuit |
|---|---|
| Bass drum (BD in, BT out) | ringing stage at 65 Hz |
| CB, CO, SB, LB, CL, RS | ringing stages at 860, 195, 600, 400, 2200 and 860 Hz; CB also has a 4600 Hz coil tank |
| Cymbal 1 and 2 (out at CT) | gated noise into a 5600 Hz coil tank |
| Hi-hat, snare 1 and 2, tambourine (TAM) | gated noise stages, the snares with 5500 Hz tanks and the tambourine with a 4600 Hz one |
| Guiro (GUI) | 65 Hz relaxation oscillator striking a 4100 Hz coil tank |
| Quijada (QUI) | 25 Hz multivibrator and gate into a 2700 Hz coil tank |
| Noise and output | one-transistor noise source; two-transistor preamp |

- **Chips:** none. Transistors (2SA564, 2SC644, 2SC828), diodes and coils (100 mH to 4 H). The same sheet holds the rhythm patterns as a diode matrix; we write our own.
- **Sources:** a 2218 × 3128 scan of Korg's over-all diagram, posted in a forum. It marks the frequencies above and sketches the waveforms. Korg's service manual for
  the [Mini Pops 120](https://archive.org/details/Korg_SR-120_Service_Manual) (sold as Univox SR-120) is also seen, but harder to read.
- **Recordings:** [KB6's set "Korg MP-7"](http://samples.kb6.de/downloads_en.php) of one unit, without a licence, so for measuring only. A [CC0 set](https://freesound.org/people/schafferdavid/packs/16510/) is of a Mini Pops 45. A Freesound pack named "Mini Pops 7" is
  synthesised, not recorded.
- **Used by:** Jean-Michel Jarre (*Oxygène*), Aphex Twin, Echo and the Bunnymen used Mini Pops machines ([Wikipedia](https://en.wikipedia.org/wiki/Korg_Mini_Pops)).
- **Reuse:** Drum-K79's frame, `Circuit::inductor`.
- **Check first:** what the short labels stand for, and whether the Univox machines sold under other names use these voices.
- **Main risk:** coil losses again, this time with nothing to fit them to.

## 5. ARP 2600

| Part | Circuit |
|---|---|
| 3 oscillators | 4027 module, around a CA3086 |
| Filter | 4012 transistor ladder; later units 4072 |
| Amplifier, ring modulator, noise | modules 4019, 4014, 4022 |
| Panel | envelopes, sample and hold, lag, inverters (LM301), preamp and envelope follower, spring reverb |

- **Chips:** CA3086 and LM301. The modules were potted, but their circuits are published.
- **Sources:** 53 pages of service notes at 150 dpi, readable where checked, and ARP or redrawn circuits for the modules.
- **Recordings:** the CC0 clips say they were recorded from a 2600; [one more](https://freesound.org/people/jonopodmore/sounds/70145/) (CC BY 4.0) doesn't describe its source.
- **Used by:** Pete Townshend, Stevie Wonder, Joe Zawinul, Herbie Hancock, and the voice of R2-D2 ([Wikipedia](https://en.wikipedia.org/wiki/ARP_2600)).
- **Reuse:** Duo-A78 (same maker), the ladders and ring modulators of Desk-E71 and Grid-E71, Mono-K78's patch cables, the springs written for Wire-Om75.
- **Check first:** which revision to build (4012 or 4072 filter, 4027 or 4027-1 oscillator).
- **Main risk:** size. It is many boards and a large panel, and the revisions sound different.

## 6. Roland TR-606

| Voice | Circuit |
|---|---|
| Bass drum | op-amp bridged-T ringing stage |
| Snare | ringing stage plus noise |
| Low and high tom | ringing stages on a sub board |
| Cymbal, open and closed hi-hat | six Schmitt-trigger square oscillators into filters and swing-type amplifiers |

- **Chips:** NJM2904 and 4558 op-amps, HD14584B and other 4000-series logic, µPD650C processor (patterns only). No custom sound chips.
- **Sources:** 8 pages at 600 dpi.
- **Recordings:** one unit sampled in 1998 through an Akai S3000XL, author and licence not stated. A Freesound CC0 pack is of a modified unit, so don't use it.
- **Used by:** OMD, the Sisters of Mercy, Aphex Twin, Nine Inch Nails ([Wikipedia](https://en.wikipedia.org/wiki/Roland_TR-606)).
- **Reuse:** Drum-R80's metal oscillators and most of its plug-in.
- **Check first:** whether the hi-hats differ enough from Drum-R80's to be worth a second machine.
- **Main risk:** it sounds close to what we have.

## Also looked at

### Drawings and chips

| Machine | Document | State and legibility | Chips in the way | Shares with |
|---|---|---|---|---|
| Moog Taurus I | [schematics](https://archive.org/details/moog_Moog_Taurus_Model_205A_Schematic_1_of_2_11_x_17), [sheet 2](https://archive.org/details/moog_Moog_Taurus_Model_205A_Schematic_2_of_2_8.5_x_11) | seen, 600 dpi, values read | none custom: 741, 1458, CA3080, SG3821, 4016, logic dividers | Mono-M70 |
| Moog Prodigy | [service notes](https://archive.org/details/synthmanual-moog-prodigy-service-notes) | seen, 300 dpi with test voltages, values read | none custom: CA3046, CA3080, LF353, 4000 series | Mono-M70 |
| Moog Rogue, Source | [Rogue](https://archive.org/details/synthmanual-moog-rogue-service-notes), [Source](https://archive.org/details/Moog_Source_Service_Manual) | seen; legibility not checked | not checked; the Source is computer-controlled | Mono-M70 |
| EDP Gnat | [reverse-engineered schematics](https://www.timstinchcombe.co.uk/index.php?pge=gnat) | seen, hand-drawn, values read | CD4069 inverters used as amplifiers need a MOSFET model; CA3080, LM3900 | none |
| EDP Wasp | original scans at synthdiy.com, [a filter clone](https://www.schmitzbits.de/wasp.html) | listed | as the Gnat | Gnat |
| Boss DR-110 | [service manual](https://el34world.com/charts/Schematics/files/Roland/Roland_boss_dr_110_service_manual_vintage_.pdf) | seen, voice board values read | none custom: NJM4558, 4000 series, HD14006 noise register | Drum-R80 |
| Farfisa Combo Compact | [service manual](https://archive.org/details/farfisa-combo-compact-sm) | seen; generator sheet readable, some sheets 72 dpi | none found; coils | Vox Continental |
| Buchla 292 | [B2920C drawing](http://fluxmonkey.com/historicBuchla/292-lopassgate.htm) | seen, readable | light-dependent resistors (vactrols), LF13331 switches, op-amps | light-sensor model |
| Buchla 208 Music Easel | manual and [adaptation pages](https://lanterman.ece.gatech.edu/buchla/boards/mea_timbre) | listed; original schematics not found | unknown | 292 |
| Serge | none found | listed | unknown | unknown |
| Simmons SDS-V | [maker's drawings](https://archive.org/details/simmons-sds-v-schematics-assort) | seen; **values not given**, only part numbers. A [clone's parts list](https://syntherjack.net/sdsv-voice-board/) reads values from photos and says the drawings have errors | SSM2044 filter; hi-hat and cymbal are sampled EPROMs | CA3080 |
| Roland SH-2 | [service notes](https://archive.org/details/roland_SH-2_SERVICE_NOTES) | seen, 400 dpi | none custom: BA662A, µA726, TL082, 4558 | Mono-R82 |
| Roland SH-09 | [service notes](https://archive.org/details/roland_SH-09_SERVICE_NOTES) | seen, 400 dpi; legibility not checked | none custom: BA662A, µA726, TL082, µPC4558 | Mono-R82 |
| Roland SH-5 | [service notes](https://archive.org/details/roland_SH-5_SERVICE_NOTES) | seen, 400 dpi; legibility not checked | not checked | Mono-R82 |
| Roland System-100 (101) | [service notes](https://archive.org/details/synthmanual-roland-system-100-model-101-service-notes) | seen; legibility not checked. The 102 wasn't opened | not checked | Mono-R82 |
| Korg MS-10 | [schematics](https://archive.org/details/JL11278) | seen, values read | as the MS-20 | a subset of Mono-K78 |
| Korg MS-50 | [schematics](https://archive.org/details/JL11277) | seen; legibility not checked | not checked | Mono-K78 |
| Korg 700S | [manual](https://archive.org/details/JL11253) | seen; only an add-on board's circuit, **main circuit missing** | Keio's own chips | none |
| Korg Monotron | [Korg's schematics](https://www.korg.com/us/support/download/others/0/109/1922/) | listed; behind a licence (personal, non-commercial) that wasn't accepted | none | MS-20 filter, already built |
| Korg Volca | none found | listed | unknown | unknown |
| ARP Axxe, Solus | [Axxe](https://archive.org/details/arpaxxeservice), [Solus](https://archive.org/details/arp-solus-service-manual) | seen; legibility not checked | not checked | Duo-A78 |
| Yamaha CS-5, CS-15 | CS-5 service manual, [CS-15 service manual](https://archive.org/details/synthmanual-yamaha-cs-15-service-notes) | seen | **excluded:** Yamaha's own IG00153 oscillator and IG00150 LFO, and in the CS-15 IG00156 filter and IG00151 amplifier; insides not published | none |
| Yamaha CS-10 | none found | listed | **excluded:** a [clone maker lists it](https://synthanatomy.com/2026/08/pilve-ig00156ap-is-a-new-yamaha-cs-80-vcf-chip-clone.html) among users of Yamaha's IG00156 filter | none |
| Hohner Clavinet D6 | [redrawn schematic](https://chicagoelectricpiano.com/hohner/clavinet-schematic-wiring/) | seen, values read | none, but the sound is strings and pickups: needs a string model | wah |
| Hohner Pianet T | [service manual](https://archive.org/details/sm_Hohner_Pianet_T_Service_manual) | seen; pickups only | no circuit to build: needs a reed model | none |
| Maestro Rhythm King | none found | listed | unknown | Drum-K79 |
| Ace Tone Rhythm Ace FR-2L | [service manual](https://archive.org/details/RhythmAceFR2LServiceManual) | seen, 72 dpi; legibility not checked | not checked | Drum-K79 |
| Univox SR-55, SR-95 | none found (the archived "SR-55" item is a text file) | listed | unknown | Mini Pops 7 |
| Synare 3 | [repair manual](https://archive.org/details/sm_synare_3_service_manual_854) | seen; **partial circuits only** | not checked | Drum-R80 |
| Roland RS-202 | [service notes](https://archive.org/details/Roland_RS-202_Service_Notes) | seen; legibility not checked | not checked | String-A74 |
| Polymoog | manuals | listed | Moog's custom chips | none |
| Crumar and Logan strings | only Crumar Trilogy and Logan Vocalsynth drawings | listed | unknown | String-A74 |

### Recordings, users, size and risk

"None found" means a Freesound search turned up nothing clearly of that unit. "Not looked up" and "none found" under users mean no sourced line is offered.

| Machine | Recordings and licence | Who used it | Size | Main risk |
|---|---|---|---|---|
| Moog Taurus I | [one note](https://freesound.org/people/ao_ks/sounds/11524/), Sampling+, unit not verified | Genesis, Yes, Rush, the Police ([W](https://en.wikipedia.org/wiki/Moog_Taurus)) | S-M | close to Mono-M70 |
| Moog Prodigy | none found | Howard Jones, Depeche Mode ([W](https://en.wikipedia.org/wiki/Moog_Prodigy)) | S | close to Mono-M70 |
| Moog Rogue | none checked | none found | S | a smaller Prodigy |
| Moog Source | none found | New Order ("Blue Monday"), Devo ([W](https://en.wikipedia.org/wiki/Moog_Source)) | M | computer control to imitate |
| EDP Gnat, Wasp | none found | Wasp: Dave Stewart of Eurythmics ([W](https://en.wikipedia.org/wiki/EDP_Wasp)) | M | the inverter model |
| Boss DR-110 | [16 preset rhythms](https://archive.org/details/Boss_DR-110_Rhythms), marked public domain by the uploader | none found | S | little demand |
| Farfisa Compact | none found | Sam the Sham, Pink Floyd ([W](https://en.wikipedia.org/wiki/Farfisa)) | M | scan quality |
| Buchla 292, 208 | none found | Morton Subotnick used Buchla systems ([W](https://en.wikipedia.org/wiki/Buchla_Electronic_Musical_Instruments)) | S (292), L (208) | 208 drawings missing |
| Serge | none found | Malcolm Cecil, Richie Hawtin ([W](https://en.wikipedia.org/wiki/Serge_synthesizer)) | L | no drawings |
| Simmons SDS-V | [kick and snare](https://freesound.org/search/?q=JWSDS), CC0, model not stated | Richard James Burgess of Landscape ([W](https://en.wikipedia.org/wiki/Simmons_SDSV)) | M | missing values |
| Roland SH-2 | [patch samples](https://freesound.org/people/modularsamples/packs/17596/), CC0 | none found | S | close to Mono-R82 |
| Roland SH-09 | none found | none found | S | close to Mono-R82 |
| Roland SH-5 | [one note](https://freesound.org/people/LincolnLog/sounds/35457/), Sampling+ | none found | M | close to Mono-R82 |
| Roland System-100 | [101 test](https://freesound.org/people/ZzoundPi/sounds/587908/), CC0 | the Human League, Daniel Miller ([W](https://en.wikipedia.org/wiki/Roland_System_100)) | M | several units make the system |
| Korg MS-10 | [percussion clip](https://freesound.org/people/lagezon/sounds/128667/), CC BY 4.0 | none found | S | nothing new after Mono-K78 |
| Korg MS-50 | [noise](https://freesound.org/people/andreas/sounds/101196/), licence not checked | none found | S | modules, not an instrument |
| Korg 700S, Monotron, Volca | none found | not looked up | S | no usable drawing |
| ARP Axxe, Solus | none found | none found | S | close to Duo-A78 |
| Yamaha CS-5, CS-10, CS-15 | none found for these models | CS-15: Marillion ([W](https://en.wikipedia.org/wiki/Yamaha_CS-15)) | S-M | custom chips |
| Clavinet D6 | a Wikimedia Commons clip, listed | "Superstition" ([W](https://en.wikipedia.org/wiki/Clavinet)) | L | the string model |
| Pianet T | not looked up | the Pianet family: the Beatles, the Zombies ([W](https://en.wikipedia.org/wiki/Hohner_Pianet)) | L | the reed model |
| Maestro Rhythm King | samples marked public domain in [oramics/sampled](https://github.com/oramics/sampled), origin unverified | Sly Stone ([Reverb](https://reverb.com/news/gear-tribute-the-maestro-rhythm-king-mrk2-sly-stones-favorite-drum-machine), title only) | S | no drawing |
| Rhythm Ace | [one beat](https://freesound.org/people/druidbloke/sounds/666732/), CC0, model not stated | none found | S | scan quality |
| Univox SR-55, SR-95 | not looked up | not looked up | S | no drawing |
| Synare 3 | [clips](https://freesound.org/people/Saltbearer/sounds/476004/), CC0, model not stated | none found | S | partial circuits |
| Roland RS-202 | none found | not looked up | M | close to String-A74 |
| Polymoog, Crumar, Logan | not looked up | Polymoog: Gary Numan ([W](https://en.wikipedia.org/wiki/Polymoog)) | L | custom chips or no drawing |

Findings F-1220 to F-1225 in [the register](findings.md) are from this search.
