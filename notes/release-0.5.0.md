# Release notes for 0.5.0, begun

Not released. What belongs in them so far; the rest follows [0.4.0's](release-0.4.0.md).

**New in 0.5.0:**

- **A new effect: [Plate-Et57](../plugins/plateet57/README.md),** a plate reverb based on the EMT 140. It plays all 26,500 resonances of the steel sheet, and DECAY moves its damper, also while it sounds. Its decay follows EMT's printed curves, or recordings of a real one. It uses 3 to 4 % of one core of an M5 Pro.
- **A new effect: [Chorus-Bo85](../plugins/chorusbo85/README.md),** a stereo chorus with four buttons, based on the Boss DC-2 Dimension C. Its circuit is calculated from its parts, with models of its two delay chips and of the chip that keeps their noise down. How fast the original's delays run is calculated and not measured. It uses 3 to 4 % of one core of an M5 Pro while something plays.
- **A new effect: [Chorus-R79](../plugins/chorusr79/README.md),** a studio chorus with four buttons, based on the Roland Dimension D. Each side also gets the other's delayed sound, so it widens a sound and hardly moves it. Its circuit is calculated from its parts, and its delays are those that the original's service notes print. It uses 4 to 5 % of one core of an M5 Pro while something plays.
- **A new effect: [Filter-Mu72](../plugins/filtermu72/README.md),** a filter that each note sweeps up or down, the harder you play the further, based on the Musitronics Mu-Tron III. Its circuit is calculated from its parts. How fast its light sensors react is an assumption. It uses about 3 % of one core of an M5 Pro with a guitar.
- **A new effect: [Echo-R77](../plugins/echor77/README.md),** a tape echo based on the Roland RE-301, with three heads, sound on sound, a chorus and a spring. Set its time in milliseconds or by the song's tempo. Its amplifiers are calculated from their parts; its heads are fitted to a measured RE-201. It hasn't been compared with a real RE-301. It uses 5 to 8 % of one core of an M5 Pro, and next to nothing in silence.
- **[Drum-K79](../plugins/drumk79/README.md)'s hi-hats are brighter,** by 2 to 4 dB above 15 kHz, as their circuit and a recorded KR-55 are. They are as loud as before, so your rhythms keep their balance.
- **Effects tell a host that uses Audio Units when their tail changes,** so that a bounce doesn't cut it off: Plate-Et57's DECAY takes it from 2 to 32 seconds, and the feedback of Echo-R77 and Pitch-Ev75 can make it endless. All effects now give their tail before they have played, too. VST3 has no such message; there the host has to ask.
