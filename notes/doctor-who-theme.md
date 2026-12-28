# Building the gear behind the 1980 Doctor Who theme

Checked 28 Dec 2026. This is research and a plan; of the gear below the Odyssey, Jupiter-4 and CS-80 style synths are built (Duo-78, Quad-78 and Twin-77), and so are the first stage of the Synthi 100 (Grid-71), the phase unit (Phase-74), the tape machine (Tape-70) and the vocoder (Talk-77). Only Duo-78's melody patch has been measured against a recording.

## Recommendation

**Build all seven pieces, and use the theme to show them off.** There is enough public
information to build each one in the style of the original, though not to claim an exact copy. Each piece is useful without the theme, and each gets a part in it:

| Build | Its moment in the theme | Size |
|---|---|---|
| ARP Odyssey style synth | the opening melody, and the closing explosion | M |
| Jupiter-4 style synth | the arpeggios in the middle eight, and half of the chords | M |
| Phase unit effect | the "fireworks" on the closing explosion | S, plus effect support |
| Tape machine effect | the backwards "gulp" in the bass, the opening whoosh, the swirl | M |
| CS-80 style synth, complete | the bass line, and the other half of the chords | XL |
| EMS style vocoder | the phrase that answers the melody | L |
| Synthi 100 style synth, complete | the whoosh and the swirl: our choice, because no source says what it played | XL |

**The two XL instruments go in stages.** The CS-80 is done: Twin-77. The Synthi 100 comes last, after its first stage, Grid-71: it is the least documented in sound and
has the hardest panel.

**Two things could limit "everything":** nobody here has the real instruments to compare with, and the CS-80's
pressure-sensitive keys need a controller that senses pressure on each key; Twin-77 accepts the mod wheel in its place. Both are under [Decisions](#decisions-for-dean).

The 1963 and 1967 versions are a different job: tape editing of single notes, not synths ([below](#the-1963-and-1967-versions)).

The [interactive diagram](doctor-who-theme-flow.html) shows each part from source to mix, with what was used then and what we
would build (download it and open it in a browser).

## Who played what in 1980

The best sources are Howell's own [web page](https://www.peterhowell-media.co.uk/doctor-who-theme) and
[Electricity Club interview](https://www.electricityclub.co.uk/peter-howell-interview/), and the
[history by Mark Ayres](https://web.archive.org/web/20110106235128/http://markayres.rwsprojects.co.uk/DWTheme.htm),
who looks after the Workshop's archive. Where Howell and Ayres differ, both are given.

| Part | Claim we were given | Verdict | What the sources say |
|---|---|---|---|
| Bass | CS-80 | **Confirmed** | Howell: the CS-80 "was only ever used for the bassline, nothing else". Ayres: assembled across two tracks |
| Bass | reversed tape echo | **Confirmed, but reverb** | Howell: he played the finished bass backwards into reverb, recorded that, turned it round again and set it slightly early, giving a "gulp" before each phrase. Ayres says "effects" and "a subtle pre-echo" |
| Opening melody | ARP Odyssey Mk III | **Confirmed** | Howell: "The ARP did the 'oooh-wee-ooooo'". Ayres agrees; the BBC names the Mk3 |
| Answering phrase | EMS Vocoder 500 | **Confirmed; model unsupported** | Howell and Ayres both say EMS vocoder. EMS's [product list](https://emssynthesisers.co.uk/emsprods.html) has a 5000 and a 2000, no 500. Which one the Workshop had is not established |
| Middle eight | Jupiter-4 arpeggios | **Confirmed** | Howell: the Jupiter did it "with a tremolo sound" and its arpeggiator. Ayres: arpeggiating in octaves |
| Chords | layered Jupiter-4 | **Disputed** | Ayres: Jupiter-4 layered with the CS-80. That contradicts Howell's "nothing else" |
| Closing explosion | malfunctioning phaser | **Disputed** | In 1982 Howell showed an Odyssey explosion through a faulty phase unit and said he used the unit for "the end explosion". Ayres: a fragment of an old Dudley Simpson tape, played backwards through effects |
| Opening whoosh | tape manipulation | **Confirmed** | Ayres: Derbyshire's 1970 "scream" plus white noise, played while a tape machine was still running up to speed |
| Swirl near the end of the opening titles | tape manipulation | **Confirmed** | Howell: a session of its own, with match flares cut up, looped and fed through echo |
| Additional sounds | EMS Synthi 100 | **Use confirmed, part unknown** | Howell lists it among the sources. No source found says what it played |

**The 1982 video** is real: [The Music Arcade, 2 February 1982](https://www.youtube.com/watch?v=RZuf0LIU-2A), on the BBC Archive
channel. Its panel shots and sound were measured for the melody (F-62 and
F-63 in `findings.md`); the spoken parts were not transcribed, so the quotes here come from the BBC's description and
[Equipboard](https://web.archive.org/web/20251008221729/https://equipboard.com/pros/peter-howell). Treat it as a
simplified demonstration, two years after the session. The vocoder in it is a
[Roland SVC-350](https://articles.roland.com/doctor-who-theme-1980-by-peter-howell/), not the EMS; by 1984 the EMS was
["largely retired"](https://www.muzines.co.uk/articles/the-sound-house/3292) in favour of Roland's.

**What no source I found gives:** written synth settings (the melody's are measured, F-62), what was fed into the vocoder, and the reverb used on the bass. Those have to
come from listening. Howell's book *Radiophonic Times* (2021) may say more; I have not read it.

## The gear: what exists and what we lack

Sizes compare the rows with each other. "New" parts are those `crates/synth-dsp` lacked on 28 Dec 2026, before these builds. It had saw, pulse, triangle and hard sync
oscillators, a four-pole low-pass, ADSR, LFO (with random steps), noise, note handling and 2x oversampling.

| Gear | Public information | Existing versions | New reusable parts | Size | Main risk |
|---|---|---|---|---|---|
| ARP Odyssey Mk III | [Service manual](https://archive.org/details/arp_ARP_Odyssey_Service_Manual), covering 2820-2823, with the 4075 filter's parts list | [GForce Oddity3](https://www.gforcesoftware.com/product/oddity3/); [Andoracle](https://github.com/mikeyoung/andoracle) (MIT, browser) | 4075-type low-pass, plain high-pass, two-note keyboard, sample-and-hold mixer, ring modulator, attack-release envelope | M | The filter's character: nothing here to compare with |
| CS-80, stage 1: one voice with both layers | [Service manual](https://therogoffs.com/cs80/manuals/CS80_Service_Manual/) with schematics and block diagram | [Arturia CS-80 V](https://www.arturia.com/products/software-instruments/cs-80v/overview), [Cherry Audio GX-80](https://cherryaudio.com/products/gx-80); [cs80maths](https://github.com/sdf-gr/cs80maths) (MIT, "not yet a calibrated replica") | Resonant high-pass and low-pass pair, filter envelope with start and attack levels, sine added after the filter | M | We don't know the patch Howell used |
| CS-80, complete | As above | As above | Eight voices of two layers, pressure for each key, ribbon, ring modulator with its own envelope, chorus and tremolo | XL | Built: Twin-77. Touch is most of the instrument |
| Jupiter-4 | [Service notes](https://archive.org/details/roland_JP-4_SERVICE_NOTES) with circuits, including the filter, arpeggiator and chorus | [Cherry Audio Mercury-4](https://cherryaudio.com/products/mercury-4); no open-source one found | Arpeggiator (up, down, both, random) that follows the song's tempo | M | [Two filter designs](https://en.wikipedia.org/wiki/Roland_Jupiter-4) were made; which one the BBC had is unknown |
| EMS vocoder | [Vocoder 2000 service manual](https://archive.org/details/ems_VOCODER-2000_SERVICE_MANUAL): 16 bands. The 5000 has 22 bands; I could not open the one page found that lists its schematics | [XILS 5000](https://www.xils-lab.com/store/xils-5000/), [Logic's EVOC 20](https://help.apple.com/logicpro-effects/mac/10.2/en.lproj/lgcef21816be.html); [Mutable Instruments Warps](https://github.com/pichenettes/eurorack/tree/master/warps) (MIT code) | Band-pass bank, envelope followers, voiced/unvoiced detector, frequency shifter, 22 x 22 patch board | L | The 14 middle bands' values aren't all in the manual |
| "Phaser": probably a Countryman 968 | [Maker's brochure](https://www.nicolascollins.com/semi-conducting/pictures/968brochure.pdf): a 0.1 to 30 ms controllable delay that can follow the signal's level; no schematic found | Any flanger, including Logic's | Modulated delay line, envelope follower | S, plus audio input | Howell said the unit had "gone wrong". The fault is part of the sound and is not documented |
| Tape machine | Method described by Howell and Ayres | Logic reverses audio but has no machine to play; [Airwindows](https://github.com/airwindows/airwindows) (MIT) and [AnalogTapeModel](https://github.com/jatinchowdhury18/AnalogTapeModel) (GPL, reference only) for tape colour | Recorder that plays back in reverse and at any speed, motor run-up, echo with feedback, tape colour | M | Reversing needs the whole phrase first, so it is record then play, not a live effect |
| Synthi 100, stage 1: the size of a Synthi A. Built: Grid-71 | [Filter model compared with a circuit simulation](https://dafx.de/paper-archive/details/y9N6dG2Rw_L1-hVzFviCrw) (abstract only read) | [synthi-js](https://github.com/AlexNisnevich/synthi-js) (no licence, so not reusable) | Diode ladder filter, trapezoid envelope, spring reverb, ring modulator, patch matrix | L | Any output can feed any input, so the engine must cope with loops: [how it does](matrix.md#loops) |
| Synthi 100, complete | [Operating manual](https://www.petetownshendsynthcollection.co.uk/ems-synthi/) for a restored unit, [module list](https://emssynthesisers.co.uk/emsprods.html); a [schematics scan](https://elektrotanya.com/ems_synthi_100_sch.pdf/download.html) is listed but not checked | [Centum](https://aletebon.com/en/centum/); [Synthi100](https://github.com/GeorgeKazakis/Synthi100) (no licence) | 12 oscillators, 8 filters, 3 envelopes, 3 ring modulators, 2 reverbs, octave filter bank, 256-step sequencer, two 60 x 60 matrices | XL | 7,200 pin positions can't each be a host parameter, and must still be usable on screen |

**Phaser identity.** The model comes from Equipboard's reading of the video; the BBC says only "phase shifter unit". The
brochure makes the 968 a flanger rather than a phaser: it delays the whole signal instead of shifting its phase in stages.

**Patents** should not stand in the way. The equipment was on sale by 1980, and patents from then have run out; Moog's
[ladder filter patent](https://patents.google.com/patent/US3475623A/en), for example, is listed as expired. I did not search
every maker's patents. Brand names are still protected, so our own names stay.

**Gaps in our framework** (`crates/synth-plugin`), each filled by the first build that needs it:

- no audio input, and the bundle is packaged as an instrument: filled by Chorus-82 for effects, and by Talk-77 for notes with audio;
- key pressure now reaches the synths, also through the Audio Unit wrapper. Whether Logic passes on the pressure of single keys is untested.

## How the theme shows each instrument

Two choices below favour the showcase over certainty. Both are marked, so nobody takes them for history.

| Part | Played on | Until that exists |
|---|---|---|
| Opening whoosh | Synthi 100 noise and falling oscillator, through the tape machine's run-up: Grid-71, patch Vortex Whoosh, into Tape-70, whose MOTOR is the run-up. **Our choice**; every setting is ours | (built) |
| Bass | CS-80 into the tape machine, reversed through reverb (Logic's: which one Howell used is unknown) | Twin-77, patch Vortex Bass, into Tape-70. The demo made so far uses Mono-82 ([demo](../demo/tape70-gulp.m4a), with our own reverb) |
| Melody | Odyssey: Duo-78, patch Vortex Melody | (built) |
| Answering phrase | Vocoder: Talk-77, patch Vortex Answer, or Talk-77 Insert with a CS-80 or Jupiter-4 chord as its carrier. The original input is unknown, and every setting is our guess | (built) |
| Middle eight | Jupiter-4 arpeggiator: Quad-78, patch Vortex Arpeggio. Every setting is our guess | (built) |
| Chords | Jupiter-4 and CS-80 together, following Ayres, although Howell's account differs | Quad-78, patch Vortex Chords, with Twin-77 (no patch for it yet) |
| Swirl | Synthi 100 and a recorded match, looped through the tape machine: Grid-71, patch Vortex Swirl, into Tape-70. **Synthi is our choice**; every setting is ours | (built, without the match) |
| Closing explosion | Odyssey through the phase unit, as Howell demonstrated in 1982: Duo-78 into Phase-74. Every setting is ours | (built) |

The best showcase is likely to be the parts one at a time, as in Howell's 1982 demonstration, then all together. Each instrument also gets
patches and a demo phrase of its own, so it isn't tied to one tune.

## Build order

Start one Logic project now with the stand-ins above, then swap in each instrument as it is finished. That gives every build
a musical test and always leaves something to play.

| Step | Build | New shared parts | Why here |
|---|---|---|---|
| 1 | Odyssey style synth: built, Duo-78 | 4075-type filter, high-pass, ring modulator, sample-and-hold, two-note keyboard | Plays the most famous part, well documented, needs no framework change |
| 2 | Jupiter-4 style synth: built, Quad-78 | arpeggiator over octaves, voice assigner with unison | Reuses the Juno-60's filter and chorus, with its own chorus sweep |
| 3 | Phase unit: built, Phase-74 | modulated delay line, envelope follower | Audio input came with Chorus-82 |
| 4 | Tape machine: built, Tape-70 | recorder with reverse and speed, echo | Uses step 3's audio input and delay |
| 5 | CS-80, stage 1: built, Twin-77 | resonant high-pass and low-pass pair, its filter envelope | Plays the bass |
| 6 | Vocoder: built, Talk-77, without the frequency shifter | band-pass bank, voiced/unvoiced detector | **The whole theme now plays on our own gear,** except the reverb. Twin-77 has no patch for the CS-80's chords yet |
| 7 | CS-80, complete: built, Twin-77 | key pressure, ribbon, tremolo | Playable from any keyboard: velocity, and the mod wheel for pressure |
| 8 | Synthi 100, stage 1: built, Grid-71 | diode filter that whistles, trapezoid envelope, spring reverb, recorder of keys, pin matrix | A playable small EMS synth in its own right |
| 9 | Synthi 100, complete | octave filter bank, larger sequencer, the full matrices | The matrix has been proved at a small size first. [What it would add](matrix.md#what-stage-2-would-add) |

Steps 1, 2, 3 and 5 don't depend on each other, so they can run as parallel threads if they agree who owns each shared part.

**For the "Frankenstein" synth,** each new block follows the [rules for a new synth](../CONTRIBUTING.md#to-add-a-synth-or-an-effect): cutoff in Hz, times in seconds,
nothing about the synth it came from. Three choices keep the parts mixable:

- the high-pass and low-pass are separate filters, joined only in the CS voice;
- the ring modulator, sample-and-hold and envelope follower take any signal, not a fixed oscillator;
- the arpeggiator outputs notes, so any voice can follow it.

## The 1963 and 1967 versions

Neither version used a synthesiser. The claim that the 1967 version was still Derbyshire's tape production with added
electronic effects and echo is **confirmed** by Ayres.

| Version | How it was made | Source |
|---|---|---|
| 1963 | Each note was recorded to tape separately, changed in pitch by tape speed, cut to length and spliced, then several machines were run together | [Ayres](https://web.archive.org/web/20110106235128/http://markayres.rwsprojects.co.uk/DWTheme.htm) |
| 1963 bass | A plucked string, plus a second electronic bass line. What was plucked is disputed: a string, a rack panel or a rubber band | Ayres; [Sound on Sound](https://www.soundonsound.com/people/story-bbc-radiophonic-workshop?page=4) |
| 1963 melody and swoops | Test oscillators, mostly the Workshop's Jason valve ones, turned by hand | [Derbyshire, quoted on WikiDelia](https://wikidelia.net/wiki/Doctor_Who) |
| 1963 hiss, bubbles and clouds | Filtered white noise | Ayres |
| 1967 | A copy of the August 1963 master with rising "electronic spangles", slightly different equalisation, and an echo with feedback. First heard in episode 2 of *The Faceless Ones*, April 1967; earlier Troughton episodes kept the 1963 music | Ayres |

To rebuild them we would need a sampled pluck of our own, a hand-swept sine and square oscillator, a band-pass on our
noise, and an echo with feedback. Logic's sampler and audio editor can do the splicing. The parts are size S; placing every
note by hand is the real work, and no synth removes it.

## Rights

General information for Australia and the UK, not legal advice. Several rights exist at once:

| What | Who and until when |
|---|---|
| The tune | Ron Grainer, who [died on 21 February 1981](https://en.wikipedia.org/wiki/Ron_Grainer). Life plus 70 years in [Australia](https://www.library.gov.au/services/copyright-library-collections/how-long-does-copyright-last) and the [UK](https://www.gov.uk/government/publications/copyright-notice-duration-of-copyright-term/copyright-notice-duration-of-copyright-term) means the end of 2051. Ayres names Warner Chappell as publisher |
| Howell's arrangement | May have its own copyright. UK law gives an [employee's work to the employer](https://www.legislation.gov.uk/ukpga/1988/48/section/11), so probably the BBC; not confirmed |
| The 1980 recording | 70 years from release in [both](https://www.legislation.gov.uk/ukpga/1988/48/section/13A) countries: the end of 2050, or 2051 if the single came out in 1981 (listings disagree) |
| Sound effects | Separate BBC recordings. The [BBC archive site](https://sound-effects.bbcrewind.co.uk/licensing) allows personal and educational projects and licenses other uses |

| Dean wants to | What applies |
|---|---|
| Play it at home | Low risk. The restricted act is performing [in public](https://www.legislation.gov.uk/ukpga/1988/48/section/19). Making and keeping recordings or notation is copying, though, and there is no blanket permission for that |
| Play it live | In Australia the venue's or promoter's licence normally covers a cover version; [report it to APRA AMCOS](https://www.apraamcos.com.au/resources/creativity/performing-covers). UK venues are licensed in a similar way; I did not check the terms. Check that a licence exists for a private or ticketed event |
| Release an audio recording | Needs a licence for the tune: in Australia, APRA AMCOS's Audio Manufacture Licence |
| Post a video | APRA AMCOS says a licence covers covers on YouTube, TikTok, Facebook and Instagram, for [personal and non-commercial use only](https://www.apraamcos.com.au/resources/get-paid/covers). Commercial use, which could include promoting the synths, needs the publisher's permission |
| Use any of the original recording, including one whoosh | Needs the owner's permission. Don't sample it |

**Get a lawyer or a licence first** for a commercial release, a close copy of Howell's arrangement on sale, use in a film or
show, or Doctor Who names, logos or pictures in the promotion.

**The showcase stays outside this repository.** In here: no BBC audio, no MIDI or notation of the tune, no copied service manuals, and demo phrases of our own.
Patches we write ourselves follow the existing rules in the [patch library](../patches/README.md).

## Decisions for Dean

1. **How far does "everything" go for the Synthi 100?** Stage 1 is built (Grid-71). Recommended: decide on the full console after
   using it. The full one is a project the size of the CS-80, for an instrument whose part in the theme is unknown.
2. **What do we compare with?** Without a reference we can only claim "in the style of". Running a commercial version beside
   ours would help: Oddity3, Mercury-4, CS-80 V, XILS 5000 and Centum are the candidates, and most cost money.
3. **Which controller for the CS-80?** The Launchkey's [pads sense pressure one by one](https://www.soundonsound.com/news/novation-unveil-launchkey-mk4-range);
   I found nothing saying its keys do. The choice is a keyboard with polyphonic aftertouch, or pressure on the pads only.
   Until then Twin-77 takes the mod wheel as pressure on every held key.
4. **Where will the showcase be seen?** Posting it for a personal project and using it to promote something are licensed
   differently. See [Rights](#rights) before recording a public version.

## Sources that could not be opened

- The 1982 video's captions (empty response from YouTube).
- The full text of the EMS filter paper (the paper archives refused or didn't answer).
- Anaphonic's Vocoder 5000 page (no response), so its schematics are unconfirmed.
- AustLII (blocked), so Australian terms come from the National Library.
