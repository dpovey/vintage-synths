# Effects to build next

A list for whoever picks the next effect plug-in: pedals and studio units, from a search for schematics, manuals and recordings on 30 December 2026. The aim is to build them all, in time.
Thirty-two are built: [Phase-Se68](phase-se68.md), [Wah-Du82](wah-du82.md), [Drive-Pc79](drive-pc79.md), [Fuzz-Eh70](fuzz-eh70.md), [Fuzz-Da66](fuzz-da66.md), [Fuzz-Se73](fuzz-se73.md), [Fuzz-Ty75](fuzz-ty75.md), [Fuzz-If75](fuzz-if75.md), [Filter-Ma74](filter-ma74.md), [Filter-Mu72](filter-mu72.md), [Filter-Sy75](filter-sy75.md), [Phase-Mx74](phase-mx74.md), [Phase-Mx75](phase-mx75.md), [Phase-Mu75](phase-mu75.md), [Phase-Mx76](phase-mx76.md), [Flange-Eh78](flange-eh78.md), [Flange-An79](flange-an79.md), [Drive-Ib79](drive-ib79.md), [Comp-Te62](comp-te62.md), [Echo-R77](echo-r77.md), [Chorus-Bo79](chorus-bo79.md), [Chorus-Bo85](chorus-bo85.md), [Chorus-R79](chorus-r79.md), [Echo-Eh78](echo-eh78.md), [Echo-Bo81](echo-bo81.md), [Plate-Et57](plate-et57.md), [Phase-Eh74](phase-eh74.md), [Comp-Ad72](comp-ad72.md), [Comp-Ur70](comp-ur70.md), [Rotor-Le63](rotor-le63.md), [Eq-Pu61](eq-pu61.md) and [Comp-Fa59](comp-fa59.md). The others are research and a plan only. How to go about one: [Building an effect from its circuit](building-an-effect.md). "Size" compares the rows with each other.

"Seen" means that we opened the document and it is what it says. "Listed" means that a search or a catalogue names it. Who used what is from the page linked there, or from memory where it says so: check it before a manual repeats it.

## The order

| | Based on | Why now | Size | Main risk |
|---|---|---|---|---|
| 1, built | Shin-ei Uni-Vibe | the best described phaser: circuit, values and one unit's measured light sensors | S-M | the lamp and sensors have to be fitted to one table and one plot |
| 2, built | Dunlop Cry Baby wah | a paper gives the main circuit's parts and the curves measured on a real one | S | needs a pedal, or something to move it, to be any use |
| 3, built | ProCo Rat | the first clipper, with recordings of one to check against | S | a clipper needs care against aliasing: solved with 8 steps a sample; the recorded Rat is a later version than the drawing |
| 4, built | Big Muff in four versions | reuses the Rat's steps, its panel and its tests | S | which version and which TONE the recorded one had isn't said |
| 4, built | Tube Screamer in two versions, and the SD-1 | reuses the Rat's steps, and has a recording to check against | S | the recorded one is a Mini, at one setting |
| 4, built | FY-2 | reuses the same again | S | no recordings of a real one found |
| 4, built | Teletronix LA-2A | recordings of two real units, dry and compressed, free to use | S-M | the slow end of the release depends on what came before |
| 5, built | Electro-Harmonix Deluxe Electric Mistress | the first with a bucket-brigade delay chip | M | its range is from its maker's alignment sheet and one measured unit |
| 5, built | Boss DC-2 | the first with a compander | S-M | how fast its delay chips run is only calculated |
| 5, built | Roland Dimension D | the DC-2's larger original, in stereo throughout | S-M | its chips' gates are fitted to the printed delays |
| 5, built | Electro-Harmonix Deluxe Memory Man | the first echo of delay chips, with its chorus and vibrato | S-M | its clock's capacitor is fitted to the maker's calibration |
| 5, built | Boss DM-2 | a short echo of one delay chip | S | its chip's gain varies by 4 dB either way, which moves where it runs away |
| 5, next | the other flangers and the choruses | [the same chip block](bucket-brigade.md#what-other-units-need) serves about six more pedals | S each | the CE-1's supply and bias aren't looked up yet |
| 6, built | Maestro FSH-1 | a filter that moves by itself; suits synths as much as guitars | S | all its drawings are of one family; a photograph of its board settles two values |
| 6, built | Musitronics Mu-Tron III | the same | S | how fast its light sensors are: catalogues of their maker give a range, and nobody has measured a pedal's |
| 7, built | Mu-Tron Bi-Phase | two phasers that share two sweep generators and a pedal | M | no type is given for its light sensors, and no recording we may use found |
| 7, built | MXR Phase 45 and Phase 90 | recordings of a 45, and a paper on the 90 | S each | each pedal's transistors differ. The 45 is a circuit of its own, not a switch on the 90 |
| 8, built | Roland RE-301, the RE-201 with a chorus | its tape loop then serves the Echoplex and the Echorec | L | the notes give no number for the tape's overload, nor how much it wavers; no recording with its dry sound found |
| 9, built | Pultec EQP-1A | boosts and cuts the same bass at once; a passive network we can calculate from its parts | M | its output transformer's iron is fitted to one published distortion, the other two to assumed ones; no recording that we may use found |
| 10, built | Audio & Design F760X "Compex" | compressor, limiter and expander on one transistor; named among the Radiophonic Workshop's effects | M | no recordings we may use found |
| 10, built | UREI 1176LN | the fast compressor, whose gain cell is of the same kind as the F760's | M | its transistor was picked by the maker; the one recording is at one setting |
| 11, built | Fairchild 670 | the valve limiter: nothing else turns a sound down with the bias of its valves | L | the 6386's own sheet contradicts itself; its iron is assumed; no recording that we may use found |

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
| **Phasers** | | | |
| Shin-ei Uni-Vibe | Hendrix at Woodstock, Robin Trower's "Bridge of Sighs", Pink Floyd's "Breathe" | seen: [paper](https://ccrma.stanford.edu/~champ/files/DAFx2019_paper_31.pdf) and [Keen's drawings with values](http://web.archive.org/web/20080124044136/http://geofex.com/Article_Folders/univibe/univtech.htm) | S-M |
| Mu-Tron Bi-Phase | Lee Perry's Black Ark, Smashing Pumpkins' "Siamese Dream" ([dealer](https://soundgas.com/products/musitronics-mutron-bi-phase)) | built: [Phase-Mu75](phase-mu75.md#sources) has the sources | M |
| MXR Phase 45, 90 and 100 | [Eddie Van Halen, "Eruption"](https://en.wikipedia.org/wiki/MXR_Phase_90) (the 90) | seen: redraws of the [45](https://generalguitargadgets.com/pdf/ggg_p45_sc.pdf), [90](https://generalguitargadgets.com/pdf/ggg_p90_sc.pdf) and [100](https://generalguitargadgets.com/pdf/ggg_p100_sc.pdf); [paper on a Phase 90 clone](https://dafx14.fau.de/papers/dafx14_felix_eichas_physical_modeling_of_the_.pdf), whose transistors were measured | S each |
| Electro-Harmonix Small Stone | [Jean-Michel Jarre](https://www.soundonsound.com/people/jean-michel-jarre-30-years-oxygene) | built: [Phase-Eh74](phase-eh74.md#sources) has the sources | S |
| EMS Synthi Hi-Fli | [David Gilmour, 1972 and 1973](https://soundgas.com/blogs/news/ems-synthi-hifli) | seen: [EMS's circuits and test notes](http://jbemond.free.fr/SDIY/EMS/EMS_Hifli.pdf), 20 pages: every card's schematic, how each works, and the waveforms at its test points. The phase card's values are hard to read | L |
| **Wahs and moving filters** | | | |
| Dunlop Cry Baby, Vox V847 | [Jimi Hendrix, "Voodoo Child"; "Theme from Shaft"](https://en.wikipedia.org/wiki/Wah-wah_pedal), for wahs in general | seen: [paper with the main circuit's values and the measured curves](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2017/10/Holters-Z%C3%B6lzer-2011-Physical-Modelling-of-a-Wah-wah-Effect-Pedal-as-a-Case-Study-for-Application-of-the-Nodal-DK-Method-to-Circuit.pdf); [stage by stage](https://electrosmash.com/posts/crybaby-gcb-95-analysis/), which has the input stage that the paper leaves out, and puts the peak at 450 Hz to 1.6 kHz; [Vox redraw](https://generalguitargadgets.com/pdf/ggg_wah_vox847_sc.pdf), without the inductor's value | S |
| Mu-Tron III | [Bootsy Collins](https://www.guitarworld.com/features/the-mu-tron-iii-without-it-there-aint-no-bootsy) | seen: [the maker's drawing](https://www.pisotones.com/MuTron-III/imgs/mutron3.jpg), [patent](https://patents.google.com/patent/US3911776A/en), [redraw](https://generalguitargadgets.com/pdf/ggg_neutron_sc.pdf) | S |
| Maestro FSH-1 | Frank Zappa (from memory) | [built](filter-ma74.md). Seen: [redraw with every value](https://generalguitargadgets.com/pdf/ggg_fsh_sc_orig.pdf), [a photograph of its board](https://www.matrixsynth.com/2022/04/vintage-tom-oberheim-designed-maestro.html) | S |
| MXR Envelope Filter | a filter that opens with how hard you play; a clock switches its parts on and off to move it | seen: [redraw](https://generalguitargadgets.com/wp-content/uploads/mxr_envelope_filter_sc.gif) | S |
| Systech Harmonic Energizer | [Frank Zappa, Adrian Belew](https://delicious-audio.com/interchange-noises-on-air/) | built: [Filter-Sy75](filter-sy75.md#sources) has the sources, which all go back to one tracing | S |
| **Flangers** | | | |
| Electro-Harmonix Deluxe Electric Mistress | Andy Summers of The Police (from memory) | seen: [redraw with its first chip, the SAD1024](https://generalguitargadgets.com/pdf/ggg_dmist_sc.pdf); [a clone's document with schematic](https://madbeanpedals.com/projects/_folders/FilterMod/pdf/CurrentLover24.pdf) | built |
| MXR 117 | Eddie Van Halen, "Unchained" (from memory) | no maker's found; seen: [a clone's schematic](https://madbeanpedals.com/projects/_folders/FilterMod/pdf/Collosalus2022.pdf), with another delay chip | S |
| Boss BF-2 | Robert Smith of The Cure (from memory) | seen: [a clone's schematic](https://madbeanpedals.com/projects/_folders/FilterMod/pdf/Fraudhacker.pdf); listed: [the factory's](https://elektrotanya.com/boss_bf-2_flanger_sch.pdf/download.html) | S |
| A/DA Flanger | its very wide sweep (from memory) | seen: [the maker's schematics of revisions 3 and 4, parts lists, manual and calibration sheet](https://moosapotamus.net/2012/01/a-da-flanger-sad1024/), in the archive on that page. Both drawings have the MN3010; the first units had an SAD1024A | built |
| **Choruses** | | | |
| Boss CE-1 | the first chorus pedal | [what it can be matched to](vintage-choruses.md) | S |
| Roland Dimension D | studio chorus | seen: [service notes](https://archive.org/details/roland_SDD-320_SERVICE_NOTES) | built |
| Boss CE-2 | the small chorus pedal | built: [Chorus-Bo79](chorus-bo79.md) | S |
| Boss CE-3 | its stereo successor | seen: [Boss's service notes](https://archive.org/details/lost_manuals_Boss--CE-3--service--ID10972), with the schematic and the sweep's rates; [recordings](vintage-choruses.md#ce-3) | S |
| Boss DC-2 | the Dimension D as a pedal | seen: [factory schematic](https://generalguitargadgets.com/wp-content/uploads/BossDC-2.gif) | built |
| Electro-Harmonix Small Clone | [Kurt Cobain, "Come As You Are"](https://catalinbread.com/blogs/kulas-cabinet/electro-harmonix-small-clone) | seen: [a clone's schematic](https://www.madbeanpedals.com/projects/_folders/FilterMod/pdf/Touchstone24.pdf), with the MN3007. Units had either of two delay chips, by the page on the left | S |
| Ibanez CS-9 | stereo chorus | seen: [schematic](https://generalguitargadgets.com/wp-content/uploads/IbanezCS9.gif) | S |
| **Fuzz** | | | |
| Electro-Harmonix Big Muff | [Carlos Santana, David Gilmour](https://en.wikipedia.org/wiki/Big_Muff); [J Mascis](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part2.html) | seen: redraws of the [Triangle](https://generalguitargadgets.com/pdf/ggg_bmp_tri_sc.pdf), [Ram's Head](https://generalguitargadgets.com/pdf/ggg_bmp_ram_sc.pdf), [late 1970s](https://generalguitargadgets.com/pdf/ggg_bmp_l70_sc.pdf) and [Green Russian](https://generalguitargadgets.com/pdf/ggg_bmp_rusg_sc.pdf), which are one circuit with other values; [stage by stage](https://electrosmash.com/posts/big-muff-pi-analysis/); [the versions' history](https://www.bigmuffpage.com/Big_Muff_Pi_versions_schematics_part1.html), with traces of real ones, by which the late 1970s redraw is [the odd one out](fuzz-eh70.md#where-the-sources-differ-and-what-decided). Not built: the [op-amp version](fuzz-eh70.md#the-op-amp-version), another circuit | S for all four |
| Dallas Arbiter Fuzz Face, Rangemaster | Jimi Hendrix; Brian May (from memory) | built: [Fuzz-Da66](fuzz-da66.md#sources) has the sources. Both are one plug-in | S each |
| Shin-ei FY-2 | [William Reid of The Jesus and Mary Chain](https://en.wikipedia.org/wiki/Shin-ei_Companion_FY-2) | built: [Fuzz-Se73](fuzz-se73.md#sources) has the sources | S |
| Interfax Harmonic Percolator | [Steve Albini](https://sonicstate.com/news/2026/06/17/steve-albinis-rare-fuzzbox-revisited/) | built: [Fuzz-If75](fuzz-if75.md#sources) has the sources, with two sets of values on a switch. None of the maker's was found | S |
| Tycobrahe Octavia | Roger Mayer's, after which it was made: Jimi Hendrix | built: [Fuzz-Ty75](fuzz-ty75.md#sources) has the sources; on a switch [the older pedal](fuzz-ty75.md#the-older-pedal) that Tycobrahe traced | S |
| Foxx Tone Machine, Ampeg Scrambler, Maestro Brassmaster | octave fuzzes | seen: redraws of the [Tone Machine](https://generalguitargadgets.com/pdf/ggg_ftm_sc.pdf), [Scrambler](https://generalguitargadgets.com/pdf/ggg_scramb_sc.pdf) and [Brassmaster](https://generalguitargadgets.com/pdf/ggg_brassm_sc.pdf) | S each |
| **Overdrive and distortion** | | | |
| ProCo Rat | [Jeff Beck, Kurt Cobain, Graham Coxon](https://en.wikipedia.org/wiki/Pro_Co_RAT) | seen: [redraw](https://generalguitargadgets.com/pdf/ggg_rodent_sc.pdf); a second one and a clone's parts list agree. Its chip's gain-bandwidth shapes the treble; its famous slowness [decides little up to half a volt](drive-pc79.md#the-chip), in our model. ProCo had changed to the OD07DP by 1996 | S |
| Ibanez Tube Screamer | [Stevie Ray Vaughan](https://en.wikipedia.org/wiki/Ibanez_Tube_Screamer) | seen: [redraw](https://generalguitargadgets.com/pdf/ggg_its8_sc.pdf); [stage by stage](https://electrosmash.com/posts/tube-screamer-analysis/); [a trace of a TS9](https://kanengomibako.github.io/pages/00336.html); [Boss's diagram of the SD-1](https://www.hobby-hour.com/electronics/s/sd1-super-overdrive.php), the same circuit with other values. [Where they differ](drive-ib79.md#where-the-sources-differ-and-what-decided) | S for all three |
| Klon Centaur | its price second-hand (from memory) | seen: [redraw](https://generalguitargadgets.com/pdf/ggg_kc_sc.pdf); [stage by stage](https://electrosmash.com/posts/klon-centaur-analysis/) | S |
| Boss DS-1, MXR Distortion +, Marshall Guv'nor and Bluesbreaker | the everyday ones; [what the Distortion + needs](drive-ib79.md#for-the-next-one) | stage by stage: [DS-1](https://electrosmash.com/posts/boss-ds1-distortion-analysis/), [Distortion +](https://electrosmash.com/posts/mxr-distortion-plus-analysis/), [Guv'nor](https://electrosmash.com/posts/marshall-guvnor-analysis/); seen: [Bluesbreaker redraw](https://generalguitargadgets.com/pdf/ggg_mbb_sc.pdf) | S each |
| Boss HM-2 | [Entombed's "Left Hand Path"](https://catalinbread.com/blogs/kulas-cabinet/boss-hm-2) | seen: [Boss's service notes](https://archive.org/details/lost_manuals_Boss--HM-2--service--ID10976) of 1983, with the schematic, waveforms to match, and the tone controls' three peaks; [its tone circuit explained](https://forum.pedalpcb.com/threads/tone-stacks-part-3-tube-screamer-hm-2-gyrators.8557) | S-M |
| **Echo** | | | |
| Roland RE-201 | dub (from memory) | its sister with a chorus, the RE-301, is [built](echo-r77.md). Seen: [service notes, 28 pages](https://archive.org/details/Roland_RE-101_RE-201_Service_Manual), with its block diagram and schematics | L |
| Maestro Echoplex EP-3 | Jimmy Page, Eddie Van Halen (from memory) | seen: [owner's and service manual](https://archive.org/details/maestro_ECHOPLEX_OWNER-SERVICE_MANUAL), with schematics of the EP-1 to EP-4 by serial number and a bulletin that explains the EP-3's circuit | M: the tape loop is built |
| Binson Echorec | Pink Floyd (from memory) | seen: [Effectrode's page on the T7E](https://www.effectrode.com/knowledge-base/binson-echorec-schematic): every stage redrawn with values and voltages, and which heads each switch position plays | M: the tape loop is built |
| Boss DM-2 | a dark, short echo | built: [Echo-Bo81](echo-bo81.md) | S |
| Electro-Harmonix Deluxe Memory Man | [The Edge of U2, "I Will Follow"](https://en.wikipedia.org/wiki/Electro-Harmonix) (a Memory Man) | built: [Echo-Eh78](echo-eh78.md) | S-M |
| **Pedal compressors** | | | |
| MXR Dyna Comp, Ross | country guitar (from memory) | [Dyna Comp stage by stage](https://electrosmash.com/posts/mxr-dyna-comp-analysis/); seen: [Ross redraw](https://generalguitargadgets.com/pdf/ggg_dnr_ross_sc.pdf) | S |
| Dan Armstrong Orange Squeezer | a compressor with one knob | seen: [redraw](https://generalguitargadgets.com/pdf/ggg_osq_sc.pdf) | S |
| **Pitch, tremolo and the rest** | | | |
| Boss OC-2 | one and two octaves down | seen: [a hobbyist's schematic](https://thermionic-studios.com/wiki/index.php?title=OC-2) with values; how such octavers work, in [the Valve Wizard's own design](https://valvewizard.co.uk/uboat.html) | S |
| Electro-Harmonix Micro Synthesizer | a guitar turned into a synth voice | seen: [the maker's schematic of 2002](https://music-electronics-forum.com/filedata/fetch?id=975682), both sheets, for guitar and bass. Builders have reported misprints in it | M |
| DigiTech Whammy | pitch pedal | none found; it is a computer whose program isn't published. Last, or by ear only | ? |
| Fender amplifier tremolos | three kinds: valve bias, light sensor and harmonic | seen: Fender's drawings of a [Concert 6G12](https://el34world.com/charts/Schematics/files/Fender/Fender_concert_6g12.pdf) (harmonic), [Twin Reverb](https://el34world.com/charts/Schematics/files/Fender/Fender_twin_reverb_ab763.pdf) (light sensor) and [Vibrolux 6G11](https://el34world.com/charts/Schematics/files/Fender/Fender_vibrolux_6g11.pdf) (bias). The Twin's sensor is lit by a neon lamp | S |
| Electro-Harmonix Frequency Analyzer | a ring modulator | seen: [a clone's schematic](https://www.madbeanpedals.com/projects/_folders/FilterMod/pdf/Freekout.pdf) | S |
| Heil Talk Box | Peter Frampton (from memory) | seen: [drawing](https://generalguitargadgets.com/pdf/ggg_talkbox_heil_sc.pdf). It is a loudspeaker and a tube: the player's mouth is the effect, so a plug-in would be a [vocoder](vocoder.md) or a set of vowels | ? |

## Studio units

Our compressor is already modelled on one, the dbx 160 (F-264). It is a clean one: these are the others.

| Based on | What it does that ours doesn't | Documents | Size |
|---|---|---|---|
| **Compressors** | | | |
| Teletronix LA-2A | a glowing panel and a light sensor; the release is half done in about 60 ms, and the rest takes seconds, by how much it was turned down before (its manual says 0.5 to 5 s in one place, 1 to 15 in another) | seen: [manual of 1966 with schematic](https://tile.loc.gov/storage-services/master/mbrs/recording_preservation/manuals/Teletronix%20Model%20LA-2A%20Leveling%20Amplifier.pdf) | S-M |
| Audio & Design F760X | three side chains that set one transistor, and the highest wins; its expander doubles as a gate | seen: [the maker's drawings](http://www.brianroth.com/library/audio+design/compex-schematics.pdf), which [`comp-ad72.md`](comp-ad72.md) reads | M |
| UREI 1176LN | a transistor as a variable resistor; very fast, and dirty when pushed. Built: [Comp-Ur70](comp-ur70.md) | seen: [manual, 60 pages](https://archive.org/details/Urei_1176LN_owners_manual), with a schematic for each revision from A to H and for K, a log of what changed, and UREI's test procedure | M |
| Fairchild 670 | valves whose gain falls as they are turned down | built: [Comp-Fa59](comp-fa59.md). Seen: [schematic](https://archive.org/details/JL10881); listed: [manual](https://archive.org/details/JL10878), [paper on a model](https://www.dafx.de/paper-archive/details/fXaFOgrmG4Fm3OHNSlHn6g) | L |
| SSL 4000 G bus compressor | gentle, for a whole mix | [console service manual, 335 pages](https://funkwerkes.com/web/wp-content/techdocs/MixedProAudio/SSL-4000G-Console-Service-Manual-v1_1.pdf), with the compressor's cards at pages 203 to 206 | M |
| **EQs** | | | |
| Pultec EQP-1A | boost and cut of the same bass at once, which don't cancel | built: [Eq-Pu61](eq-pu61.md). Seen: [amplifier's schematic](https://archive.org/details/Pultec_EQP-1A_owners_manual); [paper on its passive half](https://repositori.upf.edu/server/api/core/bitstreams/a5b72470-a1f4-4020-a42e-670709310c85/content) | M |
| Neve 1073 | inductors in the EQ, transformers at both ends | seen: [Neve's drawing EH10023](https://archive.org/details/neve_1073_channel_amplifer_schematic_EH10023). The amplifiers are boxes on it, so their cards' drawings are needed too | M |
| API 550A | a narrower curve the more it boosts (from memory) | seen: [sales sheet with schematic](https://archive.org/details/api_API_550_orig_sales_lit_w_schem), faint in places. Its sales pages are for the 550 and its installation page for the 550A; the schematic doesn't say which | S-M |
| **Tape and oddities** | | | |
| A studio tape recorder | soft clipping with a memory, a bump in the bass, wow. [Tape-70](tape-machine.md) plays tape, but its colour isn't matched to a machine | seen: [Ampex 350 manual](https://archive.org/details/ampex_Ampex_350_Manual), with its schematics and its record and playback curves; listed: [paper on a model of a Sony TC-260](https://www.dafx.de/paper-archive/2019/DAFx2019_paper_3.pdf) | M |
| Aphex Aural Exciter | adds new treble made from the sound itself | seen: [the maker's circuit diagrams and parts values for the Aphex II](https://archive.org/details/lost_manuals_Aphex_Systems_LTD--Aphex_II--service--ID9314); [patent of 1979](https://patents.google.com/patent/US4150253A/en), which Google lists as expired | S |
| Dolby 361 | noise reduction, used the wrong way round to brighten voices (from memory) | seen: [manual, 94 pages](https://bh.hallikainen.org/uploads/harold/Dolby361.pdf), with the noise reduction card's schematic and an explanation of each stage | M |

## Still missing

- **DigiTech Whammy:** its program isn't published.
- **MXR 117:** forum posts mention a maker's schematic of 1980; we have only a clone's.
- **Boss BF-2:** the factory schematic is listed, not opened; we have a clone's.
- **Boss OC-2, Small Clone, Harmonic Percolator, Systech, Echorec:** the maker's own drawings. Copies by others will do.

## Recordings to compare with

| What | Terms | Use |
|---|---|---|
| [SignalTrain](https://huggingface.co/datasets/drscotthawley/SignalTrain-LA2A): an LA-2A at many settings of its main knob, with the dry sound | CC BY 4.0 | the LA-2A. It is one [archive of 20.7 GB](https://zenodo.org/records/3824876), packed so that no single file can be fetched from it |
| [An LA-2A and a CL 1B](https://www.kaggle.com/datasets/riccardosimionato/optical-dynamic-range-compressors-la-2a-cl-1b), dry and compressed, at 11 places of the knob, 1.2 GB | CC BY-SA 4.0 | the LA-2A's light cell is fitted to it |
| [Five excerpts of SignalTrain](https://csteinmetz1.github.io/tcn-audio-effects/), 10 s each | CC BY 4.0 | the check of Comp-Te62 |
| [EGFxSet](https://egfxset.github.io/): 690 single guitar notes, dry and through 12 effects ([paper](https://ccrma.stanford.edu/~iran/papers/Pedroza_et_al_ISMIR_2022.pdf)) | [CC BY 4.0](vintage-choruses.md#ce-3) | ProCo RAT2 (made in 2010, so after the LM308: it can't check that chip's part in the sound), Ibanez Tube Screamer Mini, Boss BD-2, Boss CE-3, MXR Phase 45, and a Mooer E-Lady, a copy of the Electric Mistress. Its echoes are a digital pedal's, its reverbs an amplifier's. `scripts/fxmatch.py fetch` gets single notes. The Phase 45 in it goes round 1.92 times a second and the CE-3 2.16. Each effect has one setting, and the files' levels were evened out, so it can't show how loud each came out |
| ToneTwist: a [Big Muff Pi](https://zenodo.org/records/10891515) of a version not said, and a [home-made one](https://zenodo.org/records/10797916), guitar and bass, dry and through it | CC BY-NC 4.0: to measure with, not to pass on | the [Big Muff](fuzz-eh70.md#against-recordings-of-a-real-one), at one setting of SUSTAIN |
| ToneTwist: copies and an emulation of a Fuzz Face, a Harley Benton [Fuzzy Logic](https://zenodo.org/records/10796322) and [Silly Fuzz](https://zenodo.org/records/10796394) and a [Multidrive Pedal Pro](https://zenodo.org/records/10901450); and [four recordings through a copy of a Rangemaster](https://commons.wikimedia.org/wiki/File:Treble_booster_(Rangemaster_clone)_into_clean_amp_with_lots_of_headroom.ogg), without the dry sound, and more [through a silicon Fuzz Face's copy](https://commons.wikimedia.org/wiki/File:Fuzz_Face_into_clean_Fender_sim.ogg) (CC BY-SA 4.0) | ToneTwist's: not looked at | nothing: none is [the original](fuzz-da66.md#recordings) |

None were found for the other units here.

## What they share

Build a part once, in `synth-dsp`, when the first effect needs it.

| Part | First needed by | Then |
|---|---|---|
| A lamp and its light sensors, with their lag | Uni-Vibe, Mu-Tron III, Bi-Phase: built, `lamp.rs` in `synth-dsp`. Sensors lit by an LED, which has no lag of its own: `Coupled` there, by a Hamamatsu data sheet, and `led_cell.rs`, by a Vactec one, for the Phase 100 | the tremolo (neon) |
| A transconductance amplifier, CA3094 or CA3080 | Small Stone: built, `transconductance.rs` in `synth-dsp`; without its follower it is `Circuit::pair` | the Mu-Tron III, compressors such as the Dyna Comp, synth filters |
| An op-amp that is slow and stops short of its supply | Rat: built, `lm308` in `fx/rat_circuit.rs`, from `Circuit::pair` and `limited_between` | the op-amp Big Muff, the MXR Distortion +. The Tube Screamer's only needs its speed and input current: built, `clipper` in `fx/overdrive_circuit.rs` |
| A panel that glows with the sound, and its light sensor, which remembers | LA-2A: built, `glow.rs` | other compressors with a light cell |
| Valves | LA-2A: built, `Circuit::triode` and `pentode`, for the 12AX7A, 12BH7A and 6AQ5A; Pultec: built | Fairchild, Fender's tremolos |
| A field-effect transistor that turns the sound down as a resistor, and opens softly | F760 and 1176: built, `Circuit::soft_p_channel` and `soft_n_channel` | other limiters of the kind |
| How a compressor's gain moves after a jump, measured the same way in every test | F760: built, `bench::jump` and `reached` | Fairchild |
| A VU meter's needle | LA-2A: built, `vu.rs` | Fairchild |
| A coil | wah: built, `Circuit::inductor`, without a core that saturates | Neve |
| A transformer's iron, which saturates and remembers | Pultec: built, `iron.rs`, fitted by `scripts/iron_fit.py` | Neve, tape machines, the Fairchild |
| A guitar's pickup, cable and volume pot in front of a pedal | Fuzz Face: built, `fx/guitar.rs`, with or without a tone pot | pedals with a low input: the Tone Bender |
| A germanium transistor with its leakage | Fuzz Face: built, `Transistor` in `fx/face_circuit.rs` | the Tone Bender |
| A transistor or diode clipper at double rate or more | Rat: built, `Raised` in `oversample.rs` for the rate, and `Circuit::diode` | every fuzz and overdrive |
| An envelope follower of an op-amp and two diodes | Maestro FSH-1, Mu-Tron III: built, `follower.rs` | other pedals that follow the playing |
| A clock of one op-amp, and a capacitor that keeps a voltage | Maestro FSH-1: built, `clocked.rs` | other sample-and-holds |
| A bucket-brigade delay chip: its stages, a clock that sweeps, its loss, curve and noise | Electric Mistress: built, [`bucket.rs`](bucket-brigade.md) in `synth-dsp` | flangers, choruses, the Memory Man, the DM-2; the filters and the feedback are each pedal's own |
| A compander, the NE570's: a compressor before a noisy chip and an expander after it | Boss DC-2: built, [`compander.rs`](compander.md) in `synth-dsp` | the Dimension D and the Memory Man, which have it too; the DM-2 |
| A tape loop with several heads | RE-301: built, [`tape_loop.rs`](echo-r77.md#the-tape-loop) | Echoplex, Echorec, studio tape |
| A transformer whose coils share all of their field, without iron that saturates | Octavia: built, `transformer` in `fx/octave_circuit.rs` | other pedals with one |
| A transformer whose iron saturates | Pultec | Neve, Fairchild. The LA-2A's are ideal but for the bass of one |

## Rules for these sources

- **Redraws:** General Guitar Gadgets forbids copies of its drawings elsewhere, and Madbean's are copyright too. Link to them, and draw ours from the values. Both adapt a few parts for builders, so check each value against a second source.
- **Code:** the Fairchild model [wavechild670](https://github.com/praffensperger/wavechild670) is GPL, and so is the [tape model](https://github.com/jatinchowdhury18/AnalogTapeModel) that goes with the tape paper. Work from the papers.
- **Names:** Uni-Vibe and Cry Baby are trademarks of Dunlop. Like all originals' names it stays out of ours: [how we name things](names.md).
