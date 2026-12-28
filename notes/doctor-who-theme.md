# Can we rebuild the 1980 Doctor Who theme?

Checked 28 Dec 2026. This is research and a recommendation; nothing has been built or compared with the record by ear.

## Recommendation

**Yes, and without cloning most of the gear.** Peter Howell's 1980 version is a few plain synth parts plus careful tape
work. Three new things are worth building:

1. **An ARP Odyssey style synth.** It plays the opening melody, and Howell demonstrated the closing explosion on one.
2. **A bass voice cut down from the CS-80.** Howell says the CS-80 played the bass and nothing else, so the other seven
   voices, the ribbon and the pressure-sensitive keyboard can go.
3. **A short modulated delay, as an effect.** The broken "phaser" was probably a voltage-controlled delay. The Juno-60's
   chorus needs the same block.

**Leave out:** the Synthi 100 (Howell used it, but no source says for what) and a full CS-80.
**Fake first:** the vocoder with Logic's own, the Jupiter-4 with the Juno-60 style synth, and the backwards reverb by
reversing audio in Logic.

**Before building any of it, make a mock-up** in Logic with Poly-78, Mono-82 and Logic's effects. It shows which sounds
fail to convince, and so which of the three to build.

The 1963 and 1967 versions are a different job: tape editing of single notes, not synths ([below](#the-1963-and-1967-versions)).

The [interactive diagram](doctor-who-theme-flow.html) shows each part from source to mix (download it and open it in a browser).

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
channel. I did not watch it: YouTube returned empty captions, so this note uses the BBC's description and the quotes on
[Equipboard](https://web.archive.org/web/20251008221729/https://equipboard.com/pros/peter-howell). Treat it as a
simplified demonstration, two years after the session. The vocoder in it is a
[Roland SVC-350](https://articles.roland.com/doctor-who-theme-1980-by-peter-howell/), not the EMS; by 1984 the EMS was
["largely retired"](https://www.muzines.co.uk/articles/the-sound-house/3292) in favour of Roland's.

**What no source I found gives:** any synth settings, what was fed into the vocoder, and the reverb used on the bass. Those have to
come from listening. Howell's book *Radiophonic Times* (2021) may say more; I have not read it.

## The gear: what exists and what we lack

Sizes compare the rows with each other. "Have" means in `crates/synth-dsp` today: saw, pulse, triangle and hard sync
oscillators, a four-pole low-pass, ADSR, LFO (with random steps), noise, note handling and 2x oversampling.

| Gear | Public information | Existing versions | New reusable parts | Size | Main risk |
|---|---|---|---|---|---|
| ARP Odyssey Mk III | [Service manual](https://archive.org/details/arp_ARP_Odyssey_Service_Manual), covering 2820-2823, with the 4075 filter's parts list | [GForce Oddity3](https://www.gforcesoftware.com/product/oddity3/); [Andoracle](https://github.com/mikeyoung/andoracle) (MIT, browser) | 4075-type low-pass, plain high-pass, two-note keyboard, sample-and-hold mixer, ring modulator, attack-release envelope | M | The filter's character: nothing here to compare with |
| CS-80, bass voice only | [Service manual](https://therogoffs.com/cs80/manuals/CS80_Service_Manual/) with schematics and block diagram | [Arturia CS-80 V](https://www.arturia.com/products/software-instruments/cs-80v/overview), [Cherry Audio GX-80](https://cherryaudio.com/products/gx-80); [cs80maths](https://github.com/sdf-gr/cs80maths) (MIT, "not yet a calibrated replica") | Resonant high-pass and low-pass pair, filter envelope with start and attack levels, sine added after the filter | M | We don't know the patch Howell used |
| CS-80, whole | As above | As above | Also two layers of eight voices, per-key pressure, ribbon, ring modulator, chorus and tremolo | XL | Performance controls are most of the instrument |
| Jupiter-4 | Service notes exist ([ManualsLib](https://www.manualslib.com/manual/1011906/Roland-Jp-4.html), which blocked my check) | [Cherry Audio Mercury-4](https://cherryaudio.com/products/mercury-4); no open-source one found | Arpeggiator that follows the song's tempo, chorus | S after the Juno-60, M alone | [Two filter designs](https://en.wikipedia.org/wiki/Roland_Jupiter-4) were made; which one the BBC had is unknown |
| EMS vocoder | [Vocoder 2000 service manual](https://archive.org/details/ems_VOCODER-2000_SERVICE_MANUAL): 16 bands. The 5000 has 22 bands; I could not open the one page found that lists its schematics | [XILS 5000](https://www.xils-lab.com/store/xils-5000/), [Logic's EVOC 20](https://help.apple.com/logicpro-effects/mac/10.2/en.lproj/lgcef21816be.html); [Mutable Instruments Warps](https://github.com/pichenettes/eurorack/tree/master/warps) (MIT code) | Band-pass bank, envelope followers, voiced/unvoiced detector | M | Needs audio input, which our plug-ins don't have |
| "Phaser": probably a Countryman 968 | [Maker's brochure](https://www.nicolascollins.com/semi-conducting/pictures/968brochure.pdf): a 0.1 to 30 ms controllable delay that can follow the signal's level; no schematic found | Any flanger, including Logic's | Modulated delay line, envelope follower | S, plus audio input | Howell said the unit had "gone wrong". The fault is part of the sound and is not documented |
| Tape: reversing, splicing, run-up | Method described by Howell and Ayres | Logic reverses audio itself; [Airwindows](https://github.com/airwindows/airwindows) (MIT) and [AnalogTapeModel](https://github.com/jatinchowdhury18/AnalogTapeModel) (GPL, reference only) for tape colour | None at first. Later a tape echo, from the modulated delay line | S | Placing the reversed reverb by ear |
| Synthi 100, whole | [Module list](https://emssynthesisers.co.uk/emsprods.html): 12 oscillators, 8 filters, two 60 x 60 patch boards, sequencer | [Centum](https://aletebon.com/en/centum/); [Synthi100](https://github.com/GeorgeKazakis/Synthi100) (no licence, so not reusable) | Diode filter, trapezoid envelope, spring reverb, patch matrix | XL | No known part to aim at |
| Synthi 100, cut down | As above | [synthi-js](https://github.com/AlexNisnevich/synthi-js) (no licence), an EMS Synthi A | Three oscillators, one filter, ring modulator, trapezoid envelope and a small matrix | L | Useful for sound effects, not needed for this tune |

**Phaser identity.** The model comes from Equipboard's reading of the video; the BBC says only "phase shifter unit". The
brochure makes the 968 a flanger rather than a phaser: it delays the whole signal instead of shifting its phase in stages.

**Patents** should not stand in the way. The equipment was on sale by 1980, and patents from then have run out; Moog's
[ladder filter patent](https://patents.google.com/patent/US3475623A/en), for example, is listed as expired. I did not search
every maker's patents. Brand names are still protected, so our own names stay.

**A gap in our framework.** Every plug-in we build is an instrument with no audio input (`crates/synth-plugin`), packaged as
one (`scripts/Info.plist.in`). A vocoder or flanger that processes a track needs an effect version of both. The arpeggiator
needs the host's tempo, which `synth-plugin` does not pass on yet.

## The smallest convincing set

| Part | Use | Compromise |
|---|---|---|
| Bass | CS-style bass voice; Mono-82 or the Minimoog style synth in the mock-up | One voice instead of eight |
| "Gulp" before the bass | In Logic: record the bass, reverse it, add reverb, record that, reverse again, move it slightly early | None: this is Howell's method |
| Melody | Odyssey style synth; Mono-82 in the mock-up | None |
| Answering phrase | A Logic vocoder on a Poly-78 chord | Different bands; the original input is unknown |
| Middle eight | Juno-60 style synth with an arpeggiator and chorus | Different oscillators and filter from the Jupiter-4 |
| Chords | Poly-78 or the Juno-60 style synth | The sources disagree about the original anyway |
| Whoosh and swirl | Our own noise and recorded match flare, with speed ramps, echo and splicing in Logic | None of Derbyshire's recording, for the reasons under [Rights](#rights) |
| Explosion | Odyssey style noise burst through the modulated delay | The fault has to be invented |

## Build order

| Step | Build | Why here |
|---|---|---|
| 0 | Mock-up in Logic | Cheapest test of everything below, and it can cancel steps |
| 1 | From the Juno-60 and Minimoog threads: modulated delay line, tempo-following arpeggiator and transistor ladder, each as its own `synth-dsp` block | They are building close relatives of these now. Asking early avoids separating them later |
| 2 | Odyssey style synth | Two parts of the theme, well documented, and a good instrument in its own right |
| 3 | Effect plug-ins, starting with the modulated delay | Small first effect that proves audio input for the vocoder |
| 4 | CS-style bass voice | Its high-pass and low-pass pair is the most useful new filter for a later mixed synth |
| 5 | Vocoder, only if Logic's fails the mock-up | Needs step 3 |
| 6 | Jupiter-4 style synth, only if the Juno-60 fails the mock-up | Mostly parts from step 1 |

**For the "Frankenstein" synth,** each new block follows the rule in the [README](../README.md): cutoff in Hz, times in seconds,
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
| Post a video | APRA AMCOS says a licence covers covers on YouTube, TikTok, Facebook and Instagram, for [personal and non-commercial use only](https://www.apraamcos.com.au/resources/get-paid/covers). Commercial use needs the publisher's permission |
| Use any of the original recording, including one whoosh | Needs the owner's permission. Don't sample it |

**Get a lawyer or a licence first** for a commercial release, a close copy of Howell's arrangement on sale, use in a film or
show, or Doctor Who names, logos or pictures in the promotion.

**In this repository:** no BBC audio, no MIDI or notation of the tune, no copied service manuals, and demo phrases of our own.
Patches we write ourselves follow the existing rules in the [patch library](../patches/README.md).

## Decisions for Dean

1. **How close?** Recognisable from the first bar, or able to stand beside the record? The second makes the vocoder and
   Jupiter-4 steps more likely.
2. **Mock-up first?** Recommended. It needs someone to judge each part by ear.
3. **Do we want effect plug-ins at all?** They are new ground for the framework, and Logic's flanger may do.
4. **Home, stage or published?** Publishing decides whether to get licences before work starts.

## Sources that could not be opened

- The 1982 video's captions (empty response from YouTube).
- ManualsLib (refused automated access), so the Jupiter-4 service notes are unread.
- Anaphonic's Vocoder 5000 page (no response).
- AustLII (blocked), so Australian terms come from the National Library.
