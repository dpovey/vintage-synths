# Effects to build next

A list for whoever picks the next effect plug-in: pedals and studio units, from a search for schematics, manuals and recordings on 30 December 2026. The aim is to build them all, in time.
The first has a [design](phase-se68.md); no code is written. "Size" compares the rows with each other.

"Seen" means that we opened the document and it is what it says. "Listed" means that a search or a catalogue names it. Who used what is from the page linked there, or from memory where it says so: check it before a manual repeats it.

## The order

| | Based on | Why now | Size | Main risk |
|---|---|---|---|---|
| 1 | Shin-ei Uni-Vibe | the best described pedal: circuit, values and one unit's measured light sensors | S-M | the lamp and sensors have to be fitted to one table and one plot |
| 2 | Teletronix LA-2A | about 20 hours of a real unit, dry and compressed, free to use; its light sensor builds on the first | S-M | the slow end of the release depends on what came before |
| 3 | Maestro FSH-1 and Musitronics Mu-Tron III | two filters that move by themselves; suit synths as much as guitars | S each | the Mu-Tron's light sensor has no measurements |
| 4 | Shin-ei FY-2 | our first fuzz, and the smallest circuit here | S | a clipper needs care against aliasing |
| 5 | Roland RE-201 | the tape echo that dub is known for (from memory); its loop then serves the Echoplex and the Echorec | L | tape, motor, three heads and a spring in one |
| 6 | Pultec EQP-1A | boosts and cuts the same bass at once; a passive network we can calculate from its parts | M | its valves and transformers are most of the colour, and least described |
| 7 | UREI 1176LN, then Fairchild 670 | the fast compressor and the valve one | M, L | no recordings we may use found |

After these, take the lists below in any order.

## What gives colour

An EQ's curve alone is no reason to copy hardware: a digital filter can have the same one. What an ordinary digital effect lacks is what changes with the sound:

- **Timing that depends on the past:** a light sensor that lets go slower after a long loud passage (LA-2A), a lamp that can't keep up (Uni-Vibe).
- **Curves that depend on level:** diodes, transistors, valves, and transformers that give way in the bass first.
- **Things that never repeat exactly:** tape speed, a motor, a noisy bucket-brigade chip.

A good model has all of this. In the [Uni-Vibe paper's](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf) listening tests, 20 people rated the authors' model nearer to the measured pedal than two
hardware clones, and nearer than a second original, which the authors suspect was out of order. One other digital copy beat it, in one of three passages. So a model can come nearer to a unit than other hardware does. The LA-2A's
[manual](https://tile.loc.gov/storage-services/master/mbrs/recording_preservation/manuals/Teletronix%20Model%20LA-2A%20Leveling%20Amplifier.pdf) gives under 0.35 % distortion at +10 dBm: its character is mostly timing.

## Pedals

| Based on | Known for | Documents | Size |
|---|---|---|---|
| **Phasers and moving filters** | | | |
| Shin-ei Uni-Vibe | Hendrix at Woodstock, Robin Trower's "Bridge of Sighs", Pink Floyd's "Breathe" | seen: [paper](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf) and [Keen's drawings with values](http://web.archive.org/web/20080124044136/http://geofex.com/Article_Folders/univibe/univtech.htm) | S-M |
| Mu-Tron Bi-Phase | Lee Perry's Black Ark, Smashing Pumpkins' "Siamese Dream" ([dealer](https://soundgas.com/products/musitronics-mutron-bi-phase)) | listed: [1979 schematics on a forum](https://www.freestompboxes.org/viewtopic.php?t=24674); a service manual of 1979 was sold by musicparts.com, whose page is gone | M |
| Mu-Tron III | [Bootsy Collins](https://www.guitarworld.com/features/the-mu-tron-iii-without-it-there-aint-no-bootsy) | [patent](https://patents.google.com/patent/US3911776A/en); seen in part: [redraw](https://generalguitargadgets.com/pdf/ggg_neutron_sc.pdf) | S |
| Maestro FSH-1 | Frank Zappa (from memory) | seen: [redraw with every value](https://generalguitargadgets.com/pdf/ggg_fsh_sc_orig.pdf) | S |
| Systech Harmonic Energizer | [Frank Zappa, Adrian Belew](https://delicious-audio.com/interchange-noises-on-air/) | listed: [a hobbyist's tracing](https://www.freestompboxes.org/viewtopic.php?t=6686&start=140), its values corrected over several pages | S-M |
| EMS Synthi Hi-Fli | [David Gilmour, 1972 and 1973](https://soundgas.com/blogs/news/ems-synthi-hifli) | listed: a scan of the service manual that [builders find hard to read](https://www.madbeanpedals.com/forum/index.php?topic=29282.0) | L |
| **Fuzz and distortion** | | | |
| Shin-ei FY-2 | [William Reid of The Jesus and Mary Chain](https://en.wikipedia.org/wiki/Shin-ei_Companion_FY-2) | [redraw](https://generalguitargadgets.com/pdf/ggg_secf_sc.pdf) | S |
| Boss HM-2 | [Entombed's "Left Hand Path"](https://catalinbread.com/blogs/kulas-cabinet/boss-hm-2) | [its tone circuit explained](https://forum.pedalpcb.com/threads/tone-stacks-part-3-tube-screamer-hm-2-gyrators.8557); no factory schematic found | S-M |
| Interfax Harmonic Percolator | [Steve Albini](https://sonicstate.com/news/2026/06/17/steve-albinis-rare-fuzzbox-revisited/) | none of the maker's found, though many copies exist | S |
| Octavia, Foxx Tone Machine, Ampeg Scrambler, Maestro Brassmaster | octave fuzzes | [redraws of all four](https://generalguitargadgets.com/how-to-build-it/technical-help/schematics/) | S each |
| Big Muff, Fuzz Face, Rangemaster, Klon Centaur | the standards | [calculated stage by stage](https://electrosmash.com/big-muff-pi-analysis) | S each |
| **Echo and chorus** | | | |
| Roland RE-201 | dub (from memory) | [service notes, 28 pages](https://archive.org/details/Roland_RE-101_RE-201_Service_Manual), opened but not read | L |
| Maestro Echoplex EP-3 | Jimmy Page, Eddie Van Halen (from memory) | listed: [owner's and service manual, with its schematic](https://archive.org/details/maestro_ECHOPLEX_OWNER-SERVICE_MANUAL) | M after the RE-201 |
| Binson Echorec | Pink Floyd (from memory) | only a schematic for sale found | M after the RE-201 |
| Boss CE-1, Roland Dimension D | the first chorus pedal; studio chorus | [what each can be matched to](vintage-choruses.md) | S each |
| Electro-Harmonix Electric Mistress | flanger | [redraw](https://generalguitargadgets.com/pdf/ggg_dmist_sc.pdf) | S-M |
| DigiTech Whammy | pitch pedal | none found; it is a computer whose program isn't published. Last, or by ear only | ? |

## Studio units

Our compressor is already modelled on one, the dbx 160 (F-264). It is a clean one: these are the others.

| Based on | What it does that ours doesn't | Documents | Size |
|---|---|---|---|
| **Compressors** | | | |
| Teletronix LA-2A | a glowing panel and a light sensor; the release is half done in about 60 ms, and the rest takes seconds, by how much it was turned down before (its manual says 0.5 to 5 s in one place, 1 to 15 in another) | seen: [manual of 1966 with schematic](https://tile.loc.gov/storage-services/master/mbrs/recording_preservation/manuals/Teletronix%20Model%20LA-2A%20Leveling%20Amplifier.pdf) | S-M |
| UREI 1176LN | a transistor as a variable resistor; very fast, and dirty when pushed | [manual, 60 pages](https://archive.org/details/Urei_1176LN_owners_manual), opened; its schematic is listed in the text, not seen | M |
| Fairchild 670 | valves whose gain falls as they are turned down | seen: [schematic](https://archive.org/details/JL10881); listed: [manual](https://archive.org/details/JL10878), [paper on a model](https://www.dafx.de/paper-archive/details/fXaFOgrmG4Fm3OHNSlHn6g) | L |
| SSL 4000 G bus compressor | gentle, for a whole mix | [console service manual, 335 pages](https://funkwerkes.com/web/wp-content/techdocs/MixedProAudio/SSL-4000G-Console-Service-Manual-v1_1.pdf), with the compressor's cards at pages 203 to 206 | M |
| **EQs** | | | |
| Pultec EQP-1A | boost and cut of the same bass at once, which don't cancel | seen: [amplifier's schematic](https://archive.org/details/Pultec_EQP-1A_owners_manual); [paper on its passive half](https://repositori.upf.edu/server/api/core/bitstreams/a5b72470-a1f4-4020-a42e-670709310c85/content) | M |
| Neve 1073 | inductors in the EQ, transformers at both ends | seen: [Neve's drawing EH10023](https://archive.org/details/neve_1073_channel_amplifer_schematic_EH10023). The amplifiers are boxes on it, so their cards' drawings are needed too | M |
| API 550A | a narrower curve the more it boosts (from memory) | [sales sheet, by its title with schematic](https://archive.org/details/api_API_550_orig_sales_lit_w_schem), opened; the schematic not checked | S-M |
| **Tape, plates and oddities** | | | |
| A studio tape recorder | soft clipping with a memory, a bump in the bass, wow. [Tape-70](tape-machine.md) plays tape, but its colour isn't matched to a machine | listed: [paper on a model of a Sony TC-260](https://www.dafx.de/paper-archive/2019/DAFx2019_paper_3.pdf) | M |
| EMT 140 plate | a steel plate as a reverb; ours is a room | [EMT's leaflet of 1971](https://www.preservationsound.com/wp-content/uploads/2013/09/EMT_140_ts_1971.pdf), opened; listed: [manual with schematics](https://archive.org/details/emt_EMT_140_with_schematics_A) | M-L |
| Aphex Aural Exciter | adds new treble made from the sound itself | [patent of 1979](https://patents.google.com/patent/US4150253A/en), which Google lists as expired | S |
| Dolby 361 | noise reduction, used the wrong way round to brighten voices (from memory) | listed: [manual](https://archive.org/details/JL11201) | M |

## Recordings to compare with

| What | Terms | Use |
|---|---|---|
| [SignalTrain](https://huggingface.co/datasets/drscotthawley/SignalTrain-LA2A): an LA-2A at many settings of its main knob, with the dry sound | CC BY 4.0 | the LA-2A. About 20 GB, so fetch single files and not the set |
| [EGFxSet](https://egfxset.github.io/): guitar notes dry and through 12 effects, a Boss CE-3 among them | [CC BY 4.0](vintage-choruses.md#ce-3) | the CE-3; its other models are not looked up |

None were found for the other units here.

## What they share

Build a part once, in `synth-dsp`, when the first effect needs it.

| Part | First needed by | Then |
|---|---|---|
| A lamp and its light sensors, with their lag | Uni-Vibe | LA-2A, Mu-Tron III, Bi-Phase |
| A transistor or diode clipper at double rate or more | FY-2 | every fuzz; the 1176's dirt |
| A tape loop with several heads | RE-201 | Echoplex, Echorec, studio tape |
| A transformer | Pultec | Neve, Fairchild, LA-2A |

## Rules for these sources

- **Redraws:** General Guitar Gadgets forbids copies of its drawings elsewhere. Link to them, and draw ours from the values.
- **Code:** the Fairchild model [wavechild670](https://github.com/praffensperger/wavechild670) is GPL, and so is the [tape model](https://github.com/jatinchowdhury18/AnalogTapeModel) that goes with the tape paper. Work from the papers.
- **Names:** Uni-Vibe is a trademark of Dunlop. Like all originals' names it stays out of ours: [how we name things](names.md).
