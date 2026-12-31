# Release notes for 0.4.0, begun

Not released. What belongs in them so far; the rest follows [0.3.0's](release-0.3.0.md).

**New in 0.4.0:**

- **A new synth: [Octa-R81](../plugins/octar81/README.md),** based on the Roland Jupiter-8. It has eight voices and two patches at once, and its filter is calculated from the parts in the original's circuit diagram. It hasn't been compared with a real one.
- **A new effect: [Phase-Se68](../plugins/phasese68/README.md),** a phaser based on the Shin-ei Uni-Vibe. The original's circuit, calculated part by part, makes both the sound and the pulse; its light bulb is a model. It uses 6 to 7 % of one core of an M5 Pro.
- **A new effect: [Wah-Du82](../plugins/wahdu82/README.md),** a wah based on the Dunlop Cry Baby, calculated part by part. Drag its treadle, automate it, or use a foot pedal over MIDI; for Logic Pro, which as far as we know sends no MIDI to effects, assign the pedal to the parameter. It uses 5 to 8 % of one core of an M5 Pro.
- **[Bass-R81](../plugins/bassr81/README.md) plays from the TB-303's circuit,** all of it: envelopes, accent, oscillator, filter and amplifier. **Its notes now start about 15 ms after the key or step, and accents after about 9,** as the circuit's do and as a recording of a real one bears out. If a bass line should sit where it did in 0.3.0, move its track 14 ms earlier. Notes also start more softly. **With VOLUME at its top it is 3 to 5 dB louder than in 0.3.0,** at 0.8 about as loud, and at 0.5 up to 2 dB quieter, because VOLUME turns as the original's does. It takes about 6 % of one core of an M5 Pro, where it took 1.
- **[String-A74](../plugins/stringa74/README.md)'s brass is calculated from its circuit's own transistors.** The horn is very slightly brighter, and many keys at once saturate a little. It takes about twice the processor time.
- **[Desk-E71](../plugins/deske71/README.md)'s filters 1 to 4 are calculated from their circuit's parts.** Low notes ring a little differently, and with RESPONSE turned down they are up to 3 dB louder below their frequency and about 3 dB quieter at it, so your own patches may need another level. A fast sweep from very low thumps, as in the circuit. Each filter in use takes about 4 % of one core of an M5 Pro.
- **Its filters 5 to 8 are calculated from their parts too,** and sound almost the same as before. Each takes 2 to 4 %, and 7 to 8 % with loud noise.
- **Its ring modulators are calculated from their parts.** Moderate sounds are as before. With more than about 2 V at input B, that sound itself comes through, as in the circuit; turn it down for a clean ring modulator. Its sound is turned over against 0.3.0's, which matters if you mix it with what goes into it. Each takes 2 to 5 % of one core of an M5 Pro, about 8 % with noise.
- **Its sines and triangles come from their circuit's parts.** Off the middle, SHAPE gives slightly different waves to the left and to the right. **A triangle leaned to the right now sits lower, as in the circuit,** by up to a third of its height, so if you use one as a control voltage, you may have to turn up what it controls. High sines are a little quieter, 0.7 dB at 8 kHz.
- **There is no CLAP version any more.** Bitwig, REAPER, FL Studio and the others that took it take the VST® 3. On a Mac, each VST 3 you install removes the CLAP of the same synth, and on Windows the installer removes them all, if you install the same way as before, for everyone or only for you. **If a project uses one, stay on 0.3.0 until it is finished,** or write down its settings: the project
  won't find the synth, and the VST 3 can't read what the CLAP saved.
- **The Mac installer is much smaller, and there are two:** one for Apple silicon and one for Intel, each about 20 MB in place of 399. **If you move to a new Mac with Apple silicon** and bring your files along from an Intel one, install the Apple silicon version there.
- **To remove it from a Mac,** use the `Uninstall.command` that this version installs. An older copy of it doesn't find the new files.

**Under "Install",** both file names with `SHA-256 OF THE PKG` (Apple silicon) and `SHA-256 OF THE INTEL PKG`, and how to see which Mac you have: Apple menu > About This Mac says "Chip" for Apple silicon and "Processor" for Intel. If your music software runs under Rosetta, take the Intel one.

**On the page itself,** a section "Code signing policy" with the text from the [README](../README.md#code-signing-policy).
