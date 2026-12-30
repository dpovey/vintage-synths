# Synths to build next

A list for whoever picks the next synth, from a search for manuals and recordings on 29 December 2026. The Jupiter-8 is started, ahead of its turn ([plan](octar81.md)); nothing else here is. "Size" compares the rows with
each other. No synth has been compared with a recording below, and none may be shipped from here without checking its licence again.
Pedals and studio units have [a list of their own](next-effects.md).

## The order

| | Based on | Why | Manuals | To compare with | Size | Main risk |
|---|---|---|---|---|---|---|
| 1 | Casio CZ-101 (1984) | phase distortion, which no synth here has; no samples | [service notes](https://archive.org/details/synthmanual-casio-cz-101-and-cz-1000-service-notes), [owner's manual](https://archive.org/details/synthmanual-casio-cz-101-owners-manual) (neither opened yet) | MAME's [model of its sound chip](https://github.com/mamedev/mame/blob/master/src/devices/sound/upd933.cpp) (BSD-3-Clause); [8-bit recordings from the line out](https://files.scene.org/view/mirrors/flerp/.2/Music/Sample/cz-101.txt), some of them poor | S-M | the model may be wrong where the recordings are too poor to show it |
| 2 | Roland TR-909 (1983) | completes the set with Drum-R80 and Bass-R81 | [service notes](https://archive.org/details/synth_Roland_TR-909_service_notes), with pictures of the sounds on an oscilloscope | [160 recordings of one unit](https://aminet.net/package/mods/smpl/tr-909), 16-bit, with the knobs' positions in the file names; free to copy unchanged, not for profit | S-M | the hi-hats and cymbals are samples, so we need our own or free ones |
| 3 | Mellotron M400 (1970) | the best-known tape keyboard; nothing here has a recording under every key | [owner's manual and maintenance sheets](https://www.outofphase.fr/en/mellotron-m400-en/); no full service manual found | the recordings it would play, [below](#the-mellotrons-recordings) | S-M | who owns the original tapes' sounds isn't settled |
| 4 | Roland Jupiter-8 (1981) | the best-known synth missing here | [service notes, second edition](https://el34world.com/charts/Schematics/files/Roland/Roland_jupiter_8_service_maunal.pdf), with circuit diagrams | [Legowelt's samples](https://archive.org/details/legowelt-jupiter-8-sample-pack): by their names finished patches, without settings | M | no plain waves or filter sweeps found; close to Quad-R78, Poly-R82 and Octa-Ob80 |

A small extra at any time: the **Casio VL-1** (1979), a calculator with a synth in it. There are a [service manual](https://www.manualslib.com/products/Casio-Vl-1-694219.html)
and [recordings of its rhythms](https://archive.org/details/Casio_VL-1_Rhythms), marked public domain.

## The Mellotron's recordings

The synth would ship without them. It would link to them and read the folder a user chooses, theirs or anybody's, and have a few plain sounds of our own to start with.

- **The set:** 23 sounds of 35 keys each, about 520 MB, from an M400S and an M4000 by the owner of Leisureland: [copy on GitHub](https://github.com/ExistentiaVirae/Mellotron-SFZ),
  [the original page, archived](http://web.archive.org/web/20260613214853/http://leisureland.us/mellotron.htm). Flute, violins, strings, cello, two choirs, brass, saxophones, organs and more.
- **Checked:** 12 files of the choir, flute and string section are mono, 16-bit, 44.1 kHz and 7.4 to 8 seconds long, like the tapes, and none clips. Nobody has listened to them yet.
- **Terms,** as the copy quotes them: "free to use, but cannot be used in any commercial, for profit software". This project is free and not for profit, so using them fits. They
  still stay out of the repo and the installers: our MIT licence lets others sell what is in them, which these terms don't.
- **To do before a release:** ask the recordings' maker, or Streetly Electronics, who made the original, whether we may point to them.

## Later

| Based on | Size | What there is, and what is missing |
|---|---|---|
| Hammond B-3 with a Leslie speaker | M-L | [Service manual](https://archive.org/details/HSM4952016) and [measurements of a Leslie's horn](https://ccrma.stanford.edu/~jos/doppler/Leslie_Free_Field_Horn_Measurements.html). No dry recordings of single drawbars found. The samples in [vesper-b2-vst3](https://github.com/manueljcamargop/vesper-b2-vst3) are calculated, not recorded. |
| Rhodes | L | [Service manual](https://archive.org/details/fender_Rhodes_Keyboard_Instruments_Service_Manual) and [recordings at up to five levels](https://github.com/sfzinstruments/jlearman.jRhodes3d), made with EQ. Their licence is CC BY in one place and non-commercial in another. |
| Wurlitzer 200A | L with the Rhodes | [Service manual](https://archive.org/details/wurlitzer-200-and-200-a-service-manual). The one direct recording found is [sold](https://benjamindehli.github.io/MidnightWurli/), and of soft playing only. |
| Casio SK-1 | S-M | [Service manual](https://archive.org/details/Casio_SK-1_Service_Manual). Sample-F83 covers much of the sampling, and its own sounds would have to be ours. |
