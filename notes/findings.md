# Findings: vintage-synths

Current findings by area; superseded findings are under "History" at the end, unchanged.
Status: current | superseded by F-n (date) | retracted (date).
Strength: measured | estimate | unverified | negative.
Names: findings of 29 December 2026 and before use the plug-ins' earlier names, without the maker's letters (Mono-82 is now Mono-R82, String-74 is String-A74); `notes/names.md` has them all.

## Plug-in route

- **F-22** (2026-12-28, measured) nih-plug (ISC) as CLAP, wrapped to AUv2 by clap-wrapper (MIT), works for an instrument:
  notes, CC, state and the egui editor all pass the offline host, with no GPL crate linked. Pitch bend arrives as a tuning
  event for all notes, not as pitch bend; until `synth-plugin` handled that, a keyboard's pitch wheel did nothing in any
  of the synths. Evidence: `scripts/check.sh` (the bender checks).
- **F-74** (2026-12-28, measured) The same route works for an effect: it takes stereo or mono, gives stereo or mono, adds no
  latency and passes the offline host. Evidence: `crates/synth-plugin/src/outboard.rs`,
  `scripts/check.sh` (`chorusr82`). It passes auval, with a warning that the wrapper accepts MIDI though an `aufx` takes none.
  Affects: a vocoder and a flanger. Not tried in Logic.

## Circuit solver

- **F-1690** (2027-01-01, measured) The plug-in's and the article's copies of a circuit had drifted apart. In the TR-808's bass drum, the first that was compared part by part, R170 was 465 kΩ in Drum-R80 and 470 in the article, whose longest ring was 900 ms to a tenth for 1,245 with 465;
  and VR6 and C43, which are in series, had changed places. So parts are now written once. Evidence: `circuits/README.md`, `learn/checks/parts.mjs`, `circuits/drumr80/bass.txt`. Affects: every circuit in `circuits/to-do.txt`, which hasn't been compared.
- **F-1691** (2027-01-01, measured) Made from its list, Drum-R80's bass drum is the same: at most 4.2e-11 V off the one typed into the program, in 21 runs of 0.6 s at 88.2, 96 and 384 kHz, with strokes of 4.4, 9 and 14.4 V, the knobs at both ends and between, and DECAY and TONE moved while it sounds. Evidence: both circuits run side by side in one test; `plugins/drumr80/src/kit/drawn.rs`.
- **F-1020** (2027-01-01, measured) What every plug-in costs, main at a878e362, in millions of instructions for a second of sound at 48 kHz: the 24 that don't play from circuits take 7 to 200 when idle and 20 to 1,300 with everything at once. Those that do took up to 4,400, and three of them went on at 390 to 1,200 for a whole song once a key had been touched.
  Instructions repeat to half a percent whatever else runs on the Mac, percentages of a core don't. Evidence: `scripts/cost.py`. Affects: where to look for speed.
- **F-1021** (2027-01-01, measured) The pedals' circuits cost half as much for a guitar, with the same limit for the rounds. Millions of instructions a second, before and after: Drive-Pc79 2,131 and 964, Phase-Se68 1,092 and 566, Wah-Du82 458 and 226. With white noise at full scale: 5,392 and 2,853, 2,918 and 2,325, 710 and 570. Fuzz-Eh70: 1,488 and 612, with noise 2,413 and 1,433. Phase-Mx74: 706 and 287, with noise 1,652 and 745, which is 3 and 8 % of one core where F-1140 had 4 to 5 and up to 9. Filter-Ma74: 366 and 239, with noise 758 and 469, which is 2 and 4 %. Bass-R81's phrase: 1,265 and 945; String-A74's: 964 and 510. By themselves, without the plug-in: 2,227, 1,133 and 457; with shut parts that ask for no round, parts side by side and a curved guess 1,122, 701 and 245; with a loop for each kind of part 970, 549 and 208.
  Evidence: `crates/synth-dsp/src/steps.rs`, `scripts/cost.py`. Affects: every circuit in `Steps`.
- **F-1022** (2027-01-01, measured) The cheaper rounds hardly change the sound. Against the solver before, the difference is at least 130 dB below the sound for a guitar through the four pedals, 138 in Octa-R81, 134 in Bass-R81, 143 in Drum-K79, 107 in Grid-E71, 120 in Desk-E71 but for one patch, Siren Court, with 83, and 150 in Drum-R80 but for Ghost Train with 100, at worst over all their patches. Each of Drum-R80's sounds by itself is at least 148 dB above it, and a guitar through Phase-Mx74 at six settings 111. Through Filter-Ma74 a guitar is at least 127 dB above it at five settings, and white noise at full scale at four of them too. At the fifth, FILTER RANGE at 80 %, the noise is only 28 dB above it. That is the filter itself: there a millionth more at the input changes the sound by 21 dB below it, with either solver, and neither leaves a sample of 480,000 unsolved. The two are equally loud within 0.001 dB. In no patch of Desk-E71 or Grid-E71 does a third of an octave change by 0.01 dB. Siren Court's 83 depends on how long it is played: with one held note 96 dB after 0.2 s, 86 after 1 s, 75 after 4 s and 61 after 19 s, because its two whistles sing a few millionths of a hertz from where they did and drift apart.
  That holds for the patches, not for every setting. Of 288 settings each, 42 of Grid-E71's filter differ by more than -120 dB (the median by -160), and 66 and 89 of Desk-E71's low-pass and high-pass filters. The large ones are saws into a filter that sings or nearly does, and noise of 15 V into the high pass at 8 kHz: there both answers hang on the least thing and part slowly. The ring modulators stay at least 150 dB below the sound.
  String-A74's 8' filters, which went from `Module` to `Steps`, are 104 dB below at worst and 143 in the median patch. Loud noise is the exception, because a sample that isn't solved in time is heard: in 60 pieces of white noise at full scale through Phase-Se68, 4 s each in stereo, the solver before missed 163 samples and this one 156 of 46 million. The two differed by up to 0.2 of full scale in six of the pieces, each where only the solver before had missed a sample.
  Evidence: every patch played by both builds; `Steps::missed`. Affects: whether patches have to be set again; they don't.
- **F-1023** (2027-01-01, negative) A looser limit for the rounds isn't worth what it costs. Four times as loose, Phase-Se68 differs by -119 dB and saves 7 %; sixteen times, Drive-Pc79 differs by -101 dB with noise. Affects: `Curve::near`.
- **F-1024** (2027-01-01, negative) The order of elimination that the solver chooses is nearly the best there is: of 150 orders chosen partly by chance, the best needs 1 to 3 % fewer sums in circuits of 25 to 46 nodes and at most 9 % fewer in small ones. Affects: `Steps::write`; no search was built.
- **F-1025** (2027-01-01, measured) Code written before pays for every stock circuit. Octa-R81's filter went by lists: 1,346 and 696 million for music. String-A74's 8' filters went by whole matrices: 886 and 453. Drum-K79's snare drum and congas too: 2,213 and 1,894 with every drum at once, where its hi-hats, cymbal and cow bell, which aren't in the solver, are most of the rest.
  Evidence: `scripts/cost.py`. Affects: Octa-R81, String-A74, Drum-K79.
- **F-1029** (2027-01-01, negative) A filter that stands still while only a shut envelope hears it thumps when the next note comes. It wakes with the charge from before the pause, and its input has gone on meanwhile. Desk-E71 with filter 1 at 60 Hz, RESPONSE 0 and a pause of 4 s: the peak of the first 50 ms is 0.031 instead of 0.0017, 25 dB more; at 250 Hz 6.7 dB more; with oscillator 10 at its FREQUENCY 26 dB more. Its patch Comb Works was up to 8.5 dB louder for 450 ms, and Grid-E71 up to 9 dB.
  In Grid-E71 a shut envelope isn't silent either: by its circuit oscillator 1 gets through 50 dB below the note, and 40 dB below it through the filter, and standing still cut that off. It had saved about half of what both synths cost in silence; both go on again. Evidence: `a_note_after_a_pause_finds_a_low_filter_where_it_would_have_gone` in `plugins/deske71/src/voice/tests.rs` and `plugins/gride71/src/voice/tests.rs`. Affects: Desk-E71, Grid-E71, and any circuit that remembers and that a plug-in would like to stop.
- **F-1030** (2027-01-01, measured) Written code fits a circuit only if its lists don't hang on what a number comes to. Two things broke that. A number that is 1 on paper came out as 1 at one sample rate and next to it at another, and a factor of 1 needs no multiplication: String-A74's filters went by the lists at 44.1 kHz so. And the parts lie sorted by kind, so a diode that is taken out by turning it into another kind gets another place: the Rat's circuit went by the lists without its diodes.
  Now only a 1 that stands in the equations saves its multiplication, and `Curve::gone` gives a part that isn't there and stays of its kind. With both, the Rat's lists stay the same with any part another value, taken out or bridged. Evidence: `a_part_that_is_all_but_gone_changes_no_sum` in `crates/synth-dsp/src/steps/tests.rs`, `code_is_current`. Affects: every circuit with written code, and any that is changed while it plays.
- **F-1031** (2027-01-01, measured) Written code brings its order of divisors with it, and that order can be unsound once a part is out. With an op-amp's 1 kΩ of feedback at 10^12 Ω, a divisor was 8·10^-12 of the largest in its place: Desk-E71's low-pass missed 60 of 300 samples and was off by up to 6.8 V, Grid-E71's filter 17 and 27 V. The solver's own order missed none.
  Now a given divisor below 10^-6 of the largest sends the circuit to the lists in the solver's own order. Of 4,204 circuits with a part taken out, bridged or changed, 222 go that way, and no answer is further off than by that order. Before, 23 were, by 3 µV to 27 V, not counting Drum-R80's cymbal where it runs away. As drawn, the smallest is 2.6·10^-5 (String-A74 at 1.58 MHz), so all our circuits keep their code from 8 kHz to 1.6 MHz.
  By the lists an answer is right, and slower. In Desk-E71's filter without that resistor, 5 V of noise makes the solver miss samples in its own order too. Evidence: `SOUND_GIVEN` in `crates/synth-dsp/src/steps.rs`, `a_part_taken_out_is_solved_as_well_as_without_the_code` in both filters. Affects: every circuit that is changed while it plays.
- **F-1032** (2027-01-01, measured) What the youngest circuits cost with the cheaper rounds, as plug-ins at 48 kHz, in millions of instructions a second for a guitar and for white noise at full scale. Fuzz-Da66: 469 and 1,057 with the germanium pair, 607 and 1,446 with the silicon one, 294 and 632 with the booster, which is 4, 6 and 3 % of one core of an M5 Pro, and 16 % at most. Drive-Ib79: 815 and 1,482 in every version within 5 %, 6 and 15 %. Phase-Mx75: 186 and 307, 2 and 3 %. Flange-Eh78: 278 and 292, 2 %, and 438 and 3.7 % where its delay is shortest and stands still. Drum-R83: 508 to 1,334 for its own patterns, 5 to 12 %, and 2,946 with every drum eight times a second, 30 %.
  With their sweeps going on at rest, Phase-Se68 takes 47 million then, 0.4 %, and Phase-Mx74, Phase-Mx75 and Flange-Eh78 19 to 24, 0.2 %; the plug-ins without one take 16. All of these but Flange-Eh78, which has no such code, go by their written code at each of 78 host rates from 8 to 768 kHz, and a knob can't change that, because the choice is made when a circuit is built. Evidence: `scripts/cost.py`, `code_is_current`. Affects: the manuals, `notes/circuit-solver.md`.
- **F-710** (2026-12-31, measured) Phase-Se68's solver and ngspice agree better than its tests say once both have the same transistors: within 0.03 dB for small sounds from 10 Hz to 20 kHz, dark and at the mean, and within 0.2 dB in every harmonic louder than −60 dB, for a tone of 1 kHz from 0.2 to 4 V in VIBRATO.
  What is left against the drawing is the Early effect, which ours leaves out: up to 0.8 dB, beside a notch, and 0.9 dB in a harmonic. With the sensors bright the step at 96,000 samples a second costs up to 1.4 dB, at 20 kHz, and puts the upper notch 3 % low; four times as fine, 0.09 dB.
  Evidence: `scripts/fxmatch.py curve vibe dark mean bright`, `drive vibe mean,vibrato=1 --hz 1000`. Affects: Phase-Se68; how to read a difference from ngspice.
- **F-711** (2026-12-31, measured) EGFxSet's recordings can be used note by note, and they show how a real unit moves: its MXR Phase 45 goes round 1.92 times a second and its Boss CE-3 2.16, each the same in four notes, with rates given as 120 bpm. A RAT, which doesn't move, gives no speed, nor does the Mooer E-Lady, too slow or too uneven for notes of 5 s. Dry and wet start within 10 samples of each other.
  Evidence: `scripts/fxmatch.py movement`, `notes/fxmatch.md`. Affects: the Phase 45, the CE-3 and the Rat in `notes/next-effects.md`; narrows F-570.
- **F-712** (2026-12-31, negative) Single files of SignalTrain can't be fetched: it is one compressed archive of 20.7 GB, and the copy on Hugging Face has only a description. Evidence: the file list of [its record](https://zenodo.org/records/3824876). Affects: the LA-2A in `notes/next-effects.md`; F-564.

- **F-575** (2026-12-30, measured) Modules solved each on its own and linked give the same answer as the circuit in one piece: with a tight limit to 1e-12, with the one used to 2e-5 V of 4.9, for two stages with diodes and transistors that load each other. Evidence: `linked_modules_are_the_whole_circuit` in
  `crates/synth-dsp/src/solver/tests.rs`, `notes/circuit-solver.md`.
- **F-896** (2027-01-01, measured) `Steps::shared` solves a sample in which a switch flips once for each side of the edge, both from the same start, and takes the mean by how long each lasts. In a diode that a square of 5.4 kHz switches at 48 kHz, the capacitor's voltage is then 6 mV off a calculation fifty times as fine; with one solution at the voltage in the middle it is 60 mV off, and with edges on whole samples 11.
  With the oscillators' edges spread over two samples as well, it lets Drum-R80's cow bell play from its whole circuit: its strongest false line is 101 dB below its loudest, for 51 with the formula. Evidence: `an_edge_counts_for_its_share_of_a_sample`, `the_cowbell_folds_back_little`. Affects: circuits that a square wave switches; F-899.
- **F-604** (2026-12-31, measured) Eight voices of Bass-R81's whole filter as a list of steps, made while the plug-in runs (`crates/synth-dsp/src/steps.rs`), take 5.5 to 9 % of one core of an M5 Pro, 0.4 to 0.45 of the general code's time, and differ from it by 1e-11. Making the list takes 0.5 ms. That is with the knobs at rest: with the resonance moving at every sample they took 10.3 % where they had taken 8.3.
  For one voice the general code is faster, 1.4 to 2.7 % against 2.5 to 4.4. The whole voice of the plug-in takes 2.6 to 3.8 % with the circuit and 0.9 to 1.2 with the formula. Evidence: `cost` and `its_steps_are_the_whole` in `crates/synth-dsp/src/bass_filter/tests.rs`, `the_formula_and_the_circuit` in `plugins/bassr81/src/voice/tests.rs`.
  Affects: which synths can play from their parts.
- **F-605** (2026-12-31, measured) Parts that feed themselves, which make a switch with a memory, settle on an answer that lasts: in every one of 40,000 samples of noise at loop gains of 0.5 to 10, within 1e-6 of their own volts, and in all of 20,000 behind a moving resistor. In 400 circuits put together
  by chance, each with an amplifying pair, two diodes and a moving resistor, 148 of 2.4 million samples were silent because no answer was found in time, and in 35 of 600,000 the two solvers differed by more than 1 mV, as they may where a circuit has two places to rest.
  In 1,500 such circuits none stayed silent after input that was no number; before a voice that has little time left was given more, and one that is silent for 256 samples emptied, about 100 did. Evidence: `a_pair_that_feeds_itself_settles` in `crates/synth-dsp/src/solver/tests.rs`; `a_switch_behind_a_moving_resistor_settles` and
  `circuits_by_chance_give_what_a_module_gives_and_each_voice_its_own` and `after_input_that_is_no_number_it_plays_on` in `crates/synth-dsp/src/steps/tests.rs`.
- **F-680** (2026-12-31, measured) The circuits that the solver plays have the drawings' parts at the drawings' places, as typed a second time for ngspice: Phase-Se68's sound path and oscillator but for the 10 pF that the solver needs, and Desk-E71's high-pass filters and ring modulators but for what is solved apart or written otherwise: the output amplifiers, the ring modulator's current source, op-amps, the 3080s' transistors and limits, 100 MΩ and the junctions of T3.
  In ngspice the two netlists of the sound path are as loud as each other to 0.00 dB from 30 Hz to 8 kHz. Two faults put in on purpose were both named. Evidence: `wiring` in `scripts/vibe_circuit.py`, `synthi_highpass_circuit.py` and `synthi_ring_circuit.py`; `notes/building-an-effect.md`. It can't show that a drawing was read wrongly both times, nor like parts exchanged, such as the ring modulator's A and B: the tones in `plugins/deske71/src/circuits/tests.rs` do that.
- **F-681** (2026-12-31, measured) The solver takes coils: 0.5 H with 15 Ω and 10 nF give what the textbook has within 0.3 % from 100 Hz to 3.5 kHz at 192 kHz. They don't saturate. Evidence: `a_coil_rings_with_a_capacitor` in `crates/synth-dsp/src/circuit.rs`, `a_coil_is_solved_and_starts_at_rest` in `crates/synth-dsp/src/steps/tests.rs`. Affects: the wah, the Pultec and the Neve in `notes/next-effects.md`.
- **F-577** (2026-12-30, unverified, calculated) The parts' own noise in Bass-R81's filter: each source 76 to 90 dB below the saw, over 20 kHz. Nothing models it. Evidence: shot and thermal noise formulas with the currents and resistors of `bass_filter.rs`; `notes/circuit-solver.md` (Noise).
- **F-870** (2026-12-31, measured) In the articles' solver (`learn/engine/solver.js`) a Schmitt inverter flips at the step after its threshold, so an oscillator made of one plays flat: at 48,000 steps a second by 34 cents at 262 Hz, 133 at 1,047 Hz and 486 at 4,186 Hz, beyond the 17 cents that the
  inverter's own 1 kΩ takes beside 100 kΩ. With the flip put at its moment inside the step, and more steps from 400 Hz up, it is within 0.5 cents of the calculated pitch up to 9.9 kHz, in Chromium and WebKit. The TR-808 article's six oscillators, at 500,000 steps a second, are 2 to 14 cents flat, about as much as its thresholds are uncertain, so its text stands.
  The netlist that the solver writes for ngspice has another small fault there: its inverter's low is 50 mV and not 0, which alone makes it 1 % slower, or 18 cents. Evidence: `notes/tutorial.md` (The bench), the sample figure in `notes/tutorial-flow.html`. Affects: the tutorial; any article with an oscillator from thresholds.
- **F-871** (2027-01-01, measured) The articles' solver on a browser's own sound thread, busiest of three runs on a busy M5 Pro, as a share of real time in Chromium 156 and WebKit 27.2: lesson 6's oscillator 2 % at 440 Hz and, with twelve steps a sample, 11 and 14 % at 9.9 kHz, a Sallen-Key filter at 96 kHz 4 and 5 %, a transistor ladder of 17 parts at 96 kHz 22 and 35 %,
  the TB-303's filter alone, 52 parts, at 192 kHz 98 and 134 %. So a lesson's circuit can play while a knob turns, and an article's blocks must be calculated first. Phones weren't measured. Evidence: these figures; the script joins `learn/checks` if the tutorial is built. Affects: `notes/tutorial.md`.
- **F-872** (2027-01-01, measured) The guide's live circuits agree with ngspice: 17 of 17, at rest within 0.05 mV, their waves 106 to 137 dB below the signal, the oscillators' pitches within 0.5 cents. What plays in the page is within 2 cents of the frequency that it writes, from 99 Hz to 9.9 kHz. The inverter's 50 mV low in the netlist for ngspice (F-870) is repaired in `learn/engine/solver.js`.
  Not heard by ear yet, and phones not measured. Evidence: `learn/checks/against_ngspice.mjs guide/volts`, `learn/checks/guide.mjs volts`. Affects: `learn/guide`.
- **F-873** (2027-01-01, measured) Step 2 of the guide agrees with ngspice too: op-amps as copier, amplifier, clipping amplifier and mixer 107 to 144 dB below the signal, filters of one and four stages 71 to 129 dB below. Comparators turn over within 1 µs of ngspice's, which leaves 26 to 75 dB.
  What sounds in the browser has the harmonics that the page draws, within 0.2 dB (op-amps, filters, and lesson 3's oscillator, filter and envelope, which are the browser's own). An op-amp with its output led back to + must be slow in the netlist (120 kHz, eight steps a sample): with 3 MHz the solver settles on the unstable middle, because its steps are longer than the turning over. Live, the dearest of these circuits took 27 % of a core on a Mac with a load of 59.

## Packaging

F-483 covers all 28 plug-ins on a Mac, F-409 and F-410 the first 24, F-352 to F-356 the first 22. F-76, F-77 and F-80 to F-84 come from trials with the first five synths; F-97, F-132 and F-133 cover the first nine synths
and three effects.

- **F-618** (2026-12-31, measured) The 0.3.0 Mac installer is 399 MB because it stores each plug-in six times (Audio Unit, VST3 and
  CLAP, for two processors) and compresses each copy by itself, although nearly all of a 13.4 to 15 MB plug-in is code that all 30
  share. The three formats take 122 MiB each and the app 17. The same signed app, Audio Units and VST3s in one solid `tar.xz` with a
  64 MiB window are 32.8 MB, from 921 MB; it takes 104 s to make and 2.75 s to unpack, and the signature still verifies. Not known:
  whether Apple's notary accepts such an archive in an installer. Evidence: `notes/one-button-release.md`. Affects: the Mac installer.
- **F-626** (2026-12-31, measured) Split by processor, the app, Audio Units and VST3s of 0.3.0 in one solid `tar.xz` each are 17.3 MB
  for Apple silicon (447 MB installed) and 22.2 MB for Intel (473 MB). The window was 256 MiB, against 64 in F-618. Not made into installers, and their
  signatures not checked. Evidence: `notes/one-button-release.md`. Affects: the Mac installers.
- **F-638** (2026-12-31, measured) Two installers that hold one `tar.xz` each, unpacked by a script, are 16.8 MB for Apple silicon and 20.3 MB
  for Intel, against 399 MB. Apple's notary accepts both, but its log names only the installer, not what is in the archive; the plug-ins sent
  first in a ZIP are each named, and carry their own tickets. With 0.3.0's files the order matters: each Audio Unit beside its VST3 gives 16.5 MB
  with a 64 MiB window, all Audio Units before all VST3s 24.0. Evidence: `scripts/release/mac.sh`, `check-mac.sh`. Affects: the Mac installers.
- **F-639** (2026-12-31, measured) On GitHub's Macs, one with Apple silicon (macOS 26) and one with Intel (macOS 15), each small installer, unsigned,
  goes over 0.3.0 and over itself, for everyone and for one user: 63 bundles, no CLAP and none of 0.3.0's records left, Mono-R82 passes auval, and the
  uninstaller leaves nothing. The Apple silicon one refuses the Intel Mac. No host was opened and nobody listened. Evidence:
  `scripts/release/mac/try.sh`, `.github/workflows/mac-installers.yml`. Affects: the Mac installers, support for Intel.
- **F-640** (2026-12-31, measured, on others' files) Certum's €49 certificate for open source can sign on GitHub without a person: Maktaba 0.3.212's installer,
  published by its workflow on 30 Dec 2026, carries one, valid for 365 days, and shows the holder's name, town, state and country, but no street or email. Its projects
  calculate the sign-in code from a stored secret, which Certum doesn't document. We have not tried it. Narrows F-82 to which option fits. Evidence:
  `notes/packaging.md` (The certificate to buy). Affects: signing for Windows.
- **F-692** (2026-12-31, measured, with a stand-in certificate) The Windows installer can be signed on GitHub in a job that compiles nothing: 32 plug-ins, the app, the uninstaller and the
  installer, each with a time from Certum's clock. Installed on another of its machines, Windows accepts all 35. The check refuses an unsigned file, a changed one and another
  certificate's. Certum's program SimplySign Desktop 9.4.5.95 installs there. Not tried: signing in to Certum, for which the program takes `/autologin`; we have no certificate yet.
  Evidence: `.github/workflows/windows-installer.yml`, `scripts/release/windows-package.sh`, `signatures.ps1`. Affects: signing for Windows.
- **F-1570** (2027-01-01, measured) The Windows installer of main at bb141dea builds, installs, opens every panel and uninstalls on GitHub, and all 38 of its plug-ins pass Steinberg's validator and
  pluginval at level 10. Through clap-validator, which reaches the CLAP inside each VST 3 (F-619: none is shipped), two fail. Bass-R81 tells the host of REPORT LATENCY's change while it runs, which CLAP forbids
  and the Audio Unit needs (`vendor/README.md`); `check-windows.sh` now lets that one reason pass, for that one synth. String-A74 gives a NaN at a host rate of 12,345.68 Hz; the other rates tried were sound. Evidence:
  GitHub's run 53064150153. Affects: the release, String-A74 (not fixed here).
- **F-1571** (2027-01-01, measured) All 519 sounds of 0.3.0, its patches and each synth as it opens, through 0.3.0's plug-ins and those of 6c5768fb. Fifteen synths give the same samples. Talk-E77 differs in one patch, 37 dB under the sound, whose chorus now goes on through a rest.
  Meant to sound different, and changed in level by: Bass-R81 −2.5 to +5.9 dB, Desk-E71 −1.3 to +1.2, Drum-K79 −0.1 to +0.2, Drum-R80 −3.9 to 0, Frankensynth-26 up to +0.6 (8 sounds), Grid-E71 −9.6 to +17.1, Hybrid-R87 −0.5 to +1.1 (20 sounds), Mono-K78 −2.1 to +4.1, String-A74 −0.7 to +2.9.
  The faster solver and the limit after the effects change nothing to hear: against c34c8a3f, from before both, what differs is at least 83 dB under the sound, apart from that patch and String-A74's opening sound, whose SUSTAIN LENGTH now starts at 0.69.
  Bass-R81 against 0.3.0 by VOLUME, over six patches: −3.5 to +0.4 dB at 0.5, −2.5 to +1.5 at 0.8, −1.1 to +2.9 at 0.9, +1.3 to +5.9 at 1. Evidence: `scripts/same_sound.py`'s renders with 0.3.0's patches, level as the mean power of the whole render. Affects: the release notes.
- **F-1572** (2027-01-01, measured) Of the effects that 0.3.0 had, four give the same samples in 6c5768fb, with a guitar, a voice, a bass or saws through them for 6 to 15 s at one to three settings: Chorus-R82, Phase-Cm74, Pitch-Ev75 and Tape-70. Ensemble-A74 is as loud as before and differs by its new delay lines' filters.
  Evidence: `target/auhost` with both versions. Limits: Talk-E76 and Talk-E77 are in F-1571; no pauses, where the choruses differ. Affects: the release notes.
- **F-619** (2026-12-31, estimate) CLAP can go from the installers without losing a program: each one in `notes/packaging.md` that
  takes CLAP takes VST3 too. Projects saved with a CLAP version lose their synth. That is read from the makers' pages and our
  wrapper, not tried. Affects: the formats we ship.
- **F-624** (2026-12-31, measured) Without CLAPs, and with 31 plug-ins for 30, the Mac installer is 280 MB (unsigned), and Windows' 23. Both
  remove the CLAPs of ours that an older version installed and leave another maker's: tried on a Mac with a real 0.3.0 installation for
  one user, and on GitHub's Windows with stand-in files, for one user and for everyone. Not tried: for everyone on a Mac. From nothing,
  the Mac build takes 156 s for Apple silicon and 99 s more for Intel, on an M5 Pro with other work running; testing the Intel half takes another 98 s.
  Evidence: `scripts/release/check-mac.sh`, `check-windows.sh`. Affects: the installers.
- **F-625** (2026-12-31, unverified) Drum-K79's panel test under Wine ended once with exit 5, after its sound was right, while the Mac was
  busy. 75 further runs passed, 72 of them side by side with two other synths, and so did GitHub's Windows. Not explained. Affects: Drum-K79 on Windows.
- **F-76** (2026-12-28, measured) VST3 through clap-wrapper 0.18.0 needs no GPL code: Steinberg's SDK in it is MIT. All five
  synths pass Steinberg's validator (47 of 47) and pluginval at level 10 on a Mac. Affects: the rule in CONTRIBUTING.md that
  nih-plug's `vst3` feature stays off, which still holds.
- **F-77** (2026-12-28, measured) All five synths build for Windows x64 after two one-line fixes and with live control off,
  all on main.
  Under Wine they load, play a note and draw their panels. Not run on Windows, nor built with Microsoft's compiler; our Rust
  code alone passes `cargo check` for it.
- **F-132** (2026-12-29, measured) Without OpenGL 3.2 on Windows a panel no longer ends the host. All nine synths and three effects say in the
  panel's place that it can't be shown, keep playing, and close and open again. Reproduced first with Mono-82: the host was aborted in each
  of three simulated cases (no extensions, no 3.2 context, a missing function). Under Wine, not on Windows. Evidence:
  `scripts/winhost.c`, `vendor/nih_plug_egui/src/fallback.rs`. Affects: any test in a VM, and release.
- **F-133** (2026-12-29, measured) The Windows files of all nine synths and three effects pass clap-validator under Wine: none of 44 tests fail,
  and 9 to 11 do not apply. The validator gives no more than one warning each. Evidence: `clap-validator validate`
  (0.4.1, git 152b982, its Windows build) on each file. Affects: `notes/packaging.md`.
- **F-97** (2026-12-29, measured) No plug-in fails clap-validator any more: nine synths and three effects (44 tests, of which 8 to 10 do not
  apply). The five failures of F-79 are fixed, and one that only Chorus-82 had: it offered its mono input and stereo output one
  buffer. The fixes are patches to nih-plug, now vendored, and rounding where a value's text changes unit. Measured on a Mac.
  Evidence: `vendor/README.md`.
- **F-98** (2026-12-29, measured) Damaged settings no longer end the host, in CLAP or Audio Unit; both did, on a length that asked for
  2^63 bytes. Unreadable data is refused and the synth stays as it is, which in a newly opened project means its defaults. A second fault, found on the way: a
  value such as 1e300 loaded, was saved again as something unreadable, and so lost the project. Values are now brought into range.
  Evidence: `app/src/clap/tests.rs`, `state` in `scripts/auhost.m`.
- **F-433** (2026-12-29, measured) A CLAP or VST3 host could hang a synth, and itself, with a parameter value that isn't a number: clamping lets it through, and the loop in `synth_dsp::vco` never ended. Seen on Mono-70; six more use that oscillator. Now it is refused where
  values, notes and the song's tempo come in, and the oscillator's loop ends after eight corners; at most three fit in a sample. No way was found in Logic: Apple's Audio Unit code refuses such a value,
  MIDI and control surfaces send whole numbers, and `scripts/synth` and saved settings were guarded before. Evidence: `what_is_not_a_number_changes_nothing`, `what_is_not_a_number_is_over_in_two_samples`.
- **F-434** (2026-12-29, measured) What made `scripts/check.sh` fail at random on a busy Mac: a press, a drag or a dropped file that came before the editor had drawn was lost (41 of 336 runs of four
  steps slowed on purpose, 2 of 528 since the test host waits for the editor, both at a load above 200, cause
  not seen; other test windows at rest do no harm); a dropped file's pasteboard with a "unique" name was at times taken over by another process (6 of 96 when sixteen started at once, none of 96
  with a name of its own); and the keyboards test counted another run's keyboards (47 of 48 with four at once, none now). Evidence: `scripts/auhost.m`, `app/tests/midi.rs`.
- **F-352** (2026-12-29, measured) From the Mac installer, version 0.1.0, unsigned, all 22 plug-ins pass Steinberg's validator, pluginval at level 10 with panels, clap-validator and `scripts/formats.cpp`,
  on Apple silicon and as Intel under Rosetta, and all 24 Audio Units pass auval. The installer was taken apart, not installed. Evidence: `scripts/release/check-mac.sh`. Affects: release.
- **F-353** (2026-12-29, measured) Building VST3 and CLAP into the plug-ins changes nothing for the Audio Units: the same IDs, and the same samples in all 397 renders of every patch,
  from the universal release files too. A plug-in's VST3 and CLAP also play the same samples as each other. Evidence: `scripts/same_sound.py`, `scripts/formats.cpp`.
- **F-355** (2026-12-29, measured) Talk-77 gave NaN at sample rates below about 1.7 kHz: its tone step was matched above half the sample rate. No host uses such a rate; clap-validator does. Fixed, with no
  change to its patches' sound at 48 kHz. Evidence: `rates_and_rubbish_do_no_harm`, `crates/synth-dsp/src/vocoder/bands.rs`.
- **F-356** (2026-12-29, measured) The Windows installer, built on a Mac without Microsoft's compiler, installs and uninstalls all 22 plug-ins and the app under Wine, for one user and for everyone. All pass clap-validator and
  `scripts/formats.cpp`, and say so in the panel's place without OpenGL 3.2. In 3 of about 130 runs `scripts/winhost.c` died while a panel opened, with a different plug-in each time; 94 further runs did not show it, and the
  cause is unknown. Evidence: `scripts/release/check-windows.sh`. Affects: release.
- **F-360** (2026-12-29, measured) Closing a panel could end the host on Windows: baseview went on using the panel's memory after freeing it. On Windows Server 2025, with Mesa drawing, it ended the test
  host in 16 of 68 runs, each opening and closing two panels; with the vendored fix, in none of 200. All five crash dumps read stopped at that line. Under Wine 1 of 72 runs still ended early with the
  fix, cause unknown, and 168 more did not. Evidence: `vendor/README.md` (baseview), `scripts/winhost.c`. Affects: every Windows panel.
- **F-361** (2026-12-29, measured) Mesa's software OpenGL on Windows needs `dxil.dll` beside `opengl32.dll` and `libgallium_wgl.dll`; without it, it ends the program instead of drawing. Only testing uses
  Mesa. Evidence: `scripts/release/check-windows.sh`. Affects: `notes/windows-test.md`.
- **F-409** (2026-12-29, measured) Built with Microsoft's compiler on GitHub's Windows Server 2025, the Windows installer installs and uninstalls the first 24 plug-ins and the app, for one user and for everyone.
  All pass Steinberg's validator, pluginval at level 10 with panels, clap-validator, `scripts/formats.cpp` and `scripts/winhost.c`, and the app's window works. Mesa drew the panels; no graphics card, sound
  or host was tried. Evidence: `.github/workflows/windows-installer.yml`. Affects: release.
- **F-410** (2026-12-29, measured) The Mac installer with the first 24 plug-ins passes the same checks as F-352 lists, on both processors, with 26 Audio Units. Evidence: `scripts/release/check-mac.sh`.
- **F-411** (2026-12-29, measured) `scripts/winhost.c` still ends early now and then under Wine: in 2 of 576 separate runs, and in 3 of the 48 inside two full checks. The one caught with a trace was a
  fault in one of Wine's own system threads, in a macOS library, so not in our code; the others left no trace. On Windows none of 200 ended early (F-360).
- **F-412** (2026-12-29, measured) With Sample-83 added, all 25 plug-ins and the app pass the same checks on GitHub's Windows Server 2025. Evidence: `.github/workflows/windows-installer.yml`.
- **F-483** (2026-12-29, measured) The Mac installer of 0.2.0, unsigned, with all 28 plug-ins and the app: 351 MB, everything in it and nothing else, both processors. All pass Steinberg's validator, pluginval at
  level 10 with panels, clap-validator and `scripts/formats.cpp` on Apple silicon and under Rosetta, and all 30 Audio Units pass auval. The app opens every panel under the hardened runtime. It was taken apart,
  not installed, and has not been signed. Evidence: `scripts/release/check-mac.sh`. Affects: release.
- **F-484** (2026-12-29, measured) The 28 plug-ins have 3,319 IDs, none of them twice, and all 2,704 of the 24 there were before the renaming are among them. Evidence: `scripts/release/ids.py`. Affects: saved projects.
- **F-485** (2026-12-29, measured) clap-wrapper lists an Audio Unit's parameters by number, which is made from the ID's letters, so a new parameter lands anywhere in the list; seen on six units. Logic ties automation to the
  place in the list, not to the ID: unverified here, sourced from JUCE's documentation. The first release is not affected. Evidence: `ids` in `scripts/auhost.m`,
  `notes/packaging.md` (A parameter's place in the list). Affects: every new parameter after 0.2.0.
- **F-519** (2026-12-30, measured) The pitch pedal's six parameters are the first new ones since 0.2.0. Listed by number alone they moved old ones in 26 Audio Units, 52 of Poly-S78's 86; with the order from
  each plug-in's `ADDED` list all 31 Audio Units have the last release's parameters where they were and the new ones behind them. That Logic keeps its automation
  by this is still untried. Evidence: `order` in `scripts/check.sh`. Affects: the next release.
- **F-494** (2026-12-29, measured) `productbuild` packs only the pictures that its script names, so a picture that the installer's welcome page refers to is missing from the `.pkg`. The logo is therefore inside the page itself. Seen
  in the unpacked installer, and the page drawn by Quick Look, not by the Installer. Evidence: `scripts/release/mac.sh`, `scripts/release/check-mac.sh`.
- **F-497** (2026-12-29, measured) The first page of the unsigned 0.2.0 installer built from 845781a holds the logo byte for byte. `check-mac.sh` in that commit says it doesn't, because its pattern is one that macOS's own `grep`
  refuses; the next commit compares the picture itself. Affects: the release's tag, which goes on 845781a.
- **F-498** (2026-12-29, measured) The Windows installer of 0.2.0 built from 845781a, the release's commit, passes every check of the workflow on GitHub's Windows Server 2025: installing, each plug-in in VST3 and CLAP,
  the app, uninstalling. No person has played it on a PC. Evidence: GitHub run 52478174346; `notes/packaging.md` (What has been checked). Affects: the Windows beta may join 0.2.0.
- **F-501** (2026-12-29, measured) In 0.2.0 only the first of our Audio Units that a host loads shows its panel. Any later one plays, and in MainStage 5.0.1 its window stays empty (Table-P82, then Poly-S78 and
  Octa-Ob80). All 84 plug-in files have the same two Objective-C classes for the panel, because clap-wrapper ends their names in the time it was compiled, once for all of them. A process has one class of a name, so
  the second bundle answers that it has none. The same two in one process of our own: `classNamed:` gives nothing. Our tests had one plug-in to a process and asked for the class by its name alone. Not seen in Logic, which
  nobody has tried. Evidence: `scripts/panels.m` with the files of 0.2.0. Affects: release 0.2.0, known fault; 0.2.1.
- **F-502** (2026-12-29, measured) MainStage hides our synths, but not the effects, if two versions of them are installed when it first scans. It keeps one record for each plug-in, the last one scanned, and looks up the
  newest version: if the old one was scanned last it finds no record, takes an instrument without one to have no channels and marks it failed; an effect gets a set of standard ones. The mark stays when the old copies are
  gone. Its own functions, called with two versions of one plug-in, store just what was found on one Mac, and with one version pass; Logic's do the same. After a rescan the records were right but the menu was not; after
  another rescan and a restart it was. Which of the two did it is not known. Evidence: MainStage's settings and scan logs of 29 Dec 2026. Affects: release notes, local installs beside the installer's.
- **F-503** (2026-12-29, measured) With names of their own for the two classes, all 30 Audio Units open their panels in one process, together and one after the other, each class found through its own bundle as MainStage does it.
  The names come from the plug-in, the format and the version, so two versions of a synth, or its Audio Unit after its VST3, no longer clash either; with the files of 0.2.0 the second pair fails. The two classes were the
  only names that all 84 files shared. Not yet seen in MainStage or Logic. Evidence: `scripts/own_names.py`, `scripts/panels.m`, both in `scripts/check.sh` and the Mac check. Affects: release 0.2.1.
- **F-505** (2026-12-29, measured) Apple's notary accepted the first signed installer, 0.2.0 from 845781a, in about 5 minutes, and macOS's own check accepts it. Its 85 programs hold the same code and data, for both processors, as those of the
  unsigned installer from the same commit; only the signatures differ. The signed app opens every panel on Apple silicon and under Rosetta. It was then installed on one Mac. Evidence: `notes/packaging.md` (What has been checked). Affects: release.
- **F-506** (2026-12-29, measured) 0.2.1 sounds the same as the published 0.2.0: all 508 renders, every patch and every synth as it opens, are the same to the sample. Settings saved in 0.2.0, with every control moved, open in
  0.2.1 with the same values and the same audio in all 30 Audio Units, 8 of them silent with those settings. No project of a music program was opened. Evidence: `scripts/same_sound.py`; `save` and `load` in `scripts/auhost.m`. Affects: release 0.2.1, saved projects.
- **F-508** (2026-12-29, measured) The installers of 0.2.1 built from fcb662a pass every check: the Mac one, signed and notarised, on both processors, with all 30 panels in one process and the 3,319 IDs of 0.2.0; the Windows one on
  GitHub's Windows Server 2025. The plug-ins inside the Mac one sound the same as those of 0.2.0 in all 508 renders. Both are published, and downloaded again are the same files. Evidence: `scripts/release/check-mac.sh`; GitHub run 52493474716. Affects: release 0.2.1.
- **F-510** (2026-12-29, measured) At its first start with our plug-ins, Logic Pro 13.0.1 recorded all 30 Audio Units of 0.2.1, with one version of them on that Mac. Two synths were loaded, once each: Bass-R81 and Wire-Om75.
  Evidence: Logic's settings of 29 Dec 2026. Affects: release notes 0.2.1, F-502.
- **F-512** (2026-12-29, unverified) 0.2.1 is installed from its installer on one Mac, over 0.2.0. By its owner's word it seems to work fine in MainStage, and in a brief test in Logic the panels of both synths loaded there, Bass-R81
  and Wire-Om75, opened. No project was saved and opened again. Not written down: automation, and whether macOS showed a warning. Never tried in Logic:
  Talk-E77 and its Insert, Mono-K78 Insert, the drum machines' separate outputs. Nobody has played it on a Windows PC. Affects: release notes 0.2.1, `notes/mac-test.md`.
- **F-486** (2026-12-29, measured) macOS rejects the unsigned `.pkg` of 0.2.0 with a browser's quarantine mark on it ("no usable signature"), so its user must allow it in System Settings. No file inside carries the mark, nor
  does any of 207 other plug-ins on one Mac, and the process that runs Audio Units for Logic is allowed to load code Apple hasn't signed (macOS 27.2). Evidence: `spctl`, `xattr` and `codesign`. Affects: release.
- **F-80** (2026-12-28, measured) A universal build for Apple silicon and Intel needs no code changes, and its Intel half
  gives the same CLAP results under Rosetta. No Intel Mac, and no macOS before 27.2, was tried.
- **F-81** (2026-12-28, measured) An unsigned `.pkg` (inspected, not installed) and an unsigned Inno Setup installer
  (installed and uninstalled under Wine) can hold all synths with a choice of each. macOS rejects the unsigned `.pkg`.
- **F-82** (2026-12-28, unverified, sourced) An Australian individual can't use Azure Artifact Signing; an Australian
  organisation can. Open to an individual: SignPath (free) and Certum (€49), both for open source only. None removes the SmartScreen
  warning at once.
- **F-83** (2026-12-28, unverified, sourced) On Windows on ARM, x64 and Arm64EC hosts can load our x64 plug-ins and plain
  ARM64 hosts can't, by Microsoft's documentation. Not tried.
- **F-84** (2026-12-28, measured) Release files contain the builder's home folder path (355 times in Mono-82) unless built
  with `--remap-path-prefix`.
- **F-482** (2026-12-29, measured) A plug-in can be renamed without losing projects: 24 were, with the maker's code put in the name. All 508 renders of `same_sound.py` are the same to the bit, and states saved
  by the build before, of every synth with random settings and with up to three of its patches, load in the renamed one with the same values and sound. That was in our own host, not in Logic. What finds
  them, the Audio Unit code and the CLAP ID, did not change. Evidence: `notes/names.md`.
- **F-1013** (2027-01-01, measured, fixed) Nothing checked that a released parameter goes on meaning the same: `scripts/release/ids.py` compares only IDs and their order. Now each plug-in's tests compare its parameters with 0.3.0's: unit, steps,
  default, and value and text at 41 places. Of the 3,660 that 0.3.0 had in 33 plug-ins (30, and the 3 Inserts), **no value, step or unit has changed. One means something else: String-A74's `sustain`,** whose places give other times since it follows the Solina's circuit (0.5 says 222 ms and said 0.68 s, 0.9 says 1.84 s and said 2.15 s); a project of 0.3.0 keeps the place, so its notes end sooner, as the release notes say. Seven defaults differ: that one (0.5 to 0.67), `lp_cutoff` of Mono-K78 and of its Insert (0.7 to 0.65), and Grid-E71's
  `response` (0.2 to 0.5), `filter_level` (0.8 to 0.5), `level1` and `level2` (0.8 to 0.6). Projects save every value, so they don't notice a default. Limits: it can't see that a circuit makes something else of the same value, as Mono-K78's cutoffs do now.
  Evidence: `crates/synth-plugin/src/released.rs`, `scripts/release/parameters.txt`, `parameters-changed.txt`. Affects: saved projects, automation.

## Sound

- **F-2** (2026-12-28, measured) A four-stage filter that saturates mostly in its stages oscillates flat, by 92 to 287
  cents across 55 Hz to 5 kHz at full resonance. With the limiting in the feedback path it stays within about 10 cents
  to 5 kHz and 20 at 12 kHz. Evidence: `cargo run --release -p synth-dsp --example filter_osc`.
- **F-424** (2026-12-29, measured) Whether a note is struck as its patch loads or 0.3 s later, when the knobs have settled, matters little to the comparisons with recordings, Drum-80's apart. Quad-78's saw, square and pulse, String-74's crescendo, Duo-78's glide and filter, Mono-78's narrow pulse, triangle and glides,
  Bass-81's saw and square, Mono-82's sub and falling filter, and Poly-82's pulse widths and noise come out the same. A Bass-81 accent is up to 10 % louder against a plain note at 20 ms and up to 7 % at 45 to 135 ms,
  by the knobs; at knobs that give the published figures it is 2 to 3 %, which leaves them within 0.1. Twin-77's slow rises are 5 to 12 ms shorter.
  Hybrid-87's and Mono-70's comparisons let the patch settle, and Grid-71's measured from 0.4 s on. Drum-80's figures change with it, some by more than half, and are of settled patches (F-420). Evidence: `notes/recordings.md` (Method), `scripts/against_recording.py render`, `scripts/against_cs80.py`.
- **F-376** (2026-12-29, measured) Parts of Mono-82 agree with samples titled as an SH-101's. Modulation takes the pulse from 51 to 4.3 % there and from 50 to 4.9 % here. The filter has four poles: two bass notes of a saw and sub fit them within 0.1 to 0.3 dB, three within 0.3 to 0.6
  and two within 0.7 to 1.5. With much resonance it loses about as much bass as ours, by fits that are off by 2 to 3 dB. The filter's own tone has its 3rd harmonic at −57 dB at 579 Hz in both; in another sample, at 289 Hz, it is at −41 and ours still at −57; one sample, so it stays. An LFO there reaches 39.6 Hz; ours stops at the
  manual's 30, left on one unit's word. Neither set of samples says outright that it is of hardware, or gives settings. The envelopes, the noise and the drive levels stay unmeasured. Evidence: `notes/recordings.md`, `scripts/against_recording.py filter`. Affects: any claim that it sounds like an SH-101.
- **F-416** (2026-12-29, measured) After a key is let go, an SH-101's filter falls as Mono-82's does, as an exponential in octaves: 11 of 13 sweeps of a ringing filter are off by 1 to 14 cents, the other two by 26 and 29. The loudness is straight in the filter's octaves in both, but in 8 of the 11 it is gone 0.2 to 1.3 octaves above where the filter settles; ours reaches both together.
  Mono-82's ringing filter is cleaner: its 3rd harmonic is 55 dB below the 1st or less, there 37 to 40 at 500 to 300 Hz and 43 to 51 at 120, as in one of two earlier samples (F-376). What makes it isn't known. Not corrected. The recording has no oscillator, so it says nothing about the sub. Evidence: `notes/recordings.md` (Mono-82 and the SH-101),
  `scripts/against_recording.py whistle`. Affects: patches that play the filter as an oscillator.
- **F-419** (2026-12-29, measured) Mono-82's sub oscillator is 0.52 of the saw's height at the same slider, as in the two samples of an SH-101 with a steady filter; it was as high as the saw. The mixer's resistors (820 kΩ against 470) and three units measured by the makers of the emulator Lemus (0.52 to 0.55) agree. Measured the same way, ours came out at 0.96 before
  and 0.52 now. The pulse stays as high as the saw; the resistors (680 kΩ) and those units have it at 0.65 to 0.69, which we have not measured. Rubber Bass and Sub Floor have no room on SUB to make up for it. Evidence: `the_sub_is_half_the_height_of_the_saw`, `scripts/against_recording.py filter sub`, `notes/recordings.md`. Affects: every Mono-82 patch with sub.
- **F-4** (2026-12-28, measured) Worst alias found on a C7 saw is 67 dB below the note, below 16 kHz, at 48 kHz.
  Evidence: the `aliases_stay_far_below_the_note` test.
- **F-554** (2026-12-30, measured) Mono-R82, Poly-S78, Poly-R82, Mono-M70 and Duo-A78 gave exact silence at full resonance if every source was off from the first note on, where a real filter starts to ring from its own
  noise. Now they have the trace that Quad-R78 and Frankensynth-26 had, 1e-4 of a source at full level, one for each voice, since voices that share one ring in step and add up. At three cutoffs each, these six (Frankensynth-26 apart)
  ring at -9 to -19 dBFS and take 6 to 755 ms to reach half of it, longest at the lowest cutoff; without resonance the trace is at -103 dBFS or less. Evidence: `the_filter_starts_to_ring_from_silence` and
  `the_voices_filters_do_not_ring_in_step` in each synth's tests. Limits: the amount is ours, not measured on an original. An idle voice's filter stands still, so a short first note at a low cutoff can end before the ring is loud.
- **F-557** (2026-12-30, measured) Against 0.2.1, with its patches and one build of each, 375 of 508 renders of the then 28 plug-ins are the same to the last bit. The other 133 are of eight synths, all meant. Drum-R80 (its snare from blocks)
  is 138 dB or more under the sound. Mono-R82, Mono-M70, Poly-R82, Duo-A78 and Quad-R78 have the filters' trace of noise, 58 dB or more under, except Quad-R78's Whistle, a filter that sings by itself, which starts at
  another phase (level within 0.01 dB). Poly-S78's 19 stay within 0.5 dB in level but not in waveform: the trace draws from the noise that each voice's drift is made of, so the drift wanders by another path, not further. Desk-E71's
  21 patches sound different, up to 6 dB in level, by its new circuits (F-536 to F-553). Evidence: `scripts/same_sound.py`. Limits: the effects are played without an input there, so Phase-Cm74's change (F-520 to F-525) doesn't show.
  Affects: the notes of 0.3.0.
- **F-558** (2026-12-30, measured) In 13 of the 30 plug-ins some setting's text did not come back when typed in: 0.2.1 has this too. Mostly "-0.0" became "+0.0"; in Grid-E71 a dial's hertz or seconds were of the exact value, not of the
  number shown beside them, so "2.6  0.07 s" became "2.6  0.08 s". clap-validator tries a few random places, and first met one in the installers of 0.3.0, on both systems. Now every setting is tried at 2,001 places and all come back.
  Only texts changed. Evidence: `check_texts` in `crates/synth-plugin`, run in each plug-in's tests.
- **F-559** (2026-12-30, measured) The installers of 0.3.0 built from 776e54a pass every check: the Mac one, signed and notarised, 153 on Apple silicon and 120 under Rosetta, with all 33 panels in one process; the Windows one on GitHub's
  computer. Their 3,759 IDs include all of 0.2.1's. Not tried by hand on either system. Evidence: `scripts/release/check-mac.sh`, `scripts/release/check-windows.sh`. Affects: `notes/packaging.md`.
- **F-560** (2026-12-30, measured) Moving 18 more plug-ins onto the `settings!` table changed nothing that can be heard or saved: 519 renders of all patches of all synths are the same to the bit as with 776e54a, as are 300 of the five effects
  playing noise with settings drawn at random; all 3,618 parameters of the 25 synths and 42 of the effects have the same id, place, group, name, default, range and texts at 41 points. In instructions Drum-R80 costs 3.1 % more, Drum-K79 2.2 %, the
  other 11 synths within 0.5 %; in cycles those two take 6 to 10 % more, at most 3 million a second, under 0.1 % of a core. Evidence: `scripts/same_sound.py`, `scripts/parameters.sh`, `scripts/cycles.py`. Limits: the effects' CPU time wasn't measured, and their 300 renders came from a test that isn't kept. Affects: `notes/typed-blocks.md`.
- **F-40** (2026-12-28, measured) Mono-82's arpeggiator does what the SH-101's manual describes (pages 32, 36 and 38): a step per
  clock from the moment the keys go down, no octaves added, up-and-down without repeating the end notes, a single key
  played as normal, the gate open between steps, portamento only at ON, and hold keeping the chord until a new one.
  Evidence: the tests in `crates/synth-dsp/src/arp.rs` and `plugins/monor82/src/voice.rs`.
- **F-41** (2026-12-28, measured) The host's tempo and song position reach the engine through the Audio Unit wrapper, and
  arpeggio steps fall on the song's grid to within a sample. Tested in the offline host, not in Logic or MainStage.
  Evidence: `scripts/check.sh` (arpeggio), `ticks_stay_on_the_song`. Affects: the Juno-60's arpeggiator, a Jupiter-4.
- **F-42** (2026-12-28, unverified) Our choices where the manual gives no figure or we differ: the bender moves Mono-82's filter by up
  to 5 octaves and brings in up to 4 semitones of vibrato; the modulation has the shape set on WAVE FORM, where the
  original's is always a triangle; and with the clock on a note value, the envelope's LFO trigger follows it too.

- **F-6** (2026-12-28, measured) Ranges Poly-78 takes from the Prophet-5 service manual (Rev 3), checked by its tests:
  oscillator knobs four octaves in semitones, fine tune up one semitone; oscillator B in Lo Freq 0.1 to 40 Hz; cutoff at
  one octave a volt, with 440 Hz at 2.000 V plus the third A (we land 20 cents flat); self-oscillation starting between
  7 and 9.5 on the resonance dial; attack and decay about 1 s at 6. Evidence: the manual's sections 2-4 to 2-7, 4-1 to
  4-5 and 4-20 (medias.audiofanzine.com/files/sequentialcircuitsprophet-5servicemanual-text-470674.pdf);
  `plugins/polys78/src/voice/tests.rs`. The envelope times are set by the knob's scale and have no test.
- **F-7** (2026-12-28, measured) In the Prophet-5 only triangles modulate both ways; saw and pulse only push upwards,
  because the oscillator chip's outputs are positive (manual section 2-4). Poly-78 does the same.
- **F-8** (2026-12-28, unverified) Plausible, not sourced: Poly-78's modulation depths, filter envelope range (8 octaves),
  LFO range, drive into the filter, the ends of the envelope times, and how far Vintage spreads the voices.
  Affects: any claim that it sounds like a Prophet-5.
- **F-9** (2026-12-28, measured) Poly-78's worst alias on a C7: saw -64 dB, pulse -66, triangle -96, hard sync -59, below
  16 kHz at 48 kHz. A five-note chord takes about 2 % of one core. Evidence: `aliases_stay_far_below_the_note`,
  `scripts/check.sh`.

- **F-10** (2026-12-28, measured) Poly-78 set to the factory sheet for Sync II (3-2), the preset on The Cars' "Let's Go",
  sweeps oscillator A from 29 semitones above the key down to 8. A published by-ear recipe for the record has 28 and 9.
  This supports the poly-mod depth and envelope ranges at one setting only; it is not a comparison with a real unit.
  Evidence: `patches/polys78/songs/lets-go.json`, whose sources are the sheet and the recipe. Affects: F-8.
- **F-11** (2026-12-28, unverified) The song patches are as good as their sources: one from a factory sheet, three from
  published recipes (two of them for a Prophet T-8 part), one from a description, two guessed. None has been compared
  with its record. Evidence: `basis` and `notes` in `patches/polys78/songs/`.
- **F-414** (2026-12-29, negative) No recording of a Prophet-5 that can be used was found, so Poly-78 stays uncompared. Free ones are MP3 demos of finished patches; both links to the only lossless set, Principleasure's, have expired. No free emulator of it has a published comparison with a unit. The factory patch sheets are published.
  Evidence: `notes/recordings.md` (Waiting for a person). Affects: any claim that it sounds like a Prophet-5.

### Mono-M70 (based on the Minimoog Model D)

Nothing here has been compared with a real unit. Sources:

- *Specification*: the page in the service manual for the 204D, read as a machine transcription, because the scan and its
  calibration section could not be opened (lost-manuals.com/pdf/moog-music--minimoog-204d--service--ID9864.pdf).
- *Reissue manual*: the maker's manual for the later reissue
  (cdn.inmusicbrands.com/Moog/Model%20D/Minimoog_Model_D_Manual.pdf).
- *Review*: Gordon Reid's measurements of one original beside a reissue (soundonsound.com/reviews/moog-minimoog-model-d).
- *Ladder paper*: D'Angelo and Välimäki, "Generalized Moog Ladder Filter: Part I", IEEE/ACM TASLP 22(12), 2014.

The tests named are in `plugins/monom70/src/voice/tests.rs` unless a path is given.

- **F-23** (2026-12-28, measured) The transistor ladder, built from the ladder paper's equations, differs clearly from the
  OTA filter. With a 100 Hz sine and the cutoff at 1 kHz, no resonance: 9 % distortion at level 1 against under 0.01 %, and
  23 % against 0.01 % at level 2. At half resonance the bass drops 9.5 dB against 4.8. Evidence:
  `cargo run --release -p synth-dsp --example filter_compare`.
- **F-24** (2026-12-28, measured) The ladder had the fault of F-2: up to 55 cents flat when oscillating. With a correction
  fitted to the feedback it stays within 10 cents from 110 Hz to 12 kHz. Evidence: the tests in
  `crates/synth-dsp/src/ladder.rs`. Affects: F-2.
- **F-25** (2026-12-28, measured) Ranges Mono-70 takes from the specification, checked by its tests: oscillator 3 from 0.1 Hz to
  20 kHz; cutoff 40 Hz to 20 kHz; contour up to 4 octaves; modulation up to 1 1/4 octaves; only the lowest key sounds, and only a
  key pressed with none held starts the contours; glide up to 1 s an octave.
- **F-26** (2026-12-28, unverified, sourced) From the reissue manual: the waveforms, with a reverse saw on oscillator 3 only (the
  transcription says oscillator 2); pink noise as modulation when the switch says white, red when it says pink; pitch wheel a fifth
  either way; keyboard control in thirds. We assume the original did the same.
- **F-27** (2026-12-28, unverified, sourced) From the review: shortest attack about 1 ms, longest between 9 and 14 s (ours 12), longest decay
  about 30 s, oscillators 2 and 3 detuned up to 7 semitones, no key following at the bottom F, and self-oscillation that dies at low
  cutoffs. Ours starts at 8.2 on the emphasis dial with the cutoff in the middle (measured by our test); the review found about 9 on the original and
  8 on the reissue.
- **F-58** (2026-12-28, measured) Mono-70's triangle, shark tooth, square and narrow pulse are set from recordings of one original,
  a 1970s Minimoog (serial 5529, dry mono notes, [Legowelt's free pack](https://legowelt.org/samples)). Its square is 48.2 or
  48.3 % wide on 14 notes; its narrow pulse 16.6 % on one; its shark tooth 16 % saw on two leads (13 to 20 % fits nearly as well;
  we use 17 and had 40); its triangle has about 3 % saw in it on six notes. Its saw fits an ideal one. As modulation, the triangle
  stays pure and the square even. Evidence: `scripts/measure_note.py` on the pack;
  `waveforms_have_the_harmonics_measured_on_an_original`. Limits: one unit, settings not given.
- **F-59** (2026-12-28, measured) Pitch wander in the same recordings, in cents (standard deviation at 50 ms steps, trend removed):
  0.15 to 0.23 on the six steadiest notes, 0.5 to 1.7 on others that may have modulation in them. Mono-70 has 0.23 with Drift at 1,
  now the default, and 0.69 at 3, the old one. Slower drift, over minutes, can't be measured from these. Evidence:
  `scripts/measure_note.py`.
- **F-60** (2026-12-28, unverified) Still plausible, not sourced: Mono-70's wide pulse (35 %; two notes that seem to contain one fit
  36 %, poorly), drive into the filter, the emphasis dial's curve, the glide dial's curve, release with the decay switch off (12 ms),
  and how much fast playing raises the contours. Free recordings can't settle these, because their knob settings aren't given.
  Low notes in the recordings are also shifted in phase, with no loss of level; it may be the recording chain, so we left it out.
  The Drift knob is our own addition, where the original has its headphone volume. Affects: any claim that it sounds like a Minimoog.
- **F-61** (2026-12-28, measured) Mono-70's worst alias on a C7, below 16 kHz at 48 kHz, is 60 dB below the note, on a narrow pulse
  driven hard; the saw is at -71 dB clean and -66 driven. It takes about 0.8 % of one core. Evidence:
  `aliases_stay_far_below_the_note`, `scripts/check.sh`.
- **F-30** (2026-12-28, unverified) Mono-70's song patches: Flash Light and Cars from published recipes, Shine On from a description
  read only as a search summary, Autobahn guessed. Left out: Thriller's bass (reported as an ARP 2600), Billie Jean (disputed),
  Lucky Man (a modular) and Tom Sawyer (an Oberheim, or undocumented). Evidence: `patches/monom70/songs/`.

### Poly-R82 (based on the Juno-60)

- **F-31** (2026-12-28, measured) The Juno-60's chorus, fitted to 32 harmonics of [MIT-licensed recordings of a real
  unit](https://github.com/pendragon-andyh/Juno60) to 0.6 to 1.0 dB rms: I sweeps at 0.513 Hz and II at 0.863 Hz, triangle,
  left 1.37 to 5.10 ms and right 1.66 to 5.37 ms in opposite directions; I and II together 9.75 Hz, sine, 3.19 to 3.51 and
  3.26 to 3.59 ms, both sides moving together. The delayed sound is 1.3 times the dry one, in phase, and cut below about
  27 Hz. The [published delays](https://github.com/jpcima/rc-effect-playground/issues/2), 1.66 to 5.35 and 3.3 to 3.7 ms,
  fit these recordings less well (1.0 to 3.8 dB). Evidence: `crates/synth-dsp/src/chorus.rs`. Affects: any synth that uses
  the chorus.
- **F-32** (2026-12-28, measured) Poly-82's chorus against the same recordings, rms difference in the range each harmonic's
  level moves over, on an A2 saw, left and right: I 0.72 and 0.78 dB, II 0.66 and 0.64, I and II together 0.97 and 1.3.
  Switching it on raises the level by 2.5 to 2.9 dB, the real one by 2.9 to 3.7. The real one's noise and distortion are
  not modelled. Evidence: the recordings in F-31; the constants in `crates/synth-dsp/src/chorus.rs`.
- **F-33** (2026-12-28, measured) Ranges Poly-82 takes from the Juno-60's [service
  notes](https://archive.org/details/synthmanual-roland-juno-60-service-notes): the filter's calibration (248 Hz at FREQ 3
  with RES 10, following the keys exactly), which Poly-82 meets within 9 cents; high-pass corners of 235, 516 and 1098 Hz,
  where the recorded unit has 250, 554 and 1021; pitch from a clock divider, so notes are up to 2 cents off. Evidence:
  `plugins/polyr82/src/voice/tests.rs`.
- **F-34** (2026-12-28, measured) Taken from the recordings where the notes don't say or the unit differs: sub 0.94 and saw 1.06
  times the pulse, noise 0.40; pulse width 50 to 5 %; LFO on pitch about 96 cents either way at 5. The unit's bender reaches
  7.5 semitones at DCO 10 and about 1.3 at 5; Poly-82's has the same curve but stops at the specified 7. The unit's filter
  runs 0.5 to 1.2 octaves below the service notes at the same slider marks; the marks were set by hand, and Poly-82 follows
  the notes. Evidence: the recordings in F-31; the constants in `plugins/polyr82/src/voice.rs`.
- **F-35** (2026-12-28, unverified) Plausible, not measured: Poly-82's bass loss with resonance, drive into the filter, filter bend
  range (4 octaves), gate edge (2 ms), and that PWM from the LFO ignores the LFO delay. The voices are identical, where a
  real unit's differ. The recorded unit's low saw is duller than ours, cause unknown. Whole patches have not been compared
  with a real unit. Evidence: the constants in `plugins/polyr82/src/voice.rs`. Affects: any claim that it sounds like a Juno-60.
- **F-36** (2026-12-28, measured) Poly-82's worst alias on a C7: saw -63 dB, pulse -66, all sources together -67, below 16 kHz at
  48 kHz. Six voices with the chorus take 1.4 % of one core of an M5 Pro. Evidence: `aliases_stay_far_below_the_note`,
  `scripts/check.sh`.
- **F-418** (2026-12-29, measured) A Juno-6's oscillators have Poly-82's levels within 0.5 dB, if its sliders stood at 10: saw and sub against the pulse are +0.6 and -1.0 dB there, +0.5 and -0.5 here. Its noise is 3 dB weaker below 1 kHz. The pulse's width at 5 is 23.5 % there, 30.7 in the Juno-60 that Poly-82 was set from, and 27.5 here; at 10 it is 2.7, 5.3 and 5. The Juno-6's noise is 4 dB brighter at 8 kHz than
  the Juno-60's; ours is within 0.4 of the Juno-60's there and 2 brighter at 16. Both units' saws are 0.4 to 4 dB duller than ours above 6 kHz. No correction. Evidence: `notes/recordings.md` (Poly-82 and the Juno-6). Affects: F-34.
- **F-37** (2026-12-28, unverified) Poly-82's song patches: Rob Hyman names the Juno-60 and [preset 61 for Time After
  Time](https://articles.roland.com/rob-hyman-the-hooters-time-after-time-and-the-juno-60/), set here from the owner's manual's
  [factory sheet](https://archive.org/details/synthmanual-roland-juno-60-owners-manual) (page 27); Last Christmas follows a
  [published recipe](https://reverbmachine.com/blog/how-wham-created-last-christmas/); for Take On Me the [synth is
  documented](https://www.soundonsound.com/techniques/classic-tracks-ha-take-me), the settings are a guess. None has been
  compared with its record. Evidence: `patches/polyr82/songs/`.
  Narrowed by F-432 (2026-12-29): Take On Pluck, added since, was compared with its record.

### Duo-A78 (based on the ARP Odyssey Mk III)

Only the filter's slope, a pulse and a glide have been compared with samples, whose makers don't name the model (F-293, F-417). Sources:

- *Service manual*: ARP's, for models 2800 to 2823 ([archive.org](https://archive.org/details/arp_ARP_Odyssey_Service_Manual)),
  sections 1.3, 1.9 and 2.4 to 2.6, and its schematics.
- *Patent*: [US 4,011,466](https://patents.google.com/patent/US4011466A/en), the circuit of the 4075 filter.
- *Module list*: [ARP's sealed modules by model](https://till.com/arptech/modmain.htm).

The tests named are in `plugins/duoa78/src/voice/tests.rs` unless a path is given.

- **F-47** (2026-12-28, unverified, sourced) What the Mk III was: models 2820 to 2823, with the four-pole 4075 filter and, for pitch,
  three pressure pads (flat, vibrato, sharp) in place of the first models' knob. The service manual gives the pads about five
  semitones either way.
- **F-48** (2026-12-28, unverified, sourced) The 4075's cutoff stops near 12 kHz because of a design mistake (module list; a
  replacement maker says about 11), while the service manual and the panel both say 16. Duo-78 stops at 11.9 kHz (measured by
  our test) and keeps the panel's 16 kHz mark.
- **F-49** (2026-12-28, estimate) The high-pass is marked to 16 kHz on the original, but its parts on the schematic give 16 Hz to
  about 4.4 kHz. Duo-78 uses the calculated range and marks it so. A real unit would settle it.
- **F-50** (2026-12-28, measured) The 4075-type filter is a third kind: it limits once, at its input and feedback, and its four stages are
  linear (patent). With a 100 Hz sine and the cutoff at 1 kHz, no resonance: 5.8 % distortion at level 1, against 9.1 % for the
  ladder and under 0.01 % for the OTA; at level 0.3, 0.6 % against 0.8. At resonance 0.9 its bass drops 13.2 dB, as the ladder's
  does, against 6 for the OTA. When it oscillates with a sine passing, it stays at 1000 Hz where the ladder is pulled to 994 and the
  OTA to 998. Evidence: `cargo run --release -p synth-dsp --example filter_compare`.
- **F-51** (2026-12-28, measured) That filter doesn't have the fault of F-2: when oscillating it is within 1 cent of its cutoff from
  55 Hz to 12 kHz up to a feedback of 5, and within 4.5 at 8. Evidence: the tests in `crates/synth-dsp/src/cascade.rs`, the
  `filter_osc` example. Affects: F-2.
- **F-52** (2026-12-28, measured) Ranges and behaviour Duo-78 takes from the service manual, checked by its tests: oscillators 20 Hz to
  2 kHz at the lowest C, and a hundredth of that at LF; the lowest key drives oscillator 1 and the filter, the highest
  oscillator 2; a new key triggers and a release does not; attack 5 ms to 5 s, decay 10 ms to 8 s, release up to 10 s (ADSR) or 8 s
  (AR); a ring modulator that is an exclusive-or of the two pulse waves; a sample taken on the LFO's rising edge or a key.
- **F-53** (2026-12-28, estimate) Calculated from the schematics' parts, not measured on a unit: modulation depths, sample-and-hold mixer
  levels and lag (0.5 to 47 ms), pulse width and its modulation, the envelopes' longest time constant (3.3 s), and the LFO's
  range. Evidence: the constants in `plugins/duoa78/src/voice.rs`.
- **F-54** (2026-12-28, unverified) Plausible, not sourced: Duo-78's vibrato depth (a semitone), drive into the filter, the top half of the
  resonance slider, oscillator drift, slider curves, and which half of the LFO's square goes with its falling triangle.
  Affects: any claim that it sounds like an Odyssey.
- **F-293** (2026-12-29, measured) In two collections of Odyssey samples the filter falls by 24 to 30 dB an octave, so it has four poles, as Duo-78's and unlike the first Odyssey's; the four-pole fit is off by 0.4 to 0.6 dB.
  Neither says which model it is. They are finished patches with unknown settings, so waves, envelopes, resonance and ranges can't be told. Evidence: `notes/recordings.md`.
- **F-417** (2026-12-29, measured) An Odyssey's glide up is an exponential in semitones, as Duo-78's: 107 to 334 Hz with 0.59 s, off by 3 cents, for 14 with one in hertz. Its glide down, in the same clip, is nearly even at 0.54 octaves a second, which ours never is; whether a hand moved something isn't known. A steady pulse is 47.6 % wide,
  60 harmonics off by 0.24 dB; ours is 50 % at the end of WIDTH. Neither model nor settings are given, so nothing is corrected. Evidence: `notes/recordings.md` (Duo-78 and the Odyssey), `scripts/against_recording.py glide` and `pulse`. Affects: any claim that it glides like an Odyssey.
- **F-55** (2026-12-28, measured) Duo-78's worst alias on a C7: saw -92 dB, sync -85, pulse -86, synced pulse -80, ring modulator -68,
  below 16 kHz at 48 kHz. Two notes take 0.7 % of one core of an M5 Pro. Evidence: `aliases_stay_far_below_the_note`,
  `scripts/check.sh`.
- **F-62** (2026-12-28, measured) The Doctor Who melody, from [a 1982 BBC film](https://www.youtube.com/watch?v=RZuf0LIU-2A) of Howell
  playing it on an Odyssey Mk III (4:14 to 4:37): one oscillator with a square wave. Even harmonics are at least 37 dB down; the third,
  fifth, seventh and ninth are at -8, -12, -16 and -20 dB on C#5. The panel in shot agrees: in the mixer only VCO-1 is up. Notes
  slide with a time constant of about 45 ms, long notes get 3.8 Hz vibrato of about 23 cents either way from the pads, attack is about
  60 ms and release a few tenths of a second. The switches can't be read. Affects: `patches/duoa78/songs/doctor-who-melody-1982.json`.
- **F-63** (2026-12-28, measured) In the title music in the same film (0:55 to 1:02) the same line is close to a sine wave: the third
  harmonic is at about -31 dB on C#5 and -44 on C#6, with a slide of about 55 ms. Whether Howell closed the synth's filter or
  darkened it later is not known. Vortex Melody gives -31 and -41, and its filter settings are ours. Echo, reverb and other parts
  overlap the line, so its attack and release are taken from F-62. Affects: `patches/duoa78/songs/doctor-who-melody.json`.
- **F-64** (2026-12-28, unverified) Duo-78's other song patches: Chameleon from a published recipe written on the reissue, with its
  two-pole filter and drive switch, which we don't have; Astradyne and Fade to Grey from descriptions; Gimme! Gimme! Gimme! guessed,
  though sources name an Odyssey. None has been compared with its record. Evidence: `patches/duoa78/songs/`.

### Quad-R78 (based on the Roland Jupiter-4)

Sources:

- *Service notes*: Roland's, second edition, 1981 ([archive.org](https://archive.org/details/roland_JP-4_SERVICE_NOTES)).
- *Owner's manual*: [archive.org](https://archive.org/details/manualzilla-id-6863503).
- *Recordings*: four of one real unit, CC0, by Raymangold22 on Wikimedia Commons: [bass
  arpeggio](https://commons.wikimedia.org/wiki/File:JP-4_Bass_Arpeggio.ogg), [PWM
  strings](https://commons.wikimedia.org/wiki/File:JP-4_PWM_Strings.ogg), [sample and
  hold](https://commons.wikimedia.org/wiki/File:JP-4_Sample_and_Hold.ogg) and
  [monophonic](https://commons.wikimedia.org/wiki/File:JP-4_Monophonic.ogg). No slider settings are given.

The tests named are in `plugins/quadr78/src/voice/tests.rs` unless a path is given.

- **F-85** (2026-12-29, unverified, sourced) The Jupiter-4 as the service notes and manual describe it: 49 keys; four voices, each with
  one oscillator (saw, square or pulse of 50, 40, 20 or 10 %), a square sub an octave down, a 6 dB high-pass, a four-pole low-pass
  and two ADSRs; one LFO (sine, square, saw, falling saw), one noise source and one trigger clock for all; an arpeggiator (up, down,
  up and down, random), unison and poly assignment, a bender and an ensemble chorus. No velocity.
- **F-86** (2026-12-29, unverified, sourced) Two low-pass designs were made: four BA662 amplifiers up to serial 942749, and one IR3109 from
  952750. Quad-78 follows the IR3109: the notes give its whole circuit, `OtaLadder` already models it, and the recorded unit has it by
  its owner's account. The BA662 version isn't modelled.
- **F-87** (2026-12-29, measured) Ranges Quad-78 takes from the service notes, checked by its tests: low-pass 880 Hz at CUTOFF 5 with RES 10,
  met within 10 cents, and exact key tracking at FOLLOW 3; ringing from RES 7.5; envelope to 500 Hz from CUTOFF 0 at half amount;
  high-pass 40 Hz to 5 kHz; trigger 1 to 25 Hz; LFO 0.066 to 80 Hz, with 5 Hz at the voltage the notes give for it; attack 0.6 ms to
  3 s; bender 1 octave, 2 octaves and 12 dB; the arpeggio stops at the top C. Roland's [support
  page](https://support.roland.com/hc/en-us/articles/201955089-Jupiter-4-Technical-Specifications) gives the high-pass 2 kHz (seen only
  in a search summary); we use the service notes.
- **F-88** (2026-12-29, measured) From the recordings: unison voices spread about 6 cents; glide at a steady rate, about 1.16 s an octave at the
  slowest (the notes say 1; Quad-78 uses 1); each arpeggio note rings for four steps, so the arpeggio goes round all four voices, though the
  service text says it takes the lowest free one. Quad-78 goes round.
- **F-89** (2026-12-29, estimate) Calculated from the schematics' parts, not measured on a unit: 10.6 octaves of CUTOFF travel, 9 of envelope,
  2 either way of sample-and-hold; exponential LFO depths up to about 28 semitones on pitch; the LFO's rate bend, 0.25 or 3.3 octaves either
  way; the shape of the LFO's delay; the ensemble's sweep, 0.34 Hz, 1.6 to 6.8 ms, the sides opposed, 0.9 of the dry level.
  The delayed sound's tone is the Juno-60's (F-31), a little darker than this circuit's. Evidence: `plugins/quadr78/src/voice.rs`,
  `Sweep::DEEP` in `crates/synth-dsp/src/chorus.rs`.
- **F-90** (2026-12-29, unverified) Plausible, not sourced: how the random pattern picks notes, the tapers of DELAY TIME and PORTAMENTO, levels
  of sub, pulse and noise beside the saw, drive into the filter, where the level overloads, what a fifth key does, when unison starts its
  envelopes again, and the LFO's depth on the level. Affects: any claim that it sounds like a Jupiter-4.
- **F-91** (2026-12-29, measured) Rain Arpeggio (the bass preset with the filter opened to 3.2) against the bass arpeggio recording: with each
  spectrum set to 0 dB at its strongest octave, every octave band from 31 Hz to 8 kHz agrees within 4 dB. The notes played and the unit's settings
  are not known, so this checks the overall balance only. With CUTOFF at 2.0 ours is 8 dB darker at 1 kHz, and the factory sheet's 1.1 is darker still. Affects:
  `patches/quadr78/songs/i-sing-rain.json`.
- **F-383** (2026-12-29, measured) Quad-78's saw and square agree with a second Jupiter-4, 12-bit samples on 16 to 18 keys: the saw is a true one within 1 dB from 99 Hz to 1 kHz and 2 to 3 dB up from 2 to 4 kHz, and the square 50 % wide and 0.88 to 0.91 of the saw's height, ours 0.80. Its pulse, though, is 42.4 % wide at C1 and 49.5 at C5, where ours has the service
  notes' fixed widths. Nothing in the notes explains that and it is one unit, so ours stays. Evidence: `notes/recordings.md`, `scripts/against_recording.py waves`. Affects: F-90, for the square's level.
- **F-92** (2026-12-29, measured) Quad-78's worst alias is at least 60 dB below the note, below 16 kHz at 48 kHz. Four voices with the ensemble and
  every source on take 1.5 % of one core of an M5 Pro. Evidence: `aliases_stay_far_below_the_note`, `scripts/check.sh`.
- **F-93** (2026-12-29, unverified) Quad-78's patches: the ten factory presets from the sheet's slider voltages (service notes, page 35), with the
  switches read from small drawings in the owner's manual, so some may be a position out; Rio and I Sing Rain from descriptions; both Doctor
  Who patches without any documented setting. None has been compared with its record or with the real preset. Evidence: `patches/quadr78/`.
- **F-94** (2026-12-29, measured) The new parts in the shared crate leave the other five synths unchanged: every patch rendered before and after is the same file
  byte for byte.

### Octa-Ob80 (based on the Oberheim OB-Xa)

Sources:

- *Owner's manual*: third edition ([archive.org](https://archive.org/details/synthmanual-oberheim-ob-xa-owners-manual-3rd-ed)).
- *Service manual*: third edition ([archive.org](https://archive.org/details/synthmanual-oberheim-ob-xa-service-notes-3rd-ed)), and the first edition's
  [schematics](https://synthfool.com/docs/Oberheim/Oberheim_OBXa/).
- *The models beside it*: the OB-8's service manual ([archive.org](https://archive.org/details/Oberheim_OB-8_ServiceManual)) and Sound on Sound's
  [article on all three](https://www.soundonsound.com/reviews/oberheim-obx-obxa-ob8).
- *Filter chip*: Electric Druid's [CEM3320 filter designs](https://electricdruid.net/cem3320-filter-designs/). The makers' data sheets for the
  CEM3310 and CEM3320 were not found.

The tests named are in `plugins/octaob80/src/voice/tests.rs`.

- **F-136** (2026-12-29, unverified, sourced) The OB-Xa (December 1980): four, six or eight voices, each a card with two CEM3340 oscillators, two CEM3310
  envelopes, a CA3080 amplifier and two CEM3320 filters, one wired as a two-pole state-variable, the other as a four-pole cascade; a switch
  chooses which is heard. The OB-X before it had only a two-pole made of separate transistors and amplifiers, and Curtis chips for the envelopes
  alone. The OB-8 after it has one CEM3320 per voice, rewired by switches for either slope.
- **F-137** (2026-12-29, unverified, sourced) How the OB-Xa differs from what one might expect: no cross-modulation, which the OB-X had; F-ENV, the filter envelope on oscillator 2's
  pitch, took its place. An oscillator gives saw or pulse, not both, while the OB-8 mixes them. The mixer has switches only: oscillator 1, oscillator 2 at half or
  full, noise. Oscillator 1 steps in octaves over four (we read this as 0 to 4 up), oscillator 2 in semitones over five octaves. Three LFOs: one for each half of
  the keyboard and one at the levers. Voices take turns, also when one key is repeated.
- **F-139** (2026-12-29, estimate) Ranges calculated from the schematics' parts, or from the manuals where they give one: FREQUENCY 5 octaves, from 65.4 Hz at the lowest key with
  TRACK on; envelope to 9 octaves on the filter and one on oscillator 2; LFOs 0.14 to 28 Hz, where the manual says 0.1 to 20, up to 6 semitones on pitch, 3.4 octaves on the filter and 31 % on
  the width; pulse 50 to 87 %; attack 1.7 ms to 20 s, decay and release 5 ms to 40 s; portamento up to 4 s an octave (service manual: 3 to 5); the bender an octave, or a
  whole step with NARROW. Resistors marked only with a star are taken as 100 kΩ, inferred from the range of the fine tuning. Which of two timing capacitors the envelopes
  have is not certain, so their times could be off by a factor of two. Evidence: the constants in `plugins/octaob80/src/voice.rs`.
- **F-140** (2026-12-29, estimate) Levels from the same parts: the pulse is 0.78 of the saw, HALF is -6 dB (the manual says -5, the parts -7), the two-pole path is 6.6 dB below the four-pole's,
  and its noise, relative to the saw, twice as strong. The absolute level of the noise is a guess. Affects: any claim that it sounds like an OB-Xa.
- **F-141** (2026-12-29, unverified, sourced) Resonance: diodes hold the two-pole's peak, and a trimmer is set to where oscillation has just stopped, so it rings and does not sing. The four-pole has no
  trimmer, and whether a real one oscillates at full RESONANCE was not found; ours stops short of it. The manual says that resonance makes the two-pole louder and the four-pole
  quieter. Ours do: 3.3 dB up and 7.8 dB down at RESONANCE 9 (measured). Evidence: `resonance_makes_the_two_pole_louder_and_the_four_pole_quieter`,
  `neither_filter_sings_by_itself`.
- **F-142** (2026-12-29, estimate) Voice spread. The one figure found is the service procedure's: tuned oscillators beat slower than once a second. The rest is our guess: at VARIATION 5, up to 1.6 cents in
  tuning (12 with AUTO off), 0.06 octaves in cutoff, 5 % in envelope depth and level, and 15 % in envelope times. Measured over the eight voices, the worst is 2.0 cents out
  tuned and 10.0 untuned. Evidence: `auto_tunes_the_voices_and_without_it_they_drift_apart`.
- **F-143** (2026-12-29, measured) Octa-80's worst alias is 68 dB below the note, for keys up to C7. Eight voices take 2.3 % of one core of an M5 Pro through the two-pole and 3.6 % through the
  four-pole with every source on. Evidence: `aliases_stay_far_below_the_note`, `scripts/check.sh` (`octaob80`).
- **F-144** (2026-12-29, unverified) Octa-80's five song patches: Jump, 1999 and Subdivisions follow published recipes made on other synths; Delirious follows a player's description; Strange Little
  Girl is a guess. The sources disagree on whether Jump has an OB-Xa or an OB-X, and name the OB-X for Subdivisions. None has been compared with its record. Evidence:
  `patches/octaob80/songs/`.
- **F-430** (2026-12-29, unverified, sourced) Sweet Dreams has a song patch on two synths: Dream Sequence, Mono-82's first, and Dream Between, Octa-80's sixth. Dave Stewart [names an SH-101 for the sequence and an OB-X
  for the other line](https://www.soundonsound.com/techniques/classic-tracks-eurythmics-sweet-dreams), a string preset; no settings were found, so the values are ours. The two were set beside the record in a mix with its own EQ, and Dean
  approved that mix by ear. The patches alone, without that EQ, were not measured against it. Evidence: `patches/monor82/songs/`, `patches/octaob80/songs/`.
- **F-145** (2026-12-29, measured) The other synths are unchanged by Octa-80's shared parts: the 156 patches of the nine synths render the same files, byte for byte, as before. Evidence: `scripts/demo.py` with each build.
- **F-239** (2026-12-29, unverified, sourced) How the OB-Xa shares its voices: they sit in two groups, Lower and Upper, each with its own control circuits and LFO. In split and double each half gets half
  of them: four and four, three and three in the six-voice, two and two in the four-voice. The split point is the lowest key of the upper half, middle C unless you hold SPLIT and press another.
  Holding SPLIT or DOUBLE with LOWER or UPPER and pressing a key moves that half: LOWER counts from the lowest C, UPPER from middle C. LOWER and UPPER show and edit one patch and leave the
  other; MANUAL mode can't be used. A split can only be left with no key down. Source: owner's manual, 3rd edition (April 1982, archive.org), pages 5, 8, 13 and 14.
- **F-240** (2026-12-29, unverified, sourced) What acts on which half in the OB-Xa. For each half: its patch, with UNISON on its lowest key and its LFO; in one patch the lower LFO serves all voices. For the halves
  whose button is lit at the levers: bend, the levers' vibrato and their LFO; without split or double both are lit. For everything: the levers' TRANSPOSE, both pedals and
  AUTO. CHORD moves the whole chord by the lowest key, in a split too, and HOLD may be used in both modes. Sources: owner's manual pages 7, 8 and 17 to 19; service manual, 3rd edition (June 1982), calibration.
- **F-241** (2026-12-29, estimate) BALANCE sets the halves' relative volume, not left and right. The computer reads the pot, and a CA3080 adds its voltage to one half's amplifiers and takes it from
  the other's. From the parts, and if the amplifiers answer in proportion: at either end one half is 4.2 dB up, the other 8.4 dB down, and neither is ever silent. Octa-80 does that. Sources: owner's
  manual pages 6 and 18; service manual, schematics 1518C and 1519C. Evidence: `balance_turns_one_half_up_and_the_other_down`.
- **F-242** (2026-12-29, unverified) Not settled by any source found: whether the original's eight split and eight double programs keep BALANCE, and whether they hold copies of two patches or point to them (the
  page on programming them is missing from both scans); which half a chord's notes belong to in a split; what the pedal does to one half; how a stolen voice is chosen in a half. No
  source names a record that uses split or double.
- **F-243** (2026-12-29, measured) What we chose for Octa-80's two halves. Everything is saved with the patch. A voice always takes notes of its own half, the oldest first. In a split each note of a chord stays with the half
  it was taken from. Pedal and HOLD keep both halves. Held notes play on when the mode changes, and when the split point passes them they start again in the other half, as hard as they were
  played; notes that ring out keep the patch, pitch and side they began with. SPLIT POINT and TRANSPOSE are boxes you drag, not held buttons. With one patch the half that the panel shows is heard, on eight voices, without BALANCE or TRANSPOSE. The
  halves stand at the factory's sides (left and right) at SPREAD 10; one patch keeps our eight places. Evidence: `plugins/octaob80/src/voice/tests.rs`.
- **F-244** (2026-12-29, measured) The upper half has parameters of its own, 37 with "Upper" in their names, and the lower half keeps the old ones. The other way, one set of parameters that follows LOWER and UPPER, would send
  recorded automation to whichever half the panel happens to show. The price is that a Launchkey's fixed knobs reach only the lower half; learning a knob works for both.
- **F-245** (2026-12-29, measured) Projects saved before the second half open with it off and sound the same, byte for byte: a save from the previous version, `plugins/octaob80/before-halves.aupreset`, gives identical samples in both. So do
  all 318 patches that the synths had, rendered before and after. Evidence: `scripts/same_sound.py`, `scripts/check.sh` (`octaob80`).
- **F-246** (2026-12-29, measured) Eight voices take the same whatever the mode: 2.3 % of one core of an M5 Pro through the two-pole for one patch, split and double, and 3.6, 3.6 and 3.7 % through the four-pole with noise. The
  worst alias stays 68 dB below the note in each. Eight notes at full velocity on the opening patch peak at −4.2, −4.9 and −3.8 dBFS. With the four-pole and noise on, notes at velocity 100 go over, to +1.9, +2.0 and +3.7. The seven
  new patches play their phrases between −17.9 and −15.4 LUFS with true peaks up to −3.7 dBTP. Evidence: `aliases_stay_far_below_the_note`, `scripts/check.sh` (`octaob80`), `notes/levels.tsv`.
- **F-247** (2026-12-29, unverified, sourced) Each voice of the OB-Xa has a pan pot inside the case. The factory sets voices 1 to 4 all the way left and 5 to 8 right, so that split and layered patches come out apart (owner's manual
  page 26). Hard to one side is 4.6 dB louder than the middle, calculated from the pan circuit, and Octa-80 does the same.
- **F-248** (2026-12-29, measured) Differences from the original, by choice: CHORD puts the chord's lowest note on the key you press, where the original counts from its low C;
  AUTO is a switch for tuned or untuned, not a tuning run; velocity to the filter and loudness, SPREAD and VARIATION are ours; there is no filter pedal.
- **F-415** (2026-12-29, negative) No usable recording of an OB-Xa was found, so Octa-80 stays uncompared: the free ones are MP3 demos of finished patches, with no settings. The links to the lossless samples of its successor, the OB-8, have expired. Evidence: `notes/recordings.md` (Waiting for a person). Affects: any claim
  that it sounds like an OB-Xa.

### Octa-R81 (based on the Roland Jupiter-8)

Source: Roland's *JP-8 service notes*, second edition, 1982 ([scan](https://el34world.com/charts/Schematics/files/Roland/Roland_jupiter_8_service_maunal.pdf)). How it is made: [octar81.md](octar81.md).

- **F-647** (2026-12-31, measured) The Jupiter-8's filter solved from its parts, eight voices as `Steps` at 96 kHz, takes 6 to 9.5 % of one core of an M5 Pro on a busy Mac, where eight of `OtaLadder` take 0.8 to 1.5 %; no sample was missed. It is within 0.2 dB of four equal stages. The chips are taken as plain pairs of transistors, and it hasn't been compared with a real unit or another simulation.
  Evidence: `crates/synth-dsp/src/jet_filter/tests.rs` (`cost` and the others). Affects: whether a polyphonic synth can play from its parts.
  The end of its last sentence is superseded by F-641 (2026-12-31): it agrees with another simulation. A real unit is still missing.
- **F-648** (2026-12-31, unverified, sourced) As drawn, the Jupiter-8's 12 dB setting listens after the second of four stages while the resonance goes round all four, and its resonance is trimmed so that at 10 a knock dies away. So a stock one doesn't ring by itself. Evidence: service notes p. 12, and p. 27 § 17.
- **F-641** (2026-12-31, measured) The filter agrees with a simulation of the same drawing that shares no code with it (Runge-Kutta at 3 MHz): with up to 3.95 times round, just short of ringing, the loudest harmonic is within 0.04 dB in eight cases. All others down to 60 dB below it are within 0.15 dB for cutoffs up to 2.5 kHz. At 4 kHz the highest harmonics are up to 0.7 dB low,
  from the step of 96 kHz. Both take the chips as plain pairs, so this says nothing about a real chip. Evidence: `scripts/jet_filter_circuit.py`. Affects: F-647, which had no such comparison.
- **F-642** (2026-12-31, measured) RESONANCE 10 is 3.74 times round. The figure in § 17 has a knock's swings fall from 8 to 2 before the next one; the simulation gives 4.7 to 1 at 3.70 and 3.8 to 1 at 3.75. The filter would ring by itself from 4. Evidence: `scripts/jet_filter_circuit.py resonance`.
- **F-643** (2026-12-31, estimate) From the values in the drawings, CUTOFF goes from 36.8 Hz at 0 through 442 Hz at 4 to 18.35 kHz at 10; the 25 kHz first read from § 14 has the envelope in it. Key follow turns about middle C and is 100 % at 7.5. The longest attack is 6 s. Sliders for depth do nothing below about 1.2, where a transistor begins to conduct.
  Evidence: `scripts/jet_laws.py`; tests in `plugins/octar81/src/laws.rs`. Not in the drawings, so guessed: listed in `notes/octar81.md` (Estimates).
- **F-644** (2026-12-31, measured) Twice the host's rate is enough for cross-modulation and sync. What lies between the lines of the spectrum is within about 1 dB of the same at 2, 4, 8 and 16 times, except for a square with CROSS MOD at 5 on A4: 58 dB down, not 66. With both on, the loop between the oscillators is two samples late, which changes the tone a little.
  Evidence: `what_folds_back` in `plugins/octar81/src/voice/tests.rs`. Nobody has compared it by ear.
- **F-645** (2026-12-31, measured) The whole synth takes 12 % of a core of an M5 Pro with eight voices, with cross-modulation and sync on, 10.4 % without, and 3.5 % with one; as a browser's engine in Node, 18 to 20 % with eight keys. The Mac wasn't idle (load 9, and 35 for the browser's). Evidence: `cost` in the same file; `web/cost.mjs`. Affects: the browser version keeps all eight voices.
- **F-646** (2026-12-31, measured) The share of the input that goes round with the resonance gives back little of the bass: at RESONANCE 10 the bass at 100 Hz is 10 dB down, and without that share it would be 13. Evidence: `what_the_page_says_is_so` in `plugins/octar81/src/drawing/tests.rs`. Affects: the plan and comments, which said that the bass stays.

### Twin-Y77 (based on the Yamaha CS-80)

Sources:

- *Service manual*: [circuit descriptions, schematics and block diagram](https://therogoffs.com/cs80/manuals/CS80_Service_Manual/).
- *Owner's manual*: on the [same site](https://therogoffs.com/cs80/).

Tests named are in `plugins/twiny77/src/voice/tests.rs`.

- **F-160** (2026-12-29, unverified, sourced) The CS-80 has eight voices of two complete layers, I and II. Each layer has an oscillator with saw, pulse (50 to 90 %, with an oscillator of its own for the width) and noise; a resonant
  high-pass, then a resonant low-pass; an envelope for each of filter and amplifier; and a sine added after the filters. FEET moves the oscillator only, not the filters. MIX is between the
  layers, and a ring modulator, then tremolo or chorus, follow for all voices together.
- **F-163** (2026-12-29, estimate) Touch, from the wave-shaper and voice boards: full velocity or pressure at 10 adds 6.4 octaves of brightness and 1.33 times the LEVEL slider's top to the level, which add up before the amplifier. Pressure is smoothed over 100 ms. The velocity is held on a
  capacitor that leaks with 3.3 s, so its effect fades while a note is held; ours does the same. Evidence: `velocity_makes_a_note_louder_and_brighter_only_as_far_as_its_sliders_say`.
- **F-164** (2026-12-29, estimate) Rates and depths from the same circuits: sub oscillator 0.8 to 56 Hz (the specification says 0.7 to 60), up to 3.7 octaves faster from pressure on the hardest pressed key; width oscillator 0.22 to 200 Hz; ring modulator's sine 0.22 to 198 Hz, up to 5.5
  octaves higher from its attack-decay envelope, which starts over only once every key is up; vibrato up to 1 semitone, 1.3 from pressure; detune up to 1 semitone; portamento 0.17 ms to 0.17 s a semitone, at one speed for every
  interval; sustain to about 10 s.
- **F-165** (2026-12-29, unverified, sourced) The ribbon counts from where the finger first touches it, moves the pitch in proportion to the distance (about an octave up, down to nothing), and moves the filters with it.
- **F-338** (2026-12-29, measured) One CS-80, recorded note by note, agrees with Twin-77 on the saw, on the pulse's height (within 0.3 dB of the saw's) and on the high-pass's lowest cutoff (0.23 ± 0.01 of the 8' pitch plus 24 ± 4 Hz, ours 0.25).
  Its voices differ in level by a standard deviation of 1.1 to 1.25 dB, in pitch by about 0.9 cent. The notes go round seven voices, so one was probably out of use. Evidence: `notes/recordings.md` (Twin-77 and the CS-80), `scripts/against_cs80.py`.
- **F-339** (2026-12-29, measured) Corrected from the recording and the service manual: width modulation to ±40 points (was ±20; the recording's narrowest pulse is 14 ± 2 %), noise that falls by 9 dB from 200 Hz to 1 kHz (was white),
  a sine with its 2nd and 3rd harmonics at −33 and −27 dB (had none), and VOICE SPREAD on the level, ±2 dB at 10. Evidence: as F-338; `full_modulation_takes_the_pulse_from_a_tenth_to_nine_tenths`,
  `the_noise_is_darker_than_white`, `the_sine_goes_round_the_filters`, `the_voices_differ_in_level_by_the_spread`.
- **F-340** (2026-12-29, measured) Filters: 12 dB per octave each, 1 octave per volt, following the keys octave for octave. At the lowest key (65.4 Hz) the low-pass slider covers 27 Hz to 27 kHz before touch and envelope, and the high-pass slider 16 Hz to 17 kHz,
  calculated from the filter board. Touch, brilliance and the sub oscillator move the high-pass a third as far as the low-pass. Q is exponential: 1.6 to 5 by the slider, times or divided by 1.8 by the lever, never over 5, and it never oscillates.
  Fits to fixed tones give 4.4, 3.5, 2.5 and 2.0 where ours gives 5.0, 4.0, 2.7 and 2.3; the circuit alone would give 1.6 times less with the lever at rest, so this unit's calibration is in the figure.
  Evidence: as F-338; `the_lever_and_the_slider_share_the_resonance`, `the_filters_follow_the_keys_and_stand_where_the_sliders_say`.
- **F-341** (2026-12-29, measured) The amplifier's decay is an exponential that heads 0.155 below nothing and stops at silence, with a time constant of half the time it takes; five fixed tones without a moving filter have constants of 0.7 to 1.1 of what their resistors
  calculate to, and those that reach silence do so at 2.1 times. Attacks have our curve and also take about twice the calculated time, so the preset lines seem to lose about 1 V. The factory adjusts the panel to 4 ms at 8 V and 125 ms at 3 V,
  which is our scale. Sustains under 1.55 sink. Evidence: as F-338; `the_amplifiers_decay_ends_after_its_time_and_a_new_note_starts_from_nothing`, `a_sustain_is_what_its_slider_says_but_low_ones_sink`.
- **F-342** (2026-12-29, estimate) The filter's envelope starts at IL (down to −5 V), rises to AL (up to +5 V), falls to 0 and returns to IL: 4.15 octaves on the low-pass at full, 1.95 on the high-pass. Attack 1 ms to 1 s, decay and release 10 ms to 10 s, the same
  for the amplifier's attack and release. The shape of the filter's envelope and of both releases is ours, exponential: the recordings of F-338 end before the key is let go and can't separate the filter's settings.
- **F-343** (2026-12-29, unverified, sourced) Twin-77's fixed tones are the slider settings that the [owner's manual](https://therogoffs.com/cs80/) charts give as close to the original's (pages 28 to 30), read by eye from the scan, to about half a mark.
  For the amplifier's attack, decay and sustain of 13 tones the resistors and the recording of F-338 replace them. That recording's cutoffs are 0.7 to 2 octaves below the charts', which can't be told from its brilliance or calibration, so ours stay. Clavi 2 still sustains
  too much (0.27 of its top against 0.01) and String 4 rises too late (210 ms to 80 % against 53). Affects: any claim that a button sounds like the original's.
- **F-344** (2026-12-29, unverified) What neither the manuals nor the recording of F-338 settle, so ours is a guess: how strong and wide the chorus is and how far it sways, how deep the sub oscillator goes on the level and the wah pedal on the filter, the colours of the tone
  buttons (the scan is grey), how the original gives keys to voices (ours takes the oldest), whether SUSTAIN also lengthens the filter's release (ours lengthens the amplifier's only), and how far apart the envelopes' times are. At VOICE SPREAD 2.5 the voices drift by up to
  3 cents, 0.05 octaves and 0.5 dB. The recorded cutoffs spread by 0.2 octaves, but the fits' own error is in that.
- **F-168** (2026-12-29, measured) Velocity, the pressure of a single key, channel pressure and the mod wheel all reach the sound through the Audio Unit wrapper: with one key held, its own pressure raises the level by 4.5 dB, another key's
  by nothing, and channel pressure and the wheel by the same 4.5 dB. The wrapper needed no change. It hands on 7-bit values. Not tested: whether Logic or MainStage passes on the
  pressure of single keys, and whether the Launchkey 61 or the microKEY sends any. Evidence: `scripts/check.sh` (`twiny77`), `crates/synth-plugin/src/lib.rs`. Affects: every later synth with touch.
- **F-169** (2026-12-29, measured) Twin-77's worst alias is 62 dB below the note, for keys up to C7. Eight voices of two layers take 3.1 % of one core of an M5 Pro, 3.3 % with every source, ring modulator and chorus on, and 4.0 % with all five effects too.
  Evidence: `aliases_stay_far_below_the_note`; `target/auhost` over 5 s at 48 kHz.
- **F-170** (2026-12-29, measured) The other synths are unchanged by Twin-77's shared parts: the 162 patches of ten synths render the same files, byte for byte, as before. Evidence: `scripts/demo.py` with each build.
- **F-171** (2026-12-29, unverified) Twin-77's six song patches: five follow published recipes made on software versions or other synths, and Vortex Bass, for the 1980 Doctor Who bass, is ours from descriptions that give no setting. The recipe for Wonderful Christmastime takes it to be a CS-80;
  other accounts name a Prophet-5. Who played the CS-80 on Billie Jean is disputed. None has been compared with its record. Evidence: `patches/twiny77/songs/`.
- **F-172** (2026-12-29, measured) Twin-77 0.1.0, installed, passes auval (`auval -v aumu Tw77 Dpvy`) with no warnings. Not yet opened in Logic or
  MainStage.

### Digi-Y83 (based on the Yamaha DX7)

Sources:

- *Chip*: Ken Shirriff's reverse engineering of the sound chip from die photos: [the chip](https://www.righto.com/2021/11/reverse-engineering-yamaha-dx7.html),
  [the exponent circuit](https://www.righto.com/2021/11/reverse-engineering-yamaha-dx7_28.html),
  [the log-sine table](https://www.righto.com/2021/12/yamaha-dx7-reverse-engineering-part-iii.html),
  [the algorithms](https://www.righto.com/2021/12/yamaha-dx7-chip-reverse-engineering.html) and
  [the output](https://www.righto.com/2022/02/yamaha-dx7-chip-reverse-engineering.html).
- *Firmware*: the [annotated disassembly](https://github.com/ajxs/yamaha_dx7_rom_disassembly) of ROM 1.8. It has no licence: read for facts, nothing copied.
- *MSFA*: Google's [music-synthesizer-for-android](https://github.com/google/music-synthesizer-for-android) (Apache 2.0) and its wiki. Read, and run for
  comparison outside the repo; no code copied or ported.

Tests named are in `plugins/digiy83/src/voice/tests.rs` or `crates/synth-dsp/src/fm/tests.rs`.

- **F-99** (2026-12-29, unverified, sourced) The sound chip as the die photos show it: 16 voices of six operators at 49,096 Hz, computed from the sixth to the
  first; a 12-bit phase into a table of the sine's logarithm; levels added as logarithms, then an exponent table; each carrier divided by the number of
  carriers; feedback from the mean of the last two outputs, halved for each step below 7; a 15-bit sum sent to a 12-bit converter with a
  scale of 1, 2, 4 or 8. Digi-83 follows all of it in ORIGINAL. The low-pass after the converter, about 16 kHz, is simplified to two poles.
- **F-100** (2026-12-29, unverified, sourced) From the firmware: the tables for level, velocity and keyboard scaling; the LFO's speeds, delay, fade and random
  sequence; pitch bend, controller ranges and EG bias; portamento, glissando and which key mono follows; key sync. From MSFA: the envelope's rates in
  steps of 0.0235 dB, its curved attack and its rate scaling. No unit was measured.
- **F-101** (2026-12-29, unverified) Plausible, not sourced: how far amplitude sensitivity 1, 2 and 3 scale the modulation (a quarter, half, all); the size of a detune
  step (about 1.2 cents; MSFA measured 0.9 to 1.3); the firmware's 375 Hz tick, inferred from its timer; the pitch envelope's rates between the 13 points we
  took; portamento staying on when no pedal is connected; the 5 Hz corner that removes the offset feedback makes. Affects: any claim that it
  sounds like a DX7.
- **F-102** (2026-12-29, measured) ORIGINAL is the default because the rounding is part of the sound; CLEAN keeps everything else, and at a steady level the
  two are equally loud. Evidence: `the_original_mode_is_grainy_and_the_clean_one_is_not`, `both_modes_are_equally_loud`.
- **F-336** (2026-12-29, measured) Downloaded banks load as they should. 248 different banks, 7,936 voices, among them Yamaha's eight factory
  ones: every value reads back as a separate decoder reads it. 598 voices, some of the factory's too, hold a value above its range; it is
  brought to the highest. Three more files were refused: they hold bytes that SysEx doesn't allow. The banks are not in this repository.
- **F-337** (2026-12-29, measured) Against MSFA, the 256 factory voices with detune, LFO and pitch envelope at 0, keys C2, C4 and C6: loudness
  over the note agrees within 0.2 dB and the spectrum, in half-octave bands, within 1.2 to 1.6 dB (medians; one voice in ten differs by more than
  4 to 9 dB). As they come, detune and LFO included, 1.6 to 2.5 dB. That is with three changes to MSFA: its app's low-pass is bypassed, which
  dulled it in F-103, and it is given the voice's transpose, which it ignores, and the chip's division of carriers (F-104). One operator
  modulating another goes 0.7 dB deeper at most; feedback alone agrees within 0.3 dB up to 4 and 1.5 dB at 7. Of the voices that differ most,
  the ones looked into differ by where envelopes start (MSFA from silence, Digi-83 from level 4 as on the original) or by the phase of carriers that run free.
- **F-104** (2026-12-29, measured) MSFA leaves out two things the chip does, so the level differs by algorithm: 6 dB for two carriers, 16 for six. Also feedback
  taken from a carrier (algorithms 4, 6 and 32) is weaker on the chip, because the division comes before the feedback register. Digi-83
  follows the chip; feedback on a modulator agrees with MSFA within about 1 dB up to feedback 6. Affects: a loaded voice may sound duller than in software built on MSFA.
- **F-105** (2026-12-29, measured) Sixteen voices take 2.7 to 2.9 % of one core of an M5 Pro in ORIGINAL and 4.5 to 4.8 % in CLEAN, effects included.
  Evidence: `scripts/check.sh` (`digiy83`), with Tine Piano and Far Weather.
- **F-106** (2026-12-29, measured) Patch files are treated as untrusted: wrong framing, length or checksum is refused, values out of range are clamped, and
  no input tried makes it panic. All 32 of our voices, packed by a separate script, load with the same values. No file from a real unit or a
  downloaded bank was tried. Evidence: `plugins/digiy83/src/sysex.rs`.
- **F-107** (2026-12-29, unverified) Digi-83's song patches use sources that name the factory voice or describe the sound; no settings were published in them, so ours are our own. None has been
  compared with its record. Evidence: `patches/digiy83/songs/`.
  Narrowed by F-431 (2026-12-29): Rule the World Bells, added since, follows measurements of its record.
- **F-431** (2026-12-29, measured) Four patches for Everybody Wants to Rule the World were set beside the record, in a mix with its own EQ and reverb that Dean approved by ear; the patches alone were not measured against it.
  The record's opening bells are two nearly pure tones an octave apart, ringing for over a second, wide and beating slowly (left and right correlate at 0.40, ours in the mix at 0.46): Rule the World Bells on Digi-83. Its two
  chords are bright for under a second, then dark, so Rule the World Chords II on Poly-78 has narrower pulses and a quicker filter than the recipe of F-69, which stays as it was. Rule the World Choir on Table-82 stands in for a
  Fairlight, and Rule the World Click for a PPG. Source: [Reverb Machine](https://reverbmachine.com/blog/tears-for-fears-everybody-wants-to-rule-the-world-synths/), which names the instruments. Evidence: the patches' notes in
  `patches/*/songs`. Levels: `notes/levels.md`.
  Narrowed by F-513 (2026-12-29): the chords have other settings now, and their filter closes over 2 s, not 0.8.
- **F-513** (2026-12-29, measured) Rule the World Chords II, as F-431 first described it, was too bright at the hit: its part in the mix was 3 to 5 dB over the record's from 1 to 7.6 kHz and 4 to 9 dB under it from 120 to 240 Hz.
  EQ alone didn't mend it; the filter had to close more slowly too. It has filter decay 2 s (from 0.8; the recipe has 3.27), EQ bass +3, treble +2 and level −1, and a reverb that is stronger, shorter below and as long in the treble as before. In a mix that Dean approved by ear, the chord hits are then
  within 4 dB of the record's up to 3.8 kHz, and 4 to 13 dB under above that, where the rest of the mix covers it. The mix adds a −1.5 dB dip at 1 kHz and a slight doubling, which the patch leaves out. Evidence: the settings are in `patches/polys78/songs/everybody-wants-to-rule-the-world-ii.json`; the comparison with the record was made outside this repository, which holds no recordings, and its working isn't kept here.
- **F-108** (2026-12-29, measured) Differences from the original, by choice: a seventeenth note takes the oldest voice, where the firmware drops the new note; a
  voice name can't be typed; no SysEx over MIDI.
- **F-111** (2026-12-29, unverified) The host is told of a change of parameters only, so after STORE or LOAD Digi-83 also sets one parameter to the
  value it has, for the project to count as changed. Whether Logic then asks to save has not been tried.

### Digi-C84 (based on the Casio CZ-101)

Sources and decisions are in `notes/digi-c84.md`.

- **F-1100** (2027-01-01, measured) Three waves of MAME's model of the µPD933 differ from recordings of a CZ-1, which has the same chip: the resonance goes round warp/64 times and not once more, the pulse stands in the middle of the cycle, and the double pulse goes a quarter of a cosine up and back.
  With those changed, 440 recorded notes agree to 0.42 dB rms at the median and 0.78 at most, with nothing fitted but the loudness; with MAME's three, 1.45 and 14.1. The three shapes were worked out from these same recordings, so this is how well they fit, not a prediction. All at one note and full warp. Evidence: `scripts/cz_recording.py`. Affects: Digi-C84; worth telling MAME's authors.
- **F-1101** (2027-01-01, measured) Our chip and MAME's model with those three waves changed give the same bits in eight random programs of 200 stretches each, modulations included; before the change it did with MAME's as it is. Evidence: `the_same_bits_as_mames_model_with_three_waves_changed` in `crates/synth-dsp/src/phase_distortion.rs`.
- **F-1102** (2027-01-01, measured) Ring modulation and pitch modulation by line 1, in one recording each, have the depths of MAME's rules if the lines played at 75 % and 83 % of full level: 0.9 dB apart, so the rules hold at least that well. The noise wasn't compared. Evidence: `notes/digi-c84.md`.
- **F-1103** (2027-01-01, unverified) The inside of the CZ-101's output filter, the sealed LPF17K, isn't published. Digi-C84 has a ladder of our own for 17 kHz with 60 dB from 22.7 kHz. No recording found reaches high enough to check it. Affects: what is left between 15 and 23 kHz.
- **F-1104** (2027-01-01, measured) The CZ-1's recordings are tuned to A = 441.8 Hz, which agrees with the 442 that the chip's clock gives. Digi-C84 plays 440 with TUNE at 0. Evidence: `notes/digi-c84.md`.
- **F-1105** (2027-01-01, measured) Digi-C84's output circuit agrees with ngspice, from parts typed a second time, within 0.1 dB from 5 Hz to 18 kHz. At eight steps a sample the steep edge of its filter had moved down by 1 % and was 1.7 dB off at 18 kHz; its parts are now smaller by as much. Evidence: `the_filter_is_the_one_ngspice_has` in `plugins/digic84/src/output.rs`. Affects: any steep filter worked out in few steps.
- **F-1106** (2027-01-01, measured) Digi-C84 costs 1.6 to 1.7 % of one core of an M5 Pro with all eight lines sounding, 1.9 to 2.1 % with CLEAN on and 0.2 % at rest. Evidence: `notes/digi-c84.md`.
- **F-1107** (2027-01-01, measured) In Digi-C84 an attack from silence at a rate of 26 to 36 stays more than 20 dB under its peak for 2 to 3.4 s, because the chip's loudness rises in even steps of dB. By MAME's model, whose bits ours gives, the CZ-101 does the same. Our two slow pads start with a quick step to a level near 60. Affects: patches with slow attacks.
- **F-1108** (2027-01-01, measured) The CZ-101's program, read in a disassembly: a ninth key takes the next voice in turn, also with portamento; LINE SELECT, SOLO and a loaded tone damp all lines and let go of every key; the saw-down vibrato starts at its highest; the pitch envelope loses half a semitone of room with each key from MIDI's 113, and has none from 120. Digi-C84 does the same. Evidence: `notes/digi-c84.md` and the tests in `plugins/digic84/src/voice/tests.rs`.
  That Digi-C84 did the same held only in part: F-1412 (2027-01-01).
- **F-1412** (2027-01-01, measured) The original's LINE SELECT button loads the patch again, which lets go of every key, whichever way it moves. Digi-C84 let go only when the lines a voice takes changed, not
  between 1 and 2 or 1+2' and 1+1'; now it does on every change. A tone chosen on the panel still keeps the held keys unless it changes LINE SELECT or SOLO, where the original lets go. Evidence: ajxs's disassembly
  (`input_line_select_23c0` to `all_notes_off_and_silence_voices_41d8`), `a_switch_while_a_note_sounds_makes_no_click`. Affects: Digi-C84.
- **F-1413** (2027-01-01, unverified) On Windows no patch file can be loaded or saved: the panels' file dialog runs `/usr/bin/osascript`, which only a Mac has, and live control, the other way in, is built for Unix alone. Read from
  `crates/synth-panel/src/deck.rs` and `crates/synth-plugin/src/remote.rs`; not tried on a Windows PC. Affects: Digi-Y83, Digi-C84, Hybrid-R87.

### Hybrid-R87 (based on the Roland D-50)

Sources:

- *Service notes*: Roland's service notes for the D-550, the rack version, September 1987, and *owner's manual* for the D-550: both at
  [Cult of D-50](https://cultofd50.neocities.org/downloads).
- *MIDI*: Roland's [D-50 MIDI implementation](https://archive.org/details/synthmanual-roland-d-50-midi-implementation).
- *D-05*: the [parameter guide](https://static.roland.com/assets/media/pdf/D-05_ParameterGuide_eng01_W.pdf) of Roland's 2017 remake.
- *Descriptions*: [Sound On Sound, June 1987](https://www.muzines.co.uk/articles/l-a-synthesis-what-is-it/1975); Wikipedia on the
  [D-50](https://en.wikipedia.org/wiki/Roland_D-50) and [linear arithmetic synthesis](https://en.wikipedia.org/wiki/Linear_arithmetic_synthesis).
- *Related chip*: the [PicoVintageSynthCollection](https://github.com/Michi71/PicoVintageSynthCollection) page's account in words of how the later LA32 chip makes
  its waves. Its code and the emulator it draws on are GPL: neither was read, run or copied.
- *Songs*: Roland's [listening guide](https://articles.roland.com/listening-guide-sounds-of-the-d-50/) and a [list of examples](https://bobbyblues.recup.ch/roland_d-50/d-50_examples.html).

Tests named are in `plugins/hybridr87/src/voice/tests.rs`, `plugins/hybridr87/src/sysex.rs` or `crates/synth-dsp/src/hybrid/`. The signal's path is drawn in
[hybridr87-flow.html](hybridr87-flow.html).

- **F-274** (2026-12-29, unverified, sourced) A patch has two tones, a tone two partials, and there are 32 partials: 16 voices of one tone, 8 of two. A
  partial is a digital wave (S) with a filter, or a sampled sound (P) without filter, pulse width or level modulation. The seven structures: S+S; S+ring of S,S; P+S; P+ring of
  P,S; S+ring of S,P; P+P; P+ring of P,P. Each tone has a pitch envelope, three LFOs, an equaliser and a chorus; the patch has a reverb. From the owner's manual. Evidence:
  `each_structure_hears_its_partials`, `ring_modulation_needs_both_and_follows_the_first_partials_levels`.
- **F-275** (2026-12-29, unverified, sourced) The hardware, from the service notes: a synthesis chip with a 32.768 MHz crystal and 16-bit output, 512 KB of sampled sounds,
  a reverb chip and a chorus chip of 16 bits each, and a 16-bit converter with a 4-bit ladder after it for level. The sample rate is not printed; 32,000 Hz is our inference.
- **F-467** (2026-12-29, measured in part) Where Hybrid-87's numbers come from. *Service notes:* filter and level times 4 ms to 80 s, pitch times 9 ms to 9 s, pitch envelope, bender and pressure up to two octaves, LFO pitch up to 600 cents. *Recordings of one D-550:* LFO rates, from 0.024 to 24 Hz where the notes print 0.0004 and 27 Hz, LFO delay, vibrato, chorus rates, and the filter's, the levels' and the touch's laws (F-461, F-463 to F-466).
  *Unverified:* which side is which in output modes 2 to 4, as the one unit may have been wired the other way round (kept, being likelier right than wrong); Flanger 1, Feedback, Tremolo and Chor Trem, not measured; Flanger 2 and Dimension, from one patch each, and Chorus 2, which follows Chorus 1; vibrato by lever and by touch; pitch envelope times between their ends. *Ours, because no source gives them:* the 32 reverbs, the timing of the chase, and the room above one partial before the 16 bits clip (sixteen partials in step, or six at the greatest touch).
  Evidence: `notes/recordings.md`. Affects: how close a loaded patch comes, and any claim that it sounds like a D-50; F-283, F-387.
  Narrowed by F-590 to F-595 (2026-12-30): the chorus, and pulse widths over 40.
- **F-463** (2026-12-29, measured) Hybrid-87's LFOs follow a D-550's. Their rate doubles every ten steps: 0.166 Hz at 28, 3.505 at 72, 4.025 at 74, 5.29 at 78, all within 2 % of the law, where ours was a quarter to a half too fast. Vibrato goes in steps of about 9 cents: none up to a depth of 5, one step from 6 to 8, two from 10 to 12, three or four at 17; ours at 7 was 3 cents.
  A delay is half over after 0.40 s at 41, 0.70 at 50, 1.0 at 56 and 2.2 at 70. A triangle starts with the pitch at its lowest and the level at its highest (Syn-Harmonium, Horn Section), so Stereo Polysynth, whose LFO turns once in 6 s, starts 7 dB louder on the right; ours started even. An LFO moves the level evenly in dB, 7.4 dB down in all at 40. How a depth of over 17 goes on is a power of 1.5 drawn through these to the 600 cents of F-387. One unit.
  Not measured: vibrato by lever and by touch, the other LFO waves, depths of the filter and the width. Evidence: `lfos_run_as_measured_on_a_d_550`, `a_triangle_starts_at_its_lowest_point`. Affects: every Hybrid-87 patch with an LFO, and loaded ones; F-387.
- **F-461** (2026-12-29, measured) Hybrid-87 counted its filter's cutoff from the wrong place. On a D-550 it goes from the partial's own pitch: with the sound settled, it lies 1.45 octaves over it at a cutoff of 49 (Soundtrack), 1.2 at 48 (Spacious Sweep) and 0.2 below it at 36 (Afterthought), whose partials are set 0, 24 and 12 semitones
  below the key. That is 8 steps an octave from 38; ours counted from middle C whatever the pitch. As the cutoff comes down the edges take up the pulse's low part, whatever its width: the harmonics of Soundtrack fit that within 0.2 to 2.4 dB on 11 keys. This is why its second tone, a fifth up, was 24 to 36 dB too quiet beside the first.
  With that, one number fits the envelope's depth on all of them at two or three strengths: 0.36 steps for each step of its setting, up to six octaves, times 1 + touch x (strength - 1/2); its time is 0.65 of the level's. A pulse is 71 % high at width 24 and 82 to 84 at 33 to 40, for our 61 and 66 to 69; above 40 it wasn't measured, and ours goes straight on to 97 % at 100. The ring modulator's product is 12 dB quieter than ours, on two patches.
  One unit. Distances from the recordings: F-466.
  Evidence: `notes/recordings.md`, `at_a_low_cutoff_the_edges_are_all_that_is_left_of_the_low_part`. Affects: every Hybrid-87 patch with a wave, and loaded ones; F-277, F-283.
- **F-465** (2026-12-29, measured) Three settings of Hybrid-87 were read wrongly. *Partial balance* ran backwards: under 50 it is partial 2 that gets quieter, by 7.5 dB at 32 (Living Calliope), 4.4 at 42 (Hollowed Harp) and about 8.5 at 29 (Flutish Brass), whose partials are alike but a few cents apart. *Touch on the level* works both ways: Stereo Polysynth's second partial, at 45, lies 2 dB over the first at a
  strength of 90 and 11 over it at 127, which is 0.72 dB for each step and unit of strength, from a strength of 100; ours only took away. *Output modes 2 to 4* have the lower tone at the left on the unit recorded (Pianissimo, Picked Guitar Duo); the manuals read don't say which side, so it may be that unit's cables. Tone balance runs as ours did: turned round, the mean distance of eight patches grows from 4.0 to 4.1 dB and from 3.8 to 4.0. Negative touch is not measured: ours is the same turned round, and adds at most what positive touch does.
  Evidence: `balance_and_touch_are_as_on_a_d_550`, `output_modes_part_the_tones`. Affects: every Hybrid-87 patch with a balance other than 50 or touch on its level, and loaded ones.
- **F-466** (2026-12-29, measured) The recordings of the D-550 have its chorus but no reverb (Bass Marimba, with its room at 48, is 84 dB down after 0.4 s), are 17 cents sharp, and hold their keys for 3 to 6.5 s, by patch. The comparisons behind F-425 and F-462 had our reverb on and one length for all, so what they say about the level envelope falls. Compared alike, levels that move evenly in dB fit all eight patches better, and Hybrid-87's now do:
  60 dB in the time set for a fall, 0.6 of it for a rise between levels, 0.3 for a rise from silence. Within 3 dB of the top: Spacious Sweep after 0.14 s on the D-550, 0.50 to 0.79 before, 0.16 now; Soundtrack 0.51 to 0.56, 0.69 to 0.81, 0.53 to 0.57. In the recordings that doesn't depend on key or strength. With F-461 and F-463 to F-465, octave bands in 50 ms steps over whole notes, on keys 42, 54, 66 and 78 at the strongest and weakest layer:
  mean of eight patches 8.8 and 8.5 dB from the recordings before, 4.1 and 3.9 now; Stereo Polysynth 6.7 and 6.1, now 1.8 and 2.6. Every patch is nearer. That is the evidence, with most of those keys left out of the fitting. Heard blind beside the recordings, the new version was picked on three patches of three (Afterthought, Spacious Sweep, Stereo Polysynth), but a side was also picked on the one card whose two were the same file: a failed check, so the listening is weak and only doesn't speak against the measurements. Evidence: `the_level_envelope_rises_and_falls_as_on_a_d_550`. Affects: every Hybrid-87 patch and loaded ones; F-388, F-425, F-462.
  Narrowed by F-598 (2026-12-30): Horn Section has a room.
- **F-468** (2026-12-29, measured) All 27 patches of Hybrid-87 were set anew for the laws of F-461 and F-463 to F-466, and sound as they did: over the demo phrase within 0.2 LUFS, and octave bands in 50 ms steps within 0.2 to 2.4 dB rms, struck hard or softly; with their old settings they were 1.3 to 23 dB off. Three settings are at their ends and fall short: the upper flanger of Under the Pier sweeps 0.6 as far, the lower Dimension of Ring of Keys 0.8, and the lower filter of Wrong Side of the Tape opens by 4.5 octaves for 5.6.
  Vibrato has steps of 9 cents now, so theirs is 9 cents for 6 or 7 and 18 for 15 or 17. A new sound opens 3.2 LUFS louder, and brighter. Not heard. Evidence: `notes/levels.tsv`, `notes/recordings.md` (Patches set anew).
  Narrowed by F-596 (2026-12-30): Ring of Keys no longer falls short, and 16 patches have other settings now.
- **F-590** (2026-12-30, measured) The D-550's Chorus 1 and Chorus 2 have one echo at each side, turned over at one of them, moved by two triangles added up, which push one side later while they pull the other earlier. Rates go in steps of 100/1024 Hz, depths in steps of 1/16 ms, neither triangle turns slower than one step, and under a certain depth it stands still. The upper tone's echo is turned over at the left, the lower's at the right; with one tone for the whole keyboard that changes from note to note, and ours keeps to the upper's. *Chorus 1:* 15.53 ms at both sides, rate less 45 and less 36 steps, depth less 48 and less 49. *Chorus 2:* 28.52 ms and 19.50, less 31 and 20, less 45 and 48.
  Chorus 1's law was read from some patches and foretold others: 9 steps for Jete Strings (54/49), and one step for both of Cathedral Organ's (28 and 32). Depths of 48 and under stand still on three patches. Chorus 2 rests on Combie Strings, where one setting fits 17 keys (score 2.20; wrong settings give 0.51 ± 0.12); Pianissimo supports it weakly. Chorus 1's rates over 57 are the same law carried on.
  Evidence: `notes/recordings.md`, `two_triangles_push_one_side_and_pull_the_other`. Affects: every Hybrid-R87 patch with these choruses, and loaded ones; F-464, F-467.
- **F-591** (2026-12-30, measured in part) How strong the D-550's chorus is. The part of left minus right that follows the echo's path has the balance as its strength: 0.44 at 44, 0.27 at 26, 0.22 at 24. But that is only about half of what is at the sides. With an echo that strong ours has 4.0 dB less there than the recordings (median of 16 patches with balances of up to 35; quartiles 3.4 and 4.6), whatever the balance. Hybrid-R87's echo carries all of it, at 1.6 times the balance, up to a balance of 50.
  What the other half is wasn't found. It moves too: a fixed room explains hardly more of it than chance on the three patches tried (by 0.07 at most), nor do a second pass through the delay, a second pair of triangles or a different share for each partial. Over 52 patches, sides against middle by octave are now 3.7 dB off on average, 4.5 before: nearer on 37, farther on 9. Third-octave bands are 10.2 dB off for 10.3. Balances over 50 couldn't be read.
  Evidence: `notes/recordings.md`, `the_measured_kinds_echo_when_and_as_loud_as_a_d_550`. Affects: how wide every chorus is; F-464.
- **F-592** (2026-12-30, measured in part) The D-550's Dimension is an echo of 3.56 ms with both triangles in step, the second 0.11 of a turn ahead, moving the two sides opposite ways: one step of rate at 41 and 13 steps of depth together at 52, on Synthetic Electric. At a depth of 20 it stands still at 3.55 ms (Pipe Solo). Ethnic Session and Nylon Atmosphere couldn't be read, so how the rate goes on over 41 is assumed: as Chorus 1's does, from 40.
  Evidence: `notes/recordings.md`. Affects: patches with Dimension; F-464.
- **F-593** (2026-12-30, measured in part) The D-550's Tremolo turns at the rate less 21 steps of 100/1024 Hz: 3.51 Hz at 57 (Slow Rotor), 3.11 to 3.18 at 53 (Gamelan Bell). The left is about 105° behind the right, where ours had them opposite. Its depth can't be told: one patch asks for 1.5 of ours, the other for 0.7. Flanger 2 fits the rate it had, within 2 % at 54 and 55.
  Evidence: `tremolo_moves_the_level_and_nothing_else`. Affects: patches with Tremolo; F-464.
- **F-594** (2026-12-30, measured on one patch) On a D-550 a pulse goes on narrowing by 0.8 % of the cycle a step up to a width of about 56, where ours slowed down from 40. Glass Voices, at 59 and a touch of 3, lacks harmonics 31.5 and 63 struck at 128 and 23.7 and 47.5 at 90: 96.8 and 95.8 % wide, where ours had 92 and 89. From 56 ours now goes slowly on to 98.5 % at 100. How much touch moves a width is assumed.
  Evidence: `every_width_differs_and_the_filter_opens_six_octaves_at_most`. Affects: patches with widths over 40; F-277, F-467.
- **F-595** (2026-12-30, negative) Not to be told from the 52 recordings, and left as they were. *Flanger 1, Feedback:* no recorded patch uses them. *Chor Trem:* one does, recorded in mono. *Flanger 2's delay and depth:* the method finds a known flanger in two keys only of the patch that has it. *Vibrato by lever and by touch:* no recording plays either, and the documents found give 0 to 100 without a unit. *Negative touch on a level:* no recorded patch uses it on a partial that sounds. *LFOs on the filter:* three patches, one too short and two under the noise.
  *LFOs on the width:* two patches fit between half of our depth and one and a half times it (Pizzagogo 1.24 dB for our 1.24; Jete Strings 2.09, quartiles 1.03 and 3.27, for 1.11), which is no reason to change it. Evidence: `notes/recordings.md`. Affects: F-467.
- **F-596** (2026-12-30, measured) Sixteen Hybrid-R87 patches with these choruses were set anew, and one of them, Steel and Straw, for the pulse width too. They sound as they did: within 0.2 LUFS, octave bands in 50 ms steps within 1.3 to 3.3 dB rms, sides against middle within 1.1 dB. With its old settings Two at the Table would have been 3 dB wider. Of the three that fell short in F-468, Ring of Keys' Dimension now reaches as far as it first did.
  The other two were tried with 40 to 100 settings each against how they first sounded. *Under the Pier:* none is nearer over the whole patch. *Wrong Side of the Tape:* its settings are the nearest (2.5 dB); its filter opens as far up as at first, and what is missing is at the bottom of the sweep. Evidence: `notes/recordings.md` (Patches set anew). Affects: F-468.
- **F-597** (2026-12-30, measured on one patch) On a D-550 the two tones of a note don't start together. On Stereo Polysynth, with one tone at each side, the upper leads by 2.1 to 2.3 ms on 12 of 16 notes up to A3 and by 3.6 to 3.9 on four; ours start at once. It matters where both tones are alike and have a chorus: their echoes have opposite signs, so ours cancel at the start of a note, which leaves 4 to 8 dB too little at the sides of Shakuhachi until 0.4 s, and a lead of 1.5 to 3 ms undoes that. Not followed: it would change every patch with two tones.
  Evidence: `notes/recordings.md`. Affects: how dual patches begin; F-591.
- **F-598** (2026-12-30, measured on one patch) One of the D-550's recordings has a room after all: Horn Section, whose choruses are off, gets from 25 to 14 dB below the middle at the sides over the first 0.2 s, and rings on, alike at both sides and the middle, 62 dB down after 1.5 s. Bones and Synth Bass, with their choruses off too, stay 31 dB down and stop. Velo-Brass, Rich Brass, JX Horns-Strings and Shakuhachi stop or fall as ours do without a room. The others weren't checked for one.
  Evidence: `notes/recordings.md`. Affects: F-466.
- **F-599** (2026-12-31, measured, one listener) Heard blind beside the recordings, the new chorus and pulse widths of Hybrid-R87 make little difference. On Spacious Sweep and Synthetic Electric, and on our own High Nave, no difference was heard between old and new; on Glass Voices the new one was picked as nearer. The one card with the same file on both sides was heard as the same.
  The new Glass Voices was also noted as buzzing louder than the real one, and it does: its middle has 2.1 dB more than the recording from 2 to 4 kHz, where the old one had 5.0 dB less, and 7.4 dB less from 250 to 500 Hz (3.2 before). Not corrected. Of the 16 patches set anew only High Nave was heard. Evidence: `notes/recordings.md` has the recordings; the levels are of the first 4.2 s of key 54. Affects: F-590 to F-594, F-596.
- **F-277** (2026-12-29, unverified, sourced) The wave and the filter are one calculation. The owner's manual says that every wave is a square at the generator and that the
  saw is made at the filter; the account of the LA32 says that the cutoff sets the width of a cosine edge, that resonance adds a dying sine at each edge, and that the saw is the square
  times a cosine. That the D-50's own chip works in the same way is assumed. Two things follow that the manual also states: a saw at pulse width 50 is an octave higher, and high levels
  distort. Evidence: `a_saw_from_an_even_pulse_is_an_octave_up_and_a_narrow_pulse_brings_the_note_back`.
- **F-278** (2026-12-29, unverified) In a ring structure partial 2 takes partial 1's pulse width and filter modulation: from the owner's manual. That it also takes its level modulation is
  assumed.
- **F-279** (2026-12-29, measured) The hundred sampled sounds are ours: 47 attacks, 29 loops and 24 loops of several sounds in turn, made from sines and shaped noise when the synth starts, under
  6 MB in memory. No Roland data was downloaded, heard or measured for them; only the kinds and the order follow the manual's list. Evidence: `crates/synth-dsp/src/hybrid/sounds.rs`. Affects: loaded
  patches with sampled partials sound different from the original.
- **F-280** (2026-12-29, measured) ORIGINAL sums at 32 kHz, rounds and clips to 16 bits; CLEAN computes at twice the host's rate. They are equally loud and equally late. Energy that is not a harmonic,
  against the whole, filter fully open: saw at C5 −27.6 dB ORIGINAL, −51.0 CLEAN; saw at C7 −21.1 and −53.3; square at C7 −20.4 and −53.9. The original's own aliasing was not measured. The remake
  offers an "Original" and a "Clear" setting, but its guide doesn't say what they change. Evidence: `the_clean_setting_has_little_aliasing`,
  `both_settings_come_at_the_same_time_and_as_loud`.
- **F-281** (2026-12-29, measured) All 32 partials take 1.4 % of one core of an M5 Pro in ORIGINAL and 3.1 % in CLEAN as digital waves, 0.6 % and 2.2 % as sampled sounds, at 48 kHz with chorus and
  reverb. Evidence: the ignored test `speed`.
- **F-390** (2026-12-29, measured) The D-50's factory bank of 64, a SysEx file, loads into Hybrid-87 with every name and value in place. Patch files are treated as untrusted: wrong framing, a wrong checksum, a cut message or a patch with a part missing refuses the file, values out of range are brought into it, and no bytes tried make it panic. The
  layout is that of *MIDI*; the checksums of its three examples come out right. All settings come back as written, for a bank of 64. The factory bank is not in this repository. Evidence: `plugins/hybridr87/src/sysex.rs`, `notes/recordings.md`.
- **F-284** (2026-12-29, unverified) The five song patches rest on sources that name the original's patch, not its settings; ours are our own. None has been compared with its record. Evidence:
  `patches/hybridr87/songs/`.
- **F-285** (2026-12-29, measured) Differences by choice: a seventeenth note takes the oldest voice; no separate key modes for two MIDI channels; no SysEx over MIDI; reverb data in a file is ignored.
- **F-286** (2026-12-29, negative) A fault found while making the patches: a voice whose sampled attack had run out could never be taken again, so a solo patch went silent. A partial that has ended now counts as
  silent. Evidence: `a_voice_whose_sound_has_run_out_can_be_taken_again`.
- **F-287** (2026-12-29, measured) Hybrid-87 passes `auval -v aumu Hy87 Dpvy`, as installed. It has not been opened in Logic or MainStage, played from a keyboard or listened to. Evidence: `auval`.

### Bass-R81 (based on the Roland TB-303)

Sources:

- *Service notes*: [Roland TB-303 Service Notes, 19 February 1982](https://archive.org/details/synthmanual-roland-tb-303-service-notes), with the schematic.
- *Whittle*: Robin Whittle's measurements of a stock unit and his Devil Fish modification, [the TB-303's unique characteristics](https://www.firstpr.com.au/rwi/dfish/303-unique.html)
  and [its slide](https://www.firstpr.com.au/rwi/dfish/303-slide.html).
- *Stinchcombe*: Tim Stinchcombe's analysis of the diode ladder, [first part](https://www.timstinchcombe.co.uk/index.php?pge=diode) and
  [second](https://www.timstinchcombe.co.uk/index.php?pge=diode2).

"Calculated" is from the parts on the schematic. Tests named are in `plugins/bassr81/src/voice/tests.rs`, or in the file of the block.

- **F-173** (2026-12-29, unverified, sourced) The TB-303 has one oscillator, a four-pole filter of diodes, a decay-only envelope for the filter, a second one with
  a fixed long decay for the amplifier, and 64 patterns of 1 to 16 steps with note, transpose up or down, accent and slide. The keys C to C with
  transpose span MIDI 24 to 60, TUNING moves them 700 cents either way, and TEMPO goes from 40 to 300. The filter does not follow the key.
  Sources: Service notes, Whittle. The owner's manual could not be read, so how Bass-81's buttons write a pattern comes from their
  names on a [photo of the panel](https://commons.wikimedia.org/wiki/File:Roland_TB-303_Panel.jpg) and is our reading of them.
- **F-174** (2026-12-29, unverified, sourced) A slide is the pitch voltage through 100 k into 0.22 uF, a time constant of 22 ms, so it takes about 60 ms however far it
  goes. The gate is open for 3.5 of a step's 6 clocks, on one unit; a step with a slide keeps it open into the next, which then gets no new envelope. Sources: Service notes,
  Whittle. Evidence for ours: `an_overlap_slides_and_a_gap_does_not`, `notes_ties_rests_and_slides`.
- **F-175** (2026-12-29, unverified, sourced) The filter is `s^4 + 6.727 s^3 + 14.142 s^2 + 9.514 s + 1`, because its bottom capacitor is half the others. It rings at 1.19 times
  its corner and would need a loop gain of 17 to go on by itself. Capacitors in the signal's path and in the loop thin the bass and take the resonance away below a few hundred Hz.
  A stock TB-303 does not oscillate. Sources: Stinchcombe, Whittle. Ours stays within 0.35 dB of that formula and stops at a gain of 16.6. Evidence: `crates/synth-dsp/src/diode.rs`.
- **F-682** (2026-12-31, measured) Bass-R81 plays wholly from the TB-303's circuit: envelopes, accent, oscillator, filter and output amplifier, solved from the service notes' parts. Against ngspice with the same drawing, over eight notes, the level at the socket is within 0.08 dB with 20 to 44 dB left below the sound in seven,
  and within 0.45 dB with 12 dB left in the eighth, an accent at full resonance; there a transistor gain of 250 for 210 moves ngspice's own answer as far. The cutoff is within 4 cents, 18 with much ENV MOD. Both share the transistors' gain and Early voltage, which are typical ones. Evidence: `scripts/tb303.py voice`, `notes/bassr81.md`. Affects: any claim that Bass-R81 follows the circuit.
- **F-683** (2026-12-31, measured) How a TB-303's note opens depends on what is inside the BA662A's control pin, which no source found shows. With two junctions there our circuit reaches 40, 54, 62 and 68 % of its later height in the first four milliseconds, and 163 notes of a recorded unit 36, 52, 60 and 68. With one it is 78 to 93 %.
  Its accents start 7.3 ms before the plain notes around them, ours 5.7 to 8.8 with two junctions and 4.5 to 5.6 with one. So ours has two. One unit, from an MP3. Evidence: `scripts/tb303.py starts`, `notes/bassr81.md`.
- **F-684** (2026-12-31, estimate) CUT OFF FREQ sets 500 Hz in the middle, as the service notes ask, and the envelope and an accent do to it what the drawn circuit does. The envelope's capacitor C62 is 1.2 µF, where the drawing has 1: with 1 the shortest decay takes 168 ms to a tenth, where the same notes say 200, and with 1.2 it takes 200.
  An accent with the knob at its end is 2.4, 1.9, 1.5 and 1.2 times a plain note after 45, 75, 105 and 135 ms, a recorded one 2.1, 1.8, 1.6 and 1.4. Evidence: `plugins/bassr81/src/circuits/control.rs` and `tests.rs`, `notes/recordings.md`.
- **F-685** (2026-12-31, calculated) The square's width and the saw's shape, from ngspice with the whole oscillator: the square is high for 61, 54, 50, 49 and 44 % of the cycle at C1, C2, A2, C3 and C4, measured at Q8, and the pitch is +2 to +3 cents with the trimmer set for the least error; the plug-in is within 1 cent of true up to C4. Above C5 the drawn oscillator stops, by an amount that depends on stray capacitance. Evidence: `scripts/tb303.py reset`.
- **F-686** (2026-12-31, unverified) Our choices in Bass-R81, not the circuit's: velocity 105 and up is an accent; the pitch wheel bends two semitones; a key struck right after another always triggers. The original's gate comes 4 ms after its clock, and ours on the step. The slide could not be compared with a real unit. Affects: any claim that it sounds like a TB-303.
- **F-687** (2026-12-31, measured) Bass-R81 takes 6 % of one core of an M5 Pro at 48 kHz while it plays, 12 % in a bounce and 1.5 % silent, with its circuits written out as code; 21 % as the solver's lists. The octaves of its 21 patches, up to 25 dB below each patch's level, moved by at most 6 dB against each other, and the quiet patches are up to 6 dB louder. Evidence: `cost` in `plugins/bassr81/src/voice/tests.rs`, `notes/levels.tsv`.
  Superseded in part by F-1573 (2027-01-01): what it takes while it plays.
- **F-1573** (2027-01-01, measured) In 6c5768fb Bass-R81 takes about 8 % of one core of an M5 Pro while it plays: 8.7 % for its phrase, 9.1 in the dearest of five patches, 1.7 silent, the least of three rounds on a Mac with other work. Grid-E71 beside it came to 8.3 to 8.6 %, for 8 quoted. Evidence: `scripts/cost.py`. Affects: the manual and the release notes.
- **F-688** (2026-12-31, calculated) An accent does three things in the circuit. DECAY goes to its shortest, wherever the knob is. The filter's envelope is added to the amplifier, so that a note with the knob at its end starts 11 to 14 dB above a plain one. And it charges C13, 1 µF, through 47 k and the second half of the RESONANCE knob, which opens the filter further and empties
  slowly, so accents in a row climb. The gate doesn't cut what an accent adds to the amplifier, so a short accented note sounds on, as on the recording, and a step that is slid into keeps the accent of the one before. That half of the knob is 50 k on the schematic and in the parts list, 100 k according to Whittle; ours has 50. Evidence: `plugins/bassr81/src/circuits/control.rs`.
- **F-689** (2026-12-31, measured) Bass-R81's filter, calculated from the parts on the schematic with the transistors' Early effect, agrees with a simulation of every transistor in it: over seven saws at 110 Hz (cutoff 500 Hz to 6 kHz, resonance 0 to full) the level is within 0.10 dB and what is left is 36 to 56 dB below the sound. The formula that Frankensynth-26 plays, and Bass-R81 played up to 0.3.0, is within 2.0 dB,
  with 16 to 32 dB. It leaves out that the bottom capacitor is 0.018 µF and not half of 0.033, that the amplifier Q21 loads the ladder, and that Q21 bends. Both simulations are ours, from the drawing with values on Stinchcombe's page. Evidence: `scripts/bass_filter_circuit.py`, `crates/synth-dsp/src/bass_filter.rs`.
- **F-690** (2026-12-31, measured) Bass-R81's plain notes are at half their height about 15 ms after the key or step and its accented ones after about 9, where up to 0.3.0 all were within 1 ms. The circuit does it, in ngspice as well: C72 holds the gate back, and Q31 waits until C42 is charged, which an accent goes round. The spacing is a recorded unit's (F-683); the whole delay can't be read from a recording. After a long rest a strong accent begins with a burst of about 1 ms,
  which the recording can't confirm or rule out. Evidence: `notes/bassr81.md`. Affects: lines played against drums.
- **F-702** (2026-12-31, measured) A plain note of Bass-R81 is at a tenth of its height 12 to 14 ms after the key and at half after 15 to 17, over five notes from C2 to C6 with four settings of the filter; an accent is at half after 7.7 to 10.5. The plug-in tells the host 15 ms, unless REPORT LATENCY is off, and an Audio Unit host hears of a change while it plays. How Logic and VST 3 hosts then line it up hasn't been tried. Evidence, for five of these twenty at three sample rates: `the_reported_latency_is_when_a_plain_note_is_heard` in `plugins/bassr81/src/voice/tests.rs`, `scripts/check.sh`. Affects: F-690.
- **F-691** (2026-12-31, measured) Against the recorded TB-303's square at 64.7 Hz with little resonance, 30 to 75 ms into its notes, Bass-R81's odd harmonics up to the 9th are within 1.4 dB, the 11th 2.5 weak, and its even ones up to the 10th are up to 5 dB strong. Our square is high for 53.6 % at C2, which has the harmonics of 46.4; the unit's fits 47.6, and a second unit's 46.7. The transistors' typical values decide it, so it stays. An accent starts 7.8 dB louder than a plain note there, within our knob's 11 to 14.
  Its saw's 2nd to 5th harmonics on the second unit are −3.0, −5.3, −7.2 and −8.8 dB from the 1st, with settings not known. One unit each. Evidence: `notes/recordings.md`.
- **F-603** (2026-12-31, calculated) A stock TB-303's filter stops just short of ringing by itself because of the Early effect, on our reading of its parts. At full resonance the loop's gain is 0.78 with the cutoff at 1 kHz, 0.93 at 3 kHz, 0.96 at 5 kHz and 0.99 at 10 kHz, where 1 rings. Without
  the effect it is 1.02 at 5 kHz. It is close: with an Early voltage of 150 V it rings from about 10 kHz, and with the collector resistor R110 5 % up from 5 kHz. So units may differ. Evidence: `scripts/bass_filter_loop.py` (the gains), `it_does_not_ring_by_itself` in `crates/synth-dsp/src/bass_filter/tests.rs`. Affects: F-175.
- **F-730** (2026-12-31, calculated) R110 and R111, the collector resistors of the filter's amplifier, are 22 kΩ and not the 2.2 kΩ that the service notes print. With 22 kΩ Q19's emitter is at 5.4 to 5.8 V and rings; Roland's sketch on the same page
  shows 5.2 to 5.8 V, ringing (its arrow points behind C14, where the steady voltage is 0, so that it means Q19 is our reading; its 2 ms are set by a trimmer and prove nothing). With 2.2 kΩ it is 10.6 V and does not ring. Stinchcombe's model has a gain of 106 there, which also takes 22 kΩ. Evidence: `learn/bassr81/claims.mjs` (`r110`). Affects: F-602, F-603, which already use 22 kΩ.
- **F-731** (2026-12-31, calculated) The TUNING knob most likely hangs between ground and 5.333 V, which the service notes leave unmarked. Then the trimmer for 110 Hz sits at 48 % of its travel; with 12 V it would sit at 2 %. The knob reaches −1,080 to +870 cents by calculation, more than Roland's "approx. ±700"; why is open.
  Evidence: `learn/bassr81/claims.mjs` (`tuning`).
- **F-732** (2026-12-31, sourced) The second half of the RESONANCE knob is 50 kΩ: the parts list on page 8 of the service notes has "50kB x 2" for it, as the schematic does. Whittle's 100 kΩ is a slip or another unit. Affects: F-289.
- **F-733** (2026-12-31, calculated) From the parts: a slide has a time constant of 22 ms and is 95 % done after 66 ms at any interval; the gate opens 5.8 ms after the key and closes 8.9 ms after it; a full accent is 8.1 dB louder than a plain note (7.8 measured, F-290; F-289's 11 dB took the largest
  current); RESONANCE at full takes 10 dB from the lowest harmonic of a 65 Hz saw at the output, and would take 17 without R122. Evidence: `learn/bassr81/claims.json`. Not compared with a real unit, except the accent.
- **F-734** (2026-12-31, calculated) The page's solver and ngspice agree on the same netlist: what differs is 73 dB below the sound in the filter, 68 at the OUTPUT socket, 47 dB below the envelopes, and 0.5 cents in the oscillator's pitch. Both take the same transistor values, so this checks the solver and not the values. Evidence: `learn/checks/against_ngspice.mjs`.
- **F-735** (2026-12-31, calculated and sourced) An accented note rings on after its gate: the accent's current reaches the amplifier past the gate, and with ACCENT full 29 % of it is left 20 ms after the gate has closed (`volume.accentTail`), where a plain note has none. Whittle's page on the slide says the same.
  C25 and C27 take 4 dB off the lowest harmonic of a 65 Hz saw (`coupling`). Evidence: `learn/bassr81/claims.json`.
- **F-736** (2026-12-31, sourced) The TB-303's drawings were compared with Roland's print part by part by a second reader: 205 parts, one difference found then, the BA662A's inputs, which were the wrong way round and turned the sound upside down (corrected). The schematic gives the numbers D27 and C22 twice; by the board layout on page 6
  the second ones seem to be D29 and C20. Sources: Service notes, pages 2, 5, 6 and 8. A second one came out later: Q33's collector crossed the line to R153 and C56 without a joint, which made the socket 12.8 dB too quiet and upside down. Neither that reader nor ngspice, which had the same netlist, could show it; a deck written for the plug-in did.
- **F-180** (2026-12-29, measured) The pattern starts each step on the sample the song's position asks for. Blocks of any size give the same sound, a tempo change moves the steps with the song, a cycle plays its first step once, and no
  edit, stop, jump or mode change leaves a note open. Evidence: `crates/synth-dsp/src/pattern.rs`, `the_pattern_follows_the_song_to_the_sample_and_the_key_transposes`,
  `no_note_is_left_sounding`. In Logic it has not been tried.
- **F-185** (2026-12-29, measured) Bass-81 passes Apple's validator. Evidence: `auval -v aumu Ba81 Dpvy`.
- **F-182** (2026-12-29, unverified) Bass-81's song patches: all six records are documented as having a TB-303, but only for Everybody Needs a 303 is there a published
  recipe, and that is for a software synth. The rest are descriptions or guesses. None was compared with its record, and the stored patterns are ours. Evidence: `patches/bassr81/songs`.

### Drum-K79 (based on the Korg KR-55)

Sources:

- *Drawings*: Korg's service schematics of the KR-55, the KLM-198 board and the sound board.
- *Owner's manual*: Korg KR-55 owner's manual.
- *Electric Druid*: [Analogue drums: the Korg KR-55](https://electricdruid.net/analogue-drums-korg-kr-55/), a description with worked values. Its drawings and code are CC BY-NC-SA and not used.
- *Recording*: *Korg KR-55* by Symbion Project, one unit, 2019: single hits and loops. Sold, and not in this repository.

"Drawn" is a calculation of the printed circuits by `scripts/drumk79_circuits.py`, which shares no code with the plug-in. Tests named are in `plugins/drumk79/src`. The design is in [drumk79.md](drumk79.md).

- **F-435** (2026-12-29, measured) The drawn circuits already sound like the recorded KR-55: pitches of bass drum, toms and claves within 1.5 % from 50 ms on, the snare drum's 5 % and the rim shot's 3 % higher, and the metal drums' bands above 600 Hz mostly within 2 dB. The recorded cymbal takes
  96 ms to fall by 10 dB, 56 as drawn; no reason found. Evidence: [drumk79.md](drumk79.md#targets).
- **F-436** (2026-12-29, measured) The switch between toms and congas works the other way round than the drawing labels it: closed for congas. Only so do all four recorded drums fit, with one trimmer setting for each pair. C116, printed ".0081", is .0018 µF, for only that gives the pitch printed beside it.
  Evidence: [drumk79.md](drumk79.md#what-the-drawing-doesnt-settle).
- **F-627** (2026-12-31, measured) Drum-K79's snare drum and congas against the same circuits calculated apart, now that each is solved as one circuit. With the same noise on both sides, compared once at 200 kHz without keeping the script, every octave from 90 Hz to 11 kHz is within 0.4 dB. Over 16 strokes the snare drum is within 0.6 dB in level and 4 ms in time (its first fall 42 ms
  for 38, 54 before), and no octave is off by more than 1.3 dB, where 360 to 720 Hz was 4.9 dB strong. The transistor was not what had been wrong. It was the output amplifier, taken as ideal: at 1 MHz / f it is too slow for the noise, so its input is some 2 kΩ and not a ground. Two more: stroke and noise share the line's 300 Ω, so a
  conga's slap softens its attack; and the op-amps' speed lowers the high tom's ringing filter by 0.7 % whatever is across it, so a correction beforehand had left the conga that much sharp while loud. The high conga's remaining misses are within chance for 16 strokes. All twelve sounds are within 0.9 dB in peak level. Still off: the closed hi-hat takes 34 ms for 44
  to its first mark (33 recorded); the cymbal 87 for 60 (96 recorded); the cow bell's last mark is 158 ms for 142, the claves' 17 for 20. Not heard yet. Evidence: `scripts/drumk79_compare.py`, `level_and_times_are_the_drawn_circuits`, `every_sample_is_solved_and_none_by_chance`, `the_slap_softens_the_stroke`, `the_op_amp_is_as_slow_whatever_is_beside_the_ring`.
- **F-628** (2026-12-31, measured) At 48 kHz Drum-K79 takes 3.2 % of one core of an M5 Pro for a rhythm, 2.5 % before the solver, and 9.6 % with everything on every step, 8.0 % before. The snare drum went from 1.9 to 3.4 %; the congas have not been timed before and after. The solver goes 3.3 rounds a sample for the snare drum and 1.15 for a conga (counted once, at 96 kHz), so a table of first guesses could save
  the snare drum about a third of its rounds and the conga nothing. Evidence: `cost` in `plugins/drumk79/src/voice/tests.rs`. Affects: how many can play at once.
- **F-629** (2026-12-31, measured) What finer steps would change in Drum-K79, against the same strokes with the same noise at 32 times a 48 kHz host's rate, delay taken out. The snare drum differs by −34 dB as it runs now, at twice the host's rate, by −48 at four times and −54 at eight; the claves by −38, −50 and −63; the low tom by −56 and the high conga
  by −63 already at twice. The snare drum's top octave, 11.5 to 20 kHz, is 0.4 dB weak at twice, 0.1 at four times and 0.02 at eight. Eight strokes each. Whether that can be heard has not been tested. This is the most that steps set by their error could gain. Evidence: a one-off render at each rate. Affects: a finer rate for bounces.
- **F-1240** (2027-01-01, measured) Drum-K79's strikes don't have the fault of F-746. The snare drum's C7 is pulled to −2.505 V at a 48 kHz host's rate, −2.502 at 6 MHz, 0.8 % off at 44.1 kHz; the congas' slap is the same at every rate. Their diodes fill through kilohms, so over many samples. Evidence: `a_strike_fills_its_capacitors_as_far_as_it_should`.
- **F-1241** (2027-01-01, negative) Letting the solver switch the metal drums' transistors between samples (`switched`) folds back more than Drum-K79's own formula: off the lines, against the strongest octave, −33 to −18 dB for the hi-hats where the formula has −68 to −52, and −46 to −29 for the cow bell where it has −94 to −82. The formula stays.
  The way since found for Drum-R80's bell, edges shared between two steps, wasn't tried here. Evidence: one-off renders; no script is kept. Affects: any plan to solve cymbal, hi-hats and cow bell from their parts.
- **F-1242** (2027-01-01, estimate) Fitted by us, not read from the drawing. To a recorded unit, where the drawing says otherwise: the pitches of the six oscillators of cymbal and hi-hats, three parts of the cymbal. To the same unit, where it says nothing: the noise's 0.6 V, the congas' trimmer VR10 (12 of its 20 kΩ), the slap transistor's gain backwards,
  the toms' trimmers, the op-amps' 1 MHz, the claves' second filter 5 % off the first. To the calculation: what the lower transistors' bases hold and how fast the metal pairs follow, 0.23 µF for the open hi-hat's drawn 0.22. The congas' low noise and slap capacitor are no longer among them: the drawing has a trimmer there, and with it the drawn 0.22 µF
  fits as well as our 0.264 did. Between 290 Hz and 4.5 kHz the slap is within 0.4 dB of the recording on average, 0.8 to 1.2 before. Heard by nobody yet. Evidence: `the_congas_slap_is_the_recorded_ones`, [drumk79.md](drumk79.md#what-we-set-to-the-recording). Affects: any claim that it sounds like a KR-55; `learn/drumk79`.
  Superseded in part by F-1250 (2027-01-01): the hi-hats' metal pair has no lag any more, and the open one's capacitor is 0.235 µF.
- **F-1243** (2027-01-01, measured) After a stop the KR-55 lets drums ring for some 0.12 s; then a switch shorts its mixer's amplifier (C104, R182, IC7). Drum-K79 let them ring out; now it does the same to what the rhythm struck, and what keys struck rings on, the open hi-hat too, since a stopped rhythm shouldn't cut off a player. Evidence: Drawings (sheet "Signal, Mixer"),
  `a_stop_silences_the_rhythm_but_not_the_keys`, `the_first_stroke_after_a_stop_is_whole`, `learn/drumk79/claims.json` (`stop`). Affects: songs that stop the rhythm on a cymbal; `learn/drumk79`.
- **F-1244** (2027-01-01, measured) The article's drawings, solved as drawn, against ngspice: what is left between them is at most 0.5 % of the sound for bass drum, snare drum, toms, conga, rim shot and claves, 1.6 % for the cow bell, 2.3 % for the cymbal and 7 % for the hi-hats, over the first 8 ms for metal and 20 to 120 ms for the rest. The hi-hats need steps of 0.16 µs for it; at the page's own they are up to 3 dB
  too quiet in the first milliseconds and 1 dB later. Against single hits of the recorded unit, in Hz: bass drum 58 and 58, snare drum's shell 256 and 243, low tom 146 and 145, high tom 196 and 197, rim shot 493 and 475, claves 2304 and 2283. A conga's tone can't be measured apart from its slap on a recording: the only high
  conga reads 207 Hz at 50 ms, where a tone fitted to it from 30 to 65 ms has 250 and Drum-K79's 241; its circuit alone goes from 253 to 244 Hz by 50 ms in the article and from 253 to 241 in the script, which shares no code with it. Evidence: `learn/drumk79/claims.json`, `learn/checks/against_ngspice.mjs`, `scripts/drumk79_circuits.py`. Affects: `learn/drumk79`.
- **F-1245** (2027-01-01, sourced, calculated) Where Korg's sheets for the KR-55 disagree with themselves or say too little. C116 is printed ".0081" beside 8529 Hz, which its trimmer would miss by far, at most 2.2 kHz; .0018 gives 6.7 to 10.1. The oscillators' supply is +15 V at one end of its line and +5 V at the other. The switch across R98 is labelled for toms and has to be closed for
  congas (F-436); what then drives it, and on what supply, isn't clear. The printed pitches, 272, 8529, 633, 9073, 1458, 13500, 731 and 3946 Hz, are 1 % above to 7 % below those of one recorded unit. R149 is printed three times, C119 and R75 twice. Evidence: Drawings, `learn/drumk79/claims.json` (`ring`), [drumk79.md](drumk79.md#what-the-drawing-doesnt-settle). Affects: `learn/drumk79`.
- **F-1246** (2027-01-01, sourced) The KR-55's history: four sources have 1979, one 1980, none with a reason. Wikipedia's list for *Equinoxe* has a KR-55, but the album was recorded and sold in 1978. Evidence: `learn/drumk79/references.json`. Affects: `learn/drumk79`.
- **F-1247** (2027-01-01, unverified) The drums' 15 V come through Q13, an emitter follower, so they are some 0.6 V less, which Drum-K79 and the article leave out. It would lower the rim shot's level, set by the op-amps’ limits, by about 5 %. Not calculated with it. Evidence: Drawings (sheet "Signal, Mixer").
- **F-1248** (2027-01-01, measured) Drum-K79's claves gave no number for ever in a host at 8 to 16 kHz with their TUNE and DECAY up, and the whole synth with them. `Ring::tune` seeks the bridged T that rings as asked with an op-amp of 1 MHz. In steps that long none exists: the square for it has no root, and taken as 0 it gave a negative resistor, which feeds itself.
  Now the op-amp gets better until a T fits, as it did already for more ringing than the drawn one allows. At hosts' rates of 32 kHz and up (the drums are solved at twice that or more) a T always fitted, so nothing sounds different there: 0 of 94,136 places of both knobs fail, over eight filters and seven rates from 88.2 to 768 kHz, and 0 of 1,200 runs of jumping knobs, 40 for each drum at 88.2, 96 and 192 kHz, gave no number before the fix. Evidence: `a_ring_dies_away_wherever_its_knobs_are`, `anything_goes_without_blowing_up_allocating_or_going_on_for_ever`.
- **F-1249** (2027-01-01, measured) The effects that every synth has could make a sound some 36 dB louder, and a hand could do it, without any automation: the compressor's LEVEL adds up to 20 dB and the EQ up to 18, and nothing bounded them. Two drums of Drum-K79 with VOLUME up, at 44.1 kHz, peak at −0.6 dBFS; with the compressor on and its LEVEL up at +19, with the EQ all up at +16, with both at +36.
  Now what leaves the effects passes to the bit up to 12 dB over full scale and bends above, never past 15.6, as in a unit whose supply ends; the two levels are our choice. With no effect on, nothing is bounded. Our own patches stay below: the loudest chord in [levels.tsv](levels.tsv) is 11.1 dB over. Drum-K79's 16 patches and its opening sound are the same to the bit; the other synths' were not rendered again.
  Evidence: `no_setting_is_far_louder_than_full_scale_and_usual_sounds_pass_to_the_bit`. Affects: every synth's effects.
- **F-1250** (2027-01-01, measured) Drum-K79's hi-hats had too little treble: the open one's line at 15.8 kHz was 3.6 dB too weak against that at 10.3 kHz, the one at 18.7 kHz 4.1. Two causes. Their amplifier rings at 12.3 kHz, which the trapezoidal rule puts 7 % too low in steps of 1/96000 s; now it gets steps with which 12 kHz is right, and what is left is given back by a filter of three samples.
  And a low-pass of 7 µs was fitted to a reference that was wrong itself: our solver at 1 µs has the hi-hats 3 dB too quiet above 6 kHz in the first 10 ms, against ngspice and against itself at 1/16 µs. With ngspice as the reference (16 strokes, three fitted values set anew) each octave of both is within 1.1 dB until it is 30 dB down, and the times too but for the closed one's last, 108 ms for 95.
  Against single hits of the recorded unit, in bands of 3 kHz from 14.5 kHz up, they were 3 to 6 dB weak and are now 1 to 4; below 5.8 kHz they are 2 to 5 dB weak, up to 1.3 more than before, and the drawn circuit is the same there. Two such hi-hats take 5 % less processor time than before. Heard by nobody yet.
  Evidence: `the_hi_hats_treble_is_the_circuits`, `level_and_times_are_the_drawn_circuits`, `SPICE=1 scripts/drumk79_circuits.py`, [drumk79.md](drumk79.md#how-it-came-out). Affects: any fit to `drumk79_circuits.py` where transistors switch fast; the cymbal and the cow bell were checked and don't change.
- **F-1251** (2027-01-01, negative) The hi-hats' two transistors solved whole fold back far more than Drum-K79's formula, also with what F-1241 left untried, `Steps::shared`. With steady base current at 96 kHz, off the lines, in octaves from 1.4 kHz and against the strongest: −25, −23, −19 and −17 dB, where the formula has −62, −58, −55 and −52; at 384 kHz still −30 to −25. The ring has an edge in
  most samples, so it takes 1.6 solves a sample: 7.5 µs going by lists, where the formula and its oscillators take 0.12; written code wasn't tried, as it folds the same. The formula stays for the hi-hats, and for the cymbal, which has the same pair; the cow bell's agrees with its circuit already and wasn't tried. Evidence: one-off renders; no script is kept. Affects: any plan to solve these drums whole.
- **F-474** (2026-12-29, measured) One listener, blind, equally loud, against the recorded unit: ten of Drum-79's twelve drums were good enough to ship with the drawn values; the cymbal and the high conga were not. Averages of level had not shown why. The cymbal's lines lay 5 to 6 % low above 9 kHz and its low part was 7 dB
  strong at first; the congas' slap was spiky one way (skew −0.6, recorded −0.2) because we had guessed its noise too loud. Fitted, the cymbal is 2.3 dB from the recording for 3.2 before, the congas 2.7 for 3.9. Heard again,
  old against new beside the recording, the new cymbal, high conga and both hi-hats were nearer and the only ones to ship; on the low conga the listener could not tell and would ship either. On the check, the new congas on both sides, the listener would
  ship both but called one side nearer, so one such answer by itself says little. Evidence: [drumk79.md](drumk79.md#what-we-set-to-the-recording).
- **F-439** (2026-12-29, measured) All six groups of drums share one capacitor before the KR-55's mixer amplifier, so each balance knob changes how much bass the others keep. The knobs of the bass drum, the snare drum, the toms and the rim shot's group have 1 kΩ before them; the cymbal's and the hi-hats' have only capacitors. Evidence: Drawings, `scripts/drumk79_circuits.py`.
- **F-440** (2026-12-29, measured) How the KR-55 steps: a sixteenth, two bars of 16; twelve steps for waltzes and ballads; one bar of 20 in 5/4. Swing makes two steps longer and two shorter, 1.35 and 2.59 to 1 at two settings, and the beat stays within 1.5 %. A fill takes over at once and lasts to the end of the bar.
  Evidence: times between strokes in the recorded loops, Drawings, Owner's manual; no rhythm was transcribed. [drumk79.md](drumk79.md#rhythm).
- **F-475** (2026-12-29, measured) What folds back at 48 kHz: nothing between the cow bell's lines is above −58 dB of the strongest; hi-hats and cymbal are within 2.4 dB in each third of an octave of what they are at eight times the rate, down to 30 dB below the strongest.
  The most is the hi-hats' band at 16 kHz, 2.2 to 2.4 dB weak. Evidence: `the_cow_bell_folds_back_little`, `metal_is_as_it_is_at_a_far_higher_rate`.
- **F-443** (2026-12-29, measured) In the metal drums two voltages cross between samples. Finding that moment by four rounds of narrowing left a small jump in every cycle: a buzz about 70 dB below the stroke that never ended, so no cymbal or hi-hat came to rest. One more step along the two slopes removes it. Evidence: `anything_goes_without_blowing_up_allocating_or_going_on_for_ever`.
- **F-444** (2026-12-29, unverified) Ours, not the original's: the 48 rhythms, intros and fills, written without Korg's charts or a dump of the ROM; tune, decay and level for each drum, velocity, accents, own steps, AUTO FILL, separate outputs; an intro that waits for START; an open hi-hat that a second stroke starts again.
  Evidence: `plugins/drumk79/src/rhythms.txt`, [drumk79.md](drumk79.md#rhythm).
- **F-445** (2026-12-29, measured) The line that strikes a KR-55's drum has half a step to come back up; the toms, which take longest, need some 30 ms of it. Keys can come sooner: played as drawn, a roll 54 ms apart lost the rim shot and the claves after the first stroke and faded the other drums out. Drum-79 takes the line to have been
  back up for half the time between two strokes. Evidence: `a_roll_strikes_every_time`, `a_step_is_struck_however_far_it_swings`.
- **F-446** (2026-12-29, measured) With a gain of 10,000 at rest, the op-amps let the drawn low tom ring little longer than it does: its resistors alone made at most a fifth more of it. For longer DECAY the model's op-amp gets more gain, and all ten drums go from about a quarter to about four times as long.
  Evidence: `tune_and_decay_do_what_they_say`.
- **F-447** (2026-12-29, measured) Drum-79 passes `auval -v aumu Dr79 Dpvy`, as installed, with no warnings. It has not been listened to by anyone, opened in Logic or MainStage, or played from a keyboard or pads. Evidence: `auval`.

### Drum-R80 (based on the Roland TR-808)

Sources:

- *Service notes*: [Roland TR-808 Service Notes, 15 June 1981](https://archive.org/details/synthmanual-roland-tr-808-service-notes), with schematics, parts, a description of the circuits and a table of
  each sound's volts, pitch and decay.
- *Owner's manual*: [Roland TR-808 owner's manual](https://archive.org/details/synthmanual-roland-tr-808-owners-manual).
- *Bass drum paper*: Werner, Abel and Smith, [A physically-informed, circuit-bendable, digital model of the Roland TR-808 bass drum circuit](https://www.dafx14.fau.de/papers/dafx14_kurt_james_werner_a_physically_informed,_ci.pdf), DAFx-14.
- *Cymbal paper*: Werner, Abel and Smith, [The TR-808 cymbal: a physically-informed, circuit-bendable, digital model](https://speech.di.uoa.gr/ICMC-SMC-2014/images/VOL_2/1453.pdf), ICMC and SMC 2014.

Not read: the same authors' paper on the cow bell (AES 137, 2014), which is sold. "Calculated" is from the parts on the schematic. Tests named are in `plugins/drumr80/src/voice/tests.rs` and
`plugins/drumr80/src/kit/tests.rs`. The design is in [drum-machine.md](drum-machine.md).

- **F-320** (2026-12-29, unverified, sourced) The TR-808 has sixteen sounds on eleven channels: each tom shares its channel with a conga, the rim shot with the claves and the hand clap with the
  maracas, by a switch. Every sound has a LEVEL; bass drum and cymbal have TONE and DECAY, the snare drum TONE and SNAPPY, toms and congas TUNING, the open hi-hat DECAY. A pattern has an A and a B
  variation of up to sixteen steps, a second part for 32, four step lengths, a fill every 2 to 16 bars, and one accent row for all sounds. Sources: Service notes, Owner's manual.
- **F-321** (2026-12-29, unverified, calculated) ACCENT is a voltage of 5 to 15 V, less a junction: a plain step triggers a voice with 4.4 V and an accented one with up to 14.4 V, for 1 ms. The metal sounds get it through a
  buffer that raises small pulses more, 0.82 times it plus 3.6 V, up to 14 V. Source: Service notes. Evidence: `an_accent_is_louder_by_as_much_as_its_knob_says`.
- **F-322** (2026-12-29, unverified, calculated) The bass drum is a bridged T around an op-amp, 49 to 52 Hz. A transistor shorts part of its leg to ground for the first 5 ms, so it starts more than an octave higher; as that
  ends, a capacitor strikes it again. While it swings widely a transistor leaks and holds it slightly sharp: a stroke sinks as it fades. DECAY is feedback around it. The model of that leakage is the bass drum paper's. The service notes' table says 56 Hz.
  Evidence: `the_bass_drum_starts_high_and_strikes_twice`, `drums_ring_where_their_parts_say`.
- **F-323** (2026-12-29, unverified, calculated) Snare drum: two bridged T's, 238 and 476 Hz in the notes, and white noise through a chopped envelope. Toms and congas: one bridged T whose leg is TUNING, and
  a pair of diodes across it that make a loud stroke start sharp; a tom adds low noise, a conga has smaller capacitors. Claves: a bridged T at 2.5 kHz close to ringing for ever, which a transistor damps after 15 ms.
  The rim shot is two, at 452 Hz and 1.79 kHz by their parts (455 and 1667 in the notes), chopped. Evidence: `drums_ring_where_their_parts_say`.
- **F-324** (2026-12-29, unverified, calculated) Hi-hats, cymbal and cow bell share six square waves at 205, 304, 370, 523, 800 and 540 Hz, 48 % wide; the last two have trimmers, and are the cow bell's. For the others their sum goes through two
  band-passes. Each sound then chops an envelope with it, the cymbal in three bands. Sources: Service notes, Cymbal paper.
- **F-325** (2026-12-29, unverified, calculated) A closed hi-hat holds a transistor on that empties the open one's envelope through 100k. How long depends on how low a voltage still holds it; with ours, about 0.1 s, the open one is gone, and one struck a sixteenth later
  at 120 beats a minute rings normally. Source: Service notes. Evidence: `the_closed_hi_hat_stops_the_open_one`.
- **F-326** (2026-12-29, unverified, calculated) The hand clap is noise at about 1 kHz behind an amplifier that a sawtooth opens three times, 13 ms apart, and once more at 30 ms, with a softer tail beside it. The maracas are noise that swells for as long as a
  capacitor holds a transistor on, about 22 ms. Source: Service notes. Evidence: `sounds_last_as_long_as_the_service_notes_say_and_are_as_loud`.
- **F-752** (2026-12-31, calculated) R324, the rim shot's share, is drawn without a value in the TR-808's service notes (page 9). Roland's table (3 V plain, 10 V accented) leaves 150 to 220 kΩ: 220 gives 2.3 and 9.2 V, 150 gives 3.3 and 13.4, 100 gives 4.8 and 18.6. The article and Drum-R80 take 220, as R319 beside it has. Evidence: `learn/drumr80/claims.json` (`rim`, `r324`). Affects: how loud the rim shot is beside the other drums.
- **F-747** (2026-12-31, measured) Drum-R80's hand clap plays from its circuit: the pair Q71 and Q72, the tail with Q70, and the saw with the times of its comparators. Over twelve strokes it is 6.0 V from top to bottom and 109 ms until 20 ms swing less than a tenth of the most on a plain step, for 6.1 and 103 in the article's circuit measured alike (the article's own 95 is one stroke, in stretches of 10 ms); accented 9.2 V and 130 ms for 9.2 and 121. Out of the plug-in it takes 103 ms on a plain step, for 100 in the service notes.
  By energy, as recordings are measured, that is 74 ms plain and 85 accented, for 66 and 71 in two recorded units and about 98 in the third. Set to the same height, a plain clap is within 8 dB of the two in each stretch up to 100 ms, louder in most; from 130 ms on its tail is 2 to 9 dB under them, an accented one up to 6; 500 Hz is 5 to 6 dB weak. What had made it short: the saw's capacitor C144 emptied through R356 too, which only leads to a comparator's input, and the voltage was taken from C144 itself instead of from Q73's collector, below R367; the currents into the pair's bases were missing.
  Left simple: when the saw falls and for how long is a table of times from the article's circuit, and the diodes before C143 and C139 lose a fixed voltage. The trimmer is set for 6 V. Evidence: `clap_and_rim_shot_are_as_their_circuits_calculate`, `notes/recordings.md`. Affects: every kit with the clap.
- **F-748** (2026-12-31, measured) Drum-R80's rim shot is wired as drawn: R324 is 220 kΩ (100 before), the chopper Q62 has no resistor at its emitter (100 Ω before), D63 comes before its collector, so that the collector can swing above the envelope, and Q63 stops at the supply on accents. It gives 2.6 V plain and 9.3 accented at 768 kHz, for 2.3 and 9.2 in the article's circuit and 3 and 10 in the service notes. Each octave from 125 Hz to 16 kHz is within 1.5 dB of the circuit on a plain step;
  from 250 Hz to 16 kHz they are within 3 dB of the recorded TR-808. It is 3 to 6 dB quieter than before. Evidence: the same test; `notes/recordings.md`. Affects: F-752; every kit with the rim shot. The maracas' chopper has no emitter resistor in the drawing either, but without it ours are 5.0 V for the circuit's 4.3 and the notes' 3, so something else differs there; not looked for.
- **F-749** (2026-12-31, negative) The 10 kΩ from −15 V to Q70's emitter, which the service notes add in later units, isn't what the hand clap's tail lacks: in the article's circuit it changes the tail by 2 dB or less, the length by nothing. The parts of the first units (R346 1 kΩ, R332 22 kΩ) raise the tail by 3 to 4 dB and the whole clap by 1. Drum-R80 has the parts in the main drawing. Evidence: six strokes each with `play` in `learn/drumr80/bench.js`. Affects: F-747; it had been proposed as the correction.
- **F-890** (2027-01-01, measured) Drum-R80's bass drum, cow bell, cymbal and both hi-hats play from their whole circuits, from the drum's pulse to LEVEL's amplifier, with their transistors and diodes in them; only output followers are taken as perfect. No chopper in Drum-R80 is a formula any more. Each circuit is written down once, from its parts, so a part can be changed; the plug-in plays sums that are made from that list, and a test fails if they no longer fit it.
  At LEVEL's top they are within 0.9 dB of the article's drawings, plain and accented. Evidence: `the_code_is_that_of_the_circuits`, `they_are_as_loud_as_the_drawings` in `plugins/drumr80/src/kit/drawn/tests.rs`. Affects: every kit; F-891, F-894, F-896.
- **F-891** (2027-01-01, estimate) Set by us in Drum-R80, not read from the schematic: R324, drawn without a value, 220 kΩ as R319 beside it; the toms' diodes, taken as germanium. Fitted to a recorded unit where the print says otherwise: R313 (F-893), R170 (F-892), three values round the snare drum's C51 (F-620). The hand clap's saw falls by a table of times (F-747).
  The hi-hats, the cymbal and C63 are as printed. Parts that changed between production runs have their later values for the noise and the snare drum. Affects: any claim that it sounds like a TR-808.
- **F-892** (2027-01-01, measured) With the printed 470 kΩ for R170 the bass drum's long ring is too short: 867 ms to a tenth with DECAY at its top, for 1137 in the recorded unit. R161 and C39 take a little from the ring, which the formula for Q43 had left out. The drum is close to ringing for ever there, so 1 % of R170 changes the ring by about a third. Drum-R80 has 465 kΩ, inside a 5 % resistor's tolerance.
  It then takes 39, 318 and 1190 ms with DECAY at 0, 50 and 100 %, for 37, 477 and 1137 recorded, and loses 1.59 dB in a tenth of a second at 100 %, for 1.64. Which part is off in the recorded unit isn't known. Evidence: `the_bass_drum_rings_on_as_in_a_recorded_unit`, `figures`. Affects: every kit with the bass drum.
- **F-893** (2027-01-01, measured) R313 in the claves is more than the 390 kΩ on page 9 of the TR-808's service notes; 500 kΩ fits. With 390 a plain stroke grows by 0.24 dB a millisecond until Q74 shuts it off, and gives 7.0 V for the table's 2.5. With 500 it fades by 0.84, for 0.87 in the recorded unit, and in the article's circuit gives 3.3 V plain, 9.6 accented and 26 ms to a tenth, for the table's 2.5, 8 and 25.
  The emulator Lemus, fitted to the same unit, has 500 too. Whether the print is wrong or other parts make up for it isn't known. Evidence: `the_claves_fade_as_in_a_recorded_unit`; `r313` in `learn/drumr80/claims.json`. Affects: every kit with the claves.
- **F-889** (2027-01-01, measured) A TR-808's claves are lower than its parts say: 2422, 2413 and 2299 Hz in three recorded units, for 2530 from the printed values. In ours they were 2523. Op-amps of 3 MHz, as the rest of Drum-R80 has, take it to 2499, Roland's 2500; C117 to C119 at 0.00227 µF for the printed 0.0022, inside a 5 % part's tolerance, to 2421.
  The rim shot has the same parts, and its upper tone then is 1715 Hz for 1711 in the first unit, which wasn't fitted. With slower op-amps alone, 0.8 MHz, the pitch would fit too; that isn't ruled out. R313 is as needed as before: the op-amps' speed hardly changes the fade. Evidence: `the_claves_fade_as_in_a_recorded_unit`; `struck` of `scripts/against_recording.py`. Affects: F-891, F-893; every kit with claves or rim shot.
- **F-888** (2027-01-01, measured) With DECAY in the middle Drum-R80's bass drum isn't too short. One recorded TR-808 has five strokes named 50 %, one for each setting of TONE, and they take 303 to 477 ms to a tenth, ours 318; at the other marks all five fade alike within 9 %. So its knob wasn't at one place. 477, which F-892 and the notes had compared with, is the longest, and ours takes 520 at 70 %.
  By how fast they fade after the first 14 dB, his marks are at 18, 49 to 70, 77 and 100 % of our knob. Evidence: `BD0050` to `BD7550` in the recordings. Affects: F-892; any change to DECAY's track, for which there is no reason.
- **F-894** (2027-01-01, measured) The hi-hats and the cymbal need no turning down, and C63 no other value. In the middle of nine plain strokes closed hat, open hat, cymbal and cow bell give 2.8, 3.8, 3.9 and 3.8 V for the service notes' 3, 3.5, 3.5 and 3.5. The closed hat takes 40 ms to a tenth, for 40 and 48 to 50 in two TR-808s.
  One stroke says little: its volts and its length depend on where the six oscillators stand, and one of the cymbal's gives 3.6 to 6.0 V and 284 to 480 ms. Evidence: `figures` in `plugins/drumr80/src/voice/tests.rs`. Affects: every kit with them; how such drums are to be compared.
- **F-895** (2027-01-01, measured) By energy, in the middle of nine strokes, Drum-R80 against one recorded TR-808, ms to a tenth, with what it was before in brackets: cymbal with both knobs at 50, 75 and 100 % 558, 502 and 264 (735, 725, 312) for 563, 527 and 293; with TONE at 0, 841 (1018) for 773; open hi-hat at 75 % 517 (643) for 471; cow bell 152 (163) for 122; claves 22 (28) for 22.
  What F-420 says of toms, rim shot, maracas and the bass drum's pitch stands; its times for cymbal, hats and cow bell were of single strokes. Evidence: `figures`, `notes/recordings.md`. Affects: F-420.
- **F-898** (2027-01-01, calculated) Not explained: the cow bell takes 115 ms to a tenth in the article's circuit where the service notes' table has 50 and a recorded machine 122. The table's 2 V for the accented clap is probably a misprint: we get 9.
- **F-420** (2026-12-29, measured) Measured with its patch settled, Drum-80 agrees with recordings of three TR-808s in the bass drum's pitch (50 Hz) and its decay at both ends of the knob, the toms' pitches within 1 % and times within 5 %, the rim shot and the maracas, and the cymbal's length within 16 % with both knobs alike. The congas are 13 to 29 % long, the claves 29 ms
  for 22, the cow bell 168 for 122, the cymbal up to 42 % long at low TONE and 24 % short at full. Earlier figures were read while the controls were still gliding from how the synth opens, which made knobs' effects wrong: the cymbal with both in the middle read 364 ms and is 604. Evidence: `notes/recordings.md` (Method), `scripts/against_recording.py struck`,
  [drum-machine.md](drum-machine.md#against-the-service-notes). Affects: every figure taken from a note struck in the same moment as its patch.
- **F-620** (2026-12-31, measured) Drum-R80's snare drum now plays its wires from the whole circuit too, with D54 and Q48 in it, fitted again to the one TR-808 recorded with named knobs. C51 is 0.6 µF for the printed 0.47, which is nearer than before (0.7), 0.28 V are lost before it, and 1.4 MΩ lies across it. Against the shells and averaged over the three octaves from 1 to 8 kHz the wires are within 1.6 dB
  of the unit's in each of eight stretches from 3 to 240 ms at each setting of SNAPPY from 25 %, 0.85 dB rms. From 2 to 8 kHz alone they are up to 2.7 dB strong after 70 ms, and from 8 to 16 kHz up to 3.6. It takes 61, 66 and 77 ms to a tenth with SNAPPY at 0, 50 and 100 %, for 57, 61 and 78. The shells are as before: 174 and 336 Hz, with the parts that the service notes print on page 9 under
  "portion changed" (C58 0.056 µF, C61 0.015 µF, R191 10 kΩ, R200 0 Ω), for 172 to 186 and 327 to 340 in three units. On a plain stroke SNAPPY brings in no wires below about 20 %; no recording tells between 0 and 25 %. At 96 kHz the wires are 0.3 to 0.5 dB quieter than at 768 kHz, which the fit takes up. Not heard beside the unit since the change; the formula before it was, blind.
  Evidence: `the_snare_drums_wires_are_as_loud_and_ring_as_long_as_in_a_recorded_unit`, `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `the_wires_are_as_they_are_at_a_far_higher_rate`, `notes/recordings.md`. Affects: every Drum-R80 kit with the snare drum.
- **F-621** (2026-12-31, measured) Where a transistor empties a capacitor within a sample, the trapezoidal rule gives another sound on hard strokes: the voltage there swings from sample to sample and the transistor amplifies it. In the snare drum's wires at 96 kHz, struck with 14.4 V, a microvolt more in the noise came to as much as 13 dB below the sound; at 768 kHz it stays 156 dB below or better. The two
  capacitors at a chopper, its line's to ground and its own 3 pF, now only follow (backward Euler, `Circuit::emptied`), and the microvolt stays 103 dB below or better over 40 noises and four strokes. The closed hi-hat is now within 0.5 dB of itself at 768 kHz, before 1.2, and the open one and the cymbal stay within 0.4. On a plain stroke the closed hi-hat gives 2.1 V from peak to peak, before 2.5, the open one 3.6, before 4.1,
  and the cymbal 3.4, before 3.5. The snare drum's channel rests after 0.55 s, where the swing had kept it awake for about 1.4. Evidence: `a_microvolt_is_not_heard`, which fails by the old rule, `render` in `plugins/drumr80/src/kit/tests.rs`. Affects: every circuit with a chopper; F-613's figure for the closed hi-hat.
- **F-897** (2027-01-01, measured) With its bass drum and metal as whole circuits Drum-R80 takes 1.24 times the processor time it did with every sound on every step, and 1.18 times for a beat of bass drum, snare drum and hi-hats: the best of three runs each, old and new in turn on a busy Mac. From 14 and 3.6 % of one core of an M5 Pro (F-623, on a quieter one) that makes about 17 and 4.3.
  In cycles of the processor a sample at 96 kHz: cymbal 2473, open hi-hat 2053, cow bell 1128, closed hi-hat 1094, bass drum 564, each with about 90 for the kit. Before `Steps` took its bending parts eight at a time they were 4030, 3179, 1557, 1661 and 631. A better first guess for each sample would save at most 5 % of the rounds, so it isn't built.
  Evidence: `cost` in `plugins/drumr80/src/voice/tests.rs`; `long` in `plugins/drumr80/src/kit/drawn/tests.rs` under `/usr/bin/time -l`. Affects: how many can play at once; every synth that uses `Steps`.
- **F-630** (2026-12-31, measured) What steps of a quarter of a 48 kHz sample (QUALITY at FINE) change against the usual half, both compared with an eighth (a bounce), a stroke each of Drum-R80 and Drum-K79. With the usual steps a stroke comes 0.2 to 0.6 of a sample earlier than in a bounce; what follows is without that. A quarter comes 10 to 14 dB closer.
  Drum-R80's toms and congas differ by −48 to −64 dB at a half and −62 to −75 at a quarter, its bass drum by −44 and −53, and its claves, whose pitch at a half is a little low, by −11 and −25. Drum-K79's bass drum: −57 and −67, toms and congas −49 to −55 and −59 to −65, claves −37 and −50. Metal and most noise can't be compared sample by sample; in level all are
  within 0.2 dB of a bounce at a quarter. At a half, furthest are Drum-K79's cymbal, 0.9 dB too loud, Drum-R80's maracas, 0.6 too loud, and its hand clap, 0.3 too soft. FINE takes about 1.8 times the processor time, timed on a busy Mac. Whether any of it can be heard has not been tested, and a bounce from Logic has not been tried: the test host asks for one through
  the same Audio Unit property. Evidence: `finer_steps_come_closer_and_are_as_loud` in both drums' `voice/tests.rs`, `cost`, `finer` in `scripts/check.sh`. Affects: F-629; which synths get the same.
- **F-738** (2026-12-31, calculated and sourced) C140 in the hand clap is 0.027 µF, not the .0027 that page 9 prints: the text on page 6 has 30 ms, and .027 gives 31 ms and four strokes, .0027 gives 4 ms and two. The strokes are at 0, 13, 26 and 31 ms. Evidence: `claims.json` (`clap`).
- **F-740** (2026-12-31, calculated) A stroke of the bass drum passes through all three pitches that sources give: 117 Hz for 5.4 ms, 60 just after, 56 after 20 ms, 49.4 at the end. The jump comes on plain strokes too, where page 5 says "when ACCENT is present". The sinking at long decays is 1.0 semitone plain and 2.1 accented; it is Q43 conducting, helped by R161 on plain strokes only. Evidence: `claims.json` (`bass`, `sigh`).
- **F-741** (2026-12-31, calculated) Roland's table of voltages (page 14) has the snare drum's pitches of before the change on page 9: the old values of C58, C61 and R191 give 249 and 499 Hz for the table's 238 and 476, the later ones 173 and 334, as recorded machines have (F-620).
- **F-844** (2027-01-01, measured) Two records of 1982 seem to have an early and a later TR-808. The snare drum on “Planet Rock” rings at 244 Hz on three releases (the single, its instrumental, the Bonus Beats; 23 to 31 strokes each), its upper tone at 483 to 495 Hz on the two where nothing covers it. The drawing as first printed calculates to 249 and 499 Hz, the parts under "portion changed" to 173 and 334 (`learn/drumr80/claims.json`).
  The one on “Sexual Healing” rings at 171 Hz on two mixes (16 and 18 strokes); other notes cover its upper tone. The cow bell on “Planet Rock” has oscillators at 575 and 846 Hz, 6 % over ours with the trimmers in the middle; a tape that much too fast would not turn 173 Hz into 244, which takes 41 %. Evidence: Apple's 30-second previews; neither they nor the patterns are in the repository. Supports the early parts as built, not only printed. Affects: `learn/drumr80`, "238 and 476 Hz, or lower?".
- **F-743** (2026-12-31, measured) The article's solver charged capacitors behind diodes too high, by up to half of a pulse's jump, depending on where the pulse's edge fell between two steps: C143 in the clap was 13.0 V at 768 kHz and 11.6 at 384 and 1,536. The second-order step carries on after a jump, and the diode keeps it. It now takes eight first-order steps across a source's edge, and C143 is 11.75 V from 96 kHz to 1.5 MHz. Up to 5 % in lengths and 2 % in volts of the drums' numbers changed. Evidence: `advance` in `learn/engine/solver.js`. Affects: any other solver here with second-order steps and diode envelopes; not looked at.
- **F-746** (2026-12-31, measured) The plug-ins' solver has the fault of F-743 too, where a diode fills a capacitor in less than about a sample and the capacitor isn't `emptied`: 14 V through 100 Ω into 0.02 µF gives 22.2 V at 48 kHz and 15.0 at 192, where 13.56 is right, which `emptied` gives at every rate. From 10 µs of filling on it is under 0.5 %. Drum-R80's pulses don't fill any capacitor so, Bass-R81's envelopes are all `emptied`,
  and two circuits of Drum-K79 in a simple form are within 0.1 %. Not looked at: Drum-K79's strikes, Desk-E71. Evidence: `a_capacitor_that_a_diode_fills_at_once_must_be_emptied` in `crates/synth-dsp/src/solver/tests.rs`; the other rates from a review's scratch copy. Affects: F-743.
- **F-744** (2026-12-31, calculated) An accented stroke of each TR-808 voice, from the same netlist, differs between the article's solver and ngspice by −41 to −62 dB at the socket, in the hand clap by −36, where strokes start about 10 µs apart. Same transistor values in both, so this checks the solver only. Evidence: `node learn/checks/against_ngspice.mjs drumr80`.
- **F-745** (2026-12-31, sourced) A second reader compared the article's 629 parts with Roland's print. Two connections were wrong and are corrected: the tom's R233 comes from the inverter, and the clap's R368 from Q73's collector. With the second the plain clap is 6.0 V, Roland's figure. Neither ngspice nor the output's volts had shown the first. Drum-R80 has the tom right.
- **F-612** (2026-12-31, measured) Drum-R80's toms and congas now play from one solved circuit with both diodes and TUNING in it. Before, there were 65 filters, one for each place of the knob, with the diodes joined by hand. The sound is the same: against the
  circuit at 768 kHz both are within 0.004 dB with the knob at rest, over three toms, 4.4 and 14.4 V. While TUNING turns, the circuit is within 0.001 dB and the filters were within 0.035. It costs 0.65 to 0.95 % of a core, as before (0.73 to 0.89).
  Evidence: `a_tom_is_as_it_is_at_a_far_higher_rate` in `plugins/drumr80/src/kit/tests.rs`. Affects: which synths can play from their parts.
- **F-899** (2027-01-01, measured) What folds back in Drum-R80 at 48 kHz: the oscillators' strongest false line is 66 dB below their loudest, the cow bell's 101. Hi-hats and cymbal are within 3 dB in each third of an octave of what they are at eight times the rate, down to 30 dB below the strongest. Evidence: `the_oscillators_fold_back_little`, `the_cowbell_folds_back_little`, `cymbal_and_hats_are_as_they_are_at_a_far_higher_rate`.
- **F-330** (2026-12-29, measured) The pattern starts each step on the sample the song's position asks for, also through a loop and a change of tempo, with blocks of any size. Every one of 104 parameters survives saving and loading. With all knobs thrown about at 44.1 to 192 kHz nothing
  exceeds the mixer's limit, allocates or goes on for ever. Evidence: `the_pattern_keeps_to_the_song_through_loops_and_changes_of_tempo`, `anything_goes_without_blowing_up_allocating_or_going_on_for_ever`, `scripts/check.sh` (`drumr80`).
- **F-332** (2026-12-29, measured) Separate outputs work through the Audio Unit wrapper: twelve stereo outputs, each heard alone in the test host. Upstream nih-plug went silent as a whole when a host left one out, and read past the end of the list; both are patched
  ([vendor/README.md](../vendor/README.md)). A stereo host still hears the mix. Not tried in Logic. Evidence: `scripts/check.sh` (`drumr80`), `target/auhost ... hear N`.
- **F-333** (2026-12-29, unverified) Ours, not the original's: velocity 64 is a plain step, softer strokes are the plain sound turned down, harder ones rise to the accent; the General MIDI map; 8 dB of gain after the mixer. The three song patches rest on sources that
  place the machine on the record and give no setting. A fourth, I Wanna Dance with Somebody, was dropped: the magazine interview about its recording names no drum machine. Evidence: `patches/drumr80/songs`.
- **F-428** (2026-12-29, measured) Drum-80 passes `auval -v aumu Dr80 Dpvy`, as installed, with no warnings. Its snare drum and closed hi-hat have been listened to, blind and beside recordings (F-426, F-422). The rest has not, and it has not been opened in Logic or MainStage or played from a keyboard or pads. Evidence: `auval`.

### Drum-R83 (based on the Roland TR-909)

Sources: *the notes*, [Roland TR-909 Service Notes, 15 June 1984](https://archive.org/details/synth_Roland_TR-909_service_notes); *the recordings*, [160 sounds of one unit](https://aminet.net/package/mods/smpl/tr-909), 1995;
the [owner's manual](https://archive.org/details/synthmanual-roland-tr-909-owners-manual). Tests named are in `plugins/drumr83/src`. The design is in [drumr83.md](drumr83.md).

- **F-1120** (2027-01-01, unverified, sourced) The TR-909 has eleven sounds on ten channels: bass drum, snare, three toms, rim shot and hand clap from analogue circuits, and hi-hats (one voice), crash and ride from memory chips of 32,768 samples of 6 bits. Source: the notes.
- **F-1121** (2027-01-01, estimate) An accent is a voltage from a converter in each voice, 5 V for an accented stroke. A plain one is about 1.65 V for the analogue drums and 4.04 V for the metal ones, by the heights in the notes' oscilloscope pictures. With ACCENT at its top a step with accent is 8.7 dB louder for bass drum,
  snare and toms, 6.0 for the rim shot, 5.7 for the clap, 4.6 for the hi-hats, 6.5 for crash and ride. Evidence: the accent test in `voice/tests.rs`.
- **F-1122** (2027-01-01, estimate) The transistors that turn these drums down work backwards for half of every wave, so their gain that way round sets how loud they are. Two gains are fitted to the recorded snare: 3.3 for the ones marked (S), by its balance of noise and body, and 60 for Q47 and Q48, by how the noise holds and falls
  (20 to 100 fit about equally). All are 2SD1469, so one gain should do, and why it doesn't is unknown. The volts in the notes' pictures need 1.1, with which all but the clap are about 2.7 times as loud.
  The two don't agree, and one unit's transistors don't tell another's. Used: 3.3.
- **F-1123** (2027-01-01, measured) Bass drum: against ngspice from a netlist typed on its own, what differs is 15.6 to 19.2 dB below the sound at eight settings. Against 23 recordings its octave bands are 0.3 dB off (median, those within 20 dB of the loudest), its length 7 % shorter and its pitch 7 to 15 % higher. The printed
  C14 and R59 give our pitch. Evidence: `every_drum_is_its_drawing_in_ngspice`, `scripts/drumr83_recordings.py`.
- **F-1124** (2027-01-01, measured) Snare: 14.7 to 17.3 dB against ngspice at six settings; against 52 recordings bands 1.0 dB off, length +2 %, pitch −1 % (medians). With SNAPPY at 3 of 10 its noise is 3 to 5 dB too loud above 2.5 kHz and lasts up to 40 % longer. Evidence: as F-1123.
- **F-1125** (2027-01-01, measured) Toms: 14.9 to 20.5 dB against ngspice at 18 settings; against 48 recordings bands 0.6 to 0.8 dB off, lengths −5 to +2 %, pitches 0 to 4 % lower (medians), at worst 6 %. Evidence: as F-1123.
- **F-1126** (2027-01-01, measured) Hand clap: 21.2 dB against ngspice; against the one recording of an accented clap its bands are 0.3 dB off, its length −9 %. The notes draw a dot where the wire from R226 crosses the one to R222. With that joint the fourth burst can't come, and every recording has it, so it is an error in the drawing.
  Struck again after 30 to 80 ms it starts 14 to 22 dB quieter in ngspice and 12 to 21 in ours (first 3 ms), so that belongs to the circuit: `scripts/drumr83_circuits.py twice clap`.
  Evidence: as F-1123.
- **F-1127** (2027-01-01, measured) Rim shot: 19.6 and 21.1 dB against ngspice. Against the one recording its pitch is 1 % and its length 11 % off, and its bands above 1.3 kHz 2 to 4 dB, but it has 13 dB less from 80 to 160 Hz and 6 dB more from 640 to 1280 Hz. R417 is 3.3 k, as from serial number 415300 on. With the earlier 12 k the bands from 320 Hz to 5 kHz are within 2.3 dB, so the recorded unit may be older. Evidence: as F-1123.
- **F-1128** (2027-01-01, unverified, calculated) Hi-hats, crash and ride: the memory's clock is 30 kHz for the hi-hats and 28.8 to 71 kHz by TUNE for the cymbals; the hi-hats fade by a capacitor, the cymbals by a staircase of 64 steps from the memory's address. Our sounds are calculated; only their level in thirds of an octave and
  their fall, in whole decibels, are measured from the recordings. Evidence: `tune_is_the_clock`, `the_memory_is_full`.
- **F-1129** (2027-01-01, unverified, calculated) One generator makes the noise for snare, bass drum, toms and clap: 31 stages of shift register, clocked at 455 kHz by R184 and C47, so 0 or 15 V, white far beyond hearing. Evidence: `the_noise_is_even`.
- **F-1130** (2027-01-01, unverified, calculated) The mixer's capacitors, 1 uF against all voices' resistors side by side, take away what is below about 127 Hz from the mix; the separate outputs keep it. The notes' two pages name left and right the other way round. Used: the page with the output sockets, which has low tom and ride on the left.
- **F-1131** (2027-01-01, unverified) Shuffle in 24ths of an eighth, 0 to 6, and flams from 16 to 48 ms are from [the manual of a software emulation](https://lemusdev.org/ro-drums-909/guide), not measured on a TR-909. By the owner's manual (p. 26 and 27) 1/32 has four distinct shuffles, and flams are for bass drum, snare and toms only; ours has seven and flams rim shot and clap too.
- **F-1132** (2027-01-01, measured) An envelope circuit can be solved at 12 kHz from 10 ms after its trigger ends, with straight lines between: what differs from ngspice changes by at most 0.1 dB, and a beat costs less than half. Handing over a capacitor's volts loses its current, which is the same as being half a step
  late, so the first slow step has to be half as long; without that the bass drum's difference grew by 1 dB. Affects: every drum with a circuit for its envelope. Evidence: `Control` in `plugins/drumr83/src/kit/drawn.rs`.
- **F-1133** (2027-01-01, measured) A transistor that charges capacitors through diodes, solved whole, can leave the solver without an answer when they are already charged higher than its emitter: up to 4000 samples in 12 s of random strokes at 384 kHz. A source with the transistor's limit of current and its emitter's resistor
  has the same envelopes within 0.2 dB and misses none. Evidence: `any_stroke_can_follow_any_other`, `Tom::charge`.
- **F-1134** (2027-01-01, measured) Drum-R83 takes 0.4 % of a core at 4 GHz with nothing sounding, 3.5 % for bass drum, clap and hi-hats, 9.0 % with snare and toms, 24 % with every drum on every step (48 kHz; cycles of the plug-in, least of three runs). One tom on every step takes 5 %, the dearest drum.
  Evidence: [drumr83.md](drumr83.md#what-was-checked).
  Its cost is superseded by F-1032 (2027-01-01): the solver's rounds got cheaper.

### Drum-Ob80 and Drum-L82 (based on the Oberheim DMX and the Linn LinnDrum)

Sources, linked in [sampled-drums.md](sampled-drums.md#sources): *DMX manual* and *DMX service manual*; *LinnDrum manual* and *LinnDrum service notes*; *MAME*, its two drivers and panel layouts, read for values only.

The two were first one plug-in, Drum-82. Where a finding says so, its machine 1 is Drum-Ob80 and its machine 2 is Drum-L82, and it holds for them by F-478. Tests named are in `crates/synth-kit/src`.

- **F-450** (2026-12-29, measured) Drum-82 plays 8-bit values held as steps at a movable clock. Pitch is within 1 cent from 12 semitones down to 12 up, and what folds back from above the host's rate is at least 90.8 dB down. Evidence: `the_clock_is_exact`, `what_is_above_the_hosts_rate_does_not_fold_back`.
- **F-451** (2026-12-29, measured) Machine 1 at its starting pitch, without the card's filter and the droop of held steps, is within 0.5 dB of the finished files in third octaves from 100 Hz to 10 kHz for 18 of 20 sounds. The kick is 0.57 dB off near 5 kHz and the high clave 0.76.
  Evidence: [sampled-drums.md](sampled-drums.md#how-it-came-out). The filter and the held steps change what was passed by ear: see F-458. Affects: any claim that it sounds like a DMX.
- **F-453** (2026-12-29, unverified) By its parts a DMX fades bass and toms from 2 to 3 ms after the stroke, with time constants of 27 and 56 ms. The recordings measured against are of the bare chips, so Drum-82 leaves the fade out; with it bass would be 31 dB and toms 15 dB lower after 0.1 s.
  Whether every DMX does this is open: MAME reads the jumpers so, and the scan of the service manual is too rough to check it. Evidence: [sampled-drums.md](sampled-drums.md#not-known). Affects: any claim that it sounds like a DMX.
- **F-454** (2026-12-29, estimate) Which clock a DMX left the factory at is not known. By the parts the snare card's trimmer goes no lower than 31 kHz, and the captures run at 24, so a real snare may sit about 4 semitones above ours. Evidence: DMX service manual, MAME.
- **F-455** (2026-12-29, measured) Machine 2 plays 15 of its 17 sounds within 3 % of the loudness of the files that were passed by ear, over all pitches and moments. The tambourine is 4 % off and the low tom 5.7, whose file stops 47 ms sooner.
  The bass drum, 1.0 % off, needs the moving filter to stay for half a millisecond at a time, as in the model the files were made with; moved every 0.08 ms its beater was 3 dB louder in the first 2 ms, 5.7 % off. The circuit's own filter glides, so a real one may sound more like the second.
  That model takes its values from the service notes and MAME. Evidence: [sampled-drums.md](sampled-drums.md#how-it-came-out). Affects: any claim that it sounds like a LinnDrum.
- **F-457** (2026-12-29, measured) With every sound on every step it takes 1.9 to 2.7 % of one core of an M5 Pro on either machine, by how busy the Mac is, 3.5 to 5.4 % with separate outputs, and 0.3 % at rest. Evidence: `cost`.
- **F-458** (2026-12-29, measured) In a beat, Dean hears no difference between machine 1 with the card's filter and held steps and the finished files without them: "same" on three blind pairs and on a check whose two sides were alike. The circuit costs 4 dB at 8 to 10 kHz.
  He listened to the beats only, not to the drums alone, so a difference on a single drum isn't ruled out. Affects: the filter of machine 1 stays as it is.
- **F-459** (2026-12-29, measured) Machine 2's two snare chips play within 0.7 dB of each other's loudness, and each is within 0.1 dB of the file that was passed by ear in third octaves from 100 Hz to 10 kHz, and 0.6 dB down at 16 kHz.
- **F-478** (2026-12-29, measured) As two plug-ins they play the same samples as Drum-82 did: all 20 patches, and every key from 35 to 82 at two velocities, with each snare chip. Evidence: `scripts/same_sound.py` on both builds.
- **F-479** (2026-12-29, unverified) The DMX's swings of 50 to 71 % are 24, 26, 28, 30, 32 and 34 of its 48 ticks to a beat. The LinnDrum's manual gives no figures for A to F, only that E is an exact triplet, 32 ticks, so its six are taken to be the same.
  Evidence: DMX manual p. 9, LinnDrum manual p. 8 to 11, `swing_has_the_originals_six_and_leaves_triplets_alone`.
- **F-480** (2026-12-29, measured) Both pass `auval`, Steinberg's validator, clap-validator and pluginval at strictness 10 on Apple silicon. clap-validator found that at a host rate of 8 kHz the LinnDrum's filters became unstable and gave no number at all; Drum-82 had the fault too, but its runs only ever played the DMX. Corrected, with the same samples at 44.1 kHz and above.
  Neither has been opened in Logic or MainStage, and the separate outputs have been tried only in our own test host. Evidence: `scripts/release/validate.sh`, `it_is_stable_at_any_rate_of_a_host`.

### Mono-K78 (based on the Korg MS-20)

Sources:

- *Owner's manual*: [Korg MS-20 owner's manual](https://cdn.korg.com/us/support/download/files/9af7ceee94ace953cb8abbea2d113bcd.pdf), pages 6 and 8 and the drawings of both panels.
- *Service manual*: [Korg MS-20 service manual](https://archive.org/details/korg_MS-20_SERVICE_MANUAL), and the [KLM-307 board](http://machines.hyperreal.org/manufacturers/Korg/MS-synths/schematics/KLM-307.GIF) with the later filter.
- *Stinchcombe*: Tim Stinchcombe, [A Study of the Korg MS10 & MS20 Filters](http://www.timstinchcombe.co.uk/synth/MS20_study.pdf).
- *SOS*: Sound On Sound on [the MS-20](https://www.soundonsound.com/reviews/korg-ms20) and [the MS-20 mini](https://www.soundonsound.com/reviews/korg-ms20-mini).

Tests named are in `plugins/monok78/src/voice/tests.rs`, or in the file of the block.

- **F-188** (2026-12-29, unverified, sourced) The MS-20 has two oscillators, the second with a ring modulator, a high-pass and then a low-pass that both oscillate, an envelope with delay, attack and release, another
  with hold, attack, decay, sustain and release, a modulation generator from 0.1 to 20 Hz whose triangle leans from a falling saw to a rising one, 37 keys, and a patch panel. Both cutoffs go from 50 Hz to 15 kHz, envelope times to 10 s
  and hold to 20 s. Sources: Owner's manual; the service manual tunes both filters to oscillate at 500 Hz with cutoff at 5 and peak at 10.
- **F-190** (2026-12-29, estimate) Mono-78 starts with the early filter: its distortion is most of what the synth is known for, and Korg chose that circuit for the MS-20 mini (SOS). The later one is the switch FILTER TYPE, which the original lacks.
  Affects: every house patch but one, Second Draft.
- **F-191** (2026-12-29, unverified, sourced) What the jacks carry, as printed on the panel: cutoffs 2 octaves a volt, FREQ 1 octave a volt, envelope 1 from 0 to 5 V and its reverse from 5 to 0, the modulation generator 5 V from peak to peak, noise the same, the keyboard 8 V at its
  top key and half that for each octave down (hertz per volt), triggers on when grounded. The manual's own list has envelope 1 from -5 to 0 V instead; we follow the panel. Sources: Owner's manual. Evidence: a test for every jack.
- **F-270** (2026-12-29, measured) Oscillator 2's narrow pulse is 7 % wide: 7.6 % at 66 Hz falling to 6.9 % at 1053 Hz on one 1978 MS-20, each fitted within 0.8 dB. Ours was a guess of 12 % and is now 7 %. The square is 49.3 to 50 % wide
  there and the pulse of oscillator 1 runs from 49.4 % to nothing, as ours do. Evidence: `notes/recordings.md`, `scripts/against_recording.py waves`. Affects: Thumb Siren.
- **F-271** (2026-12-29, measured) The triangle isn't a clean one: its upper tip is rounded off and it has a trace of the saw. Its 2nd to 5th harmonics are −21 to −27, −22, −30 to −33 and −33 dB below the first in four recordings of a 1978 unit, and
  −23, −23, −31 and −35 dB on an MS-20 mini; an ideal triangle has none, −19, none and −28. Ours was ideal; it now has −26, −22, −31 and −33 dB. Evidence: `notes/recordings.md`. Affects: Cellar Kick, Clockwork Thrush, Kettle Choir, Alpine Whistle.
- **F-272** (2026-12-29, measured) The portamento glides in volts, which are hertz, not in semitones as ours did. Up, it is an exponential (within 4 cents, 0.41 s at the slowest heard). Down, it falls evenly until about 124 Hz above the key and then
  settles (within 10 cents, in three glides of 2.7 octaves at two speeds); in semitones the same glides are 70 to 110 cents off even with their best end pitch. That is 1.9 V if the scale was 16', the only one with those notes in it. One unit. Ours now does the same; its slowest, 0.44 s,
  is still the schematic's. Evidence: `scripts/against_recording.py glide`. Affects: Hollow Reed, Kettle Choir, Thumb Siren, Alpine Whistle, Yellow Nodder.
- **F-194** (2026-12-29, measured) Patch cables work: each jack has a test, drags on the panel plug, replace, move and take out, and the project keeps the cables. Every output into every input, all at once in random sets, stays finite and under a ceiling. A damaged list drops the entries it can't read.
  Evidence: the voice tests, `crates/synth-surface/src/cables.rs`, `scripts/check.sh` (`monok78`). Not tried in Logic. Affects: `notes/cables.md`, cables in Frankensynth-26.
- **F-195** (2026-12-29, measured) Mono-78 takes 1.0 to 1.2 % of one core of an M5 Pro with both filters oscillating, four cables and a feedback loop among them. Evidence: `scripts/check.sh` (`monok78`).
- **F-196** (2026-12-29, measured) The other synths are unchanged by Mono-78's shared parts: all 251 patches and starting sounds from before, Frankensynth-26's among them, render the same samples with this build as with one
  without it. Evidence: `scripts/same_sound.py`.
- **F-197** (2026-12-29, unverified) Mono-78's song patches: only Open Eye Signal has its player's word for the MS-20 on that part. For Flat Beat a magazine says so and the player that he bought one; for Bunker Soldiers and Lovely Head a magazine and a fan site; for Da Funk it is disputed. No settings are published for any: two
  come from recipes for a software synth and three are guesses. None was compared with its record. Evidence: `patches/monok78/songs`.
- **F-198** (2026-12-29, measured) Mono-78 passes Apple's validator. Evidence: `auval -v aumu Mo78 Dpvy`.

The external signal processor, from the *service manual's* board KLM-129 (page 5) and the *owner's manual* (page 7). No published analysis of it was found. Tests named are in `crates/synth-dsp/src/external/tests.rs`.

- **F-253** (2026-12-29, unverified, sourced) An amplifier of two stages, up to 5000 times, clips at about 13.5 V. From it a band-pass (a high-pass of two poles and a low-pass of four, none of them peaked) feeds the pitch converter, and a half-wave follower feeds ENV OUT and the
  trigger. The specification gives low cut 50 to 2500 Hz, high cut 100 Hz to 5 kHz and envelope 0 to 5 V. The parts give 47 to 2411 Hz, 104 to 5305 Hz, and 0 to 6.75 V, of which 5.5 V lights PEAK. The follower rises in 1 ms and falls in 22 ms. Threshold at 10 triggers at 0.8 V of ENV OUT and
  lets go at 0.25; at 0 it never triggers. Source: Service manual; the values at the jacks are calculated by us from its schematic. One capacitor of the low-pass is printed as 0.15 µF; we take 0.015, which matches its neighbours and the specification.
- **F-254** (2026-12-29, unverified, calculated) The converter is a pulse counter: a comparator with 66 mV of hysteresis gives a pulse of fixed length at each zero crossing, up and down, and two poles at 26 to 284 Hz, on the LOW CUT knob, average them. The pulse's trimmer reaches from 185 to 308 µs. In tune with the oscillators
  takes 266 µs, about its middle, so that is ours, with CV ADJUST at 10. The voltage stops rising near 1.7 kHz, where the amplifier behind it reaches its limit. A builder also describes the MS-20's as a tachometer with ripple ([synth-diy, 2005](https://synth-diy.org/pipermail/synth-diy/2005-December/094443.html)), and the makers of a software one call the original's tracking
  "somewhat squirrely" ([PS-20 manual](https://docs.cherryaudio.com/cherry-audio/instruments/ps-20/esp)). Not compared with a real unit.
- **F-255** (2026-12-29, measured) Pitch error at SIGNAL LEVEL 6, HIGH CUT 5 and LOW CUT 0. E2 to C6 is within 4 cents on average for sines and saws from -20 to 0 dBFS, with COUNT and with HOLD. COUNT swings around that average: 99 cents either way on a sine at E2, 55 at A2, 13 at A3, 2 at C5. A saw doubles the swing on low notes.
  HOLD swings 6 cents at most. At LOW CUT 3 COUNT swings by 7 semitones at E2 and 1 at A3. Under -46 dBFS there is no pitch, nor at -40 for the lowest and highest notes. A third harmonic louder than the note makes COUNT read more than an octave high, and a low HIGH CUT puts it right. Evidence: `table`, `a_strong_overtone_fools_the_counter_and_the_high_cut_puts_it_right`.
- **F-256** (2026-12-29, measured) From a note's start until the pitch is within 50 cents, E2 to C6: COUNT 33 to 35 ms at LOW CUT 0, 13 to 24 at 3; HOLD 48 ms at E2, 28 at A3, 16 at C6. A tone at -14 dBFS triggers within 2 ms at the starting settings; at -20 it doesn't reach the threshold, so SIGNAL LEVEL has to go up. Evidence: `table`.
- **F-257** (2026-12-29, measured) With both filters oscillating, one core of an M5 Pro gives Mono-78 1.1 % before and 1.2 % after this change, 1.4 % with a cable in SIGNAL IN, and Mono-78 Insert 1.4 %, or 1.1 % on a silent track. The five new patches peak between -6.5 and -1.0 dBTP. With a full-scale tone through the
  filters and every level at 10 the Insert peaks 1 dB over full scale. Evidence: `scripts/auhost.m`, `notes/levels.tsv`.
- **F-258** (2026-12-29, estimate) The way in is a second Audio Unit, Mono-78 Insert (`aufx`), and Mono-78 keeps having no audio input. An input bus on it would change what Logic validates and saves for a plug-in that is in use, for a side chain that may not come: in 2003 a developer reported that Logic showed the
  menu for a third-party instrument but connected nothing, in [2008](https://lists.apple.com/archives/coreaudio-api/2008/Sep/msg00165.html) another that the first input is the side chain, and no current source was found. Not tried in Logic. A third form, played by keys and a side chain as Talk-77 is, was left out.
- **F-259** (2026-12-29, unverified) No source settles these, so they are ours: the curves of the knobs, that a track's full scale is 1 V, where the knobs start, and that every unit is in tune at CV ADJUST 10. By choice: PITCH FOLLOW starts at COUNT, because its faults are the reason to want the circuit, and HOLD is not in the original;
  in the Insert the trigger and pitch take the keyboard's place without cables, as Logic sends no notes there; the panel is 40 points taller, so that the section stands where the original has it, and what is ours moved to a strip at the foot. Evidence: `demo/monok78.png`.
- **F-260** (2026-12-29, measured) What there was sounds the same: all 341 patches and starting sounds of every synth render the same samples as before the external signal processor, and a project saved before it opens with its cables and renders the same samples. Evidence: `scripts/same_sound.py`; `scripts/check.sh` (`monok78`, `an old project`).
- **F-261** (2026-12-29, measured) A calculated plucked string plays Second Player and Floor Below at the right pitch on all eleven notes (A2 to C4), COUNT and HOLD, at any HIGH CUT from 0 to 3. A string whose fundamental was up to 27 dB under its overtones lost most notes at HIGH CUT 0 to 1, and with COUNT jumped an octave at 3. So the patches have it at 2. No real guitar,
  voice or drum kit was tried, and nobody has listened to the patches. Evidence: `scripts/sounds.py`, `demo/monok78-external.m4a`.
- **F-262** (2026-12-29, measured) Mono-78 with this change and Mono-78 Insert pass Apple's validator. For the Insert it warns that the wrapper accepts MIDI though an `aufx` takes none, as for every effect here (F-74). Evidence: `auval -v aumu Mo78 Dpvy`, `auval -v aufx Mi78 Dpvy`.

From the article on how the MS-20 works ([`learn/monok78`](../learn/monok78/article.html)). "Calculated" is from its drawings; there is no unit to measure. The plug-in was then changed to follow it (F-780).

- **F-760** (2026-12-31, sourced) Two second readers compared the article's 404 parts and their connections with Korg's prints: no wrong value, connection or polarity. In two places the print lacks a dot without which the circuit couldn't work (the mixer's feedback and an input of the ring modulator's gates). A third compared the sentences with their sources; about thirty were changed.
- **F-761** (2026-12-31, sourced) The inside of the KORG35 isn't in the service manual. It is known from the drawing that Korg sent someone in 2000, as Stinchcombe redrew it in 2006: five transistors, six resistors. With it among the manual's parts both filters whistle, reach the manual's 500 Hz within their trimmers, and move 1.9 octaves for a volt (Korg: 2). Affects: F-189.
- **F-762** (2026-12-31, sourced) Both of Korg's circuit diagrams leave out R62, between oscillator 2's saw and its switch. The manual's picture of the board (page 6) shows it, without a value. With a plain wire that saw would be three times as loud as oscillator 1's. The article takes 100 kΩ, as oscillator 1 has.
- **F-763** (2026-12-31, calculated) The high-pass falls by 6.0 dB an octave in both versions, the low-pass by 12.3 to 12.5. The early high-pass weakens the sound by 17 dB when wide open.
- **F-764** (2026-12-31, calculated, open) How high the saw is: Korg's block diagram says 7.5 V from peak to peak, the parts give 6.1 V on C2 and 5.4 V behind Q1, and the recording of F-270 and F-273 implies 6.3 V by the narrow pulse's width and 6.0 to 6.7 V by the pulse's loudness. Not decided: the voltage at which the reset starts, and Q1's curve.
- **F-766** (2026-12-31, calculated) PEAK full up, a sine at 110 Hz going in. Early: from 1 to 2 V its output stays at 0.54 V from peak to peak; at 1 V the whistle keeps a pitch of its own, 8 dB weaker; at 2 V only overtones are left, 11 dB below the free whistle. Later: 1.9 V and 3.8 V, and the whistle is gone at 1 V already (26 dB).
- **F-770** (2026-12-31, sourced) Likely misprints in the drawing of the later filters (KLM-307): the high-pass's FC ADJ has +15 V at both ends, where the first diagram has + and −; R36 is 3.2 kΩ, where its twin is 8.2.
- **F-771** (2026-12-31, calculated) The pitch converter's drawing agrees with the plug-in's COUNT: it swings 97, 13 and 0.5 cents each way at E2, A3 and A5, and is within half a semitone after 37 ms. Affects: F-254 to F-256.
- **F-772** (2026-12-31, calculated) The triangle keeps a spike of the saw's jump: 2nd to 5th harmonics −18, −21, −46 and −27 dB. The recording of F-271 has a weaker 2nd (−21 to −27) and a stronger 4th, so the real fold is cleaner in one way and rounder in another. The plug-in stays at the recording.
- **F-773** (2026-12-31, sourced) Early and later filters weren't made one after the other: in a list of 336 serial numbers the later board appears in the first thousand, and the KORG35 among the last. The list shows few of its entries to be proven. It puts production near 10,000; another source says more than 20,000 and gives no reason.
- **F-774** (2026-12-31, calculated) The article's solver and ngspice agree on the same parts: early filters −53 dB, later −84, amplifier −63, follower −78, sample and hold −85, oscillator 0.4 cents, pitch converter 7 cents. ngspice's inverter had 1 Ω inside, which lifted its low level behind 100 Ω; it has 0.01 now. Evidence: `node learn/checks/against_ngspice.mjs monok78`.
- **F-775** (2026-12-31, sourced) The filter was made in two versions, and they weren't made one after the other: the list of serial numbers in F-773 has the LM13600 board among the first thousand and the KORG35 among the last. "Early" and "later" name the designs. The early one is a Sallen-Key circuit on Korg's own chip, `s^2 + (3 - k)s + 1`, with the diodes in the amplifier that the signal passes through. The later one uses an LM13600 with buffers, `s^2 + (2 - k)s + 1`, with the diodes in the feedback. In both the low-pass falls by 12 dB an octave and the high-pass by 6. Sources: Stinchcombe for the circuits, the list for the order. Evidence for ours: `small_signals_get_the_circuits_response` in `crates/synth-dsp/src/sallen_key.rs` holds both to those formulas within 2 %. Replaces F-189.
- **F-778** (2026-12-31, calculated) WAVE FORM changes the modulation generator's speed when FREQUENCY is low: at 0 the two ends give 0.0995 and 0.138 Hz, 38 % apart, at 5 within 1 %. Mono-K78 does the same (F-780).
- **F-779** (2026-12-31, calculated) R36 of the later low-pass sets its highest cutoff: 19.7 kHz with the printed 3.2 k, 18.5 with the 8.2 k of its twin R17. So the likely misprint of F-770 makes little difference to the sound.
- **F-780** (2026-12-31, calculated) Mono-K78 now follows the parts, each by a formula fitted to the article's circuits. PEAK: the early filters whistle from 7.3, the later from 9.0 (low-pass) and 9.3 (high-pass). Early diodes: they bend almost evenly, not unevenly as we had guessed, and squeeze a sine of 1.05, 2.1 and 4.2 V at the mixer by 0.4, 1.9 and 5.2 dB in the high-pass and 1.1, 3.8 and 8.3 behind both. The amplifier: 1, 2, 3 and 4 V of envelope open it to 0.12, 0.36, 0.59 and 0.80; its transistor makes most of the early sound's even harmonics (2nd at -25 dB for 0.25 V). The later units' amplifier (KLM-307) takes 5 to 6 dB off above 1 kHz, by C9 (0.0047 uF) and R42 (100 k) across R41, and takes 0.4, 1.4, 4.5 and 7.2 dB off a sine of 0.5, 1, 2 and 3 V; for the orange and yellow ranks its base resistor is R45, 240 k. Pulse: 1.57 V at the mixer, which is 0.86 of the parts' own saw, but 0.74 of the 6.3 V saw that recordings imply (they have 0.69 to 0.77); so ours is 0.74. Ring modulator: 1.23 V, 0.58. VCO 2 LEVEL and VOLUME are linear tracks. MASTER TUNE: 2.1 semitones by the parts, 2 here. The sample-and-hold's clock switches at 1.36 V. WAVE FORM changes the slowest speed (F-778). As before: RING is an exclusive-or of both oscillators' pulses, oscillator 2's square whatever its wave; the portamento's time constant reaches 0.44 s. The transistors' gains are typical values. Evidence: the last tests in `plugins/monok78/src/voice/tests.rs`. Affects: F-273.
- **F-781** (2026-12-31, measured) How different it sounds. One saw at C3 through both filters and the amplifier, cutoff 5, PEAK at 0, 5, 7 and 10, both types: harmonics 1 to 16 were 4.5 dB rms from the circuit's on average and are 1.9 dB now; farthest off is the early filter with PEAK at 10, 3.9 dB. With their settings untouched the 26 patches change by -2.4 to +3.8 LUFS and 0.5 to 5.3 dB rms over octave bands, which is what a saved project will hear. The patches were set anew: PEAK for the same ringing, the two linear tracks converted, and 19 are within 0.2 LUFS of before; the other seven have VOLUME at its top and are 0.5 to 2.6 LUFS quieter. Their tone still moves by 0.9 to 6.4 dB, most in Rubber Stair, Loose Change and Clockwork Thrush, which have less treble. The CPU use is about as before, 1.0 to 1.5 %. Not heard by Dean, and not tried in Logic.
- **F-784** (2026-12-31, measured) The recorded 1978 MS-20 of F-783 has the later filters, by three signs. Its low-pass whistles from 27 Hz to 19.2 kHz as the cutoff is turned over its range; the later circuit gives 27 Hz to 20 kHz, the early one 13 Hz to 30 kHz with PEAK at 8 (38 kHz at 10). Its square falls short of an ideal one by 2.5 to 4.3 dB from 500 Hz to 7 kHz, as the later units' amplifier makes it (3 to 4.6 dB); the early one loses nothing below 2 kHz. And PEAK at 10 gives its whistle: 1.7 dB over the two lowest harmonics, overtones at -21.6 and -25.4 dB; the circuit with the oscillators at 0.3 of full level has 2.7, -23.1 and -27.2, Mono-K78 at 0.35 has 1.4, -25.2 and -28.2. So Korg's printed 50 Hz to 15 kHz isn't what a unit does, and Mono-K78 now has the circuit's cutoffs in both types: 13 Hz to 30 kHz early, 27 Hz to 19.5 kHz late, about 524 Hz in the middle. Its later filter's whistle is 1.3 dB rms from the circuit's over PEAK 7 to 10 and five levels. A recording of an MS-20 mini goes from 13 Hz to 21 kHz. Still as Korg prints it: 2 V from end to end at SIGNAL OUT, where the parts give 1.1 V for one saw at C3 with the early filters and 4.9 V with the later, so FILTER TYPE doesn't change the level by the 13 dB that the drawings would. No recording says where on PEAK an early filter starts. Evidence: `lpms20.wav`, `lpmini.wav`, `notes/recordings.md`; the test `cutoffs_are_the_circuits`. Affects: F-188, F-781.
- **F-785** (2026-12-31, measured) Why Rubber Stair and Loose Change lost their squeal with F-780: their PEAK was converted for the same ringing of a quiet filter, but the early diodes now damp the ringing more while loud oscillators play (with two of them at 0.75, the whistle at PEAK 7.5 went from 0.5 dB over the notes to 8.8 below). The filter agrees with the circuit there, so the patches were wrong. PEAK was set again by the sound of the patch's own phrase: Rubber Stair 9.4, Loose Change 8.8, Coal Hole 6, Yellow Nodder 7; third-octave bands over time are 8.6 and 4.5 dB rms from the first version of the two, 11.0 and 6.1 before. Steel Yard has its source's knob positions again, 6.1 and 6. All other cutoffs were moved to the same frequency on the new scale. 25 of the 26 patches are within 0.2 LUFS of before, Second Player 0.3. Not heard by Dean yet.
- **F-786** (2026-12-31, measured) The later filter's whistle has the recorded unit's overtones. Followed by the whistle's phase from 850 Hz to 9 kHz, the unit's 2nd overtone is at -31 to -35 dB up to 3 kHz and climbs to -22 at 8 kHz; its 3rd stays at -26 to -27. Mono-K78 is 1.0 dB rms from that; it was 7.2, mostly because its 2nd didn't climb. All of it is the later units' amplifier. From the circuit: it bends more the less it is open (3rd overtone 1.7 dB stronger at 2 V of envelope than at 5 V), and its 2nd rises with pitch. Set to the recording: the limit is 1.18 oscillators at full level, where the drawing gives 1.27, 0.6 dB, which the spread of parts could explain; and how much the 2nd climbs. The gain of its transistor makes no difference; its gain in reverse does, and isn't known. The oscillators' levels, PEAK at 10 and the note's fade in the recording were guessed: 1 dB more or less of oscillator changes the fit by 0.2 to 0.4 dB. One unit. The early filters are untouched, as no recording of them was found. Evidence: `lpms20.wav`; the tests `the_late_amplifier_takes_the_treble_and_limits_loud_sounds` and `the_late_whistles_second_overtone_rises_with_pitch`. Affects: F-780, F-784, Second Draft, Opened by Hand.
- **F-787** (2026-12-31, measured) What stands of F-273 now that the filters, the waves and MASTER TUNE follow the parts (F-780): drift is none here, as no figure was found; that 8' is the pitch of the MIDI note is ours; that the highest key wins and envelopes start only once per phrase is from SOS alone. The recorded 1978 unit's pulses are 0.69 to 0.77 of its saw's height; ours are 0.74. That recording's quick filter sweeps are too fast to tell a slope or a peak; its slow one is F-784's. Affects: any claim that it sounds like an MS-20.
- **F-788** (2026-12-31, measured) The later amplifier's 2nd overtone depended on the host's sample rate, by up to 2.6 dB between 48 and 192 kHz. It is now the same within 0.5 dB at every rate, and 1.1 dB rms from the recorded unit's by F-786's measure. F-784's overtones of Mono-K78 (-25.2 and -28.2 dB) are from before F-786. Evidence: `the_late_amplifier_takes_the_treble_and_limits_loud_sounds`.
- **F-789** (2026-12-31, measured) Whistles above hearing are left out of Mono-K78, unlike the original's. Their overtones folded down at the doubled sample rate: with cutoff and PEAK at 10 and no oscillator, the early low-pass gave 5.0 kHz at -24 dBFS at 48 kHz and 3.3 kHz at -23 at 44.1 kHz, and with both filters whistling up to -14; the later ones gave -26. PEAK now eases to just under a whistle for cutoffs above about 15 kHz at 44.1 kHz, 16 kHz at 48 and 19 kHz at 96. With both knobs at 10 nothing under 14 kHz is above -100 dBFS. Just below that edge some is left: at 48 kHz an early whistle of 15.6 kHz leaves 13.4 kHz about 27 dB under it with the low-pass and 24 with both filters. All 26 patches keep their loudness and peaks within 0.1 dB. Evidence: `a_whistle_too_high_to_be_heard_is_silent_and_leaves_no_tone_below`, `notes/levels.tsv`. Affects: F-784, F-786.
- **F-790** (2026-12-31, by ear) Dean has heard Rubber Stair, Loose Change and the later filter's whistle after F-785 and is happy with them. The other patches, and all of it in Logic, haven't been heard since the change. Affects: F-781, F-785.

### Table-P82 (based on the PPG Wave 2.2)

Sources:

- *German manual*: the Wave 2.2's, version 3 with the software V6 appendix ([hermannseib.com](http://www.hermannseib.com/documents/wave22getxt.pdf)).
- *English manual*: the Wave 2.2's of 1982 ([hermannseib.com](http://www.hermannseib.com/documents/w22omeng.pdf)).
- *Service manual*: of the 2.3 and 2.2 ([hermannseib.com](http://www.hermannseib.com/documents/w23_serv.pdf)).
- *Wave 2 manual*: of the model before ([knetonator.de](http://www.knetonator.de/dashboard/PPG/Manuals/Wave%202%20User%20Manual_EN.pdf)).
- *Kopper*: Till Kopper's "PPG Wave demystified" ([till-kopper.de](https://www.till-kopper.de/ppg-wave_demystfied.html)).
- *Format*: studies of the wave memory by [jacajack](https://jacajack.github.io/music/2019/12/10/PPG-EPROM.html) and [xbraindance](https://github.com/xbraindance/wave), read for the format only.

The tests named are in `plugins/tablep82/src/voice/tests.rs` unless a path is given.

- **F-206** (2026-12-29, unverified, sourced) Table-82 follows the 2.2: eight voices, each with a main and a sub oscillator, a 24 dB low-pass (an SSM2044) and a CEM3360 amplifier, two groups of settings, and an 8-bit converter for each
  voice. The 2 has one oscillator for each voice. The 2.3 has 12-bit converters, MIDI and eight outputs, but its factory waves are still 8-bit. Sources: German manual; Kopper.
- **F-207** (2026-12-29, unverified, sourced) A wave has 128 samples of 8 bits, of which 64 are stored; the second half is the first one backwards and upside down. A table has 64 positions, few of them stored: the software fills the gaps with blends. Positions 60 to 63
  are a triangle, a pulse, a square and a saw in every table, and 64 upper waves follow. The studies disagree on how the blend is rounded, and whether the mirrored half is off by one wasn't settled. Sources: Format; German manual.
- **F-208** (2026-12-29, measured) No wave of the original is in this repository, and none was used to make ours. All 30 tables and the upper waves are formulas, in the same format: 128 samples, 8 bits, every n-th position computed and the rest blended. So the factory sounds
  can't match exactly. Evidence: `crates/synth-dsp/src/wavetable/tables.rs`; `every_table_is_whole_and_ends_on_the_plain_waves` in `crates/synth-dsp/src/wavetable/tests.rs`.
- **F-209** (2026-12-29, unverified, sourced) An oscillator puts out 183,824 samples a second (25 MHz divided by 8 and by 17) and reads the stored samples without interpolating. That its pitch counts in 20 bits, so in steps of 0.18 Hz up to 11.5 kHz, is our reading of the
  service manual's schematic. Sources: Kopper; service manual, page 29.
- **F-210** (2026-12-29, measured) ORIGINAL rings on high notes and CLEAN hardly does. On a 1.5 kHz saw the strongest tone between the harmonics below 20 kHz is under -75 dB in CLEAN, and at least 15 dB higher in ORIGINAL. Both play the same level and pitch. Evidence:
  `a_high_note_rings_where_it_should_not_only_when_stepped` in `crates/synth-dsp/src/wavetable/tests.rs`; `both_ways_are_equally_loud`.
- **F-211** (2026-12-29, unverified) How often the original's software moves a wave, a pitch or an envelope wasn't found. Kopper gives 38.4 ms for the control voltages, which seems too slow for the attacks it can play. Table-82 uses 5 ms in ORIGINAL. This sets how coarse a sweep sounds. Affects:
  any claim that it sounds like a Wave.
- **F-212** (2026-12-29, unverified, sourced) The controls: SW, how the sub's wave follows; KW, KF and KL, how the keys move waves, filter and loudness; nine keyboard modes; attacks of 52 and more, which run by themselves; the arpeggio in the order of the keys; SEMIT for each voice.
  The two manuals disagree on two: the English one has automatic attacks from 31, and says that KW 4 runs backwards. We follow the German one, which describes later software. Sources: both manuals.
- **F-213** (2026-12-29, estimate) Set by us because no source gives them: the curves between the shortest and longest envelope times (the longest, 15 s for attack and 30 s for decay, are the Wave 2 manual's), LFO rates of 0.05 to 25 Hz, the delay, DETU 1 to 4 in cents, the filter's range in Hz,
  and how far the wheel, pressure and envelope 3 reach. The filter is our OTA ladder, not a model of the SSM2044, and stops short of oscillating by itself because the service manual trims it so. Affects: as F-211.
- **F-380** (2026-12-29, negative) No usable recording of a PPG Wave was found, so Table-82 stays uncompared: the free ones are demos of finished sounds or recorded through studio equipment, with no settings. Table-82's waves are our own, so a recording could only settle its filter and envelopes. Evidence: `notes/recordings.md` (Looked
  at and not used). Affects: any claim that it sounds like a Wave.
- **F-214** (2026-12-29, measured) Eight voices with both oscillators take 3.4 to 3.5 % of one core of an M5 Pro at 48 kHz, in either sound. Evidence: `scripts/check.sh` (`tablep82`).
- **F-215** (2026-12-29, unverified) Song patches: a player's or producer's word places a PPG on See You (Alan Wilder names the choir and the bell), Windpower (Thomas Dolby, model not named), Red Lenses (Geddy Lee) and Take On Me (Alan Tarney). No source found gives a setting, so all are ours.
  None was compared with its record. Evidence: `patches/tablep82/songs`.
  Narrowed by F-431 and F-432 (2026-12-29): of the four added since, Take On Bell and the tone of Rule the World Choir were compared with their records.
- **F-432** (2026-12-29, unverified, sourced) Three patches for Take On Me follow an [analysis of the multitrack](https://www.muzines.co.uk/blog/sound-diving-2-take-on-me/40): the riff layers a Juno-60 pluck and a PPG bell, and the
  opening chords are a glassy PPG sound played twice with vibrato at two speeds. Its author found the demo version's bell in two factory presets, but had not matched either PPG sound of the single, so the values are ours: Take On Pluck on Poly-82 and Take On Bell on Table-82 by comparing harmonics with the record's,
  Take On Glass with a wave of our own choice. Dean approved a mix of them, with its own EQ, by ear; the patches alone were not measured against the record. They add to Take On Me Lead and Taken On Trust, which were guesses made before.
  Evidence: `patches/polyr82/songs`, `patches/tablep82/songs`.
- **F-216** (2026-12-29, measured) The other synths are unchanged by Table-82's shared parts: all 276 patches and starting sounds from before render the same samples with this build as with one of a4e553b. Evidence: `scripts/same_sound.py`.
- **F-217** (2026-12-29, measured) Table-82 passes `auval`, Apple's validator, as installed. Evidence: `auval -v aumu Ta82 Dpvy`.

### Frankensynth-26

Called Graft-26 until 29 December 2026; the findings below use the new name for the synth, its files and its AU code.

- **F-112** (2026-12-29, measured) Moving five formulas from Mono-70, Duo-78, Poly-82 and Quad-78 into `synth-dsp` didn't change how those synths
  sound: each has a test against a rendering from before the move. Evidence: the voice tests in those four plug-ins.
- **F-114** (2026-12-29, measured) Every part can be changed while notes sound without a click, an allocation or silence. Envelopes hand over their
  level and stage, the rest crossfade over 10 ms. Evidence: `plugins/frankensynth26/src/voice/tests.rs`, `crates/synth-parts/src/tests.rs`.
- **F-115** (2026-12-29, unverified) The parts are those of our synths, so what is not yet compared with a real unit there isn't here either. How the
  mixer's drive and soft clip, the matrix ranges and the voice spread feel is our choice; nobody has judged the sound or the patches by
  ear yet.
- **F-186** (2026-12-29, measured) Digi-83's operator pair in Frankensynth-26 left every patch of every synth as it was: 249 renders are equal, sample for sample,
  between builds of 964f4af and of the commit that adds it. Evidence: `scripts/same_sound.py`.
- **F-187** (2026-12-29, measured) Two operators need an exact ratio. A smoothed ratio stopped 0.04 cents short of 14, enough to turn the tone's colour
  every seven seconds, so the voice takes the patch's own number once it is within a thousandth of an octave. Evidence: `plugins/frankensynth26/src/voice/tests.rs`.
- **F-200** (2026-12-29, measured) Twin-77's filter pair in Frankensynth-26 also left the 249 renders of 964f4af and the 274 of fb65a42 as they were. With eight voices it is lighter than Duo-78's
  cascade: 5.5 to 5.7 % of one core of an M5 Pro against 7.5 to 7.8 %, and 6.9 % against 8.9 % under Digi-83's operators. Evidence: `scripts/same_sound.py`, `scripts/auhost.m` (`run`).
- **F-199** (2026-12-29, measured) In Frankensynth-26 one envelope moves the pair's high-pass 0.47 times as far as its low-pass, and the LFO and the matrix 0.325 times, the shares of
  Twin-77. Evidence: `plugins/frankensynth26/src/voice/tests.rs`.
- **F-201** (2026-12-29, measured) Twin-77's ring modulator in a slot of Frankensynth-26 leaves a tone's sum and difference and nothing of the tone itself. With the slot off, the
  274 renders of fb65a42 are unchanged. Evidence: `crates/synth-parts/src/tests.rs`, `scripts/same_sound.py`.
- **F-202** (2026-12-29, measured) In Frankensynth-26, String-74's oscillator adds a note and its octave up to the same level, within 1 %, however late the second key comes, with
  vibrato, and when it takes a voice that still sounds; Mono-82's does not. The octaves line up no longer after a glide or a matrix row has moved one voice's pitch, until its
  next key. Evidence: `plugins/frankensynth26/src/voice/tests.rs`.
- **F-203** (2026-12-29, measured) With all of its slots' heaviest parts (Digi-83's or String-74's oscillators, Mono-78's later high-pass, Duo-78's filter, the ring
  modulator, Quad-78's overload and ensemble) and two oscillators as modulators, Frankensynth-26 takes 12.3 % of one core of an M5 Pro with eight voices, measured while other builds ran.
  Evidence: `scripts/auhost.m` (`run`), best of three runs of 3 s.
- **F-204** (2026-12-29, unverified) The parts from Digi-83, Twin-77 and String-74 sound in Frankensynth-26 as our synths have them. Nobody has judged the new patches by ear; their
  levels were set by measurement. Affects: the patches Cold Chapel, Loose Bearing, Paper Lantern, Pier Organ, Rust Bells, Slow Comet, Tin Whistler and Wet Cable.
- **F-205** (2026-12-29, measured) Frankensynth-26 with the parts from Digi-83, Twin-77 and String-74 passes `auval -v aumu Fr26 Dpvy`, and the 274 patches and starting sounds of every synth
  at fb65a42 render the same samples. Not tried in Logic or MainStage. Evidence: `scripts/same_sound.py`.
- **F-219** (2026-12-29, measured) Cables in Frankensynth-26 leave a patch without them as it was: 306 patches and starting sounds of all synths render the same with the
  bundles of 7f66a88 and with cables, byte for byte. Eight voices of a heavy patch without cables take 9.6 % of one core of an M5 Pro, before and after (median of five runs of each,
  spread 0.9). One cable raises that to 13.5 %, 34 cables to 16.8 %. Evidence: `scripts/same_sound.py`, `scripts/check.sh` (`frankensynth26`). Affects: [modular.md](modular.md#cables).
- **F-220** (2026-12-29, measured) Every output of Frankensynth-26 reaches every input, and ten wirings full of loops stay finite with every part. Cables make the loudest settings no louder:
  with eight keys and every level at its top the output peaks at 17.9 times full scale without cables and at 18.5 over 53 wirings; with the knobs as the synth opens, one output into all
  34 inputs peaks at 2.8 at most. Plugging, unplugging and changing a part under a soft chord make no click and allocate nothing. Evidence: `plugins/frankensynth26/src/voice/cable_tests.rs`; the
  peaks from renders in `auhost`, which aren't kept.
- **F-221** (2026-12-29, unverified) The six patches with cables were set by measuring them with and without their cables. Nobody has judged them by ear. Evidence: `patches/frankensynth26/house/`.
- **F-222** (2026-12-29, measured) Frankensynth-26 with cables, and Mono-78 with its cable drawing in the shared crate, pass `auval`, Apple's validator, as installed. Evidence: `auval -v aumu Fr26 Dpvy`,
  `auval -v aumu Mo78 Dpvy`.

### Grid-E71 (based on the EMS Synthi A)

Sources:

- *Handbook*: Peter Grogono, Synthi Educational Handbook, EMS America, April 1972 ([archive.org](https://archive.org/details/ems-synthi-aks-educational-handbook)), chapter I.
- *Hinton*: Hinton Instruments, A Guide to EMS: [adjustments](http://www.hinton-instruments.co.uk/ems/essential.html), [recommended](http://www.hinton-instruments.co.uk/ems/recommended.html) and
  [optional](http://www.hinton-instruments.co.uk/ems/optional.html) modifications, [notes](http://www.hinton-instruments.co.uk/ems/emsmisc.html).
- *SOS*: [Sound on Sound's review of the VCS3](https://www.soundonsound.com/reviews/ems-vcs3-retrozone). *Stinchcombe*: [Tim Stinchcombe's filter analyses](https://www.timstinchcombe.co.uk).

- **F-226** (2026-12-29, unverified, sourced) Oscillators 1 and 2 follow 0.32 V an octave, oscillator 3 0.26 V, the filter 0.2 V (Handbook). At 6 on the dial the first two play 261 Hz and at 8 2,088 Hz;
  oscillator 3 plays 63 Hz at 8; the filter rings at 261 Hz at 5 (Hinton). SOS gives 0.6 Hz to 16.7 kHz and 0.015 to 500 Hz. Ours follow all of these. Evidence: `plugins/gride71/src/voice.rs`.
- **F-228** (2026-12-29, unverified, sourced) The envelope rises in 2 ms to 1 s, stays up to 2.5 s, falls in 3 ms to 15 s and waits 10 ms to 5 s before it starts by itself; its loudness falls evenly in dB, and the
  trapezoid is low while the envelope is on (Handbook). Hinton agrees that it is upside down.
- **F-229** (2026-12-29, unverified, sourced) The filter is a ladder of diodes with four equal capacitors and three diodes at its top, called 18 dB an octave; a later one has five stages (Stinchcombe). Ours is the first.
  Bass-81's ladder has a half-size capacitor at the bottom and high-passes in its loop, so the two share the method and not the filter. Civolani and Fontana compared a model with a circuit simulation
  ([DAFx 2008](https://dafx.de/paper-archive/details/y9N6dG2Rw_L1-hVzFviCrw)); only the abstract was read. Evidence: `crates/synth-dsp/src/diode.rs`.
- **F-230** (2026-12-29, unverified, sourced) White pins have 2.7 k at 5 %, red ones 2 % (Hinton). A column is a weighted average of its pins, and a known modification makes it a true sum (Hinton), which is what ours does.
  The springs take 25 and 30 ms and ring up to 2 s (Handbook).
- **F-232** (2026-12-29, measured) 40 random and full matrices with random and extreme knobs stay finite and within their limits, and it is a normal synth again once the pins are out. A drone stays silent until a key, ATTACK or PLAY.
  Evidence: `plugins/gride71/src/voice/tests.rs`, `scripts/check.sh` (`gride71`).
- **F-413** (2026-12-29, measured) A VCS3's filter is consistent with Grid-71's diode ladder, and doesn't prove it. If its noise is white, 30 averaged bursts are off by 0.8 to 1.0 dB from a diode ladder and from three equal poles alike, and by 1.6 to 1.8 from two or four. If the noise is tilted, which its COLOUR knob can do,
  three poles fit best (0.4 to 0.6 dB) and two or four fit as well as the diodes. An oscillator there sweeps from 200 Hz to beyond 13 kHz roughly straight in octaves, up to 2.7 semitones flat at the ends. Nothing else can be read from the three recordings found, a VCS3's and two of a Synthi AKS, because none gives settings.
  No correction. Evidence: `notes/recordings.md` (Grid-71 and the VCS3),
  `scripts/against_recording.py noise`. Affects: F-229, any claim that it sounds like a Synthi.
- **F-236** (2026-12-29, measured) The other synths and effects are unchanged by Grid-71's shared parts and by its two parts in Frankensynth-26: 302 patches and starting sounds render the same samples as with the bundles of e5a233a (Table-82's
  as installed from main). In Frankensynth-26 its oscillator and filter are in tune, at the others' level, and change without a click. Evidence: `scripts/same_sound.py`, `plugins/frankensynth26/src/voice/tests.rs`.
- **F-237** (2026-12-29, measured) Grid-71 passes `auval -v aumu Gd71 Dpvy`. It has not been opened in Logic or MainStage, nor played from a keyboard. Evidence: `auval`.
- **F-693** (2026-12-31, measured) Grid-E71's filter plays from the parts of EMS's sheet for the VCS3's, solved together for every sample. Against ngspice, which shares no code: from rest within 0.5 % of the peak at six settings with cutoffs of 100 Hz and 1 kHz, and 5 % at one where it nearly sings along; singing, within 1 % of its level, 0.2 % of its pitch up to 1 kHz and 0.6 % at 5 kHz,
  second harmonic within 0.7 dB and third within 1.5. In both, singing begins between RESPONSE 5.6 and 5.75. At 10 kHz ours sings some 34 cents sharper than ngspice. ngspice rests within 0.4 V of the sheet's voltages, but for Q23's base, 0.7 V lower. How the knob and the column set the frequency is still a formula. Evidence: `scripts/vcs3_filter_circuit.py`, `plugins/gride71/src/filter.rs`, `notes/gride71.md`. Affects: patches and saved projects that use the filter, which sound different at the same setting.
- **F-800** (2027-01-01, measured) Grid-E71's ring modulator plays from the parts of EMS's sheet for the VCS3's. Against ngspice, which shares no code, from rest: within 0.2 % of the peak for seven pairs of sines from 0 to 8 V, and the sum within 1 %, both inputs and the third harmonics within 0.6 dB for eight pairs from 0.05 to 5 V. It keeps B out up to some 3 V, where Desk-E71's lets it through from 2 (F-674), and passes no steady voltage.
  At 0.75 V at either input the sum is 2.1 V, with the sheet's 5 kΩ level knob all the way up; the Handbook says up to 6 V peak to peak, ours gives 7.6 there. Assumed: current gains of 200 and 100, which set the loudness, trimmers where the Handbook's 50 dB are left, 6 pF at the pair's collectors, and R104, which is faded. Nobody has judged it by ear, or measured it on a real one. Evidence: `scripts/vcs3_ring_circuit.py`, `plugins/gride71/src/ring.rs`, `notes/gride71.md`. Affects: patches that turned a control voltage over with it.
- **F-801** (2027-01-01, measured) Red pins keep both oscillators within 1.5 cents over two octaves, white ones put them 5 to 120 cents off. The ring modulator's inputs are over 40 dB below its product. The filter sings within 15 cents of its dial at 5, and as its circuit does 56 cents flat at 1 kHz; against eight times the rate it is 0 to 4 cents off at 0.5 to 2.5 kHz. In a loop through the filter and the ring modulator the parts one and two times B's frequency away are within 0.33 dB of the same patch at eight times the rate;
  with those rows a step late, up to 3.5 dB off. Evidence: `plugins/gride71/src/voice/tests.rs`; [matrix.md](matrix.md#loops).
- **F-802** (2027-01-01, measured) Grid-E71's ring modulator takes 0.65 billion instructions and 0.11 to 0.16 billion cycles a second of sound at 48 kHz, about 3 % of a core, in Bell Foundry, Telegraph Office and Lost Signal; without a pin in its row it isn't run and costs nothing. Six of the 20 patches used it. Four needed only their levels set again; Vortex Swirl and Vortex Whoosh turned a control voltage over with it and do without now. All 20 play their demo phrases at −18.1 to −17.9 LUFS, and by octaves the six are within 3 dB of what they were. Nobody has judged them by ear. Evidence: `patches/gride71/`, `notes/levels.tsv`.
- **F-820** (2027-01-01, measured) The waves of Grid-E71's oscillators come from the parts of EMS's sheets for the VCS3. Against the whole oscillators in ngspice, which shares no code, at five places of SHAPE: at 262 Hz, oscillator 3 at 20 Hz, the steady voltage is within 0.05 V and the first three harmonics within 0.04; a sine of 5 kHz has its first harmonic within 4 % (0.3 dB). Moment by moment triangles are within 3 % of their height, and squares within 7 %, on their slanted edges.
  A capacitor (C66) and the time of the ramp's fall are left out: at 5 kHz oscillator 2's triangle has its first harmonic up to 0.4 dB stronger than ngspice's, and at SHAPE 5 its second at 0.03 V for 0.10.
  The waves' middles are above or below 0 V by up to 2.6 V, depending on SHAPE, the sine's too but at SHAPE 5; the service manual says that oscillators 2 and 3 aren't even about 0 V. With SHAPE to the left the triangle rises slowly, the other way than ours did, while the square is narrow as before. Assumed: gains of 200, PR17 at 3.5 kΩ and R227 padded to 18.3 kΩ, where the sine is purest and the triangle even at SHAPE 5. How knob and column set the frequency is still a formula. Nobody has judged it by ear, or measured it on a real one.
  Evidence: `scripts/vcs3_oscillator_circuit.py`, `plugins/gride71/src/oscillators.rs`, `notes/gride71.md`. Affects: patches in which an oscillator moves a frequency or a level, and those with a leaning triangle.
- **F-821** (2027-01-01, unverified, sourced) Levels, peak to peak (Handbook): oscillator 1 2 V, oscillator 2 square 2 V, triangle 1.5 V and ramp 3 V, oscillator 3 twice that, noise 3 V, ring modulator up to 6 V with its inputs 50 dB down, envelope signal and reverberation 5 V, trapezoid and joystick ±3 V and ±1.5 V; the channels open 15 dB a volt. By the circuits, with one output of a row at full level, oscillator 1's sine gives 1.8 V and its saw 2.2, oscillator 2's square 2.4, triangle 2.0 and ramp 3.7,
  oscillator 3's 4.8, 4.2 and 7.0: up to 40 % more than the Handbook. The rest is within 6 % of it, the ring modulator aside (F-800). Evidence: `plugins/gride71/src/voice/tests.rs`.
- **F-822** (2027-01-01, measured) Grid-E71's 20 patches with the circuit's waves: SHAPE, levels and the dials that an oscillator moves were set so that slopes, swings and middles stay. All play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −3.2 dBTP, and in the octaves that matter, those within 20 dB of the loudest, they are within 5 dB of what they were. Three of them take 4 to 7 % more instructions, 0.02 billion cycles a second or under 1 % of a core. Kettle Laboratory uses both of oscillator 3's waves, whose slopes now go opposite ways: it keeps the triangle's, so its square is up for some 15 % of the time and not 88, and its rhythm is another. Nobody has judged them by ear.
  Evidence: `patches/gride71/`, `notes/levels.tsv`.
- **F-826** (2027-01-01, unverified) Not sourced, so set by us: the green pin's 68 k and the share it lets through, that a held key keeps the envelope on from OFF 8, the springs' chirp, colour and level, and the meter's speed. In the filter: current gains and Early voltage, and that its response transistor shuts at 3 V, the middle of the sheet's 2.5 to 3.5. In the ring modulator and the oscillators: what F-800 and F-820 assume; in the output channels, what F-825 does. Affects: any claim that it sounds like a Synthi.
- **F-824** (2027-01-01, measured) The VCS3's noise amplifier is flat within 1 dB from 30 Hz to 16 kHz in ngspice, within 2 dB for other values of R282, which is faded, and 6 dB down at 16 kHz with its trimmer near one end. So Grid-E71's noise is white noise through the tone network from its parts, the same as in the Synthi 100, within 0.3 dB of ngspice at five places of COLOUR. Fully to the left it now falls by 40 dB from 100 Hz to 16 kHz, where our earlier formula fell by some 25.
  In the ten patches with noise COLOUR and level were moved to within 1.2 dB of the old balance from 60 Hz to 12 kHz. Not known: the junction's own loudness, so the level is still the Handbook's. Nobody has judged it by ear. Evidence: `scripts/vcs3_noise_circuit.py`, `crates/synth-dsp/src/matrix_tone.rs`, `notes/gride71.md`. Affects: patches with noise and COLOUR off the middle.
- **F-825** (2027-01-01, measured) Grid-E71's output channels play from the parts of EMS's sheet for the VCS3's. Against ngspice, which shares no code, at 1 kHz: the loudness is within 3 % at 12 places of LEVEL and of the voltage in its column, the output filter within 5 % at eight pitches and places, and the first three harmonics within 12 % of the first for tones of 2 to 8 V. Loudness goes evenly with the voltage, 3.0 times a volt, and not by the Handbook's 15 dB a volt (F-821), which would be a curve that this circuit has nothing to make with.
  A loud sound through a shut channel comes out faintly and bent, 28 mV for 2 V. Assumed: LEVEL's taper, and the transistor's 3.5 V and 1 mS, chosen so that the service manual's test tone gives its volts at LEVEL 5. Nobody has judged it by ear, or measured it on a real one. Evidence: `scripts/vcs3_channel_circuit.py`, `plugins/gride71/src/channel.rs`, `notes/gride71.md`. Affects: patches with a pin in CHANNEL LEVEL, and those that take a channel's row.
- **F-827** (2027-01-01, measured) Grid-E71's 20 patches with the circuit's noise and output channels: LEVELs moved by their loudness, the output filters to where they are nearest the old ones (0.67 for what was flat), and the six whose channels follow a voltage set by hand, with less of it. All play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −3.3 dBTP. In the octaves that matter, those within 20 dB of the loudest, 19 are within 2 dB of what they were. Glass Corridor has up to 11 dB less overtones in them: its envelope signal is turned down, so the reverberation no longer squashes it. Nobody has judged them by ear.
  Evidence: `patches/gride71/`, `notes/levels.tsv`.
- **F-828** (2027-01-01, measured) Grid-E71's envelope shaper plays from the parts of EMS's sheet for the VCS3's. Against ngspice, which shares no code: the loudness is within 2 % of it, or 0.002, at 11 heights of the envelope, 20 Hz within 0.03 of 1 kHz, and the first three harmonics within 8 % of the first plus 0.01 V, for tones of 4 and 8 V. Loudness goes evenly with the trapezoid's volts, where our formula went by 60 dB; the trapezoid's row goes from +2.8 to −3.05 V; 0.255 V behind a pin doubles the decay's speed or halves it, where we had 0.4.
  Started by a key or the button it stays on 1.8 to 2.0 times as long as when it starts itself, and the service manual says 5 s for 2.5; ours is twice as long. With the sheet's 12 kΩ at R148 and our Q45 it doesn't start itself again, so the simulation has 18, the most the manual allows. The four times are still formulas that follow each other. Assumed: 1.5 mS for Q48, 6.7 V for Q40's breakdown, gains of 200. Nobody has judged it by ear, or measured it on a real one.
  Evidence: `scripts/vcs3_shaper_circuit.py`, `plugins/gride71/src/shaper.rs`, `crates/synth-dsp/src/trapezoid.rs`, `notes/gride71.md`. Affects: every patch with an envelope, or a pin in ENVELOPE DECAY.
- **F-829** (2027-01-01, estimate) By the parts of EMS's sheet for the VCS3's reverberation, simulated in ngspice, one transistor turns the springs up and cancels the dry sound: from MIX 2 to 6.2, 0.61 of the way for a volt, with the springs 26 dB down when it is shut and the dry sound 2.4 times as loud as it goes in. Ours went from 2 to 10 and 0.25 for a volt. By the sheet's polarity a positive voltage would make it drier, against the service manual's −2 V for none and +2 V for all of it, which we keep. Assumed: that the transistor is chosen so that the dry sound is just gone when it is open. Nobody has judged it by ear.
  Evidence: `plugins/gride71/src/voice.rs` (`DRY`, `LEFT`, `OPENS`), `scripts/vcs3_reverb_circuit.py`, `notes/gride71.md`. Affects: patches with the reverberation.
- **F-696** (2026-12-31, measured) Grid-E71 takes 10 % of one core of an M5 Pro with its four starting pins at 48 kHz, where it took 4.4 % with the formula for its filter (three runs of 3 s of each). In a browser it takes 12 %. Evidence: `scripts/auhost.m` (`run`), `web/cost.mjs`.
- **F-697** (2026-12-31, measured) A pair whose current is a mean over the sample (F-664) must not take its base currents as a mean: Grid-E71's filter then sang sharp high up. Taken at the sample's end alone they make high notes lock to whole samples: 5,000 and 5,040 Hz played the same. Both are gone with an ordinary pair for the base currents and a mean over a straight line of what drives the bases, not of their own voltage
  (`Circuit::switched`, `ohms`). Evidence: `it_sings_as_its_circuit` in `plugins/gride71/src/filter.rs`, `the_mean_is_a_mean` in `crates/synth-dsp/src/solver/curve.rs`. Affects: Desk-E71's filters 1 to 4, which sing 0.6 % sharper than ngspice at 5 kHz, where it was 1.3 % (F-660).
- **F-698** (2026-12-31, measured) 14 of Grid-E71's 20 patches use the filter. RESPONSE was moved to where its peak stands as far above the pass band as before, LEVEL to as many volts, and all 20 play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −2.9 dBTP. Night Watchman, whose filter sings, has more overtones, as the circuit does. Nobody has judged them by ear, and none was compared with a record. Evidence: `patches/gride71/`, `notes/levels.tsv`.
- **F-699** (2026-12-31, estimate) By that circuit in ngspice, with the cutoff at 1 kHz, the pass band goes from 21 dB at RESPONSE 0 to 7.7 dB at 5.5, and the gain at the cutoff from 7.9 to 20.9 dB. Full singing is 0.59 V RMS. R288 gives the ladder about 1.3 µA of its own, so a filter trimmed at 262 Hz sings about 130 cents sharp at 100 Hz. (Our copy of the circuit is 480 cents sharp at 33 Hz.) Evidence: `scripts/vcs3_filter_circuit.py`, `notes/gride71.md`.
- **F-700** (2026-12-31, estimate, sourced) C31, from the control node of the VCS3's filter to 0 V, slows its frequency: with 10 µF and some 900 ohms, by a pole at 18 Hz. The value is faded on the sheet; [Yves Usson](https://electro-music.org/forum/topic-24482.html) names 10 µF for this place and has seen a second drawing with the capacitor elsewhere, and [PIN Electronics](https://pinelectronics.com/2012/12/19/slewunslew-filter-mod/)
  describes a switch that takes C31 out, so that the filter follows fast voltages. Grid-E71 now has it. Which units had it isn't known. Evidence: `FILTER_SLEW_HZ` in `plugins/gride71/src/voice.rs`. Affects: patches that move the filter with a tone or a quick envelope.
- **F-1470** (2027-01-01, sourced) EMS's service manual for the VCS3 and Synthi A has each circuit twice: redrawn sheets beside the tests (PDF pages 43 to 61) and older, clean ones at its end (67 to 76). The article on the original (`learn/gride71`) is typed from both, 12 drawings with 407 parts. Where they differ it says so on the part: R225 15 or 12 kΩ, C37 100 or 80 µF, D31 or a wire, oscillator 2's triangle and square on one row or two. Evidence: `learn/gride71/circuits.js`.
- **F-1471** (2027-01-01, calculated) The article's solver and ngspice agree on the same parts: filter −43 dB, ring modulator −80, shaper −40, channel −41, reverberation −45, noise amplifier −101, the singing filter's pitch 0.4 cents, oscillators 0.3, 3.2 and 0.3 cents and 2 mV, the envelope's round 0.1 % and 3 mV. Against the manual's tests: oscillator 1 at 8 on the dial 2,111 Hz for 2,088; singing from RESPONSE 4.9 ("above 5"), 1.84 V for 1.5; longest ON 2.6 s for 2.5 and 4.3 after the button for about 5; channel 1.0 V for "around 1", with a sawtooth as in the test, shut 2.6 mV for at most 5, loudspeaker line 1.74 V for 1.8; twelve voltages of the filter's sheet within 0.36 V.
  Assumed: current gains of 200, the field-effect transistors' currents, the voltages at which Q40, Q63 and Q106 break through. Evidence: `node learn/checks/against_ngspice.mjs gride71`, `learn/gride71/claims.json`.
- **F-1472** (2027-01-01, sourced) The noise generator's R282 is legible on both sheets as 1 kΩ, its trimmer PR22 as 10 kΩ, and the LEVEL knob VR26 as 5 kΩ. `scripts/vcs3_noise_circuit.py` has 4.7 kΩ for R282 as the faded value, tried 1 kΩ too, and loads the tone network with 10 kΩ. By F-824 R282 changes the amplifier by at most 2 dB up to 16 kHz; the 5 kΩ load lowers 1 kHz by 1.2 to 1.4 dB, and 100 Hz and 8 kHz move against it by at most 1.2 dB, whatever COLOUR is at. That is small beside COLOUR's own 16 to 24 dB. Evidence: manual, PDF pages 61 and 67. Affects: F-824; `crates/synth-dsp/src/matrix_tone.rs` as Grid-E71 uses it.
- **F-1473** (2027-01-01, calculated) With 3 mA at 3 V for Q26 the filter of the drawings begins to sing at RESPONSE 4.9; Grid-E71's takes 4.5 mA and begins between 5.6 and 5.75 (F-693). The manual's test wants it silent up to 5 and singing above (PDF page 50), and Hinton's test says the same. The same drawing with 4.5 mA begins at 5.5, which fits the test better. A distributor's table for the 2N5163 (https://www.americanmicrosemi.com/product/2n5163/) allows at most 500 Ω when fully on, and a transistor that closes at 3 V is exactly there with 3 mA, so a typical one carries more. The closing voltage, the transistors' gains and R89 and R90 move the begin of singing as much, so the current isn't settled. Grid-E71 needs no change for it. Evidence: `learn/gride71/claims.json` (`sings.begins`), `fet` in `plugins/gride71/src/filter.rs`. Affects: F-693; patches with RESPONSE near 5.
- **F-1474** (2027-01-01, unverified) The mix of the reverberation: by EMS's specifications −2 V in column M make it dry and +2 V make it all springs (PDF page 39); by the sheet a lower voltage opens Q10 and brings the springs (page 45). Two things speak for the specifications: the knob's arrow on the sheet points to +12 V, and the manual's test wants more reverberation as MIX is turned up (page 46). The article draws the sheet, with the knob turned round; Grid-E71 keeps the specifications (F-829). Nobody has tried it on a real one.
- **F-1475** (2027-01-01, calculated) Three more places where print and test disagree. Oscillator 2's R225 and R227 are 15 and 27 kΩ on the newer sheet, whose margin notes that R227 was 15, and 12 and 15 kΩ on the older one. At SHAPE 5, where the test wants an even wave, the newer pair holds the square up for 91 % of the time and the older for 48. The article has 15 and 18.3 kΩ: 55 %. The output amplifier's + input is drawn at −9 V, its own supply. The 1.8 V of the test take −7.8 V there with 100 kΩ for R47 and −7.2 V with 150. The newer sheet of oscillator 1 has a wire for D31, which would make a diode of Q68; those of oscillators 2 and 3 have neither. Evidence: `learn/gride71/claims.json`, manual, PDF pages 43, 44, 55, 57 to 60, 69 and 70.
- **F-1476** (2027-01-01, calculated) Near the right end of SHAPE the amplifier before oscillator 2's fold runs out of current, and C66 then helps its input along: it jumps, as fast as the transistors' own capacitance lets it. A solver without any finds no answer there. The article gives Q83's base 10 pF; the numbers elsewhere move by less than 0.2 %. Evidence: `oscillator` in `learn/gride71/bench.js`; `node learn/checks/figures.mjs gride71`. Affects: any simulation of this oscillator with C66 in it.
- **F-1477** (2027-01-01, unverified) When the Synthi A came out in 1971: Wikipedia says May, without a source. Frances Morgan's thesis (page 131) cites an article in Record World, dated October 1971 in her text and 2 February in her note; the magazine hasn't been seen. On Won't Get Fooled Again the VCS3's filter gates a Lowrey organ, by Townshend's own statement; whether Baba O'Riley's organ went through it too, the same statement leaves unclear. Evidence: `learn/gride71/references.json`.
- **F-1478** (2027-01-01, sourced) The output channel's C16 and C19 are 16 µF on both sheets, where `scripts/vcs3_channel_circuit.py` has 22 from the board's picture. R47 has both 100 and 150 kΩ written at it on the newer sheet; the article takes 100, the script 150. Evidence: manual, PDF pages 43 and 76. 150 is likelier with the 741: R70, its twin, has only that one on page 43, and the 100 belong to the older sheet's amplifier. Affects: F-825, by little: 22 µF instead of 16 change 30 Hz by less than 0.1 dB, and R47 changes the resting voltage but not the loudness.

### Desk-E71 (based on the EMS Synthi 100)

Sources:

- *Specification*: EMS, Synthi 100 brochure and specification, 1971 ([scan](https://whitefiles.org/rwz/zxe/1971_synthi_100.pdf)); also in the
  [heritage nomination of the University of Melbourne's](https://portal.engineersaustralia.org.au/system/files/engineering-heritage-australia/nomination-title/Synthi%20100.Nomination.V7.27%20May%202016_0.pdf).
- *Manual*: the operating manual and the patch sheet of a restored unit, by Matthew Jefferies ([Pete Townshend Synth Collection](https://www.petetownshendsynthcollection.co.uk/ems-synthi/)).
- *Product list*: [EMS](https://emssynthesisers.co.uk/emsprods.html). *Hinton*, *Stinchcombe* and the Synthi A's *Handbook*: as for Grid-71.
- *Drawings*: EMS's circuit and wiring drawings for the Synthi 100, 63 pages, from the BBC Radiophonic Workshop's papers ([scan](https://whitefiles.org/rwz/zxe/1977_synthi_100_sch.pdf)). Cited as drawing number and page of the scan.

- **F-535** (2026-12-30, unverified, sourced) The Drawings give the circuits of most of the Synthi 100's modules, with the values of their parts. They are of about 1973, each with its issue, beside a calibration sheet of serial number 3019 (page 10); their
  modules, numbers and ranges are those of the Specification of 1971, which F-345 lists, except for F-539. For each module:

  | Module | Drawing (page) | Ours, or settled by a trimmer |
  |---|---|---|
  | 12 oscillators | 32/06 issue G (18, 19), 32/17 (30) | the exact middle of the sine and the triangle; F-538 for sync |
  | 2 noises, random voltages | 32/07 (20), 32/08 (21) | how the random times are spread |
  | 4 low-pass filters | none: 32/00 sheet 1 is missing | the Synthi A's diode ladder (Stinchcombe). The pitch converter (32/09) has a ladder of the same form, which supports that and doesn't prove it |
  | 4 high-pass filters | 32/01 issue J (13) | F-670 |
  | Octave bank | 32/05 (17) | nothing that is known to matter |
  | 3 envelopes | 32/02 (14), 32/03 (15) | nothing: they agree with the four times and 60 dB built before |
  | 3 ring modulators | 32/00/2 issue C (12) | how much of the inputs leaks, from the Specification |
  | 2 reverberations | drive 32/04 (16), its controls 31/12 (41) | the springs' chirp and colour, the drive's overload, the second pair's slightly longer times |
  | 3 slew limiters, 2 followers, pitch to voltage | 32/12 (25), 32/10 (23), 32/09 issue H (22) | the pitch converter's zero at middle C and not at 320 Hz |
  | 8 output channels | 32/13 (26), 32/14 (27), 32/15 (28) | the level knobs' law; the curve at overload |
  | 2 joysticks, 2 keyboards | 32/11 (24), 32/18 (31) | how one MIDI keyboard is shared; the original's second voltage swings both ways and comes about 24 ms late |
  | Sequencer | only its power supply and its wiring (36 to 56, 63); no logic, no converters | the song's clock and the clock's scale |
  | Matrices | wiring 31/06 to 31/28 (36 to 56) | the green pin's fifth |

  Evidence: `plugins/deske71/src/circuits.rs`, `crates/synth-dsp/src/folded.rs`, `notes/deske71.md` (Circuits). Affects: any claim that it sounds like a Synthi 100.
  Its row on the low-pass filters is superseded by F-547 (2026-12-30): the filter board's layout was found, and it has that ladder's parts; and by F-548 (2026-12-30): the circuit was put together.
- **F-536** (2026-12-30, measured) What the drawings changed in Desk-E71, from single modules played through the build before and after. An octave-bank band falls 15 to 17 dB in the first octave instead of 7. The high-pass filters are 13 dB below their pass band
  an octave under the corner and 36 dB three octaves under it, instead of 16 and 48, and have no peak at RESPONSE 4.5, where there were 19 dB. The sine loses 4 dB with SHAPE at 7.5 and 17 dB at 10; the triangle gains 6 dB. The tones lose 36 to 39 dB at 16 kHz on
  the far left instead of 23. The ring modulators' third harmonic of A at 0.4 V is 30 dB below the sum instead of 45. A channel passes a sine 1 dB louder in its middle. Evidence: `notes/deske71.md` (Circuits), `plugins/deske71/src/circuits/tests.rs`, `plugins/deske71/src/voice/tests.rs`.
  Its numbers for the sine and the triangle are superseded by F-678 (2026-12-31): −5 and −20 dB, and 7 dB.
- **F-538** (2026-12-30, measured) On drawing 32/06 a volt at the sync input moves the top of the ramp by 6 to 7 % and never its bottom, so the oscillator is pulled into step from about 6 % of a cycle below a multiple to 5 % above it and isn't started again. With the
  1 µF of oscillators 10 to 12 the solved circuit moves the bottom as well, so they wouldn't lock, while the Specification says that all twelve can run at multiples of each other. Desk-E71 follows the Specification and treats all twelve alike.
  Evidence: `crates/synth-dsp/src/folded.rs` (tests). Affects: patches with a pin in a sync column.
- **F-539** (2026-12-30, unverified, sourced) Drawn, and left as they were in Desk-E71: the level knobs' law of about 6 dB a division; oscillators 10 to 12 at 1.6 Hz with the dial at 5 (calibration sheet) against 16 Hz by the Specification; the pitch converter's zero; the
  sequencer clock's scale; the keyboards' second voltage; the reverberation drive's overload. Each would move saved patches, make playing late, or needs a part that isn't given. Evidence: `notes/deske71.md` (Circuits).
- **F-540** (2026-12-30, measured) Only Desk-E71 changed with the new circuits: 487 renders of the other synths and effects are the same to the last bit, and all 21 of Desk-E71 differ. Its parameters are the same 242, with the same names, ranges and defaults. Evidence: `scripts/same_sound.py`, `scripts/parameters.sh`.
- **F-542** (2026-12-30, measured) What folds back in Desk-E71 is 73 dB below a ramp or a square at 523 Hz, 63 dB at 2.1 kHz and 60 dB at 4.2 kHz; 67, 58 and 59 dB for one that another holds in step; at least 95 dB for a triangle.
  Evidence: `cargo test --release -p deske71 folds -- --ignored --nocapture`.
  Its number for the triangle is superseded by F-678 (2026-12-31): 92 dB at 2.1 kHz and 84 dB at 4.2 kHz.
- **F-346** (2026-12-29, unverified, sourced) The Synthi 100 has two envelope followers and three slew limiters, not one of each as EMS's product list suggests, and also a random voltage generator, two joysticks, eight output channels, an
  oscilloscope and a frequency meter (Specification, Manual).
- **F-347** (2026-12-29, measured) The figures of F-345 hold in the engine: ranges and dials, volts, the envelope's times and 60 dB, 0.5 V for 6 dB, ring modulator inputs 60 dB down, bands, springs. The low-pass filters sing within 32 cents of their dial from 100 Hz to
  2 kHz and are 56 cents sharp at 6 kHz. Evidence: `plugins/deske71/src/voice/tests.rs`, `plugins/deske71/src/settings.rs`.
  Its sentence on the low-pass filters is superseded by F-550 (2026-12-30): they have another circuit.
- **F-351** (2026-12-29, measured) 600 pins and 256 events come back unchanged from a host's saved project of 34 kB. Letters typed quickly into the search all arrive; at first every other one went to the host, because egui takes the focus from an item it doesn't draw.
  Evidence: `scripts/auhost.m` (`save`, `load`, `type`).
- **F-358** (2026-12-29, measured) With its window open and Long Playing playing, Desk-71 takes 16 to 19 % of one core of an M5 Pro, engine included, beside 14 to 17 % for Grid-71 with Walking Machine. It took 35 % while every movement of a meter drew
  the page again at up to 60 times a second. One reading of 27 % came while the computer was busy with other work. Evidence: `EVERY` in `crates/synth-panel/src/studio.rs`; processor time of the app over 6 s.
- **F-359** (2026-12-29, measured) No other synth or effect changed with Desk-71: 397 sounds are the same to the last bit as before it. Evidence: `scripts/same_sound.py`.
- **F-382** (2026-12-29, negative) No recording of single sounds of a Synthi 100 was found, free or sold, so Desk-71 stays uncompared. Evidence: `notes/recordings.md`. Affects: any claim that it sounds like a Synthi 100.
- **F-545** (2026-12-30, estimate, sourced) The Synthi 100's reverbs are two separate, identical short spring tanks, side by side on a tray under the card racks, each with its transducers' solder tags at the two ends of one long side. Seen in a photograph of the one in the Pete Townshend collection
  at the University of West London ("EMS Synthi 100 Repair Part 1 – Diagnosis", Really Nice Audio, youtube.com/watch?v=qWv8j3q0tFE, from about 0:20). Against the 19-inch rack above, a tank's flange is 22 cm long if it is level with the rack's front and at most 35 cm if it is as deep as the panel behind,
  which fits the common 9¼-inch tank and not the 17-inch one. No maker or type number can be read, so its response is still unknown. Affects: F-553.
- **F-547** (2026-12-30, unverified, sourced) The Synthi 100's low-pass filter has the parts of the diode ladder that Desk-E71 already has: two columns of seven diodes (D10 to D23, 1N4148) and four equal capacitors (C33 to C36, 100 nF), placed beside the lower four.
  EMS's layout of the board, drawing 33/00 of 14.4.71, gives the parts and is shown at 9:28 to 9:35 of "Fixing a Real EMS SYNTHI 100!!" (Hack Modular, youtube.com/watch?v=sIZ5wX58E2M); the board itself, with the same diodes and capacitors, is at 19:28 to 19:38.
  The numbers and most values that can be compared are those of the Synthi A's circuit ([a fragment](https://www.keithrobertmurray.com/img/synthi-a-rebuild/synthi-a-filter-schematic.jpg)), which has three diodes in a row at the top; its C37 is 100 µF against 80. The layout shows no wiring: that the ladder is connected alike is read from the numbers,
  and the law of RESPONSE, the level at which the input bends and the output stage are still ours. Affects: F-535, any claim about the low-pass filters.
  Its last sentence is superseded by F-548 (2026-12-30): the VCS3's sheet gives the connections, and all three now follow from the parts.
- **F-548** (2026-12-30, estimate, sourced) The Synthi 100's low-pass filter can be put together without its own sheet: EMS's sheet for the VCS3's filter (page 6 of [YuSynth's scan](http://yusynth.net/VCS3/EMS-VCS3-schema.pdf)) has the connections and the same part numbers as layout 33/00 (F-547), which
  has the Synthi 100's values. Solved with the VCS3's values, the circuit comes within 0.6 V of all voltages printed on that sheet, most within 0.35 V. Four things are assumed: that the Synthi 100 is connected as the VCS3; that its trimmer PR12, 100 kΩ, sits where the VCS3 has a fixed 10 kΩ, since without
  that coupling the amplifier's gain is about 6 and the filter couldn't sing; that PR12 stands at 2 kΩ, where singing is as pure as the Specification's 3 %; and that the response transistor, a 2N5461, shuts at 3 V, the middle of the 2.5 to 3.5 noted beside it on the VCS3's sheet, and has 333 Ω when open. The sheet itself (32/00 sheet 1) would settle the first three.
  Evidence: `plugins/deske71/src/circuits/low_pass.rs`. Affects: F-535, F-547, any claim about the low-pass filters.
- **F-701** (2026-12-31, measured) Desk-E71's filters 1 to 4 play from their parts, solved together for every sample. Against ngspice, which shares no code, from rest: within 1 % of the peak at seven settings with cutoffs of 100 Hz and 1 kHz, and singing with RESPONSE at 10, at 100 Hz, 1 kHz and 5 kHz, within 3 % of its level, 0.2 % of its pitch up
  to 1 kHz and 0.6 % at 5 kHz, harmonics within 1.5 dB. With nothing played, a sweep from 20 Hz to 1 kHz in 20 ms gives a thump of about 0.7 V in both. In the engine at 48 kHz they sing 0, 1 and 4 cents above the same patch at eight times the rate at 0.3, 1 and 3 kHz. One late step moves a filter that just sings, with a high-pass filter's output added to its input, by −3, −10 and −30 cents there,
  against the same. What F-548 assumes, this assumes too, and an Early voltage of 100 V. Evidence: `scripts/synthi_lowpass_circuit.py`, `plugins/deske71/src/circuits/tests.rs`, `one_late_step_costs_little_in_a_loop` in `plugins/deske71/src/voice/tests.rs`. Affects: `notes/deske71.md`, patches with loops.
- **F-830** (2027-01-01, measured) Desk-E71's low-pass filters swing by themselves at very low cutoffs with RESPONSE at 0: with the cutoff at 16 Hz and below, not at 18 and above, at 9 Hz and 5 Hz with the cutoff at 16 and 12. ngspice, which shares no code, does the same with these parts: a push of 0.2 mV on one of the ladder's capacitors grows at 18 Hz and below and dies away at 20 and above. So it is the circuit's, as far as the amplifier's values that we assume are right. Grid-E71's filter doesn't with its dial at 0, 1 or 3.
  Evidence: the plug-in played for 12 s with nothing at the filter's input; `net` of `scripts/synthi_lowpass_circuit.py` for 2 s with one push. Affects: Desk-E71 with a filter's FREQUENCY below 1.5.
- **F-661** (2026-12-31, estimate) By that circuit in ngspice, the lower half of RESPONSE does a little: with the cutoff at 1 kHz, the pass band goes from 9.3 dB at 0 to 5.9 dB at 4.5, and the gain at the cutoff from 3.8 to 6.5 dB. The gate of the response transistor conducts there, to its drain as well as to its source; F-549's calculation had left out the drain's side. From about 4.5 the pass band
  sinks, to 1.1 dB at 5.5; singing begins at about 5.6 (5.4 to 5.9, by F-549's calculation, for a transistor that shuts anywhere from 1.5 to 5 V) and is full by 6.5. It sings 44 cents higher against its dial at 100 Hz than at 1 kHz and 7 % quieter, because the amplifier's base currents weigh more there. Driven with 8 V, the output stops at −8.1 and +8.5 V.
  Evidence: `scripts/synthi_lowpass_circuit.py`. Affects: patches with filters 1 to 4; Grid-E71's filter, whose RESPONSE is still the earlier law.
- **F-663** (2026-12-31, measured) With the solved filters, Desk-E71's 20 patches had moved by up to 1.3 dB. 12 were levelled again: all play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −1.8 dBTP. RESPONSE stands where F-552 put it. Nobody has judged them by ear. Evidence: `notes/levels.tsv`, `scripts/levels.py`.
- **F-664** (2026-12-31, measured) A pair that turns over within a sample, solved only at each sample's end, puts a wrong charge on its capacitor: 26 % off for a square of 2.3 kHz at 96,000 samples a second. With the mean of its current over the sample (`Circuit::switched`) it is 0.05 % off. Evidence: `a_switched_pair_turns_over_between_samples` in
  `crates/synth-dsp/src/steps/tests.rs`. Affects: circuits with a comparator, such as Drum-R80's cow bell.
- **F-670** (2026-12-31, measured) Desk-E71's filters 5 to 8 play from the parts of drawing 32/01, solved together for every sample. Against ngspice, which shares no code but the same picture of an op-amp, from rest: within 0.2 % of the peak at six settings with cutoffs of 100 Hz and 1 kHz, 1 % at 5 kHz, and 0.05 dB for the open pass band up to 20 kHz. Singing, with RESPONSE from 5.2 to 10
  and dials from 100 Hz to 10 kHz, they are within 1.5 % of its level, 0.15 % of its pitch and 2 dB of its second and third harmonics; at 15 kHz within 0.5 % of its pitch. The formula before was within a few tenths of a decibel of the same circuit with cutoffs up to 1 kHz. Assumed: the damping transistor shuts at 1 V, the least its maker allows, singing starts at the middle of RESPONSE,
  where a trimmer would put it, and the followers carry 6 mA and shut at 2.75 V. Nobody has judged it by ear. Evidence: `scripts/synthi_highpass_circuit.py`, `plugins/deske71/src/circuits/tests.rs`. Affects: patches that whistle.
- **F-672** (2026-12-31, measured) An output stage's limit made of a diode to each supply left 25 % of the samples of loud noise unsolved in Desk-E71's high-pass filter: below the limit the diode says nothing, and just past it everything. With a limit that begins 2 % before it and is whole at it (`Circuit::limited`), and shorter steps for a pair in late rounds, none was left out of 100,000 at each of 88.2, 96 and 384 kHz, with
  the knobs in steps or with a new frequency at every sample. 161 renders of eight other synths and effects that use the solver stayed the same to the last bit. Evidence: `nothing_is_missed` in `plugins/deske71/src/circuits/high_pass.rs`, `crates/synth-dsp/src/solver/curve.rs`. Affects: circuits with op-amps.
- **F-673** (2026-12-31, measured) An op-amp's capacitor has to go by the trapezoidal rule although it settles far within a sample. By the backward Euler rule (`Circuit::emptied`) Desk-E71's high-pass filter lost 0.2 dB at 10 kHz and 0.8 dB at 20 kHz at 96,000 samples a second, where ngspice loses 0.01 and 0.05, and singing just past the start at 20 kHz it was at a third of its level. Against the same circuit
  at sixteen times the rate, forty sines of 2 to 5 V together are 8 to 13 dB closer with a cutoff of 100 Hz or 1 kHz, and no worse at 5 kHz. It takes about a third more time, and 70 % more with loud noise. Evidence: `the_high_pass_filter_is_its_circuit`; the comparison of rates was a one-off. Affects: every circuit with an op-amp in it.
- **F-674** (2026-12-31, measured) Desk-E71's ring modulators play from the parts of drawing 32/00/2. Against ngspice, which shares no code, from rest: within 0.2 % of the peak for seven pairs of sines from 0 to 8 V, and the sum within 1 %, both inputs and the third harmonics within 0.5 dB for seven pairs from 0.05 to 5 V. What is left of an input is about 60 dB below that input up to 1.6 V. Past some 2 V at B its pair
  saturates and B comes out itself: with 3 V at both, 15 dB below the sum, with 0.05 V at A, 10 dB above it. The formula before stayed balanced at any level. How loud B is past 2 V is an estimate, to some 10 dB: it moves by −10 to +8 dB at 2.5 V for reverse current gains from 20 to 0.1 instead of the 2 assumed, and the chip's substrate is left out. The sum is within 0.15 dB of the formula's up to 1.6 V, turned over. Also assumed: current gains of 200 and 100, which set only the loudness, 6 pF at the pair's collectors, 10 kΩ behind the output, and trimmers set for the specification's 60 dB. Nobody has judged it by ear, or measured it on a real one. Evidence: `scripts/synthi_ring_circuit.py`,
  `plugins/deske71/src/circuits/tests.rs`. Affects: patches with loud sounds at a ring modulator's B; Grid-E71's, which is still a formula.
- **F-675** (2026-12-31, measured) Two nodes of that circuit hang on transistors alone, and with loud noise all of those shut at once. 31 % of the samples were missed with noise of 15 V at both inputs, and none with the chips' own few picofarads there and `Steps::opens_at`; with 5 V a quarter as many samples go the slow way. Against the same circuit at sixteen times the rate, forty sines of up to 5 V at
  each input together are 57 to 87 dB below the sound. Evidence: `nothing_is_missed` in `plugins/deske71/src/circuits/ring.rs`; the comparison of rates was a one-off. Affects: chips made of long-tailed pairs, one on another.
- **F-676** (2026-12-31, measured) Desk-E71's engine takes 0.5 % of one core of an M5 Pro at 48 kHz without pins, 4.8 % with the ten it starts with, 32 % with a pin in every column, so that all modules run, and 36 % with all 5,488. A ring modulator alone takes 1.5 % at rest, 3 % with sines of 1 V, 4.5 % with 5 V, 8 % with the noise generators at both inputs, and 27 and 63 % with noise of 5 and 15 V there; at a host's 192 kHz about four times as much, so that noise of 15 V can't be played there; a high-pass filter about 1.7 % at rest, 3 to 4 % with a sine or singing at 1 kHz,
  5.6 % singing at 10 kHz, 7 to 8 % with noise of 2 to 5 V and 19 % with noise of 15 V, the most a column holds; a low-pass filter about 4 %. With the filters and ring modulators solved, Desk-E71's 20 patches play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −2.5 dBTP; since F-663 only Time Room had to be levelled again. Evidence: `notes/levels.tsv`, `cargo test --release -p deske71 cost -- --ignored --nocapture`, the same with `what_a_high_pass` and `what_a_ring`.
- **F-678** (2026-12-31, measured) Desk-E71's sine and triangle come from the parts of drawing 32/06, solved once for 65 places of SHAPE and kept in a table. Against ngspice, which shares no code, 24 moments of a cycle at nine places of SHAPE are within 1.1 % of the wave's height with SHAPE in the middle, the sine at 1 kHz and the triangle at 100 Hz, also with the ramp held back until it is
  1.3 times as high. The formulas before were close: the sine's first harmonic changes by at most 1.5 dB, but 3 at SHAPE 0, and the triangle's height by at most 7 %. New are that left and right of the middle differ, a second harmonic 41 dB under a sine in the middle, C52, which takes 0.7 dB at 8 kHz, and a steady voltage of a triangle leaned to the right, −0.67 of half its height at SHAPE 10. What folds back is
  92 dB below a triangle at 2.1 kHz and 84 dB at 4.2 kHz, instead of the 95 in F-542. Assumed: the resistors chosen for each oscillator (22 kΩ and 18 kΩ, the usual values that make the waves most even), current gains of 200, and usual small silicon diodes for the HS1395; with ones that conduct more suddenly, a sine's third harmonic is 30 dB down instead of 36. Not in it: what two capacitors of 50 µF do below 10 Hz.
  Nobody has judged it by ear, or measured it on a real one. Evidence: `scripts/synthi_shapes_circuit.py`, `the_waves_are_their_circuits` and `little_of_the_waves_folds_back` in `plugins/deske71/src/circuits/tests.rs`. Affects: every patch with an oscillator, and those with a leaned triangle as a voltage.
- **F-679** (2026-12-31, measured) In a simulation of that sine a capacitor of 50 µF needs 4 s to settle, as it charges through 22 and 15 kΩ. After 1.5 s the sine's second harmonic seemed 52 dB down with 27 kΩ, and is less than 40; the value that really makes it most even is 22 kΩ. Evidence: `scripts/synthi_shapes_circuit.py` (`SETTLED`). Affects: any simulation of a circuit with large capacitors.
- **F-553** (2026-12-30, measured) Desk-E71's springs reach the Specification's "useful frequency range" of 30 Hz to 12 kHz (Drawings, page 6): against 1 kHz they are 2 dB down at 32 Hz, 2 dB at 4 kHz, 4 dB at 8 kHz and 7 dB at 12 kHz. Chosen because the Specification is the only evidence; nobody has compared them by ear.
  It doesn't say how many decibels "useful" allows, nor whether the chirps reach that high, and the spring unit isn't known (F-545). Grid-E71 and Wire-Om75 keep the darker springs, the same to the last bit. Evidence: `Springs::reaching` in `crates/synth-dsp/src/springs.rs`, `plugins/deske71/src/voice.rs` (`REACH_HZ`).
  Affects: any claim that the reverberation sounds like a Synthi 100's.
- **F-1480** (2027-01-01, sourced) The article on the Synthi 100 (`learn/deske71`) is typed from EMS's scan of 63 pages: 12 drawings with 334 parts, those that differ from the VCS3's or do something that it can't. Missing from the scan are the low-pass filters' sheet (32/00 sheet 1) and the sequencer's logic and converters (34/41 to 34/49). The article names what else it leaves out. Evidence: `learn/deske71/circuits.js`.
- **F-1481** (2027-01-01, calculated) The article's solver and ngspice agree on the same parts: pitches within 2 cents, the voltages of the circuits that swing by themselves within 10 mV, the other outputs 50 to 139 dB below the sound. Against EMS's figures: 0.499 V for an octave (0.5); oscillators 12 to 10,100 Hz (10 to about 10,000) and 0.05 to 52 Hz (0.1 to 50); the follower 0.94 V for 6 dB (1); a level 2.3 dB for a volt of the knob (2.5) and, with the knob at 5, 14 dB for one at the card's input where the sound is soft, 5 dB near the top (14 by the note on 32/15, 12 by the Specification for the output channels). Through a pin's 10 kΩ it is 6.4 and 4.2 dB. Where it flattens depends on PR4, whose value isn't printed (we took 220 kΩ). Random voltages ±2.3 V (±2.5); shortest envelope 1.1 ms (2). The pitches at 5, the longest envelope of 20 s, the longest wait of 10 s between random voltages and where the filter begins to sing are set by trimmers and prove nothing. Evidence: `learn/deske71/claims.json`, `node learn/checks/against_ngspice.mjs deske71`.
- **F-1482** (2027-01-01, calculated) The envelope's R45 is printed as 68 kΩ (drawing 32/02, PDF page 14). Then a key has to bring 10.5 V to start it, more than any source of the machine gives; with 680 Ω 0.98 V. With 6.8 kΩ it takes 5.6 V, still more than the keyboard's ±2.5 V, so 680 Ω is very likely right, and the article takes 68 kΩ for a slip of the pen. The Specification's start "above zero" (page 6) fits neither exactly. Where Desk-E71's envelopes start is F-1492. Evidence: `starts` and `printed` in `learn/deske71/claims.json`.
- **F-1483** (2027-01-01, estimate) The octave filter bank's sheet (32/05, PDF page 17) joins the mixing line of the bands of 63, 250, 1,000 and 4,000 Hz to 0 V at A18, which would silence them. The notes on the sheet explain it: R78 was added on 5 August 1971 and the op-amp for the turned bands (A19) on 3 December 1971, so the joint seems to be left from before. The article leaves it out. With it out, neighbouring bands add up between their middles: +6.1 dB at 707 Hz, where two bands that weren't turned against each other would give −7.8 dB. Evidence: `between` in `learn/deske71/claims.json`. Affects: F-536.
- **F-1484** (2027-01-01, calculated) Oscillators 10 to 12 don't fall into step in the drawing, as F-538 found on another solver: with 1 µF a volt at SYNC moves the bottom of the ramp too, and 1.5 to 3.3 Hz at 1.6 Hz pull nothing. The Specification (page 5) and the data sheet of 1977 say that all oscillators can. Oscillators 1 to 9, at 320 Hz, follow a sine of 1 V that comes through a pin (10 kΩ) from 307 to 335 Hz, and also from 612 to 671 Hz (twice) and 919 to 1,006 Hz (three times), at a half and a third of it. A sine at half the pitch doesn't pull them; a sawtooth at 162 Hz does. Desk-E71 keeps to the Specification. Evidence: `sync`, `steplow`, `stephigh`, `doublelow`, `triplelow`, `halfsine` in `learn/deske71/claims.json`. Affects: F-538.
- **F-1485** (2027-01-01, estimate) The random voltages of drawing 32/08 (PDF page 21) are probably not independent of the last choice nor of each other, where Desk-E71's are, and where the Specification (page 5) says "uncorrelated in level". Each is the place where a small oscillator, pushed on by noise, stands when the clock's stroke ends. With 1 V of noise it goes round in 0.47 ms, and a stroke lasts 0.32 ms, so it makes about 0.64 of a round for each choice. One noise pushes the wheels of both voltages during the same stroke, and both have the same parts: with capacitors 2 % apart, the gap between two of them changes by only 0.08 of a round on average from one choice to the next (0.25 if independent). Louder or brighter noise, or PR3 set for a longer stroke, would hide that, and the sheet gives neither. Desk-E71 needs no change for it. Evidence: `clock.stroke`, `wheel.round`, `pair` in `learn/deske71/claims.json`.
- **F-1486** (2027-01-01, calculated) The high-pass filter falls by 8.5, 11.2 and 11.9 dB in the first three octaves below its cutoff. The Specification calls it "similar, but complementary" to the low-pass filters with their 12 and then 18 dB; drawing 32/01 has two stages, so 12 is the most. Desk-E71 has the drawing's too (F-670). Evidence: `slopes` in `learn/deske71/claims.json`.
- **F-1487** (2027-01-01, calculated) With VARIANCE down, PR2 of drawing 32/08 alone decides the longest time between two random voltages: 3.2 s in its middle, 7.6 s at 0.40 and 10.0 s at 0.37 of its travel, while the shortest stays at 16 ms (Specification, page 6: 10 ms to 10 s). The article sets it to 0.37. Before 3 December 1971 C4 was 2.5 µF, which makes all times 2.5 times as long. How much chance can change the time depends on MEAN TIME: 53 to 1 at 5, 210 to 1 at 3. At 2.5 and below, a random voltage at its lowest leaves the unijunction transistor too little current to fire, which depends on its assumed data (F-1491). The Specification says 1,000 to 1, the data sheet 100 to 1. A stroke lasts 0.3 ms: a simulation in longer steps misses some and gives multiples of the true time. Evidence: `clock` in `learn/deske71/claims.json`.
- **F-1488** (2027-01-01, sourced) EMS's papers disagree among themselves. The Specification of 1971 lists nine oscillators, three noise generators and 10,240 bits, the data sheet of 1977 twelve, two and 10,750. Both list five ways to start an envelope, and the wiring sheet (PDF page 39) has a switch for four. The Specification's "5v/octave" for the fast oscillators is a slip for 0.5: the calibration sheet, the data sheet and the drawing have that. Evidence: PDF pages 5, 6, 8, 10 and 39 of the drawings; the [data sheet](https://whitefiles.org/rwz/zxe/1977_synthi_100_sheet.pdf).
- **F-1489** (2027-01-01, sourced) EMS made 30 Synthi 100s and Datanomics one more, by Frances Morgan's thesis (page 154), who had the customers' list. That explains why both 30 and 31 are found. Open: the BBC's price (£5,400 by WikiDelia, which cites Niebur's book; the list price was £6,500) and when it was taken apart (about 1978 by Brian Hodgson in 1984, or 1984 by Morgan). Niebur's book wasn't opened. Evidence: `learn/deske71/references.json`.
- **F-1490** (2027-01-01, unverified) Left out of the article's songs for want of a statement by their makers: Curved Air's "Ultra-Vivaldi" (one list names EMS's Synthi 100) and The Hitchhiker's Guide to the Galaxy (Gordon Reid in Sound On Sound). "On the Run" was made on the small Synthi AKS. Evidence: `learn/deske71/references.json`.
- **F-1491** (2027-01-01, estimate) The random voltages' two unijunction transistors are modelled from typical figures: they fire at 77 % of the way (data sheets allow 70 to 85) and then conduct well. That changes the times by about as much as the trimmers do. T3 of the high-pass filter shuts at 1.2 V here, where its data sheet allows 1 to 7.5, and PR2 is set so that singing begins in the middle of RESPONSE. PR4 of the level amplifier (32/15) has no printed value: 220 kΩ is assumed, set so that the sound comes out as loud as it goes in at 5. The panel's knobs are not assumed: drawings 31's panel views (PDF pages 57 to 59) say "all potentiometers 10K lin", with two exceptions. Evidence: notes on the parts in `learn/deske71/circuits.js`.
- **F-1492** (2027-01-01, calculated) An envelope of Desk-E71 starts when its key column goes above 0.1 V; by drawing 32/02 it takes 0.98 V, if R45 is 680 Ω as F-1482 reads it (10.5 V as printed). A key at full level brings 2.5 V and starts both. Between 0.1 and about 1 V only Desk-E71 starts: a key through a green pin, which passes a fifth (0.5 V), or a key or random key turned far down. The Specification says "positive zero crossing" for the single shot, which is nearer to Desk-E71. Nothing was changed. Evidence: `PRESSED` in `plugins/deske71/src/voice.rs`; `starts` and `printed` in `learn/deske71/claims.json`. Affects: F-1482.

### String-A74 (based on the ARP Solina String Ensemble)

Sources:

- *Service manual*: the 1976 edition ([archive.org](https://archive.org/details/ARP_Solina_Schematics)) and the 1979 one
  ([synfo.nl](http://www.synfo.nl/servicemanuals/Solina/SOLINA_STRING-ENSEMBLE_SCHEMATICS.pdf)).
- *Recordings of every key*: each voice of one real unit, ensemble on ([archive.org](https://archive.org/details/arp-solina)). No licence is
  stated, so they were measured and are not kept here.
- *Clips*: two public-domain ones of another unit, made in 1976, on Wikimedia Commons, one of them with the ensemble off.

The tests named are in `plugins/stringa74/src/voice/tests.rs` unless a path is given.

- **F-116** (2026-12-29, unverified, sourced) The Solina as the service manual draws it: 49 keys from C2; one top-octave chip and dividers, so every
  key has its own note and all sound at once, with octaves locked. Viola, trumpet and horn at 8', violin at 4'. Contrabass (16') and cello
  (8') play one note, the lowest key held of the lowest 20. The horn is the trumpet with more capacitors, and wins if both are on. Each key has
  its own release, and one amplifier makes the crescendo, which starts only when no key was held. Trumpet and horn bypass that
  amplifier. The filters are fixed. A switch bypasses the ensemble. Two outputs: one direct, one through a filter.
- **F-117** (2026-12-29, measured) Every key of the recorded unit is within 0.2 cents of equal temperament for its pitch class, and the whole unit 10 to 11 cents sharp.
  String-74 uses exact equal temperament from twelve clocks.
- **F-118** (2026-12-29, measured) On the 1976 unit, a released note takes from 0.15 to 0.2 s, at the shortest sustain, to about 2.9 s, at the
  longest, to fall by 38 dB. It gets duller as it fades, and a new chord cuts a fading one by 10 to 12 dB. String-74 does all three.
- **F-119** (2026-12-29, measured) The ensemble, from six recorded notes over four voices: slow sweep 0.722 to 0.729 Hz, 615 to 621 µs either way;
  fast sweep 6.25 to 6.30 Hz, 214 to 220 µs; lines at 0, 123 and -114° in the slow sweep and 0, 144 and -113° in the fast. The circuit's trimmers
  allow 0.61 to 0.95 Hz and 5.36 to 7.79 Hz. The middle delay, 1.95 ms, is calculated from the circuit and was not measured. Evidence:
  `Sweeps::CLASSIC` in `crates/synth-dsp/src/ensemble.rs`.
  Its middle delay is superseded by F-840 (2027-01-01): solved from the drawing, 1.88 ms on average, and 1.91 before the sweeps bend it.
- **F-392** (2026-12-29, measured) The crescendo at its longest agrees with a Solina's: a chord reaches a quarter, half and 0.71 of its top after 0.18, 0.42 and 0.74 s there, 0.16, 0.38 and 0.68 here. Still not measured: the 500 Hz bass cut on the strings (the circuit suggests 300 to 500 Hz, the recordings about 650), the bass level
  beside the strings, and stereo. This manual sums the three lines to one output, and later units have two whose wiring was not
  found, so ours puts the lines left, centre and right; summed to mono, that is the original's balance. Pitch bend, vibrato on the wheel and keys beyond the 49
  are our additions. Evidence: `notes/recordings.md`.
  Its bass cut and bass level are superseded by F-840 (2027-01-01): both come from the drawing. Its crescendo's times were not compared again; F-842 has the harmonics.
- **F-122** (2026-12-29, measured) All 49 keys with every register on take 2.4 % of one core of an M5 Pro at 48 kHz; one key takes 1.6 %. The worst
  alias of the three high keys tested is 76 dB below the note. The patches of the seven synths from Mono-82 to Digi-83, and Chorus-82, render the same as before, byte for byte. Evidence:
  the ignored cost test and the alias test, `scripts/check.sh`.
  Its costs are superseded by F-649 (2026-12-31): the brass is solved.
- **F-649** (2026-12-31, measured) String-A74's brass is solved from the drawing: its two transistors and the preamplifier's, with the drawn bias from 13 V. It agrees with a calculation that shares no code with the solver within 0.1 % of the peak, for a hundredth of a key, one key and eight on the same note.
  Against the same circuit with transistors that never bend, that calculation differs by −45 to −54 dB for one key, −45 and −49 for a chord of three and −35 and −38 for six keys (trumpet, horn). The preamplifier's transistor swings by 3.7 of its 5.4 V with six keys, so with many keys the brass runs out of room. The real bias, 3.8 mA where 3 was assumed,
  lifts the horn's fourth harmonic by 0.5 dB; no other of an F's first eight moves by more than 0.2. **How hard it is driven is an estimate:** 0.1 mA a key, as the gate chip is described as transistors with joined bases and collectors, so that 100 kΩ from some 10 V sets it; no data sheet was found. With twice that, six keys clip in the preamplifier
  and differ by −20 dB. The Early voltage, 100 V, is an estimate as well. Not heard yet, nor compared with the recordings again (F-120). Cost, on the same Mac within minutes: one key 3.3 % of a core for 1.3, all 49 with everything on 5.4 for 2.3. Evidence: `the_brass_is_the_drawn_circuit_solved_another_way`, `registers_have_the_spectra_of_the_circuit`, the ignored cost test; the calculation's script is not in the repo. Affects: which synths move to the solver.
  How hard it is driven is superseded by F-840 (2027-01-01): 60 µA a key by the drawing of the gate, whose ten transistors remain our reading of the chip. Its costs are superseded too.
- **F-840** (2027-01-01, measured) String-A74 follows the circuit of the 1979 manual, as the article on the original draws and solves it (`learn/stringa74`). Against those drawings, at 44.1, 48, 96 and 192 kHz: the first eight harmonics of viola and violin
  are within 0.8 dB for four keys, level included, trumpet's within 0.8, horn's within 1, and cello's and contrabass's within 1.7 for three keys, plus 0.4 dB above 15 kHz; the strings' amplifier within 0.5 dB at nine places; a swell's first and eighth harmonic within 12 % of 131 and 424 ms; and a note's end within 20 % of 0.10, 0.24 and 2.15 s to a hundredth. The brass is solved from its parts.
  The gates, the bass, the amplifier with its crescendo and the filters around the lines are simpler sums fitted to the drawings. The drawings agree with ngspice within 2.6 % of the peak in eight circuits, and within 1 % but for the bass (1.8 %) and the pulse that cuts old notes. **Not as in the original:** all spikes have the same share of the cycle, ±0.5 dB in the first harmonic; LOW OUTPUT
  is as loud as HIGH, for the original's 9 to 28 dB less; no noise and no distortion of the delay chips, nor what TR3 adds to loud sounds. The strings' amplifier goes 13.6 V either way, as its chip does on ±15 V, so many keys at once are cut off there. No control clicks or thumps, notes end in blocks of one sample too, and the worst alias is over 60 dB down in eleven settings, the bass's too. Transistors have the middle of the gain that their printed types allow. Nobody has judged it by ear yet. Evidence: `tabs_are_the_drawings`,
  `it_has_the_gain_of_the_drawing`, `a_swell_brings_the_low_tones_in_first`, `a_note_dies_away_as_in_the_drawing`, `learn/stringa74/claims.json`. Cost: a chord of eight takes 14 % more instructions and about 10 % more time than the version before, measured on a busy Mac; Ensemble-A74's instructions stayed the same. Affects: `learn/stringa74`.
- **F-841** (2027-01-01, measured) The drawings against recordings of a Solina with its ensemble off (Commons), a second unit: over twelve harmonics, trumpet and horn are within 1.4 dB rms in the lower three octaves, and up to 3.4 and 2.5 dB off in the top one, where the recorded unit is brighter. How well TR3 conducts upside down isn't printed: 2.8 and 4.6 fit the two recorded units' strings best, and we took 3.4, so the strings prove less.
  Against the other unit, whose every key was recorded with the ensemble on, String-A74 is within 0.5 to 2.4 dB rms over twelve harmonics for the four upper tabs, worst at the highest keys, and its bass is 4 to 7 dB louder beside them; where that unit's bass slider stood isn't known.
  Evidence: the calculations are not in the repository, as the second set of recordings states no licence.
- **F-842** (2027-01-01, measured) A recorded crescendo brings low tones in first, as the drawing does. When the first harmonic of a C at 262 Hz is still 1.9 dB short, the second, third, fifth and eighth are 4.6, 6.3, 8.0 and 8.9 dB short in the recording (Commons, `ViolaViolin_Crescendo_clean`), and 5.2, 6.7, 8.0 and 8.4 at 2.4 dB in the drawing. Affects: `learn/stringa74`.
- **F-843** (2027-01-01, measured) SUSTAIN LENGTH follows the original's slider: 0.09 s at 0, 0.22 at 0.5, 1.07 at 0.7 and 2.0 at 1, most of it in the upper third. The 17 patches and the setting it opens with were moved so that a note falls by 20 dB in the time it did. They are as loud as before within 1.1 LUFS, but for Horns and Low Strings, which are 2.5 and 2.8 louder, with no other setting changed. Evidence: `notes/levels.tsv`.
  Its claim that the patches' notes fall by 20 dB in the time they did is superseded by F-1411 (2027-01-01).
- **F-1411** (2027-01-01, measured) For a viola note of String-A74 to fall by 20 dB in the time it did in 0.3.0, SUSTAIN LENGTH's 0.2 becomes about 0.5, 0.3 about 0.6, 0.5 about 0.69, 0.7 about 0.73 and 0.9 about 0.86
  (C3, C4 and C5, and a violin's C4; by 40 dB: 0.56, 0.62, 0.66, 0.71 and 0.95). The patches were moved to 0.41, 0.53, 0.67, 0.72 and 0.8, so at the ends of that list their notes die away sooner than they did, by 11 to 20 % to 20 dB.
  Evidence: renders of v0.3.0 and of bb141dea's `Strings`, by a measurement that isn't in the repository. Affects: release 0.4.0's notes, `notes/recordings.md` (Patches set anew), `patches/stringa74/`.
  What it says of the patches is superseded by F-1414 (2027-01-01).
- **F-1414** (2027-01-01, measured) String-A74's 17 patches and the setting it opens with now fall by 20 dB in 0.97 to 1.05 of the time they did in 0.3.0, each with its own registers (C4, G4, C5 and C6, modulation off), where before
  it was 0.80 to 0.95. Their SUSTAIN LENGTH is 0.45 to 0.94. The fade has another shape than it had, so by 40 dB they take 0.79 to 1.47 of the old time. Evidence: renders of v0.3.0 and of bb141dea's `Strings`, by a measurement
  that isn't in the repository. Affects: release 0.4.0's notes, `notes/recordings.md` (Patches set anew).
- **F-845** (2027-01-01, measured) At host rates from 9 to 18 kHz String-A74 gave NaN within 470 samples, with every patch: clap-validator found it at 12,345.68 Hz. The very top of the LOW output, a filter at 17,970 Hz, was matched
  by a tangent that turns negative once the corner lies beyond half the synth's own rate, which is twice the host's, and then it grows with every sample; it runs at either position of the switch. The corner now stops at 0.45 of that rate, as in the other filters. From 22.05 kHz up every sample is the same as before,
  with all 17 patches and the setting it opens with. Ensemble-A74, and Frankensynth-26 with each of its patches, never had it. Evidence: `it_sounds_at_every_rate` in the three plug-ins, at 18 rates from 1.2 to 768 kHz. The other synths haven't been through that test.
  That last sentence is superseded by F-1672 (2027-01-01), and the three tests by the shared one described there.
- **F-1670** (2027-01-01, measured) At host rates from about 9.4 to 18.7 kHz the sine of Desk-E71's oscillators 1 to 6 ran off and was heard as silence. Its last filter, C52 at 18.7 kHz, was matched without a limit, as in F-845. What was no number became 0 at the matrix, so nothing but
  the level showed it: 7 of the 21 patches lost 13 to 77 dB somewhere between 10 and 17 kHz, and Observatory was silent. The corner now stops at 0.45 of the synth's rate. From 22.05 kHz up every sample is the same as before, with all patches at 11 rates.
  Evidence: `a_sine_is_as_high_at_every_rate` in `plugins/deske71/src/circuits/tests.rs`. Affects: the release after 0.4.0.
- **F-1671** (2027-01-01, measured) Three more filters grew without end at low host rates, with settings that no patch has: Digi-Y83's 16 kHz low-pass with the clean sound, from 8 to 16 kHz; Poly-R82's high-pass at its top, below 2.2 kHz; and the low shelf of Hybrid-R87's equaliser
  at its top, below 1.7 kHz. Each now stops at 0.45 of its rate. From 22.05 kHz up every sample is the same as before, with all patches at 11 rates. Evidence: `check_panel_and_presets` in each. Affects: the release after 0.4.0.
- **F-125** (2026-12-29, unverified) String-74's five song patches: the instrument is documented for each
  ([Wikipedia](https://en.wikipedia.org/wiki/ARP_String_Ensemble), and [MusicBrainz](https://musicbrainz.org/instrument/54fc9c17-b16f-4d10-a372-c3f1bb6da70f/recordings)
  for "Heroes"), but no source gives settings, so those are guesses. None has been compared with its record. Evidence: `patches/stringa74/songs/`.
- **F-299** (2026-12-29, measured) No patch goes over full scale with its demo phrase: the highest true peak of 360 is −0.5 dBTP, Rain Gauge on Bass-81. All but two are below −13.8 LUFS; those two, on Mono-78, use
  the volume as part of their tone. When the volumes were evened out, 49 patches were changed. Eight keys struck together at velocity 127 take 103 patches over full scale, by up to 8.8 dB. Evidence: `notes/levels.md`, `scripts/levels.py`.

### Organ-H55 (based on the Hammond B-3 and the Leslie 122)

How it is made, and every source: `notes/organ-h55.md`.

- **F-1640** (2027-01-01, measured) The AO-28 preamplifier's circuits, from the contacts to the line, agree with ngspice, from a netlist typed from the drawing: with the pedal down within 0.6 dB at 34 Hz and 0.25 dB from 66 Hz to 3 kHz; with it up, or with the chorus at 6 kHz, within 0.9. At rest ngspice has 55 V at the 6AU6s' screens and 163, 163 and 285 V at the plates of V4 and V3, where the drawing prints 60, 145, 140 and 285.
  Its gains at 130 Hz are 71, 64 and 508 at V4a, V4b and V5 with T5; the drawing prints 75, 62 and 500. Evidence: `scripts/tonewheel_circuit.py`, `plugins/organh55/src/circuits/tests.rs`.
- **F-1641** (2027-01-01, measured) The gears of E are 69 to 67, not 103 to 100 as some tables have it: in a CC0 recording of an M-100, E over C is 5.040088, 0.04 cents from the first and 0.29 from the second. Limit: one organ, of another model with the same generator. Evidence: `notes/organ-h55.md#recordings`.
- **F-1642** (2027-01-01, measured) In that recording wheels that share a compartment with a sounding one leak at about −50 dB, others at about −64, both less below 800 Hz. Limit: its maker had treated it against noise, so the real leakage is likely to be higher.
- **F-1643** (2027-01-01, estimate) The expression pedal is a capacitor whose plate divides between two sources. Its shares fit HammondWiki's four measured curves of an AO-28 to 0.72 dB rms, with 33 H for the output transformer's primary and one more pole at 3.9 kHz. Its size, 200 pF, is assumed.
- **F-1644** (2027-01-01, measured) Key 25 with the first four drawbars out gives 4.48 V on the line. Hammond's shops set the organ to 3 to 5 V there. Evidence: test `a_key_gives_the_volts_that_the_shops_set`.
- **F-1645** (2027-01-01, estimate) The percussion's output transformer has no printed ratio. 1.5 to 1 gives V7 a gain of 5.6 at 25 V, where the drawing prints 5.5, and makes FAST 29 % louder; the manual says "about 50 %". 1 to 1 gives 4.4 and 53 %.
- **F-1646** (2027-01-01, measured) The 122's amplifier agrees with ngspice within 0.15 dB from 34 Hz to 6 kHz, and within 0.1 dB in level and 0.3 dB in harmonics 3 and 5 for eight loud tones up to 30 V on the line. It gives 45 W at 8 V; the cabinet was sold as 40 W. Evidence: `crates/synth-dsp/src/rotary_tests.rs`.
- **F-1647** (2027-01-01, measured) A recorded Leslie's horn goes from 0.51 to 6.6 turns a second in about 2.5 s and back to 1.2 in 1.7; its drum from 0.7 to 6.1 in 9.5 s, and back to 0.85 in 10.7. Ours follow within 0.6 turns a second, the drum's run-up within 0.08. Limit: one cabinet, model not said. Evidence: the test `they_speed_up_and_slow_down_as_recorded`.
- **F-1648** (2027-01-01, unverified) Nobody has published for a B-3 when a key's nine contacts close; the paper that measured it couldn't be obtained. Ours close within 1.5 to 21.5 ms by how fast the key goes down, and don't bounce.
- **F-1649** (2027-01-01, unverified) No dry recording of single drawbars of a B-3, C-3 or A-100 under a free licence was found on Freesound or Wikimedia Commons. Organ-H55's tone isn't checked against a real organ.
- **F-1650** (2027-01-01, measured) A valve amplifier that stays near its rest can be played from its tangent there: one matrix a sample, and Newton's method for only what the valves bend away. The answer is the solver's, to 128 dB below the sound or better for Organ-H55's circuits; four of them took 2.3 to 2.7 times as long by `Steps`, side by side in one test on a busy computer.
  Limit: for one voice, and for parts that don't switch. Evidence: `crates/synth-dsp/src/tangent.rs`, its tests, and `they_are_as_the_solver`. Affects: later preamplifiers, tape machines and consoles with valves.
- **F-1651** (2027-01-01, measured) Organ-H55 takes 7 % of one core of an M5 Pro for ten keys with its cabinet, 9 with the chorus too, 15 with all keys and the cabinet at full, and 0.6 when silent. Cycles of the plug-in in the offline host at 48 kHz, counted at 4.5 GHz. Limit: not timed in Logic. Evidence: `notes/organ-h55.md`.
- **F-1652** (2027-01-01, measured) Switching PERCUSSION under held keys makes a step of about 0.07 in Organ-H55's sound, from the circuit: the switch moves a valve's rest. It is left in. Whether a real B-3's is as loud isn't known. Evidence: test `switches_do_not_click`.

### Wire-Om75 (based on the ondes Martenot)

Sources:

- *Circuits*: the scans that the technician Jean Landry published, [schematics](https://ondes.net/schematics/) and [documentation](https://ondes.net/documentation/): the seventh model's boards of
  1971 to 1983 and a drawing of 2016, the sixth model's, and a table of waves from Jeanne Loriod's book of 1993.
- *Key*: Quartier and others, [Intensity Key of the Ondes Martenot](http://hal.upmc.fr/hal-01587642), Acta Acustica united with Acustica 101, 2015, who measured a real one.
- *Theses*, most of them in [one collection](https://ondes.net/publications/): Najnudel (2018, for the Musée de la Musique and [IRCAM's project](https://www.ircam.fr/projects/pages/ondes-martenots)), on simulating a model with valves;
  François, on the technique and the speakers; Schampaert (Leeds, 2018), on the instrument and its players today; Mäkiniemi (2020), on building a relative.
- *Simulation*: [the AES paper](https://www.aes.org/e-lib/browse.cfm?elib=20707) on the ribbon-controlled oscillator; only its abstract is open.

The tests named are in `plugins/wireom75/src/voice/tests.rs` unless a path is given.

- **F-362** (2026-12-29, unverified, sourced) Full schematics are published, against what we had expected: the seventh model's generator, amplifier, mixer and timbre boards, in *Circuits*. That model has no two
  oscillators at radio frequency. One triangle oscillator follows a voltage through an exponential converter. Schampaert says that the seventh works by heterodyning; its circuit doesn't.
- **F-363** (2026-12-29, unverified, sourced) Wire-75 follows the seventh model, and takes its year, 1975, from [the player Thomas Bloch's history](https://www.thomasbloch.net/en_ondes-martenot.html) and a tuning sheet for "models 75/80"; the boards are dated from 1971. Jonny Greenwood of Radiohead
  used a student model by Jean-Louis Martenot, with four octaves and its controls on top, according to Mäkiniemi, who saw it in a film of 2012, and Schampaert; that no technical document of it turned up is why it isn't the one followed.
- **F-364** (2026-12-29, unverified, sourced) The tone switches are O onde, C creux, g petit gambé, G gambé, N nasillard, 8 octaviant and T tutti; S souffle is noise with a wheel of its own, and F feutre a mute under a pedal. From the
  circuit: a sine; a triangle clipped at 74 % of its peak; the square through a low-pass at 750 Hz; a square; a pulse of 0.21 ms; a rectified sine. T adds all of them but the petit gambé through resistors of its own. The mute is a low-pass at 337 Hz.
  The noise falls below 72 Hz and above 470 Hz, which may be why one text calls it white and another pink.
- **F-365** (2026-12-29, unverified) Sources disagree on the gambé: the circuit's threshold makes its square 22 to 36 % wide, while the book and a mémoire say symmetrical. Wire-75's is symmetrical.
- **F-366** (2026-12-29, unverified, sourced) The intensity key goes from its contact to full in 4.5 mm: 45, 53, 62, 70, 78, 87 and 95 dB at 4.3, 5.3, 5.9, 6.4, 6.8, 7.3 and 8.8 mm, whatever the speed or the pitch (*Key*). FEEL at 0 is that
  curve; the level at and below 4.3 mm is ours.
- **F-367** (2026-12-29, unverified, sourced) The keyboard has 72 keys, the instrument reaches from C1 to B7, the lowest key wins, and the pitch stays after a key is released. Keys move sideways by up to a semitone. Buttons raise the pitch by
  a quarter tone, semitone, tone, third and fifth while pressed, or lower it by a quarter tone.
- **F-368** (2026-12-29, unverified, sourced) Four speakers: an ordinary one; résonance, a cone with six or seven large springs; métallique, a gong of 40 to 75 cm driven at its centre, slow and strongly non-linear; palme, of 1950, with
  twelve steel strings on each face, tuned in semitones from about B3. No source gives measured responses, so the four models' numbers are ours, set to behave as described.
- **F-369** (2026-12-29, measured) Wire-75 is in tune within 0.01 cents from C1 to B7. Over glides, a glide turned round, and the pitch going from key to ring and back, its wave bends no more than a steady note does, so there are
  no steps or clicks. A mouse that reports 60 times a second makes a speed within ±4 %.
- **F-370** (2026-12-29, measured) Aliasing below 16 kHz is -62.5 dB at worst up to B6 and -54 dB up to B7, for the gambé and the nasillard. The harmonics of the six waves agree with the formulas of their shapes within 0.6 dB.
- **F-371** (2026-12-29, measured) At 48 kHz one player costs 0.6 % of a core; the springs add 1.4 %, the gong 0.3 % and the palme 0.1 %. Eight players with every tone and speaker cost 4.2 % on a quiet computer and 8.3 % on a
  busy one. With 20 times full scale going in no speaker goes above 6.5; at random settings, changed 160 times, the synth stays under 2.7.
- **F-372** (2026-12-29, measured) How hard a Force Touch trackpad is pressed can be read from the application's last event without a hook in the host. Tested in the offline host with imitated events; not with a finger, nor in the app,
  Logic or MainStage. The height of the finger is therefore the default. Evidence: `crates/synth-panel/src/force.rs`, `scripts/check.sh` (`wireom75`).
- **F-373** (2026-12-29, measured) In a 20-second clip of an Ondomo, a small modern relative, ten glides of one or two semitones take from 28 to 240 ms from 10 to 90 %, about 120 in the middle. HAND TIME begins at 0.3 s for an
  octave, which gives 90 to 105. One player and one clip, whose reverberation blurs the shortest steps. No recording of an original could be downloaded, so no tone or speaker has been compared.
- **F-374** (2026-12-29, unverified) Neither the Launchkey nor the microKEY has been checked for sending aftertouch, so nothing in Wire-75 depends on it.
- **F-375** (2026-12-29, unverified, sourced) Wire-75's panel has the original's table, wire with ring, dimples and studs, keyboard, left-hand drawer and four speakers. Ours: EASY, ATTACK, FALL, FEEL, vibrato, section, VALVES, and
  that the transposition buttons latch. Evidence: `demo/wireom75.png`.
- **F-1010** (2027-01-01, measured, fixed) A host's reset was silent in 11 of 24 synths. In the other 13, 192 of 278 patches were still louder than -40 dB a tenth of a second later, up to 4 s: `Engine::reset` had a default that only let the notes go. It has none now.
  **After a reset nothing is heard, and the next notes are a new synth's first,** with every patch and with the wheels and the pedal where the player has them: to the last bit, but for a trace under -140 dB in Bass-R81, Desk-E71 and Wire-Om75, whose
  circuits rest only nearly where they began. In Grid-E71 a loop of two oscillators made more of such a trace: 2e-6 mostly, and once 1.7e-3, until its filter and ring modulator kept a copy of how they begin. The effects start anew too, also one that rests while its sweep
  goes on: before, a chorus was up to 0.47 off and the ensemble 0.26. Two came out last: Table-P82 forgot a pedal that is held if its arpeggio was running, and Drum-K79's open hi-hat was 2.8e-5 off. No reset takes memory. Four things stay on purpose: RECORD, if it is down, in Grid-E71 and Desk-E71, as a host may reset when its song starts; what the vocoders' FREEZE holds; the sounds and recordings a player has loaded; and Duo-A78's AUTO REPEAT, which plays without a key, waits for one as after "all notes off". Talk-E76's frequency shifter leaks its carrier, after a reset as when new.
  Not tried: when Logic sends a reset. Evidence: `check_reset` in `crates/synth-plugin/src/check.rs` and `outboard.rs`, `after_a_reset_it_is_as_a_new_one`, `a_reset_leaves_record_as_it_is`, `a_reset_does_not_allocate` in the app. Affects: every synth.

## Controllers

- **F-488** (2026-12-29, measured) A Launchkey MK2 61 in Basic mode, recorded, sends what its guide (1.01, page 14) says: knobs CC 21-28, faders 1 to 8 CC 41-48 and fader 9 CC 7, all on channel 1. We bind all but fader 9: CC 7 is
  channel volume, which songs also send, so it is left to learn. CC 42 and 43 are also the fine parts of pan and expression: a song with those on channel 1 could move the second and third control; none has been seen. Its pads
  send notes 36 to 51 on channel 10, the drum machines' range. It sent no aftertouch in 46 strikes, but perhaps nobody pressed a key further. InControl mode wasn't recorded and isn't bound. Evidence: `LAUNCHKEY_61` in
  `crates/synth-surface`; the same numbers move the controls in the offline host, `mono_midi` in `scripts/check.sh`. Affects: `docs/using.md`.
  Narrowed by F-496: in the app fader 9 is bound.
- **F-493** (2026-12-29, unverified) The bindings for the Launchkey 61 MK3 and MK4 come from Novation's programmer's guides: DAW mode, channel 16. The MK4's encoder numbers conflict within the guide, so both sets are bound. Not tried
  on either keyboard. Evidence: `LAUNCHKEY_61` in `crates/synth-surface`. Affects: `docs/using.md`.
- **F-555** (2026-12-30, measured) A Launchkey MK2 61 in Basic mode, recorded, sends CC 114 for stop, 115 for play, 116 for loop and 117 for record, on channel 1 from its MIDI port, 127 when pressed and 0 when let go, as in Novation's MK2 programmer's guide
  (page 15). The guide has 112 for rewind and 113 for fast forward; those two were not seen, so they are unverified. PLAY puts a synth's `run` at its second step and STOP at its first, and the release does nothing, where a learned control would run only while
  held: in eight synths. On the four drum machines loop is the FILL pad, and rewind and fast forward step through the patches while the window is open. Tested in the offline host with those numbers; not in a host that has its own
  use for the buttons. InControl mode's are not bound. Evidence: `LAUNCHKEY_61` in `crates/synth-surface`, `druml82` in `scripts/check.sh`. Affects: `docs/using.md`.
- **F-1410** (2027-01-01, measured) Desk-E71's sequencer never heard a Launchkey MK2's PLAY and STOP, also not in 0.3.0, though its manual said so: they were bound to a parameter called `run`, and its is `seq_run`. Bound now. Evidence: `plugins/deske71/checks.sh`, which fails without the change. Affects: Desk-E71, `docs/using.md`, which was right about what it should do.
- **F-1433** (2027-01-01, measured, fixed) A Launchkey MK2's STOP froze Talk-E76, Talk-E77 and both Inserts, also in 0.3.0, because any parameter called `run` was bound to PLAY and STOP, and that is what their freeze switch is called. The frozen sound went on at -23 to -28 dB (rms) after the voice had ended, and a project saved then opened frozen, while the host went on showing the switch as off.
  Each plug-in with something to start and stop now says so (`Instrument::RUN`), and the list in `docs/using.md` is tested against the nine that do. Evidence: `play_and_stop_of_a_launchkey` in both vocoders' `src/voice/review.rs`, `the_manual_names_what_play_and_stop_work_on` in `crates/synth-plugin/src/lib.rs`. Not tried with the keyboard itself. Fixed in a9c83eb3. Affects: both vocoders, F-1410.
- **F-556** (2026-12-30, measured) The rest of a Launchkey MK2 61's keymap in Basic mode, recorded, also agrees with Novation's guide. All on channel 1, 127 when pressed and 0 when let go: rewind CC 112 and fast forward 113, which F-555 left open; track left
  103 and right 102; the nine buttons under the faders 51 to 59; the round buttons beside the pads 104 and 105. The pads send notes on channel 10: 40 to 43 and 48 to 51 in the upper row, 36 to 39 and 44 to 47 in the lower. The
  octave buttons send nothing. Neither a key nor a pad that was held and pressed hard sent aftertouch, two tries on one key and one on one pad, so this keyboard most likely has none (F-374, F-488). Only 112 to 116 are bound.
  Evidence: `LAUNCHKEY_61` in `crates/synth-surface`. Affects: synths with touch, which need another keyboard or the mouse for it.
- **F-489** (2026-12-29, measured) A control turned by hardware or a script while the synth's window is closed was heard but lost from the project, as the host's parameters didn't have it. A saved project now keeps such moves beside the
  parameters, and they are in them once it is loaded: in the offline host the loaded project sounds as before saving. The host still isn't told of the move, so it records no automation; whether it asks to save is untried. It
  holds for the 23 synths and Talk-E77; the other effects take no controllers. Evidence: `Moves` in `crates/synth-plugin`, `mono_midi` in `scripts/check.sh`. Affects: `docs/using.md`.
- **F-490** (2026-12-29, measured) Cables, sequences and samples set by a script are not parameters, so the synth moves its first control to where it is, to tell the host that the project has changed. The next audio block dropped that
  move before an open window could pass it on. It now waits for the window. Evidence: `a_control_driven_to_where_it_is_is_sent_on_all_the_same`, `crates/synth-surface`. Not tried in Logic.
- **F-491** (2026-12-29, measured) A patch sent to a drum machine by a script lost a pattern row whose only hits are in the first three steps: as a number, such a row is too close to an empty one for the check that drops needless moves.
  Now it is played. Of 508 renders 12 changed, and they are exactly the patches with such a row, on Drum-K79, Drum-L82, Drum-Ob80 and Drum-R80. A patch chosen on the panel always had the hits. The recordings in `demo/` were made by a
  script and have not been made again. Evidence: `scripts/same_sound.py`, `a_step_of_a_drum_pattern_is_saved` in `crates/synth-surface`. Affects: the drum machines' demos.
  Those recordings are now made again: F-495.
- **F-492** (2026-12-29, measured) With the window open, a fast turn could jump back when several of its values were still on their way to the host, as with blocks longer than a frame of the window: only the last one sent counted as our
  own when it came back. Now the last eight do. Shown by `a_fast_turn_outruns_its_echoes` in `crates/synth-surface`; not tried in Logic.
- **F-495** (2026-12-29, measured) The four drum machines' recordings in `demo/` lacked the hits of F-491 and are made again. They differ from the old ones only in seconds where patches with such a row play. Evidence: `scripts/demo.py --reel`.
- **F-496** (2026-12-29, measured) In the app CC 7 is the synth's volume, on every channel but 16, where it is a Launchkey MK4's third fader. The app plays no songs itself; music software that sends it MIDI through a virtual cable
  could still turn the volume down. What the player learned still wins, and nothing of it is saved. Desk-E71 and Grid-E71 have no
  volume, so there it is the ninth fader's control. In a host it stays unbound (F-488). Evidence: `load_bindings` in `crates/synth-plugin`, `a_volume_slider_works` in `app`. Affects: `docs/using.md`.
- **F-109** (2026-12-29, measured) Channel aftertouch reaches a synth as a pressure of every note, not as channel pressure, in the same way as pitch bend
  (F-22). `synth-plugin` handles both. Tested in the offline host; neither Launchkey nor any other keyboard has been checked for sending it. Evidence: `scripts/check.sh` (`digiy83`).
- **F-1014** (2027-01-01, measured, fixed) CLAP's note-off for any key (-1) reached the engines as key 255, which nobody holds, so the notes sounded on. It now does what MIDI's "all notes off" does, and so does a choke; other keys above 127 are taken as
  keys 0 to 127 in that one place. With a note's number beside the -1 it ends that note alone. No host was seen to send one. Evidence: `check_every_key` in `crates/synth-plugin/src/check.rs`, for every synth.
- **F-1012** (2027-01-01, measured) A parameter that the host automates moves in steps of the host's block, as `SAMPLE_ACCURATE_AUTOMATION` is off. A one-second filter sweep with a value every 64 samples differs from the one in blocks of 64 by 47 to 49 dB under the sound with blocks of 128, 30 to 32 dB
  with 512 and 10 to 13 dB with 4,096 (Mono-R82, Poly-R82, Quad-R78). MIDI controllers aren't affected. Open: whether Logic sends more than one value in a block; if not, turning it on gains nothing there.

## Sample-F83, based on the Fairlight CMI Series IIx

Sources: the [service manual](https://www.hermannseib.com/documents/CMI_IIx_Service_Manual.pdf) of February 1985 (SM, pages of the PDF); the operation manual for software 3.09, August 1982 (OM); the Page R manual of July 1983;
two articles on the Computer Musical Instrument in E&MM, August and October 1984. The first four are on [Hermann Seib's page](https://www.hermannseib.com/english/synths/fairlight/default.htm) or linked from it. Nothing of them is in the repo.

- **F-394** (2026-12-29, unverified, sourced) Eight identical voice cards, each with 16 KB of 8-bit memory in 128 segments of 128 samples (SM 35, 78, 115). A card's pitch is the rate it reads its memory at: an octave register and 1,024 steps in each octave
  (SM 120), 16.32 Hz at the lowest for a cycle that fills a segment (SM 111). SM's overview says 12 bits for the steps, its detailed text 10; ours has 10. The cards' own circuit diagrams aren't in the manual (SM 108).
- **F-395** (2026-12-29, unverified, sourced) The filter is an analogue low-pass on each card, a CEM3320 on the first two revisions and an SSM2045 on the later two. Its control adds the pitch's octave to eight bits in steps of 1/32 octave, so the hardware follows
  the key by octaves, not by semitones; [MAME's driver](https://github.com/mamedev/mame/blob/master/src/mame/fairlight/cmi01a.cpp) (BSD-3-Clause, read for facts only) agrees. The SSM card's graph (SM 164) fits four equal poles: the 6 dB point is about 1.5 times the 3 dB point. Fully open it is 6 dB down at 21.6 kHz; the
  CEM card at 19.3 kHz.
- **F-396** (2026-12-29, unverified, sourced) The envelope is an 8-bit counter whose converter is the reference of the sound's converter; a separate 8-bit volume goes to a VCA (SM). Signal to noise is 85 dB on the later cards. Sampling is with 10 bits, of which the upper 8 are kept
  (E&MM). SM's recording rates are 2,100 to 30,200 Hz with 14,080 as the default (OM).
- **F-397** (2026-12-29, unverified, sourced) A loop is a number of whole segments, and a sound is in tune and loops well only if whole cycles fit a segment (E&MM). With SUSTAIN off, a key let go fades by DAMPING while the loop goes on; with it on, the loop ends and the rest plays out
  (OM, text; a figure there reads otherwise).
- **F-398** (2026-12-29, unverified) What we remembered and the sources correct: the filter doesn't follow every note (F-395). Page R's pattern is one bar for eight parts of one note each, not a pattern for each voice, and it was already in the Series II. Confirmed: eight voices, 16 KB, 8 bits, pitch by rate, a low-pass for each voice, loops,
  attack, damping and vibrato.
- **F-399** (2026-12-29, negative) No public description of the bytes of the original's disks or voice files was found, so Sample-83 reads none.
- **F-400** (2026-12-29, measured) Sample-83 is within 0.01 cent of the original's grid of pitches, which is up to 0.6 cents off equal temperament for keys 24 to 101. From key 105 a sound with one cycle in a segment passes the top of the register and is flat.
  Evidence: the tests of `plugins/samplef83`.
- **F-401** (2026-12-29, measured) What our sampling rate adds is 94 dB under the voice at 44.1 kHz, 99 at 48 and 101 at 96 (target 75). The first image of the staircase is at -43.0 dB where -43.1 is calculated. The filter is within 0.15 dB of four equal poles up to its corner and
  0.7 dB to three times that. A loop of whole cycles adds nothing above -141 dB between the harmonics.
- **F-402** (2026-12-29, measured) Eight voices take 0.95 % of a core of an M5 Pro, 1.9 % in the highest octaves (engine alone, 48 kHz, target 3). Eight sounds of noise are 186 KB in a project (target 200), eight silent ones 243 bytes. A file of 10 s at 96 kHz is converted in 31 ms.
  Evidence: `cargo test --release -p samplef83 cost -- --ignored --nocapture`, the tests of `synth-samples`.
- **F-403** (2026-12-29, unverified) Our choices, not the original's: a step of LEVEL is 0.25 dB; touch takes up to 40 dB off; damping falls 48 dB in its time; the depth, up to a semitone, and rate of the vibrato, 0.5 to 12 Hz; the times of the glide; 3 ms for a voice that is taken; four octaves under the lowest pitch, for sounds with
  many cycles in a segment; pan, key ranges, touch to filter and attack; the filter by key; that the loudness of page 4 also shapes recordings. The operation manual gives most of these settings a range but no unit. Nothing was compared with a recording or a real unit. Affects: any claim that it sounds like a CMI.

- **F-404** (2026-12-29, unverified, sourced) Page R: up to 255 patterns of one bar for eight parts; 48 slots in a bar of 3/4 or 4/4, twice as fine up to a half note and half as fine over a whole one; velocity 1 to 8; lengths 0 to 48; a song of 255 steps and 26 sections of 8, each step 1 to 127
  times or for ever. Evidence: Page R manual, July 1983 (PDF pages 26, 28 to 31, 40 and 49).
- **F-405** (2026-12-29, measured) Page R's notes are within 1.5 samples of their place at 48 kHz, from 60 to 300 beats a minute, in blocks of 64 to 1,024 samples, with the host's position rounded to a millionth of a beat. Jumps, cycles and starts in the middle of a bar keep the song in place.
  Evidence: `plugins/samplef83/src/page_r/tests.rs`. Not tried in Logic.
- **F-406** (2026-12-29, measured) With Page R playing seven or eight lines, Sample-83 takes 2.0 to 2.2 % of a core of an M5 Pro at 48 kHz, effects included. An instance takes 0.5 to 1.9 MB more memory
  than one of Desk-71 or Poly-78. Its 22 patches are between -20.3 and -17.1 LUFS with their demo phrases, the highest true peak at -2.1 dBTP. Evidence: `scripts/levels.py`, the offline host's `cpu`.
- **F-407** (2026-12-29, unverified, sourced) The records that four patches follow: [MusicRadar](https://www.musicradar.com/news/the-40-greatest-synth-sounds-of-all-time-no-24-kate-bush-running-up-that-hill)
  and [Reverb Machine](https://reverbmachine.com/blog/kate-bush-synth-sounds/) name a sampled cello of the Fairlight's library with bent notes for Running Up That Hill;
  [Wikipedia](https://en.wikipedia.org/wiki/Close_(to_the_Edit)) a neighbour's car that stalls for Close (to the Edit), and [sampled gun cocks](https://www.wikipedia.org/wiki/Army_Dreamers) in Army Dreamers. Nothing was found on Moments in Love, so its patch is a guess.
- **F-408** (2026-12-29, measured) A recording of a Series IIx agrees with the playback of F-394. A snare sound played far down repeats its spectrum around 2,793.75 Hz, where the lowest F times 128 samples is 2,793.83 (steps of the search: 0.63 Hz, 0.4 cents). Those images
  are on average 1.9 dB under a staircase's from 1.5 to 2.7 kHz, 4.8 dB from 2.9 to 4.1 and 9.7 dB from 4.3 to 4.7, as a staircase through a low-pass would be. One note of one unit, recorded at 11 kHz; the filter's setting isn't known, and its poles can't be told apart.
  Evidence: `notes/recordings.md` (Sample-83 and the Fairlight CMI). Affects: F-394, F-395, F-401.

## Live control

- **F-12** (2026-12-28, measured) A synth can be set, played and read from another process over a Unix socket with the
  editor closed; changes reach the host's parameters once an editor is open. Tested in the offline host, not in Logic or
  MainStage. Neither app is sandboxed, so nothing is expected to block it there. Evidence: `scripts/check.sh`.
- **F-96** (2026-12-29, measured) Live control had three faults, each reproduced by a test and now fixed. Its listener outlived
  the synth when the socket's file had been removed. A lasting error on the listener took a whole core; running out of file
  handles, the likelier error, did not, because macOS drops the client. Notes stayed on when 256 were waiting and their end
  was refused or lost: now only the start of a note can be refused. Evidence: `crates/synth-plugin/src/remote/socket/tests.rs`.

## The app

- **F-70** (2026-12-28, measured) nih-plug keeps the parts a direct host needs (parameter setters, the transport, the task
  executor) private, but its CLAP wrapper is public, so an app can link the synths and host them through CLAP in-process.
  All five synths, their panels, effects and saved state work this way with no change to their code. Its own standalone
  wrapper can't change synth or device while running and takes a mutex in the audio callback. Evidence: `notes/app.md`,
  `scripts/check.sh` (the app).
- **F-71** (2026-12-28, measured) On an M5 Pro the app took 2 to 5% of one core while playing and drawing (Poly-78 with ten
  voices the most), and 140 MB. Core Audio reported 5.1 ms from the app to a wired headphone output with a 128-sample buffer at
  48 kHz, 3.8 ms with 64. That is the reported figure, not a recording of a key and its sound. Effects were off.
  Evidence: the app run with `--muted --for 6` for each synth, a ten-note chord held through `scripts/synth`, and `ps`.
- **F-72** (2026-12-28, measured) The app adds no allocation to the audio thread: a test counts them for every synth while
  notes, wheels, pedal and a change of synth go through. nih-plug allocates once, the first time a synth runs, so the app
  runs each one once before handing it over. Evidence: `app/src/audio/tests.rs`.
- **F-134** (2026-12-29, measured) The Windows app shows the synths' panels. Under Wine, not on Windows: they fill the window at 100% and
  150% scale, resize by the corner, shrink to fit the screen, stay out of the way on the first page, and leave the computer's keys to the
  app. With old OpenGL the app runs and a message takes the panel's place; with none a message box says why it can't start.
  Not tried: moving it to another screen, and a real graphics driver. Evidence: `scripts/winapp.c`, `app/src/embed.rs`.
- **F-135** (2026-12-29, measured) On Windows, letting go of the mouse outside a panel was lost, so a control dragged past the edge stayed
  held. Found in the app under Wine; the plug-ins' panels use the same code. Fixed in the vendored egui-baseview.
  Evidence: `vendor/README.md`, `scripts/winapp.c` (it failed before the fix).
- **F-73** (2026-12-28, measured) When a Core Audio device in use was removed, the app moved to the system's output, said so,
  and went back when it returned. Tried with an aggregate device made for the purpose, not by pulling out an interface.
  Evidence: `--muted` with that device chosen, and the first page's text before, during and after.
- **F-250** (2026-12-29, measured) With 14 synths the app's file was 63 MB, held 289 MB with its first page open and used 0.68 s of processor time to open it, because it carried and unpacked every
  panel's full picture. With pictures 480 pixels wide it is 15 MB, holds 234 MB and uses 0.16 s. It opens in about a second either way. Evidence: `/usr/bin/time -l` and `footprint` on the app with
  `--silent`, no synth on.
- **F-469** (2026-12-29, measured) The app's bar went black for good when the synth was changed, on some changes and not on others. A closing panel deleted its OpenGL objects by number in
  whichever context was current; when the panel hadn't drawn since the app last did, that was the app's, which lost its own. With one synth left on for 24 s the bar stayed; with the
  synths changing it went black at the first change in one run and stayed so. Fixed in the vendored egui-baseview, so it no longer touches a DAW's drawing either. With the deletion put back, `--tour` finds the
  bar's text over 1 of 21 synths; without it, over all 21, four times out of four. Not the display, a covered window, or time. Evidence: `vendor/README.md`, `Tour` in `app/src/window.rs`, `scripts/check.sh` (the app).
- **F-476** (2026-12-29, measured) On a Mac a closed panel now leaves memory. baseview held two references to its OpenGL view, the one it was made with and a `retain`, and let go of one, so every panel ever opened stayed, in a
  DAW too. After 24 rounds of opening and closing Mono-82 as an Audio Unit, 38 of 38 views and 425 MB were left; now none, and under 1 MB. The app's tour of 22 synths ended at 873 MB with 19 views; now at 401 MB with
  the one that is open. Closed by taking the view away, with the host's window first, before it has drawn, with its own menu open and a button down, and by a second window on the same synth: 48 times each, no view left and no growth. The
  same with freed memory unmapped (`libgmalloc`), where using it would end the host. Not tried: Logic itself, and the app's own menu open as the window closes. Evidence: `reopen` in `scripts/auhost.m`, `closing` in `scripts/check.sh`, `vendor/README.md`.
- **F-471** (2026-12-29, measured) Notes sent from outside play while the app's menu of synths is open on a Mac. An open menu takes key presses even when another app is in front, so no check opens it: they pick by its
  lines without showing it. Not tried on Windows. Evidence: `app/src/menu.rs`; `scripts/synth play` during an open menu.

## The pedalboard

- **F-1380** (2027-01-01, measured) Several effects' panels work in one egui window: each has its own egui context and is drawn into a texture, which the window shows moved, tilted and scaled. Nine, two of them Drive-Pc79, were made in 60 ms; a knob of one and a footswitch of
  another were used and only those two changed. A changed panel takes 0.4 to 2.4 ms to draw at two pixels a point, an unchanged one under 0.03 ms. The panel can say whether the mouse has hold of a control, so a press elsewhere can pick the pedal up.
  The texture must be sRGB, or the colours come out pale. Evidence: a trial on an M5 Pro, macOS 27.2; `notes/pedalboard.md` (Trials). Affects: the pedalboard.
- **F-1381** (2027-01-01, measured) By their own reports a MacBook's devices add, at 48 kHz: headphone socket 2.7 ms, speakers 16.6, microphone 31.5. The quickest other device had 2.7 in and 1.7 out at 44.1 kHz. With two blocks of 64 samples that is 7.2 ms from string to speaker through such an interface and 51 ms through the
  built-in microphone and speakers. With silence and other programs busy, callbacks of 64 samples came at most 1.37 ms apart (a block is 1.33). No input was opened. Evidence: Core Audio's properties and time stamps, M5 Pro, macOS 27.2. Affects: the pedalboard's delay; under 10 ms needs an interface.
- **F-1382** (2027-01-01, measured) A program can make a private aggregate device of an input and an output, with drift correction, without the user: 9 ms, both sides listed. Not started, because that opens the microphone. Evidence: the same trial. Affects: a guitar and speakers on two devices.
- **F-1383** (2027-01-01, unverified, sourced) `cpal` 0.18.2 has no callback with input and output together: two streams, a queue between them, and nothing against the drift of two devices. Evidence: its source, read. Affects: the pedalboard uses Core Audio itself on a Mac.
- **F-1384** (2027-01-01, unverified, sourced) Instrument inputs at their lowest gain are full at +12 dBu (Focusrite Scarlett Solo and 2i2, 4th gen, Focusrite's specifications), +12.5 (Universal Audio Volt 2, 2nd gen) and +16 (MOTU M2), the last two from shops' listings only. With 1 V at full scale, as our pedals have it, +12 dBu needs a trim of +12.8 dB.
  Evidence: `notes/pedalboard.md` (Input level). Affects: how hard the distortions are driven.
- **F-1385** (2027-01-01, estimate) All eleven effects on one board take about 60 % of one core of an M5 Pro with a guitar, adding up the dearest figure in each one's note; wah, distortion, phaser and chorus take 22 to 32 %. Not measured together, nor in blocks of 64 samples. Affects: how many pedals fit.

## In a browser

- **F-600** (2026-12-30, measured) All 23 synths that make sound by themselves run in a browser with the plug-in's own panel and engine, as two WebAssembly modules that exchange messages. In headless Chromium and WebKit every one opens, sounds from a key and shows
  that key; Poly-S78's knobs, pedal, patches and MIDI volume work, Mono-K78's cables, Sample-F83's sounds, and the rhythms of the four drum machines. Evidence: `web/test.mjs`, 23 of 23 in both. Sample-F83 records
  and is drawn on while it plays: `apart_` tests in `plugins/samplef83`. Limits: Desk-E71's sequencer was tried only cell by cell, in `crates/synth-surface/src/mirror.rs`; no real Safari, phone, touch or MIDI keyboard was tried,
  and nobody has listened.
- **F-601** (2026-12-30, measured) Their engines take 0.5 to 11 % of a core of an M5 Pro with eight keys held, in blocks of 128 samples, with the first patch; the most are Frankensynth-26 (11 %) and Twin-Y77 (8 %). No block took more than 12 % of its time. Evidence:
  `web/cost.mjs`, in Node. Limits: a browser's audio thread wasn't timed, nor a slower computer.

## Panels

- **F-39** (2026-12-28, measured) Mono-82's panel has the SH-101's sections and controls in the original's order, checked
  against a photo of a grey one from above (commons.wikimedia.org, `SH-101.jpg`) and the [owner's
  manual](https://www.manualslib.com/manual/1029350/Roland-Sh-101.html?page=31). It leaves out the sequencer, key transpose,
  the power switch and the sockets. It adds a velocity slider, in VCA, and a clock knob in place of the external clock
  socket. The bender's VCO slider counts semitones, 0 to 12 as in the manual. Evidence: `demo/monor82.png`.
- **F-44** (2026-12-28, measured) Poly-82's panel has the Juno-60's strip of sections in the original's order, checked against
  [Roland's photo](https://articles.roland.com/wp-content/uploads/2021/02/JUNO-60_LK-TOP_IMG_0031-1536x1024.jpg). It leaves out the arpeggiator (there was no shared one yet; there is now, F-40), key
  transpose, the power switch and the tape controls. Tune sits where the power switch was, velocity where the arpeggiator
  was, and the preset display fills Memory. Evidence: `demo/polyr82.png`.
- **F-57** (2026-12-28, measured) Duo-78's panel has the Mk III's sliders, routing switches, boxes and signal lines in the original's
  order, checked against photos of a Mk III and of Korg's reissue. It leaves out the external audio input and the sockets. Our
  additions sit beside the keys: a bend range, five semitones by default, and a volume. Evidence: `demo/duoa78.png`.

- **F-95** (2026-12-29, measured) Quad-78's panel has the Jupiter-4's sections, sliders, signal lines and button rail in the original's order, checked
  against photos on Wikimedia Commons (`Roland Jupiter-4, PNW SynthFest 2013.jpg`) and the owner's manual. The preset display replaces the
  preset and memory buttons, and WRITE, PROTECTION and MANUAL with them; EXT CLOCK, a note value, replaces the clock socket. It leaves out the
  power switch and the OVERLOAD light. Evidence: `demo/quadr78.png`.

- **F-110** (2026-12-29, measured) Digi-83's panel has the DX7's sliders, membrane buttons, display and printed charts in the original's order, checked against
  photos on Wikimedia Commons ([whole](https://commons.wikimedia.org/wiki/File:Yamaha_DX7.jpg), [buttons](https://commons.wikimedia.org/wiki/File:Yamaha_DX7_settings.jpg)).
  The two memory-protect buttons became the cartridge's LOAD and SAVE, and function button 8 the ORIGINAL/CLEAN switch. EFFECTS, EDITOR and the drawer
  are ours. Evidence: `demo/digiy83.png`, `demo/digiy83-editor.png`.

- **F-126** (2026-12-29, measured) String-74's panel has the Solina's wooden case, strip of buttons and sideways sliders, and the ensemble's button right of the keys, in
  the original's order, checked against photos of real units. The patch display and EFFECTS, left of the keys, are ours. So are the lights over the buttons. The output switch
  replaces two sockets, and the power switch is left out. Evidence: `demo/stringa74.png`.

- **F-131** (2026-12-29, measured) Phase-74's panel has the Countryman 968's plate, block diagram, two knobs and output switch in the original's
  places, checked against the data sheet's drawing and [a photo](https://www.nicolascollins.com/countryman.htm). The sockets are printed
  terminals, the control input is a printed level follower, and FAULT replaces the battery switch. Values are printed by the knobs. Evidence: `demo/phasecm74.png`.

- **F-218** (2026-12-29, measured) Table-82's panel has the Wave 2.2's blue plate, two rows of knobs in white frames, display, keypad, page keys and printed lists in the original's order, checked against a
  [photo on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:PPG_Wave_2.2_front_panel.jpg) and the manuals. SEQU. CLOCK, a note value, replaces the display's brightness knob; the PANEL key opens our drawer, where the original turns the knobs to a second
  set of functions; the sequencer's modes and LOOPS aren't in the printed lists. Evidence: `demo/tablep82.png`.

- **F-224** (2026-12-29, measured) The dark band over some demo pictures was the title bar of the test host's window, not part of a panel. Evidence: `scripts/auhost.m` (`shot`).
- **F-225** (2026-12-29, measured) No panel is larger than 1440 by 796 points with its drawer shut. With the drawer open Bass-81 is 862 points tall, Digi-83 838 and Table-82 830,
  more than a 13-inch screen has below the menu bar beside the host's own controls, so a drawer now opens at the scale that fits. Tested as a calculation, not on such a screen.
  Evidence: `crates/synth-panel/src/screen.rs`.
- **F-249** (2026-12-29, measured) Octa-80's panel has the OB-Xa's sections, knobs, buttons and lettering style in the original's order, with its blue lines, wooden ends and the levers left of the keys,
  checked against a [photo on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Oberheim_OBX-a_Front.jpg) and the owner's manual. BALANCE is beside VOLUME, and SPLIT, DOUBLE, LOWER and UPPER are in one row
  under the oscillators, as there; a second LOWER and UPPER are between the levers' two knobs. Ours: the boxes for split point and transposition, the coloured titles and the bars over the keys, SPREAD, VARIATION, and
  SAW and SQUARE beside the levers, where the original has a pull switch. The patch display, GATE, LEARN and EFFECTS take the place of the program buttons, WRITE and the cassette controls. Evidence: `demo/octaob80.png`.

- **F-334** (2026-12-29, measured) Drum-80's panel has the TR-808's twelve columns with their orange and white knobs, cream labels, tempo dial, table of step lengths and sixteen buttons in red, orange, yellow and white, checked against photos on Wikimedia Commons
  ([front](https://commons.wikimedia.org/wiki/File:Roland_TR-808_(large).png), [at an angle](https://commons.wikimedia.org/wiki/File:TR-808_-_MIM,_Phoenix_(2019-08-30_14.59.26_by_Bryan_Pocius)_(cropped).jpg)). START BY, LAST STEP and OUTPUTS are ours and take the place of the
  mode switch, the rhythm selectors and the intro; the drawer with all rows is ours. Evidence: `demo/drumr80.png`, `demo/drumr80-pattern.png`.

- **F-477** (2026-12-29, measured) On all 27 plug-ins, pointing at a control or a jack changes no word on the panel; after half a second its label comes, inside the panel and off the control and its scale, at 0.7, 1 and 2 times
  the design's size with the longest value. A control that a controller message moves shows its value in place of its printed name, or beside it if it has none, without spilling onto another value; automation, patches, live control and the
  wheels light nothing. At rest the panel neither paints nor asks to be woken. Tested with simulated messages and photographed on eleven panels; not tried with a controller connected, nor in Logic.
  Evidence: `crates/synth-panel/src/check.rs`, `notes/labels.md`.
- **F-481** (2026-12-29, measured) The glow on played keys changes no sound and nothing else on a panel. All 508 renders of `same_sound.py` are the same to the bit; each of the 28 plug-ins' panels is the same picture with it off, at rest and with keys down, as
  before the change, but for moving lights that differ as much between two runs of one build; with it on, only what plays is lit, on every synth and drum machine, in every state of the panel. Counting strikes on the audio thread costs less than can be measured: the difference is within 0.02 % of a core, inside the spread between runs.
  Its brightness goes up in even steps: 0.012 to 0.016 in OKLab for every 22 of velocity on a white key. Photographed and filmed in our own host with simulated messages; not tried with a keyboard connected, nor in Logic.
  Evidence: `crates/synth-panel/src/check.rs`, `crates/synth-panel/src/glow.rs`, the glow job of `scripts/check.sh`.
- **F-1330** (2027-01-01, measured) Listing the pins of a matrix (`Board::cables`) looked at every pair of jacks. It now looks at the holes there are, and Desk-E71's panel asks once a picture instead of up to four times. For two matrices of 60 by 60 with 60 pins, one list takes 6 to 7 µs
  instead of 61 to 67 in a release build, and 0.13 to 0.18 ms instead of 3.0 to 5.6 in a test build. Evidence: `a_matrix_takes_a_pin_in_every_hole` and `a_pin_stays_within_its_matrix` show the same lists in the same order; pictures of Desk-E71 and Grid-E71 with the 16 patches of most pins are the same to the byte.

## Effects

- **F-65** (2026-12-28, measured) With the effects off, every synth sounds exactly as it did without them: all patches, rendered
  offline before and after the change with one compiler, are the same files byte for byte. The older parameters keep their ids.
  Evidence: `crates/synth-dsp/src/fx/tests.rs` (off passes every sample unchanged) and the 5 synths' patches in `patches/`.
- **F-66** (2026-12-28, measured) Switching one on at a mix of 15 to 50 % changes the level, on pink noise and on a saw chord, by -1.1
  to +0.1 dB (chorus), 0 to +0.9 (echo) and -1.3 to +0.2 (reverb). Summed to mono the chorus and reverb lose up to 2.2 dB.
  Evidence: `crates/synth-dsp/src/fx/tests.rs`.
- **F-67** (2026-12-28, measured) Cost at 48 kHz on an Apple M5 Pro: EQ 0.04 % of one core, chorus 0.12, echo 0.04, reverb 0.22.
  Off they cost nothing, and once a tail has fallen below -120 dB they rest at under 0.01 %. Evidence:
  `cargo run --release -p synth-dsp --example fx_cost`.
- **F-68** (2026-12-28, measured) The reverb's decay is within 5 % of its knob from 0.8 to 3.5 s. A bass cut of 5 dB takes off 4.8 dB at
  40 Hz, 3.1 at 150 Hz, 1.5 at 300 Hz and 0.2 at 1 kHz. Evidence: `crates/synth-dsp/src/fx/tests.rs`.
- **F-69** (2026-12-28, unverified, sourced) The [recipe](https://reverbmachine.com/blog/tears-for-fears-everybody-wants-to-rule-the-world-synths/) for "Everybody Wants to Rule the World"
  puts a Prophet-5 plug-in's own chorus on the chords at 40 % dry/wet with some compression, and at 50 % on the repeated note with
  5 dB less bass. It gives no rate, depth or EQ corner, so those are ours, and what that plug-in's 40 % means in level is not
  published. Evidence: the two patches in `patches/polys78/songs`.

- **F-127** (2026-12-29, unverified, sourced) The Countryman 968's [data sheet](https://www.nicolascollins.com/semi-conducting/pictures/968brochure.pdf):
  a delay of 100 µs to 30 ms, exponential in its control ("LOG⁻¹" on the panel), shortened by a positive control; an envelope follower with a
  1 ms attack and a 100 ms release; slewing of 0.5 ms per ms shorter and 10 ms per ms longer, measured from 0.5 to 1.5 ms; 1 kHz control bandwidth at 1 ms; half a volt
  covers the whole range at full sensitivity; the bias is worth ±2 V; clipping above +12 dBm. The output switch has direct, both and
  delayed, and there is no feedback control. A seller's text says the later 968A was
  [used at the Radiophonic Workshop](https://www.matrixsynth.com/2018/04/countryman-associates-type-968a-phase.html).
- **F-520** (2026-12-30, unverified, sourced) The Countryman 968 is a phaser: six all-pass stages of 22 kΩ, 22 kΩ and 0.01 µF, each with a light sensor and 1 MΩ to ground, and one lamp for all six. Source: the maker's
  hand drawing, page 19 of Nicolas Collins's ["Pea Soup" – A History](https://www.nicolascollins.com/texts/peasouphistoryOLD.pdf) (2011). The delay of low notes is 12 RC, so the data sheet's 0.1 to 30 ms needs 833 Ω to 250 kΩ, and at BOTH there are
  three notches, at 0.268, 1 and 3.73 times a stage's corner. The follower's 3.3 µF empties in 165 ms with the sensitivity at ZERO and 113 at MAX, for the data sheet's 100. The data sheet's slew rate (F-127) is
  the time for each millisecond of delay: 0.5 ms to shorten, 10 to lengthen. Drawing and data sheet disagree on the control input's polarity and the bias's worth. Evidence: `notes/phase-unit.md`. Affects: Phase-Cm74.
- **F-521** (2026-12-30, measured) In the BBC's 1982 film the box held its delay at its shortest: against the film's three dry explosions, the three through the box have the tone of six stages at BOTH with 0.07 ms. That leaves 1.4, 1.3 and 1.6 dB of
  5.4, 5.0 and 5.9, from 0.3 to 8.5 kHz; the third was not used to find the 0.07. The dry hits differ from each other by 1.0. A plain delay fits as well, so this shows the switch at BOTH and not the stages. No notch moves in the two hits searched. Evidence: `notes/phase-unit.md` (What the film says).
- **F-522** (2026-12-30, measured) The fault's whistles are one tone sweeping past others: three of them, all near the end of one hit, pass a second tone 27.0, 27.3 and 27.0 kHz after the first, and a third 22.6, 22.6 and 22.5 kHz after that. So it runs at least 50 kHz past hearing, and what is heard is
  a difference. Whether the fixed tones are in the box or in the recording chain can't be told. The first (0.24 to 0.34 s) probably come while the delay is still at its shortest (measured from 0.05 to 0.3 s), which speaks against a stage left without light and a follower that fails at low level. The cause is unknown. Evidence: `notes/phase-unit.md` (The cause isn't known).
- **F-523** (2026-12-30, measured) Phase-Cm74's FAULT, set on two of the film's boxed hits and fed the film's dry ones, is 3.7 dB from the third by eight bands and 0.1 s over 0.9 s, where the healthy unit is 6.5 and the dry hit 6.4; from a shorter dry hit 7.7, 10.2 and 10.1. The
  film's own three differ by 3.8 to 7.0. This shows the right amount of treble, not whistles: steady hiss as strong scores 3.2 and 7.6. The whistles rest on F-522 and on counts. A second, from 0.4 to 1.1 s: 20 to 43 in the film, 13 to 40 in ours; after 1.1 s 4 and 10 against 32, so ours has too many there. When they start (4 dB below the peak) and that their level follows the sound's peak are our rules; the film allows others. That a whistle is a V, and when they start, came from an earlier look at all three hits. Evidence: `notes/phase-unit.md`.
- **F-524** (2026-12-30, measured) Phase-Cm74's lowest notch is where its DELAY says within 2.5 % from 0.1 to 30 ms at 44.1, 48 and 96 kHz; at 4 ms all three notches cut more than 40 dB, and there is no fourth. The upper notches are low near the top of the band: at 0.07 ms the second is at 16.7 kHz at 48 kHz, where the circuit has it at 27.3 (calculated). The delay shortens by 1 ms in 0.9 ms with its smoothing and lengthens in 9.9. What of the whistles
  could fold is more than 33 dB below them. Switching it on at a mix of 15 to 50 % changes the level by 0.3 to 0.8 dB. It costs 0.12 % of one core at 48 kHz on an M5 Pro. Evidence: `crates/synth-dsp/src/fx/tests.rs`, `cargo run --release -p synth-dsp --example fx_cost`.
- **F-525** (2026-12-30, estimate) Assumed in Phase-Cm74, not sourced: digital full scale is the original's clipping level, so full sensitivity moves the delay 8.7 times its range at full scale; the sensitivity knob is a square law; the light sensors are alike and their delay
  moves evenly in octaves; whistles end at 18 kHz. No working unit was measured: a [demonstration of a 968A](https://www.youtube.com/watch?v=HfpHJEsXx84) neither shows nor rules out the three notches (six stages, a plain delay and four or eight stages leave 3.3 to 3.4 dB in ten held chords, though the
  same test finds notches planted in them). Affects: any claim that it sounds like a 968.
- **F-263** (2026-12-29, measured) The effects run in this order: EQ, compressor, drive, phase, chorus, echo, reverb. A new one's parameters come after
  all the older ones, whichever effect they belong to: the echo's note comes after the compressor's. Against the build before, all 341 sounds that
  `scripts/same_sound.py` renders (every patch, and every synth as it opens) are the same to the byte, and a Mono-82 and a Poly-78 project saved by the older build
  with five effects on renders the same file in both. Evidence: `BLOCKS` in `crates/synth-plugin/src/effects.rs`, `scripts/same_sound.py`.
- **F-264** (2026-12-29, unverified, sourced) The dbx 160 of 1976 has three knobs: threshold (10 mV to 3 V), compression (1:1 to infinity) and output gain
  (±20 dB). Its [manual](https://www.manualslib.com/manual/3334646/Dbx-160.html) gives true RMS detection with feed-forward gain reduction, 63 % of the change done after 15, 5 and 3 ms
  for steps of 10, 20 and 30 dB, and a release of 120 dB a second. The later 160XT's [manual](https://www.manualslib.com/manual/1392726/Dbx-160xt.html?page=18) couples
  two units by adding their power. The detector is that of [US patent 3,681,618](https://patents.google.com/patent/US3681618).
- **F-265** (2026-12-29, measured) One average explains all four of those times: a mean square with a time constant of 36.2 ms falls by 120 dB a second, and does 63 % of a
  change after 16.3, 6.9 and 2.9 ms for 10, 20 and 30 dB. The compressor is that average, with no other setting for speed. Its curve is within
  0.15 dB of straight lines that meet at the threshold, from 1:1 to infinity, 40 dB below it to 20 above. Both sides are turned down by the same
  amount. Evidence: `crates/synth-dsp/src/fx/tests.rs`.
- **F-266** (2026-12-29, estimate) Assumed in the compressor, not sourced: that the 160's knee is sharp (the 160XT's manual offers the sharp knee as one of two),
  that its two sides are linked by power as in the 160XT, though the 160 is mono, and a threshold of -40 to 0 dB of full scale. The distortion the manual gives is left
  out. No original was measured. Affects: any claim that it sounds like a 160.
- **F-267** (2026-12-29, measured) The compressor costs 0.03 % of one core at 48 kHz on an M5 Pro while it works. Switched off, it and every other effect measure 0.003 %, which includes
  making the test's sound. Evidence: `cargo run --release -p synth-dsp --example fx_cost`.
- **F-268** (2026-12-29, measured) On Digi-83's Finger Bass, played soft and hard in turn, the compressor at -34 dB and 5:1 brings the hard notes from 9.4 dB above the soft ones to
  3.4 dB. Evidence: `demo/effects-compressor.m4a`, by `scripts/effect_demos.sh`.
- **F-269** (2026-12-29, measured) An echo in time keeps to the tempo without a click through jumps, ramps, a tempo that wavers and one that stops. While a song slows by 2 beats a minute each second, its
  echoes stay within 0.1 dB. Through the Audio Unit, a quarter note's echo comes after 1 s at 60 beats a minute, playing or stopped, and also once the
  host gives no tempo any more; after 0.5 s if it never gave one. Evidence: `crates/synth-dsp/src/fx/tests.rs`, `scripts/check.sh`.
- **F-148** (2026-12-29, measured) Tape-70 turned round twice gives the phrase back to within 0.00075 of full scale; played from the middle of
  a song it is within 0.000001 of playing through. DRIVE at 25, 50 and 100 % puts the third harmonic at -36, -21 and -13 dB and changes the
  level by +0.9, +0.6 and -2.2 dB; what folds back is at -119 dB. WOW at its most moves the speed by about 1.5 % either way.
  On an M5 Pro at 48 kHz it costs 0.02 % of one core stopped or recording, 0.6 % playing and 1.0 % at four times backwards. Evidence:
  `crates/synth-dsp/src/tape/tests.rs`, `cargo run --release -p synth-dsp --example tape_cost`.
- **F-149** (2026-12-29, estimate) Assumed in Tape-70, not sourced: the wow's rates and depths, the saturation curve and treble loss of DRIVE,
  the shape of the motor's curve, and that the sound fades below an eighth of the speed. There is no hiss, and no real machine was
  measured. Affects: any claim that it sounds like a particular recorder.
- **F-1430** (2027-01-01, measured, fixed) When a host says that it plays while the song stands still, Tape-70 at SONG played the same bit of its phrase over and over, and in the recorded bar it recorded over the phrase with blocks of 64 samples. Now it is silent, as the synths' patterns are, and keeps the phrase. Filter-Ma74's SONG SYNC goes on at the song's tempo then.
  Where the song first stands can't be told from a start, nor where it goes on from the same place from standing: one block may sound or be recorded at the first, and is missing at the second. Evidence: `a_song_that_plays_without_moving` in `plugins/tape70/src/review.rs`. Whether a real host does this isn't known. Fixed in cced7cde.
- **F-1434** (2027-01-01, measured, fixed) When the tempo jumped in the middle of a block while Tape-70 recorded bars of the song, what it had recorded before was lost: from 120 to 180 or 90 bpm with blocks of 1,024 samples and more, to 60 from 512. Now the first half of the phrase is as loud with every block size from 64 to 2,048, for seven tempi from 60 to 180. Bars and tape still drift apart, as the manual says.
  Evidence: `a_tempo_that_jumps_while_it_records` in `plugins/tape70/src/review.rs`. Fixed in 371df9e6. Affects: Tape-70, also in 0.3.0.
- **F-150** (2026-12-29, unverified) While Tape-70 has a phrase to play or a bar to wait for, it reports a tail without end so that a host keeps
  calling it in silence. The offline host reads that back; how Logic treats it, in playing and in a bounce, has not been tried.

- **F-514** (2026-12-30, measured) What is known of the Eventide H910, from its instruction and technical manual, theory pages 21 to 27: 33.5 kHz, 10 bits
  between a 2:1 compressor and expander, 20 Hz to 12 kHz within 1 dB, a read clock of 16.5 to 67 kHz, a read point that drifts through 1024 samples, and
  a splice that fades to a copy 512 samples later and back over 1024 samples of the output, whatever the sound does. An Eventide engineer says 11 bits; the
  manual's counter goes to 1024. Not found in any source: the compressor's timing, the rate of the anti-feedback circuit, the output filter.
  Evidence: `notes/pitch-shifter.md` (The machine), with links. Affects: Pitch-Ev75.
- **F-515** (2026-12-30, measured) One pass through Pitch-Ev75 shifts by what it is set to within 0.1 cent, from -1200 to +1200 at 22.05 to 192 kHz, in both sounds, for steady sines that turn a whole number of times in a splice; for others see F-1437. CLEAN is the
  same as the pass-by-pass calculation of two fading read points to -96 dB, at 48 kHz, with 3 cents down each 90 ms at 84 % and 14 up each 65 ms at 88 %: what
  rings on sinks on one side and climbs on the other. 1975 is flat within 0.8 dB from 30 Hz to 12 kHz, and its grain is 55 dB below a sine near full level and 47 dB below one 20 dB
  softer. Its loop loses 1.5 % more each time round than FEEDBACK says, so that it ends: at up to 98.5 %, and at 98.9 % below 48 kHz, both sounds are gone in the time the host is told, at 22.05 to 192 kHz. At 110 % either stays below 12 dB over full scale. One
  instance costs about 0.6 % of a core of an M5 Pro. Evidence: `crates/synth-dsp/src/shifter/tests.rs`, `scripts/check.sh` (`pitchev75`).
- **F-1437** (2027-01-01, measured) F-515's 0.1 cent is true only for a steady sine that turns a whole number of times in a splice. For any other, the splices make neighbours that can be stronger than the pitch that was asked for. A sine of 440 Hz an octave down has its strongest partial 57 cents above it in 1975 and 165 below it in CLEAN; at +702 cents, 23 above and 53 below. At -9 cents it is right within 1 cent.
  Evidence: `the_strongest_partial` in `plugins/pitchev75/src/review.rs`. Affects: F-515. The manual claims no figure.
- **F-1436** (2027-01-01, measured, fixed) If a host gave an effect no main input, the effect took what the host had left in the output buffer for its input: 0.5 left there came out of Tape-70 as 0.5, and louder out of Pitch-Ev75. That was in our copy of nih-plug, so it was true of every effect and Insert. Now it is silence.
  Evidence: `inputs` in `crates/review-host/src/checks.rs`, in five plug-ins, with no input, with input and output in the same memory, and with a side chain alone; `a_used_output_buffer` in `plugins/monok78/src/review.rs` for a synth without an input, which was right before too. Whether a real host leaves the input out isn't known. Fixed in 618833ba. Affects: `vendor/nih_plug`.
- **F-1435** (2027-01-01, measured, fixed) After a host's reset a synth with its chorus or reverb on played the same notes differently: the chorus by up to 0.34 in a sound that peaks at 0.38, the reverb by 0.11 in 0.36. Their sweeps went on from where they were. So did those of Chorus-R82 and Ensemble-A74, and the clock of Flange-Eh78's delay chip. Now all of them start anew, and the take is the same to the last bit with any pedal on and with all eight.
  Without a reset nothing changes: `Effect::renew` is called only by `Slot::clear`. Evidence: `after_a_reset_it_is_as_a_new_one` in `crates/synth-dsp/src/fx/tests.rs`, `a_cleared_board_is_as_new` in `crates/synth-plugin/src/effects/tests.rs`, `a_reset_with_a_pedal_on` in `plugins/monok78/src/review.rs`. Fixed in fc87be79. Affects: F-1010, every synth with the pedalboard.
- **F-516** (2026-12-30, measured) At the same FEEDBACK, noise in 1975 rings on longer than in CLEAN, whose fades between two unlike places take some level off each
  pass: at 84 % and 90 ms it falls 14 against 19 dB a second, at 88 % and 65 ms 15 against 18. 1975 matches CLEAN with FEEDBACK 3 to 6 % lower; a held
  note differs more, by its pitch. Evidence: measured through the plug-in, 1 s of noise. Affects: Pitch-Ev75's manual.
- **F-517** (2026-12-30, estimate) Assumed in Pitch-Ev75, not sourced: 10 ms for the compressor and the expander, which listen to the same samples; an
  anti-feedback that turns round each time the delay has moved 0.48 ms, by at most 15 cents; a filter of two poles at 17 kHz before the converter and one of four after it, fitted to be flat to 12 kHz; and a converter that clips
  6 dB above digital full scale. No real unit was measured. Affects: any claim that 1975 sounds like the original.
- **F-518** (2026-12-30, measured) An expander that listens to its own output at the host's rate, not to the converter's samples, is ahead of the compressor inside a click: at 96 kHz a click in a loop
  of 97 % then went round for ever, 37 dB below full scale. Pitch-Ev75's expander hears the same samples as the compressor and undoes it exactly, before the output filter.
  Without the further 1.5 % a loop of 98.9 % at 0 cents still went on, at 44.1 kHz near 11.45 kHz: a second review found it, and why isn't proved. Evidence:
  `a_loop_just_below_100_percent_ends_when_it_says_at_any_sample_rate` in `crates/synth-dsp/src/shifter/tests.rs`.

- **F-183** (2026-12-29, measured) The Drive pedal keeps a synth's level within 6.5 dB over the whole of its knob. Averaging the clipping between samples keeps what folds back at least 32 dB below a 3.1 kHz note driven hard.
  It is off by default. Its curve and its slight lean, which adds even harmonics, are ours and follow no particular pedal. Evidence: `crates/synth-dsp/src/fx/tests.rs`.
- **F-184** (2026-12-29, measured) The other synths and Talk-77 are unchanged by Bass-81's shared parts and the Drive pedal: their 197 patches with a demo phrase render the same
  files, byte for byte, as before. Evidence: `scripts/demo.py` with each build.
- **F-1011** (2027-01-01, measured, fixed) One sample that isn't a number silenced eight of the 13 effects there were until a reset and stopped the compressor compressing (0.200 at the peak instead of 0.119); one of 1e30 left an echo 60 dB too loud after 20 s. Now whatever isn't a number, or is
  louder than 1,000 times full scale, is silence to every effect and to every synth that hears a track, and an effect that breaks all the same is cleared. All of them, and Fuzz-Eh70 since, then play as if the sample had been silence, to the last bit, also while bad samples last.
  The same goes for a synth's engine: if what it gives isn't a sound, it is silent for that block and starts anew. A note's velocity, and pressure, count as 1 at most: one of 1e30 had made Poly-R82, Poly-S78, Frankensynth-26 and Wire-Om75 give no numbers until a reset.
  14 guards of single effects went; the pedals' limits of 10 times full scale and Mono-K78 Insert's of 14 stay, as their circuits are solved within those. 130 renders of ordinary sounds, ten settings of each effect, are the same to the last bit.
  Evidence: `crates/synth-dsp/src/door.rs`, `a_bad_sample_is_silence_to_every_effect`, `check_door` for each effect's plug-in. Affects: every new effect, which needs no guard of its own.
- **F-1530** (2027-01-01, measured) A plate of 2 m by 1 m by 0.5 mm has 26,548 resonances from 20 Hz to 20 kHz, 1.3 to 1.4 in each hertz at every pitch. All of them can be played in stereo for 2.9 % of one core of an M5 Pro at 48 kHz, 4.1 while the damper moves (cycles at 4.5 GHz; the median block took 5.1 % in time on a busy computer), when they are worked out in bands 500 Hz apart once in 32 samples.
  Every resonance at every sample takes 95 %, a grid without losses 68 %. The method itself is 101 dB below the exact sum after its first 8 ms and 73 dB below in them; with neighbours sharing a loss, 51 to 82. Evidence: `crates/synth-dsp/src/modal.rs`, `fx/plate_tests.rs`. Affects: anything made of many resonances.
- **F-1531** (2027-01-01, measured) Plate-Et57's formulas give EMT's three printed decay curves within 6.7, 7.2 and 4.3 % (rms), at most 20 %, with two fitted values for heat (28 and 31 % below tables of steel; at high frequencies 1.38 per second where Russo's SAE 1010 gives 3.59, so they may hide another error), one number for the rest of the steel's loss, and a porous sheet at 6.0, 11.2 and 47 mm. The distances and the sheet's resistance are fitted. Evidence: `it_dies_away_as_emt_printed`.
- **F-1532** (2027-01-01, measured) The EMT V 54 amplifier, by formulas from its parts, is within 0.3 dB (way in) and 0.6 dB (way out) of ngspice from 50 Hz to 15 kHz. Its last stage isn't even: it loses about 4 dB at 15 kHz. Its bass switch gives 6.3, 11.3 and 16.2 dB at 50 Hz. The 4, 10 and 16 dB that the manual prints are the transistor amplifier EMT 162's, at 80 Hz and with other capacitors. Evidence: `scripts/plate_circuit.py`, `the_valve_amplifier_is_as_ngspice_has_it`.
- **F-1533** (2027-01-01, measured) Measured responses of a real EMT 140 exist: Greg Hopkins', 15 of one unit, under Creative Commons Attribution as a page that isn't Hopkins' says, without a version. Below 500 Hz it rings as EMT's undamped curve says, within about 15 %; above, it loses treble faster, 1.43 s against 2.5 at 4 kHz. Why isn't known. Below 100 Hz, extrapolated from 6 to 7 s, it takes 20 to 37 s at 40 Hz and 9 to 15 at 80. DARK follows it within 8 % rms from 125 Hz up, with four fitted numbers. Evidence: `notes/plate-et57.md`, `the_second_plate_dies_away_as_a_recorded_one`. Affects: Plate-Et57's PLATE switch, which has both.
- **F-1534** (2027-01-01, estimate) The coil's 0.19 g and the pickup's resonance at 494 Hz in Plate-Et57 come from no source: they are fitted so that the valve amplifier's unit lands in the middle of the field that EMT's manual allows at 2 s, 0.6 dB rms from it. That field is headed EMT 140 TS, the transistor unit. Evidence: `the_whole_unit_is_within_emts_tolerances`. Affects: any claim about its tone.
- **F-1535** (2027-01-01, measured) In bands with few resonances a decay time read from one pair of places scatters: at 63 to 250 Hz the engine gives up to a third more or less than the formula, and an independent sum in Python gives the same within 0.05 s. Affects: how to read a plate's recorded decay below 250 Hz.

## Vintage choruses

- **F-45** (2026-12-28, unverified, sourced) The Dimension D's service notes give each mode's delay range and sweep time: 8 to 12 ms and
  5 to 10 ms in 4 s, then 6 to 9 ms twice in 2 s, with the two sides opposed. This is enough to build one from the
  circuit, but no recording we may use was found to check it against. Evidence: `notes/vintage-choruses.md`.
- **F-561** (2026-12-30, unverified, sourced) The CE-1's delay is 1.28 to 4.1 ms: its factory schematic ([copy](https://generalguitargadgets.com/wp-content/uploads/BossCE-1v1.gif), board ET-10D) has a 512-stage MN3002 whose clock's period
  is marked 5 to 16 µs. That agrees with the 1.28 to 4.27 ms we had second-hand. The oscillator's parts are on it, but its rates are not worked out yet. No recording of a CE-1 found. Evidence: `notes/vintage-choruses.md`.
- **F-562** (2026-12-30, unverified, sourced) A real CE-3 pedal has been recorded with its dry signal, under CC BY 4.0. The Solina's ensemble has been measured (F-119). Evidence: `notes/vintage-choruses.md`.
- **F-124** (2026-12-29, measured) Ensemble-74 is String-74's ensemble with a mix knob. Off, it passes the sound unchanged to the bit. It costs
  0.13 % of a core. Evidence: `scripts/check.sh`, `cargo run --release -p synth-dsp --example fx_cost`.
- **F-75** (2026-12-28, measured) At its default mix Chorus-82 gives the same sound as Poly-82's chorus, which was fitted to
  recordings (F-31, F-32), to within 0.00001 of full scale on a saw chord, apart from one fixed gain that keeps the loudness.
  Switching it on changes the level by -1.1 to -0.3 dB on pink noise and that chord, and by -0.7 to +1.5 dB on the
  Poly-78 patch Rule the World Chords (+1.5 with both buttons in); summed to mono it loses up to 2.7 dB. It costs 0.09 % of a core. The original's noise is left out. Evidence: `crates/synth-dsp/src/fx/tests.rs`
  (`the_classic_sweeps_...`), `cargo run --release -p synth-dsp --example fx_cost`.

## Effects to build

For `notes/next-effects.md` and the design in `notes/phase-se68.md`.

- **F-1160** (2026-12-31, measured) The solver has valves, and with them an amplifier of four triodes under feedback and a side chain with a 6AQ5A agree with ngspice: gains within 0.03 dB from 20 Hz to 15 kHz, and eleven tones, far into clipping, within 0.3 % in level and 0.5 dB in every harmonic above −80 dB.
  Koren's equation has to be changed for it: how softly a valve opens is a number of volts, so that a valve bends with one voltage. Fitted to General Electric's data sheets within 1 % of full scale (12AX7A), about 12 (12BH7A) and 5 (6AQ5A). With Koren's own 12AX7 a stage's plate rests at 130 V, with ours at 110; the LA-2A's drawing says 115. Evidence: `scripts/valve_stages.py`, `scripts/leveler_circuit.py`, `crates/synth-dsp/src/solver/valves.rs`. Affects: the Fairchild, the Pultec, Fender's tremolos.
- **F-1161** (2027-01-01, measured) A T4 cell can be fitted from recordings of a whole LA-2A, dry and compressed: its output, taken back through the amplifier's curve, gives the volts at the sensor, and so what its side chain heard. The loop is then open.
  The light grows with the power of 4.5 of the panel's volts and falls below 240 Hz; the sensor needs one kind of trap to remember. Fitted to COMPRESS at four places of PEAK REDUCTION. Not fitted, and so the check: another minute of sound at all eight places from 3 to 10, 0.5 to 0.9 dB rms from the recorded gain in COMPRESS and 0.45 to 1.8 in LIMIT. Limit: one unit. Evidence: `notes/comp-te62.md`, `scripts/leveler_match.py`. Affects: Comp-Te62, other light cells.
- **F-1162** (2027-01-01, measured) Five excerpts of SignalTrain are published by themselves, 10 s each, with the paper on [its neural model](https://csteinmetz1.github.io/tcn-audio-effects/). Comp-Te62's gain is within 0.27 to 0.92 dB rms of that unit's, with only our PEAK REDUCTION set to fit, and what is left of the sound is 22 to 28 dB down. The full archive was not fetched. Evidence: `scripts/leveler_match.py`. Affects: F-712, F-564.
- **F-1163** (2027-01-01, measured) The recorded LA-2A behaves in LIMIT as if R7 had about 1.2 kΩ; the drawing of 1965 has 2.7 kΩ. With 1.2 the worst of eight places is 1.25 dB rms off, with 2.7 it is 1.79. Ours has the drawing's. Evidence: `scripts/leveler_match.py --r7 1200`. Affects: Comp-Te62.
- **F-1164** (2027-01-01, measured) An LA-2A is quicker than its reputation: the recorded unit falls by 8 dB within 3 ms, and lets go of half its decibels in well under 0.1 s. The 10 µs of the manual of 1966 and the 10 ms and up to 15 s of Universal Audio's manual for its later 2-LA-2 describe neither. Limit: one unit, and sounds of a minute; what a cell remembers for longer isn't known. Evidence: `notes/comp-te62.md`. Affects: Comp-Te62.
- **F-1166** (2027-01-01, measured) An amplifier of four triodes under feedback can be played as its curve between linear filters. Up to 2 dB below full scale what is left against the solved circuit is about 45 to 52 dB below the sound, with the second and third harmonic within 1.5 dB; in clipping only 16 dB, as grid current moves the bias there. The curve has to come from a ramp that is slower than the treble's lift and quicker than the bass, with the step in its middle taken out, or a quiet sound gets a third harmonic of −48 dB in place of −109. Evidence: `the_quick_amplifier_is_the_circuit` in `crates/synth-dsp/src/fx/leveler_tests.rs`. Affects: Comp-Te62; clean line amplifiers in the Pultec and the Neve.
- **F-1165** (2027-01-01, measured) At PEAK REDUCTION 0 the recorded LA-2A's transformers add little: a third harmonic of 0.1 % at 30 Hz, 0.04 % at 50 and 0.01 % from 100, at 8 to 12 dB below digital full scale. Limit: how many volts that was isn't known; about 2.5 at full scale fits our model. Affects: Comp-Te62, whose transformers are ideal; the Pultec and the Neve.
- **F-1167** (2027-01-01, hypothesis) Something in the recorded LA-2A runs out at the highest settings, perhaps the panel's light: in the tenth of the test file that it turns down most, its LIMIT adds only 0.4 to 2 dB over COMPRESS from PEAK REDUCTION 6 up. In COMPRESS the steps from 8 to 9 and 10 are 2.8 and 2.6 dB, or 3.4 and 1.8 by another reckoning: each file has its own make-up gain, so the steps depend on what is taken as its rest. Ours turns loud bass down up to 6 dB more there. A limit on the light, fitted, lowers the fit's cost by 13 % and the open loop's error at LIMIT 10 from 5.4 to 4.7 dB rms; a limit on the sensor changes next to nothing.
  Unlikely: light from volts that stand still as the cause, because without it the fit costs 12 % more and LIMIT gets worse at every place. Not tried: a source for the panel that sags, and the recorder's own clipping. Evidence: `notes/comp-te62.md`. Affects: Comp-Te62.

- **F-564** (2026-12-30, unverified, sourced) Free recordings of a real studio compressor exist: the LA-2A in [SignalTrain](https://huggingface.co/datasets/drscotthawley/SignalTrain-LA2A), CC BY 4.0, about 20 GB, with the dry sound. Not downloaded.
  None found for the 1176, the Fairchild, the Pultec or a tape recorder. Affects: the order in `notes/next-effects.md`.
- **F-565** (2026-12-30, estimate) The Uni-Vibe's two notches, calculated from its parts and one unit's measured ranges: 167 Hz and 9.5 kHz with the lamp bright, 8 and 412 Hz with the sensors at their mean, and one at 33 Hz in the dark. The upper is 17 dB deep.
  No sound of a real unit was measured. Evidence: `scripts/vibe_notches.py`. Affects: Phase-Se68.
- **F-566** (2026-12-30, estimate) Calculated: equation 20 of the paper on the Uni-Vibe (DAFx-19, paper 31) lacks the factor tan() of the corner: as printed, with the sensors at their mean and at 48 kHz, the four stages are 34 to 158 dB too loud from 5 kHz down to 50 Hz, and with it they agree with the circuit to 0.01 dB.
  Its correction of each stage at its own corner puts the highest notch 12.9 % high at 96 kHz; plain steps put it 3.1 % low, and 10.6 % low at 48 kHz. Evidence: `scripts/vibe_notches.py`. Affects: Phase-Se68 runs at double rate with plain steps.
- **F-567** (2026-12-30, unverified, sourced) In that paper's listening tests (20 people, three guitar passages) the authors' model was rated nearest to the measured Uni-Vibe in two and second in the third; a second original was rated further from it than the model each time.
  The authors suspect that the second was out of specification. Affects: how close is close enough.
- **F-569** (2026-12-30, unverified, sourced) A wah can be checked against a real one without buying it: [Holters and Zölzer, DAFx-11](https://www.hsu-hh.de/ant/wp-content/uploads/sites/699/2017/10/Holters-Z%C3%B6lzer-2011-Physical-Modelling-of-a-Wah-wah-Effect-Pedal-as-a-Case-Study-for-Application-of-the-Nodal-DK-Method-to-Circuit.pdf) prints the main circuit's parts of a Cry Baby (its inductor 500 mH) with its measured response at three pedal positions, and its level and distortion at 719 Hz. It leaves out the input stage, whose values [ElectroSmash](https://electrosmash.com/posts/crybaby-gcb-95-analysis/) has.
  Affects: the wah is second in the order.
- **F-570** (2026-12-30, unverified, sourced) [EGFxSet](https://egfxset.github.io/), CC BY 4.0, has 690 dry guitar notes and the same notes through a ProCo RAT2, Ibanez Tube Screamer Mini, Boss BD-2, Boss CE-3, MXR Phase 45 and Mooer E-Lady flanger.
  One setting each, and levels evened out, so it can check tone and movement but not gain. The RAT2 is from 2010, after ProCo dropped the LM308 chip that our drawing of the Rat has. Not downloaded. Affects: the Rat is the first clipper; Phase 45.
- **F-571** (2026-12-30, estimate) Madbean's clone of the Electric Mistress sweeps from about 0.9 to 7.8 ms on 9 V and 0.7 to 7.5 ms on 18 V, and its clone of the MXR 117 from about 0.9 to 21 ms: calculated as 512 clock periods of their 1024-stage chip, from its measured clocks (66 to 560, 68 to 715 and 24 to 600 kHz).
  The original Mistress has an SAD1024 with its two 512-stage halves side by side ([redraw](https://generalguitargadgets.com/pdf/ggg_dmist_sc.pdf)), so at the same clock its delay would be half; its real clock isn't known. The 117's own is reported as 30-50 kHz to 1 MHz. Affects: the shared bucket-brigade delay needs its number of stages as a setting.
- **F-572** (2026-12-30, unverified, sourced) The Triangle, Ram's Head, late 1970s and Green Russian Big Muffs are one circuit with different values, by their four redraws, so one plug-in can hold them all. The op-amp version isn't among these. Affects: Big Muff as one plug-in with a version switch.
  Superseded by F-1060 (2027-01-01): checked against traces of real ones, and built.
- **F-579** (2026-12-31, unverified, sourced) Of the pedals and studio units wanted, only the DigiTech Whammy has no drawing at all. What F-563 and F-568 list as seen still stands. New, and seen: the maker's own for the HM-2, CE-3, A/DA Flanger, Bi-Phase, Hi-Fli, Micro Synthesizer, RE-201, Echoplex, 1176, API 550, Aphex II, Dolby 361, EMT 140 and an Ampex 350 tape recorder;
  others' copies for the Small Stone, Small Clone, OC-2, Harmonic Percolator, Systech and Echorec. The maker's own is still missing for those six and the MXR 117, and the BF-2's is listed but not opened. Evidence: `notes/next-effects.md`. Affects: nothing in the order waits for a document.
- **F-580** (2026-12-31, unverified, sourced) The HM-2 can be matched without a pedal: [Boss's service notes](https://archive.org/details/lost_manuals_Boss--HM-2--service--ID10976) give its three tone peaks, 90 ± 10 Hz, 950 ± 50 Hz and 1.3 kHz ± 200 Hz, each raised by 21 dB (+2, -3) from the middle of its knob to full, and pictures of five output waves with their levels for a 200 Hz square wave of 20 mV peak to peak.
  Affects: the HM-2 has its maker's own test to match.
- **F-581** (2026-12-31, unverified, sourced) The A/DA Flanger's oscillator runs from 34.8 kHz to 1.3 MHz by [its maker's calibration sheet](https://moosapotamus.net/2012/01/a-da-flanger-sad1024/), a sweep of 37 to 1. In revisions 3 and 4 that is measured at a CD4047's oscillator pin, which runs at twice the clock that the delay chip gets.
  The chip's two 512-stage halves work side by side in both drawings, so the delay is 0.4 to 14.7 ms; the maker's manual says 0.4 to 14 ms. Affects: the range of the shared bucket-brigade delay.
- **F-582** (2026-12-31, unverified, sourced) From Boss's service notes: the [CE-3](https://archive.org/details/lost_manuals_Boss--CE-3--service--ID10972)'s sweep takes 3 s at its slowest and 0.27 s at its fastest, within 20 %, and it has an MN3207; the [DM-2](https://archive.org/details/lost_manuals_Boss--DM-2--service--ID10964) echoes from 20 to 300 ms. Affects: `notes/vintage-choruses.md`.
- **F-608** (2026-12-31, negative) Fitted to that paper's table 1 and figure 8 alone, with one curve for all four sensors, the model failed its check on figure 9: the notch got up to 2.6 kHz, not 6.9, and three sensors' means were 1.5 to 2 times too high. Those two sources don't settle the bright end; a check on a third did show it.
  Evidence: `notes/phase-se68.md` (The lamp and the sensors). Affects: how the next lamp model is fitted.
- **F-611** (2026-12-31, measured) A recording of an original Uni-Vibe that we may use exists: [14 minutes by Fret Junkies](https://commons.wikimedia.org/wiki/File:Original_Shin-Ei_Univibe_demo_with_Stratocaster_on_clean_amp_%28with_spring_reverb%29.ogg), CC BY 3.0. In two passages at 1.37 Hz its partials move as in our model, which was not fitted to it, with INTENSITY at 8.5 to 9.5: correlation 0.70 and 0.61, where the best of three controls gets 0.56 and 0.51. A third passage says little (0.43 against 0.38), and one at 1.89 Hz nothing (0.23 against 0.28).
  The player says that the knob was at 4 to 5, where ours swings much less; not explained. Faster speeds are not checked. Evidence: `scripts/vibe_recording.py`, `notes/phase-se68.md`. Affects: Phase-Se68, its manual.
- **F-656** (2026-12-31, measured) Phase-Se68's sound path plays from the Uni-Vibe's circuit, ten transistors solved together. Against ngspice, which shares no code, it is within 0.1 dB from 30 Hz to 8 kHz (0.5 on the flank of a notch), and with a 1 kHz tone of 0.5 to 4 V within 1 % and its second and third harmonics within 1 dB.
  Its notches are at 439 Hz with the sensors at their mean (ngspice 437) and at 167 Hz and 9.2 to 9.4 kHz when bright; the formula before, which left out what loads each base, had 412. At full scale a tone of 3.1 kHz folds back 70 dB below itself, one of 5 kHz 59, one of 11 kHz 50. It takes 5.5 to 7 % of one core of an M5 Pro for a chord, where the formula took 0.5 to 1, and 48 % for white noise 10 dB over full scale.
  Evidence: `crates/synth-dsp/src/fx/throb_tests.rs`, `scripts/vibe_circuit.py`. Not tried in Logic. Affects: Phase-Se68; F-607, whose fit used the formula's notches.
- **F-657** (2026-12-31, measured) The unequal loudness of a Uni-Vibe stage's two sides, 1.10 to 1.15 between them on the measured unit, comes from the bias resistors that hang on the emitter: the circuit gives 1.08 to 1.14 by itself. It also decides between Keen's text (3.9 k between the preamp's emitters) and his drawing (3.3 k): the first stage was measured at 1.10, and the circuit gives 1.08 with 3.3 k and 0.96 with 3.9 k.
  Evidence: `scripts/vibe_circuit.py gains`, `notes/phase-se68.md` (Where the sources differ). Affects: Phase-Se68; how to settle a value that two sources give differently.
- **F-658** (2026-12-31, negative) A fixed resistor for the Early effect is wrong for transistors that are overdriven: in the Uni-Vibe's stages it made the clipped sound 5 % too soft and moved harmonics by up to 7 dB against ngspice. Without it they agree within 1 % and 1 dB; in ngspice the Early effect itself changes levels by 0.1 dB and those harmonics by 0.9 dB at most. It stays right for a filter near ringing (F-603).
  Evidence: `it_is_the_circuit_that_ngspice_has`, `scripts/fxmatch.py curve vibe` and `drive vibe`; the trial with the resistor isn't in the repository. Affects: every circuit with transistors that clip.
- **F-665** (2026-12-31, measured) Phase-Se68's oscillator and what drives its lamp play from the Uni-Vibe's circuit too. Against ngspice the speed is within 0.1 % and the lamp's current within 0.02 mA at ten settings. INTENSITY moves the speed by itself, 7 % at the fast end from 4 to 10. It takes 5.7 to 7.5 % of a core for a chord, where the sine took 5.5 to 7.
  Not tried in Logic. Evidence: `crates/synth-dsp/src/fx/throb_tests.rs`, `scripts/vibe_circuit.py lamp`. Affects: Phase-Se68.
- **F-666** (2026-12-31, estimate) Two of that oscillator's parts are not the drawn ones, and both are inferred. 2.2 k for the 4.7 k beside each half of the pedal: as drawn it goes from 0.86 to 4.3 Hz and the measured unit reached 7.6; of the changes tried, only this one gives the fast end and leaves the slow one. Diodes that drop 0.5 V at 10 µA; a clone has 1N4148s (0.37 V), the original's are not known. With 1N4148s the lamp model misses the measurements by 106 to 133 over eight starts, against 72 to 104, and the notch gets to 4.5 kHz at most where 6.9 was measured. Two 1N4148s in a row overshoot (7.5 kHz and more) and miss by 84 to 121, which overlaps. The starts lie around the values in use, which favours the 0.5 V a little.
  Nobody has looked inside a unit for either. Evidence: `scripts/vibe_circuit.py oscillator`, `notes/phase-se68.md` (The oscillator). Affects: Phase-Se68.
- **F-667** (2026-12-31, measured) The lamp and sensor model fitted again with the oscillator from its circuit, agrees better overall with what is published of one Uni-Vibe (67 off against 88 for the sine, with two fewer values in the fit, but two parts chosen by hand from the same unit): every sensor's range within 2 %, but for the first one's darkest, 13 % low; the first sensor's most at 4 Hz within 8 % at INTENSITY 2 to 10, where F-607 had 5 % from 3 on, and 15 % low at 1; figure 9's notch up to 6.2 kHz, drawn 6.9.
  Not fitted, and so the check: when that notch passes 627 to 3792 Hz, 0.8 to 1.2/64 of a turn too late going up and 0.4 to 1.3/64 too soon going down. The recording of F-611 agrees as well as before (0.70, 0.63, 0.43 and 0.25). Evidence: `scripts/vibe_lamp.py`, `scripts/vibe_recording.py`, `notes/phase-se68.md`. Affects: Phase-Se68, the LA-2A.
- **F-668** (2026-12-31, negative) A simplified stand-in for a circuit inside a fit has to be checked against the circuit first: the first refit ignored how INTENSITY loads the oscillator and what a saturated transistor's base takes, so its lamp got 18.3 mA where ngspice has 17.4, and the plug-in's sensors came out 10 % off the fit that they were from.
  Evidence: `driver` in `scripts/vibe_lamp.py` agrees with `scripts/vibe_circuit.py lamp` within 0.06 mA. Affects: the next fit that has a circuit in it.
- **F-669** (2026-12-31, negative) The two resistors that set the Uni-Vibe oscillator's voltage are not exchanged in Keen's drawing, though his text has 8.6 V at the base where the drawing gives 12.3 from 21 V, and exchanged they give 8.7. The Neo-Vibe's drawing has 11.7 V between them, which is right as drawn for a supply of 20 V. Fitted with them exchanged, 2.7 k beside the pedal and the 0.5 V diodes, the lamp model does as well (72 to 122), so the measurements alone can't tell.
  Evidence: the Neo-Vibe's build document, `scripts/vibe_lamp.py --fit SEED upper=4700 lower=3300 series=2700`, `notes/phase-se68.md` (The oscillator). Affects: Phase-Se68.
- **F-720** (2026-12-31, measured) The Cry Baby GCB-95's circuit, with the input buffer that the paper on it names but doesn't draw, agrees with the pedal measured there within 0.42, 0.44 and 0.33 dB rms at heel, middle and toe, from 20 Hz to 20 kHz; at worst 2.2 dB, at 616 Hz in the middle. Without the buffer it is 0.72, 0.83 and 0.66. With 9 V for the paper's 8.15 it is 0.65, 0.41 and 0.46, and closer near the middle's peak, so the supply isn't settled.
  One value is fitted: 55 Ω for the coil's wire, from the heel and the middle; the toe, kept out, went from 0.37 to 0.33. Evidence: `scripts/wah_circuit.py coil parts`, `scripts/measured/wah-*.txt`, `notes/wah-du82.md`. Affects: Wah-Du82.
- **F-721** (2026-12-31, estimate) In that pedal the coil's core doesn't colour the sound: it carries 0.1 mA at most, by our estimate a hundredth of what would saturate a small ferrite core, and with an ideal coil the distortion at 719 Hz is within 1.7 dB of the measured one from −40 to 0 dB. A core that takes energy fits the heel but spoils the toe (0.78 dB).
  Holds for this coil only; older Fasel coils are said to saturate sooner. Assumes that 0 dB in the paper is 1 V rms. Evidence: `scripts/wah_circuit.py loud coil`. Affects: Wah-Du82; whether `Circuit::inductor` needs a core.
- **F-722** (2026-12-31, estimate) The Cry Baby's pot, which nobody has published a measurement of, is probably gentler than an ordinary audio pot: Keen says so in words, and ElectroSmash has the peak at 750 Hz at the pot's "mid position". Logarithmic from the toe with 25 % left at the middle gives 741 Hz there; with the ordinary 15 % it is 911. The recordings of F-724 lean weakly the other way.
  Evidence: `scripts/wah_circuit.py peaks`, `notes/wah-du82.md` (The pot). Affects: how Wah-Du82's pedal feels; change it before a release or not at all.
- **F-723** (2026-12-31, measured) Wah-Du82 plays from that circuit. Against ngspice it is within 0.16 dB from 30 Hz to 8 kHz, and within 5 mV of 2.1 V while the pedal goes from heel to toe in a tenth of a second. A host's steps in blocks of 256 samples stay 89 dB below a tone. It takes 4.6 to 8 % of one core of an M5 Pro for a chord.
  Not heard against a real one, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/wah_tests.rs`. Affects: Wah-Du82.
- **F-724** (2026-12-31, estimate) In two clean recordings of another GCB-95 the peak goes from about 400 to 1750 Hz between the 5th and the 95th percentile; ours, rocked evenly over its whole range of 414 to 2204, gives 439 to 1475 by the same method, and gave 465 to 1656 with a pot of 15 %. Foot and pot can't be told apart there. The low end is weak evidence, as a guitar without a wah gives 310 to 439 Hz. Evidence: `scripts/wah_recording.py`, `notes/wah-du82.md`. Affects: Wah-Du82's range.
- **F-725** (2026-12-31, measured) An effect of ours hears MIDI as an ordinary Audio Unit (`aufx`) once it asks for it: controllers 4 and 11 move Wah-Du82's pedal in our test host, with its window open or closed, and a saved project keeps the place. If Logic sends such a unit none (F-151, unverified), a pedal there needs a controller assignment; not tried.
  Evidence: `wahdu82` in `scripts/check.sh`, `crates/synth-plugin/src/outboard.rs`. Affects: every effect that a foot could play.
- **F-810** (2027-01-01, measured) Drive-Pc79 plays from the ProCo Rat's circuit, on which two redraws and a clone's parts list agree but for where the follower's gate rests, worth 0.4 dB. Given the same model of the chip, ngspice, which shares no code, is within 0.05 dB from 30 Hz to 8 kHz at three settings of DISTORTION, and within 0.3 % and 0.5 dB in level and harmonics for sixteen tones of 3 mV to 1 V.
  Not tried in Logic. Evidence: `crates/synth-dsp/src/fx/rat_tests.rs`, `scripts/rat_circuit.py tested wiring`, `notes/drive-pc79.md`. Affects: Drive-Pc79.
- **F-811** (2027-01-01, estimate) For notes up to half a volt, and in our model, the LM308's slew rate decides little of the Rat's sound: from 0.13 to 13 V/µs the harmonics 2 to 7 of clipped tones up to 0.5 V stay within 1.4 dB rms of a version with all 29 of the chip's transistors. Its gain-bandwidth sets how much treble is amplified, and its unequal stops, 1.3 V above ground and 0.65 V below the supply, make the even harmonics.
  At 1 V and 2.5 kHz the even harmonics come from its speeds being unequal up and down: with equal ones they are 32 dB off, with ours 5. The 29 transistors are our own ordinary models, one resistor (R19) is 3 k where 6.4 k is drawn, and two output transistors are larger, all to come nearer the data sheet's curves; with 6.4 k the result is the same. No LM308 was measured. Evidence: `scripts/rat_circuit.py speed stage`, `notes/drive-pc79.md` (The chip). Affects: Drive-Pc79; which other op-amps need this model.
- **F-812** (2027-01-01, measured) Hard clipping by diodes after a gain of up to 1300 folds back 31 to 72 dB below the tone at 2 steps a sample at 48 kHz, 50 to 83 at 4 and 62 to 107 at 8, for tones of 440 Hz to 5 kHz with FILTER at half. With it open, at 8 steps, it is 60 dB or more. Drive-Pc79 takes 8, and with them 12 to 18 % of one core of an M5 Pro for notes and chords, up to 38 for white noise at full scale.
  Evidence: `clipping_folds_little_back` and `what_it_costs` in `crates/synth-dsp/src/fx/rat_tests.rs`; the trials at 2 and 4 steps aren't in the repository. Affects: the Big Muff, the FY-2 and every other hard clipper.
- **F-813** (2027-01-01, negative) A chip redrawn from its data sheet with ordinary transistor models has to be held against that sheet's curves before it is a reference: ours first stopped 2.3 V above ground, which made the clipped sound's even harmonics 4 to 14 dB below the first, not 18. The curve of output swing against load showed it, and a stronger output pair mended it.
  Evidence: `scripts/rat_circuit.py chip swing`, `notes/drive-pc79.md` (The chip). Affects: the next op-amp or transistor array that is modelled from the inside.
- **F-814** (2027-01-01, measured) Five notes of EGFxSet through a real RAT2 of 2010 differ from Drive-Pc79 by 1.4 to 2.4 dB rms over pitches and moments, and by 1.2 to 2.1 with the later chip's speed of 600 kHz; the dry notes differ by 13 to 18. The level that went in isn't known: all are at 2 V at the peaks, the best of 1, 2, 4 and 8. Only DISTORTION at full and FILTER at half were recorded, and no level.
  Moving either knob from there makes it worse: 15 k at the middle of FILTER, an audio pot's 15 %, fits better than 8 k or 30 k. Evidence: `scripts/fxmatch.py pair --unit rat`, `notes/drive-pc79.md` (Against recordings). Affects: Drive-Pc79; answers what F-570 left open for the Rat.
- **F-1060** (2027-01-01, measured) Fuzz-Eh70 plays from the Big Muff's circuit in four versions, which differ only in values: by traces of real ones and by redraws, that holds for the Triangle, the Ram's Head, the late 1970s and the Green Russian. ngspice, which shares no code but has the same transistor and diode models, is within 0.05 dB from 30 Hz to 3 kHz and 0.2 at 8 kHz, and within 0.1 % in level and 0.3 dB in harmonics 2 to 5 for 27 of 28 tones of 10 mV to 1 V.
  In the 28th a harmonic 30 dB down is 1.9 dB off. Not heard, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/muff_tests.rs`, `scripts/muff_circuit.py tested wiring`, `notes/fuzz-eh70.md`. Affects: Fuzz-Eh70; confirms F-572 and gives it a second source.
- **F-1061** (2027-01-01, sourced) General Guitar Gadgets' redraw of the late 1970s Big Muff has eighteen values that neither Kit Rae's trace of the commonest one nor ElectroSmash's parts list has, and by ngspice is 2 to 15 dB louder for small sounds. Its Green Russian has 2 k where two traces have 2.7, 2.6 dB louder.
  Evidence: `scripts/muff_circuit.py doubts`, `notes/fuzz-eh70.md` (Where the sources differ). Affects: any other pedal built from one redraw only.
- **F-1062** (2027-01-01, measured) As drawn, a Big Muff's TONE carries a steady current, so turning it from end to end at once thumps by 3.8 to 5.1 V. Giving its ground the stage's volts at rest, and the stage the current, takes the thump away; a clipped tone with the knobs still stays within 0.14 mV. It works wherever a knob sits in a network of only resistors and capacitors whose resistance to ground is the same at every setting.
  Evidence: `the_tone_control_is_only_quieter` in `crates/synth-dsp/src/fx/muff_tests.rs`. Affects: Fuzz-Eh70, and other pedals with this tone control.
- **F-1063** (2027-01-01, measured) Clipping by diodes from a stage's output to its input folds back about as much as the Rat's diodes to ground (F-812): at 48 kHz with SUSTAIN and TONE full, tones that don't belong are 30 to 45 dB below the sound at 2 steps a sample, 51 to 73 at 4, and 72 to 92 at 8. A chord costs 6 to 9, 12 to 15 and 20 to 24 % of one core of an M5 Pro.
  Evidence: `clipping_folds_little_back` and `what_it_costs` in `crates/synth-dsp/src/fx/muff_tests.rs`, with `DOUBLINGS=1`, `2` or `3`. Affects: Fuzz-Eh70; the FY-2 and other fuzzes.
- **F-1064** (2027-01-01, estimate) A recording of a Big Muff of a version not said (ToneTwist, SUSTAIN at 5) differs from Fuzz-Eh70's Ram's Head and late 1970s versions by 2.0 to 2.4 dB rms over octaves and moments in two stretches of 8 s, from the Triangle and the Green Russian by 3.1 to 3.7; the dry sound differs by 17 to 24. TONE was all the way up. Fitted: the volts that went in, SUSTAIN, TONE, and a high-pass of 160 to 400 Hz behind the pedal, without which it is 4.4 to 8.4 dB.
  The high-pass may be the input that the pedal was plugged into: 10 k behind 0.1 µF is 160 Hz. Not tested: any other TONE or SUSTAIN, and level. Evidence: `scripts/muff_recording.py`, `notes/fuzz-eh70.md` (Against recordings). Affects: Fuzz-Eh70; that no recordings of a Big Muff were known is no longer so.
- **F-1080** (2027-01-01, measured) A bucket-brigade chip can be played at its own clock without an intermediate rate, for next to nothing: every fold and image within 0.05 dB of theory and nothing else above −92 dB, the treble within 0.01 dB of the hold times the loss, the delay exact, a sweeping clock 73 dB below a tone in error.
  Two channels at 96 kHz take 0.1 to 0.8 % of one core of an M5 Pro at a chorus's or an echo's clock and 5 % at 1.5 MHz, measured while the Mac did other work. The shortest delay is 12.5 samples, and a moving clock is heard 6 samples late. Evidence: `crates/synth-dsp/src/bucket_tests.rs`, `notes/bucket-brigade.md`. Affects: every flanger, chorus and echo with such a chip in `notes/next-effects.md`.
- **F-1081** (2027-01-01, measured) One curve of volts before the row gives the data sheets' distortion of the MN3007, MN3005, MN3204, MN3207 and SAD1024 within 4 to 14 % on average. The worst point is the SAD1024 at 0.354 V rms, 0.60 % against 0.45; all others are within 11 %. The supply moves the point where they clip, which only the MN3207's sheet shows: twice as loud at 10 V as at 5. So a pedal at 9 V needs a value of its own.
  Evidence: `crates/synth-dsp/src/bucket_tests.rs`, `notes/bucket-brigade.md` (The chips). Affects: the CE-2, the Small Clone.
- **F-1082** (2027-01-01, measured) The Deluxe Electric Mistress's delay follows from its parts: ngspice's oscillator, with one fitted value, a comparator 30 ns late, and the trimmer as the maker's alignment sets it, is within 2.5 % of Ralf Metzger's measured curve of one pedal, read at five control volts; the control volts at the slowest go from 1.23 to 9.44 V where Metzger measured 1.2 to 9.55.
  Its turn is 7 to 9 % shorter than measured, within a capacitor's tolerance. Evidence: `scripts/mistress_circuit.py sweep clock`, `notes/flange-eh78.md` (The clock). Affects: Flange-Eh78.
- **F-1083** (2027-01-01, measured) Two drawings of that pedal differ in one capacitor, 500 or 300 pF. The maker's alignment sheet speaks for 300: its "almost x2" at 3 kHz is 0.9 V from 0.5, 1.8 times, which 300 pF gives, where 500 gives 2.1. Metzger's curve of a real one with COLOR up speaks for 500, 1.4 dB rms off against 2.3; with COLOR down they are nearly alike. Flange-Eh78 has 500, as that pedal's drawing does.
  Evidence: `scripts/mistress_circuit.py aligned`, `scripts/mistress_curves.py` (the fit), `notes/flange-eh78.md` (Where the sources differ). Affects: Flange-Eh78's treble.
- **F-1084** (2027-01-01, sourced) Of twelve other units with such chips, six need only values and wiring beside the block, and four a compander, so that is the next part to share. Most rest on the drawings' chip lists and not on a full reading of each circuit. Evidence: `notes/bucket-brigade.md` (What other units need). Affects: the order of `notes/next-effects.md`.
- **F-1085** (2027-01-01, measured) The sweep of a recorded flanger can be read from a dry and a wet recording of the same playing. A real Deluxe Electric Mistress (Metzger's V2) sweeps as a triangle of 4.6 s, from about 0.3 to 4.5 ms; EGFxSet's Mooer E-Lady goes round in 2.05 to 2.07 s in three notes, from about 0.9 to 6.6 ms, with rounder turns. The peak along the fitted sweep is 0.13 to 0.19, along the same sweep at other moments at most 0.02.
  The named knob positions don't fit the same author's measurements, so RATE's and RANGE's marks stay unconfirmed. Evidence: `scripts/mistress_recording.py`, `notes/flange-eh78.md` (Against recordings). Affects: Flange-Eh78; narrows F-711, which got no speed from the E-Lady.
- **F-1086** (2027-01-01, measured) The Deluxe Electric Mistress adds its delayed sound to the dry one, with notches at 1, 3, 5... times the frequency whose half period is the delay: by the drawings of versions 1 to 3, Metzger's curves of versions 2 and 5, where the maker's sheet has 400 Hz loudest, and a search through a recording of version 2 by loudness alone.
  The correlation of dry and wet is negative in the recordings all the same; why isn't known, so its sign is no evidence. Evidence: `scripts/mistress_recording.py --loudness`, `notes/flange-eh78.md` (Dry and delayed add). Affects: Flange-Eh78, whose sign is right; whoever reads a sign from `scripts/mistress_recording.py`.
- **F-1087** (2027-01-01, measured) Flange-Eh78 plays from the Deluxe Electric Mistress's circuit. Against ngspice its gain is within 0.02 dB from 50 to 410 Hz outside the notches, and ten tones of up to 1 V are within 2 % in level and 0.1 dB in their third harmonic; in the treble the two differ by the chip's own loss, which ngspice's ideal line lacks. It takes 2.0 to 3.6 % of one core of an M5 Pro.
  Not heard against a real one, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/flange_tests.rs`, `scripts/mistress_circuit.py tested wiring`, `notes/flange-eh78.md` (What was checked). Affects: Flange-Eh78.
- **F-1088** (2027-01-01, measured) ngspice's ideal delay line in a circuit with feedback or clipping can hang: its breakpoints breed new ones, and two of ten tones hadn't ended after 34 minutes of processor time. With `REL=1e9 ABS=1e9` on the line and a small largest step the same tone takes 1.6 s; on one that both ways can do they agree within 0.001 % in level and 0.01 dB in the third harmonic.
  Evidence: `scripts/mistress_circuit.py` (`net`). Affects: every script that puts a delay line in ngspice. `scripts/spice.py` now ends a run after a set processor time.
- **F-1140** (2027-01-01, measured) Phase-Mx74 plays from the MXR Phase 90's circuit, on which a redraw, a clone's drawing and a paper agree. Against ngspice, small sounds agree within 0.03 dB, 24 tones up to 2 V within 0.13 %, their harmonics above -60 dB within 0.1 dB, and the oscillator's speed within 0.05 %. A chord in stereo takes 4.0 to 5.4 % of one core of an M5 Pro, and up to 6.1 % when the Mac is busy.
  Not heard, not tried in Logic, and not compared with a recording. Evidence: `crates/synth-dsp/src/fx/ninety_tests.rs`, `scripts/phase_circuit.py tested wiring`, `notes/phase-mx74.md`. Affects: Phase-Mx74.
  Its cost is superseded by F-1021 (2027-01-01): the solver's rounds got cheaper.
- **F-1141** (2027-01-01, estimate) The 2N5952 that the DAFx-14 paper measured in a Phase 90 clone follows the square law within 0.6 V of its source to 0.013 mA rms, with 1.21 mA for a volt squared and 2.18 V to shut. Over all 225 points it is 0.07 mA off. It doesn't shut at a point: it conducts 0.044 mS at 2.34 V. One transistor of one set, read off a drawing.
  Evidence: `notes/phase-mx74.md` (The transistors). Affects: `Circuit::n_channel` where a transistor works near the end of its range; the Phase 45 and 100.
- **F-1142** (2027-01-01, estimate) In that circuit the volts that shut the transistors change nothing once the trimmer is set anew, and what they conduct for a volt squared scales the whole sweep: from 1.21 to 0.8 or 1.6 mA it moves the low end by about 18 %, and the high end by about 31 %. Four that differ by 25 mV from one to the next move the lower notch's lowest point by 14 %, and the trimmer 20 mV lower halves it. Calculated, for the older version at its slowest.
  Evidence: `scripts/phase_circuit.py spread`. Affects: how far any one unit can be the standard for Phase-Mx74.
- **F-1143** (2027-01-01, estimate) The first Phase 90s turn at most 5.4 times a second and early block-logo ones 10: photos of one board of each show 10 k and 4.7 k in the same place by the oscillator's 10 nF, and ngspice gives those speeds. Both start at 0.13. The redraw of the first board has 4.7 k. If the oscillator's capacitor is 10 µF, as two sources have it, and not 15, all speeds are 1.4 to 1.5 times as fast. Evidence: `scripts/phase_circuit.py turns`, `notes/phase-mx74.md` (Where the sources differ). Affects: SPEED's upper end in Phase-Mx74.
- **F-1144** (2027-01-01, negative) The MXR Phase 45 isn't a Phase 90 with two stages fewer: its input amplifies 1.5 times, each transistor is fed back half of what it sees, its oscillator hangs on 9 V and ground, and its mixer is two resistors. One circuit with a switch can't be both. By two redraws that agree. Evidence: `notes/phase-mx74.md` (Decisions). Affects: the plug-in for the 45, `notes/next-effects.md`.
- **F-1180** (2027-01-01, measured) Drive-Ib79 plays from the circuit of the Ibanez Tube Screamer, which the TS808, the TS9 and the Boss SD-1 share with other values. ngspice, which shares no code but has the same models, is within 0.03 dB from 30 Hz to 3 kHz and 0.08 at 8 kHz, and for 21 tones of 30 mV to 1 V within 0.21 % in level and 0.14 % of the first harmonic in harmonics 2 to 5.
  Not heard against a real one, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/overdrive_tests.rs`, `scripts/overdrive_circuit.py tested wiring`. Affects: Drive-Ib79.
- **F-1181** (2027-01-01, measured) A TS808 and a TS9 differ in two resistors at the output, by all five sources that say, and in ngspice by 0.1 dB. Their odd harmonics are the same; the even ones, 47 dB down, differ by 3 dB.
  Not measured: whether real ones differ more, by tolerances or wear. Evidence: `scripts/overdrive_circuit.py doubts`, `notes/drive-ib79.md`. Affects: which versions are worth a switch.
- **F-1182** (2027-01-01, measured) Of a 4558's limits, its speed (3 MHz) and its input current (25 nA) are in a Tube Screamer's sound: without the first, 8 kHz is 1.1 to 1.5 dB too loud with DRIVE full, and without the second the TS808's even harmonics, 42 dB down, are 15 dB off. A quarter of its slew rate changes nothing over 0.2 dB, as the diodes round it keep its output slow. Its stops matter above 2 V at the input.
  Against a chip of 14 transistors after the data sheet's simplified circuit. Evidence: `scripts/overdrive_circuit.py chip chips loud`. Affects: Drive-Ib79; any chip with diodes in its feedback. It doesn't hold for diodes to ground (F-811).
- **F-1183** (2027-01-01, measured) The Tube Screamer folds back 33 to 80 dB below the tone at 2 steps a sample at 48 kHz, 47 to 96 at 4 and 65 to 103 at 8, for tones of 5 kHz down to 442 Hz with DRIVE and TONE full; the SD-1 26 to 76, 40 to 91 and 50 to 96. A chord costs 5 to 6, 8 to 10 and 15 to 17 % of one core of an M5 Pro. Cut at the chips' outputs into four circuits, it is within 0.2 mV of the same circuit solved as one, for 0.6 V of tone with noise.
  Evidence: `clipping_folds_little_back`, `what_it_costs` (with `DOUBLINGS=1`, `2` or `3`) and `four_pieces_are_the_whole` in `crates/synth-dsp/src/fx/overdrive_tests.rs`. Affects: Drive-Ib79; every pedal with op-amps.
  Its cost is superseded by F-1032 (2027-01-01): the solver's rounds got cheaper.
- **F-1184** (2027-01-01, estimate) Five guitar notes through a Tube Screamer Mini (EGFxSet: DRIVE full, TONE and LEVEL at half) differ from Drive-Ib79's TS808 at that setting by 0.5 to 0.9 dB rms over octaves and moments; the dry sound differs by 10 to 12. Two things are fitted for each note: its level, and the volts that went in, which come out as 2 V at the peak for four and 2.8 for the highest. Controls: the SD-1 is 1.3 to 2.5 dB off at its best volts, DRIVE at half 2.7 to 3.5 (at 4 V, the most tried). TS808 and TS9 can't be told apart, and TONE at 35 or 65 % fits as well as half.
  No circuit of the Mini was found, so this doesn't show that a TS808 of 1979 sounds like it. Not tested: level, any other setting.
  Evidence: `scripts/fxmatch.py pair DRY WET --unit overdrive --setting ts808-full`, `notes/drive-ib79.md` (Against recordings). Affects: Drive-Ib79.
- **F-1145** (2027-01-01, measured) Phase-Mx75 plays from the MXR Phase 45's circuit, on which a redraw and a clone's drawing agree. Against ngspice, small sounds agree within 0.02 dB, 15 tones up to 1 V within 0.02 %, their harmonics above -60 dB within 0.1 dB, and the oscillator's speed within 0.14 %. A chord in stereo takes 1.9 to 2.4 % of one core of an M5 Pro.
  Not heard, and not tried in Logic. No photo of an original board was found to check the drawings by. Evidence: `crates/synth-dsp/src/fx/fortyfive_tests.rs`, `scripts/phase45_circuit.py tested wiring`, `notes/phase-mx75.md`. Affects: Phase-Mx75.
  Its cost is superseded by F-1032 (2027-01-01): the solver's rounds got cheaper.
- **F-1146** (2027-01-01, measured) On eight EGFxSet notes through a real Phase 45 at 1.92 turns a second, Phase-Mx75's circuit is 0.6 to 1.7 dB rms off where the pedal moves by 1.3 to 4.0. Its trimmer and transistors were fitted on five; the other three, 0.8 to 1.1 dB off, have only two or three partials each to go by. Moments where the recording's turns differ by more than 2 dB are left out, up to 62 % of a note's, the deepest of the notch among them. Four stages are 2.66 dB off where two are 1.03, and a filter that stands still 2.40. The recordings can't tell the stages' capacitors, the 20 k beside the transistors, or the sweep's shape and direction.
  The plug-in's own output, read the same way, gives back what it was set to. Evidence: `scripts/phase45_recording.py`, `notes/phase-mx75.md` (Against recordings). Affects: Phase-Mx75.
- **F-1147** (2027-01-01, estimate) That pedal's transistors conduct 0.50 mA for a volt squared (0.48 to 0.51 with any one note left out) if its oscillator moves the gates by the 0.316 V that the circuit gives; only the product can be told. The Phase 90 clone's 1.21 mA is 1.2 to 7.4 dB off. The pedal was built in the U.S.A. in 1980. The recordings also lose their lows below about 330 Hz; the cause isn't known. An input of about 5 k behind the pedal would do it, as its 47 nF has 5 k of its own in series.
  Evidence: `scripts/phase45_recording.py`, `notes/phase-mx75.md` (Against recordings). Affects: Phase-Mx75; anything compared with EGFxSet's phaser.
- **F-1148** (2027-01-01, estimate) Feeding a transistor used as a resistor half of its own signal at the gate takes 17 dB off its second harmonic, for 0.3 V at 200 Hz near the lowest of the sweep. Calculated. Evidence: `scripts/phase45_circuit.py bend`, `notes/phase-mx75.md` (The circuit). Affects: the Phase 100 and other pedals with such transistors.
- **F-1149** (2027-01-01, negative) `fxmatch.py movement` can't judge a phaser on EGFxSet's notes: it puts Phase-Mx75 and the pedal 3.1 to 4.0 dB apart, and the pedal's own turns are 3.3 to 4.4 dB apart. Its partials in the notch are lost in what else sounds there. Evidence: `notes/phase-mx75.md` (Against recordings). Affects: `notes/fxmatch.md`, the next phaser or flanger compared with those notes.
- **F-1150** (2027-01-01, measured) An effect that rests in silence used to stop its sweep too: at 0.60 Hz, notes of 0.1 s with 0.4 s between them made Phase-Mx75 turn 0.28 times a second. The oscillator alone now goes on. At rest that takes 0.4 % of one core of an M5 Pro in Phase-Se68, and 0.1 % or less in Flange-Eh78, Phase-Mx74, Phase-Mx75, Chorus-R82, Ensemble-A74 and the synths' own chorus.
  The pitch shifter still splices at other places after a rest; it has no sweep. Phase-Cm74 has no oscillator. Filter-Ma74's own clock in its S/H mode still stops in rests. Evidence: `sweeps_go_on_through_rests` and `what_resting_costs` in `crates/synth-dsp/src/fx/tests.rs`. Affects: every effect with an oscillator, `Effect::rest`.
- **F-1200** (2027-01-01, measured) Filter-Ma74 plays from the Maestro FSH-1's circuit. Against ngspice with the same models: the filter's curve within 0.3 dB with its peak up to 3 kHz and 1.1 at 15 kHz; loud tones within 0.1 dB; the whole pedal from the jack to the chips' current within 2 %, but for the first hundredth of a second of a 41 Hz tone (3 %) and a 3 kHz tone at full scale (5 %); held voltages within 1 mV. The range pot's load on the sound is part of it: without it, 41 Hz at 0.3 V with RANGE full up opens the filter 8 semitones too far.
  Not compared with a real one: no recording with its dry sound was found. Evidence: `crates/synth-dsp/src/fx/hold_tests.rs`, `scripts/hold_circuit.py`, `notes/filter-ma74.md`. Affects: Filter-Ma74.
- **F-1201** (2027-01-01, sourced) The FSH-1 is of 1974 by its designer's own list. All drawings found are of one family, and most show builders' changes. A photograph of a real board shows 27 nF where the redraw has 0.03 µF, and 150 nF at the clock where most copies have 330.
  Evidence: `notes/filter-ma74.md` (Where the sources differ). Affects: the name; any copy built from those drawings.
- **F-1202** (2027-01-01, measured) The FSH-1's filter is a band-pass, though its sources call it a low-pass: a peak of 19 dB, as narrow at every frequency. At rest it is at about 320 Hz. Evidence: `scripts/hold_circuit.py curves`. Affects: how the manual describes it.
- **F-1203** (2027-01-01, estimate) How loud the FSH-1's noise is and where its two trimmers stood isn't known, so how far its sample-and-hold jumps is a guess in Filter-Ma74, and two knobs. Evidence: `notes/filter-ma74.md` (What isn't known). Affects: S/H SPREAD and S/H MIDDLE.
- **F-1340** (2027-01-01, measured) An NE570's halves as a compressor and an expander, from the data sheet's parts, follow the makers' curves: tracking from −40 to +5 dBm within 0.14 dB (figure 2), the rectifier's error from −59 to +14 dBm within 0.08 dB (figure 10) with 45 nA of its own inside the rectifying, and the second harmonic by the cell's offset within 14 % (figure 13).
  The same 45 nA give AND8159's figure 8 within 1.2 dB down to −90 dBm. A compressor takes 0.4 to 1.0 % of one core of an M5 Pro at 96 kHz, an expander 0.2 %. Evidence: `crates/synth-dsp/src/compander_tests.rs`, `notes/compander.md`. Affects: every unit with such a chip.
- **F-1341** (2027-01-01, measured) That block agrees with ngspice, which has the cell's transistors: ten tones within 0.1 % in level and 1 dB in the second and third harmonics, four steps of 20 and 40 dB within 4 %. Evidence: `scripts/compander_circuit.py`, `crates/synth-dsp/src/compander_tests.rs`. Affects: every unit with such a chip.
- **F-1342** (2027-01-01, sourced) The makers' papers on the NE570 disagree about how fast the gain falls. Figure 9 of AND8159 is slower than the decay formula on page 3 of the data sheet, as if the capacitor were 1.4 times as large: after a fall of 30 dB it has −4 dB at one time constant where the formula gives −8.2. Figures 10 and 11 of AND8159 are a little faster than the block. The block follows the formula, and is up to 6 dB from figure 9 during that fall. Evidence: `notes/compander.md` (Where the makers' curves disagree). Affects: attack and release of every unit with such a chip.
- **F-1343** (2027-01-01, sourced) The Boss DC-2's signs, followed through the factory drawing: dry and delayed reach the output amplifiers the same way up, so they add; each output gets the other's treble upside down. One half of an NE570 compresses before both chips and one half after each expands. Evidence: `notes/chorus-bo85.md` (Which way up). Affects: Chorus-Bo85; corrects the table in `notes/bucket-brigade.md`, which had two halves before the chips.
- **F-1344** (2027-01-01, estimate) The DC-2's delays, 1.3 to 7.5 ms, follow from its clock oscillators only in ngspice; no measurement pins them. A transistor 30 mV off its typical value moves them by 10 %, 10 pF of wiring by 8 %, an op-amp 1.5 times as fast by 12 to 16 % at the slow end only. The speeds, 0.27 to 0.76 Hz, hang on two resistors and a capacitor only.
  The factory drawing has 4.7 k before the second clock and a trace 5.6 k; Chorus-Bo85 has 4.7. Evidence: `scripts/dimension_circuit.py clock sweep`, `notes/chorus-bo85.md` (The clocks). Affects: Chorus-Bo85.
- **F-1345** (2027-01-01, measured) Chorus-Bo85 plays from the DC-2's circuit. Against ngspice it is within 0.2 % of the input at both outputs up to 1 kHz, stereo and mono; nine tones of up to 1 V are within 0.2 % in level, and their harmonics within 1 dB down to 50 dB below. It takes 3.2 to 4.0 % of one core of an M5 Pro.
  Not heard against a real one, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/dimension_tests.rs`, `scripts/dimension_circuit.py small tones`, `notes/chorus-bo85.md` (What was checked). Affects: Chorus-Bo85.
- **F-1346** (2027-01-01, measured) In a circuit with several NE570 cells the sign of each cell's offset counts, as their second harmonics partly undo each other and the delay chips': 0.3 V at 110 Hz has it 48 dB below the tone with one sign and 63 with the other. Evidence: `scripts/dimension_circuit.py tones` with the offset turned over, `notes/chorus-bo85.md` (What was checked). Affects: whoever compares such a circuit with ngspice or one real unit.
- **F-1347** (2027-01-01, negative) No recording of a DC-2 or a Dimension D beside its dry sound under a licence, and no measurement of one, was found in three searches. Evidence: `notes/chorus-bo85.md` (Sources). Affects: Chorus-Bo85, a Dimension D.
- **F-1580** (2027-01-01, sourced) The Dimension D's signs, followed through the service notes' drawing: each output gets the other side's delayed sound the same way up as the dry one, and 0.31 times its own upside down; button 4 makes that about once, and does nothing else. The notes' check with a slow square wave says the same. Evidence: `notes/chorus-r79.md` (Which way up), `crates/synth-dsp/src/fx/crossed_tests.rs`. Affects: Chorus-R79; any chorus named after it.
- **F-1581** (2027-01-01, sourced) Several of the Dimension D's buttons pressed at once give two more sounds, 1+4 and 2+4: the sweep of 1 or 2 with 4's output. The switches are a chain on the service notes' board layout, so the lowest button sets the sweep; only 4 has a second switch for the output. Boss's page on the DC-2W also says two. Evidence: `scripts/crossed_circuit.py sweep`, `notes/chorus-r79.md` (The clocks). Affects: Chorus-R79.
- **F-1582** (2027-01-01, measured) In ngspice the Dimension D's clocks give all three printed ranges of delay, within 0.1 ms but for the short end of button 1 (8.7 for 8 ms, unexplained), once its gates turn at 0.462 of their supply, the only fitted value, and with the filters' 0.2 ms counted in; at 0.5 all delays are 1.3 ms longer. Evidence: `scripts/crossed_circuit.py clock`. Affects: Chorus-R79; any other unit with a clock of CMOS gates, where the same guess would be 10 to 20 % off.
- **F-1583** (2027-01-01, measured) Why the Dimension D seems to stand still: with both sides together, the pitch of twenty tones is off by 0.12 to 0.23 cents rms, where a plain chorus of the same parts has 1.1 to 2.2; in mono 0.12 to 0.29. One side alone wavers as the plain one does, but for button 4. That is for many tones together: a single tone in mono still wavers by about a tenth to three quarters as much as with the plain one. Loudness in mono moves as with the plain one. In Chorus-R79, not in a real unit.
  Evidence: `it_keeps_the_sound_in_place` in `crates/synth-dsp/src/fx/crossed_tests.rs`. Affects: Chorus-R79.
- **F-1584** (2027-01-01, measured) Chorus-R79 plays from the Dimension D's circuit. Against ngspice both outputs are within 0.35 % of the input up to 1 kHz and 4.2 % at 5 kHz, and nine tones of up to +14 dBm within 0.2 % in level, with their second and third harmonics within 1.5 dB down to 58 dB below; of another tone, 740 Hz at 1.2 V left and 0.4 right, the third is 3.7 dB off. It takes 4.0 to 4.4 % of one core of an M5 Pro with music, and 9.0 to 9.6 % with loud noise.
  Not heard against a real one, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/crossed_tests.rs`, `scripts/crossed_circuit.py small tones`, `notes/chorus-r79.md` (What was checked). Affects: Chorus-R79.
- **F-1585** (2027-01-01, measured) An NE570 compressor with 47 k and 10 µF at rest takes about a second to settle in ngspice; measured after 0.4 s, its second harmonic is up to 10 dB too high. Evidence: `scripts/crossed_circuit.py tones` with a wait of 0.4 and of 1.5 s. Affects: whoever compares such a circuit with ngspice.
- **F-1204** (2027-01-01, measured) Filter-Mu72 plays from the Mu-Tron III's circuit. Against ngspice with the same models: small sounds within 0.2 dB up to 3 kHz and 0.45 at 8 kHz with the filter anywhere the lamp takes it with the resistor we chose; loud tones within 0.02 dB, and 0.33 where LP or BP would be 50 dB louder; the sensors' place, as a pitch, within 27 cents at nine moments of eight tones. Cost: about 3 % of a core of an M5 Pro for a guitar or a chord, 10 for the loudest noise; solving its amplifier as a circuit of its own made that a fifth more.
  Not compared with a real one: no recording with its dry sound was found. Evidence: `crates/synth-dsp/src/fx/touch_tests.rs`, `scripts/touch_circuit.py`, `notes/filter-mu72.md`. Affects: Filter-Mu72.
- **F-1205** (2027-01-01, sourced) The maker's drawing of the Mu-Tron III (11/13/75, units above serial 02050) has every value but the lamp's resistor, and the patent has the same circuit without values. The copies follow the drawing and change chips, supply, sensors and some parts. Evidence: `notes/filter-mu72.md` (Where the sources differ). Affects: any copy built from them.
- **F-1206** (2027-01-01, estimate) How fast the Mu-Tron III's light sensors are hasn't been measured on a pedal that we know of. Their maker's papers leave 57 to 40 ms to get light and 86 to 10 ms to get dark at 26 kΩ; Filter-Mu72 takes the middle by ratio, 47 and 30. Lit, one is of about 10 to 15 kΩ by [Whirl-A Sound](https://www.whirl-asound.com/blog/mu-tron-3-opto-information), and ours comes to 13.4. The lamp's resistor isn't on the drawing; [one unit had 3.9 k](http://liquitone.blogspot.com/2014/02/on-workbench-mu-tron-iii-envelope-filter.html), with sensors that had been changed, and the knob SWEEP starts there. Evidence: `notes/filter-mu72.md` (What isn't known), `scripts/touch_circuit.py spreads`. Affects: how the sweep feels; a recording of a real one with its dry sound would settle it.
- **F-1207** (2027-01-01, measured) In the Mu-Tron III's circuit, very loud notes charge the capacitor before the envelope follower, which then holds the lamp lit for about a second after the sound has ended, in ngspice and in ours. Evidence: `scripts/touch_circuit.py moves` (the 8 V tone). Affects: Filter-Mu72; not a fault.
- **F-1208** (2027-01-01, measured) A filter of three 4558s howls by itself once its peak is above about 43 kHz with PEAK full, in ngspice: the chips lag by more than PEAK leaves. A solver that makes up for its coarse steps by asking for a higher peak (`tan(x) / x`) gets there long before the sound does: Filter-Mu72's peak of 32 kHz became 64 at 44.1 kHz, and it howled at 19 to 22 kHz. Limit what is asked for, not only what the knobs give. Evidence: `scripts/touch_circuit.py howl`, `it_never_howls` in `crates/synth-dsp/src/fx/touch_tests.rs`. Affects: any filter of op-amps with its peak put right that way.
- **F-1510** (2027-01-01, measured) Echo-R77's amplifiers, pots, filters and tone controls play from the Roland RE-301's service notes. Against ngspice, from drawings typed a second time: within 0.4 dB up to 8 kHz and 1.9 dB at 15 kHz; the driven recording amplifier within 0.2 %, its third harmonic within 0.1 dB.
  Not compared with a real RE-301: no recording with its dry sound was found. Evidence: `crates/synth-dsp/src/tape_echo/tests.rs`, `scripts/tape_echo_circuit.py`, `notes/echo-r77.md`. Affects: Echo-R77.
- **F-1511** (2027-01-01, measured) The play heads of a Roland RE-201, which the RE-301 has too by their part numbers: 7.8 µm from the magnetic layer, a gap of 9 µm, and edges 2.57 mm from the middle that pick up 21 %. 0.31 dB rms from one unit's impulse response between 70 Hz and 12 kHz, 1.6 at worst, near 12 kHz; 0.23 rms up to 9 kHz.
  Assumes that the recording is of head 3, at 25 cm/s. Evidence: `notes/echo-r77.md` (Fitted, set and assumed). Affects: Echo-R77; an Echoplex or Echorec needs its own numbers.
- **F-1512** (2027-01-01, measured) With only the trimmers set that the service notes say to set, Echo-R77's chorus is −2.71 dB against the direct sound, and the notes have −2.63. That checks the chorus's whole path for level. Evidence: `the_levels_are_those_of_the_service_notes`. Affects: how far the circuit can be trusted.
- **F-1513** (2027-01-01, measured) The RE-301's service notes (adjustment 2-8) set INTENSITY's trimmer so that with head 1 the echo oscillates as loud as the direct sound at the drawing's point A, 7.4 of 10. Echo-R77 settles 0.1 dB below the direct sound at 0 VU there, at 320 ms, and 3.5 dB above it at 210 and 720 ms. It starts to oscillate at 65 % at 320 ms and at 44 at 500; with two heads from 35 %, with three from 34. A sound must go round some hundred times before this can be told: after ten rounds a dying echo can still grow, because its tones beat. Evidence: `it_oscillates_as_loud_as_the_direct_sound_at_point_a`, `it_runs_away_by_itself_from_two_thirds_on`. Affects: INTENSITY, and the tail that the host is told.
- **F-1514** (2027-01-01, estimate) No source found gives the RE-301's tape overload as a number, its wow and flutter, or how its limiter's light sensor behaves. Echo-R77 has common values: 1 % of third harmonic at 0 VU, four waves of 0.03 to 0.04 %, 15 and 80 ms. The service notes support the first: the overload is what stops an oscillation from growing, and with 1 % it stops where adjustment 2-8 wants it (F-1513). Evidence: `notes/echo-r77.md` (Fitted, set and assumed). Affects: how near Echo-R77 is to a real one.
- **F-1515** (2027-01-01, measured) Echo-R77 can play both echoes wanted for the Doctor Who theme: one repeat after 0.317 s with the next below −95 dB, and repeats 0.288 s apart. At INTENSITY 45 % those fall by 6.9 dB each at 150 Hz, 6.0 at 600 Hz, 4.5 at 2 kHz, 3.4 at 4 kHz and 3.7 at 6 kHz: so six are heard of a sound round 600 Hz, and a bright one goes on for about 12 until it is 40 dB softer. Other times differ: at 500 ms 2 kHz loses 0.5 dB a repeat, at 210 ms 6 kHz lasts longest, with 1.2. Evidence: `the_song_gets_its_echoes`; the table in `notes/echo-r77.md`. Affects: the cover.
- **F-1516** (2027-01-01, measured) Echo-R77 takes 5 to 8 % of one core of an M5 Pro at 48 and 96 kHz, 11 to 18 at 192, and 0.1 to 0.2 at rest in silence. The slowest block of 256 samples took 12 % of its time, and 37 at 192 kHz, on a busy Mac. Evidence: the thread's processor time for each block, in two runs; `notes/echo-r77.md` (What was checked). Affects: nothing to speed up.
- **F-1220** (2027-01-01, estimate) Licensed recordings of a known real unit are scarce. In the top six, only the CR-78 has single hits under CC0 and the 2600 a few clips. Evidence: search of Freesound, archive.org and Aminet; other sites may have more; `notes/next-circuit-synths.md`. Affects: which circuit synths come next.
- **F-1221** (2027-01-01, measured) The solver has junction field-effect transistors by the square law, without the gate's diodes: `Circuit::p_channel` and `n_channel`. It has no model for the MOSFETs in the logic inverters of the EDP Gnat's and Wasp's filters, which can't be built without one. Evidence: `crates/synth-dsp/src/solver.rs`. Affects: which circuit synths come next.
- **F-1222** (2027-01-01, sourced) No organ is built, and transistor organs have drawings with values (Vox, Farfisa). Evidence: README; drawings seen; `notes/next-circuit-synths.md`. Affects: which circuit synths come next.
- **F-1223** (2027-01-01, sourced) The Yamaha CS-5, CS-10 and CS-15 rest on Yamaha's custom chips, so they can't be played from parts. Commercial clones of the filter and amplifier chips exist, without published circuits. Evidence: CS-5 and CS-15 manuals seen; CS-10 from a clone maker's list; one web search for the chips' circuits; `notes/next-circuit-synths.md`. Affects: which circuit synths come next.
- **F-1224** (2027-01-01, sourced) The Simmons SDS-V maker's drawings give part numbers, not values. Evidence: two archive copies seen; `notes/next-circuit-synths.md`. Affects: which circuit synths come next.
- **F-1225** (2027-01-01, sourced) Three "recordings" or "schematics" are not what their names say: a Freesound "Mini Pops 7" pack is synthesised, a TR-606 pack is a modified unit, and the archived SR-55 item is a text file. Evidence: descriptions and file read; `notes/next-circuit-synths.md`. Affects: which circuit synths come next.
- **F-1360** (2027-01-01, measured) Fuzz-Da66 plays from the circuits of the Fuzz Face, with an ordinary and a poor germanium pair and with silicon, and of the Rangemaster. ngspice, which shares no code, is within 0.05 dB for small sounds to 4 kHz, and within 1 % for 34 tones' first harmonic; the volts at rest agree to 1 mV.
  Not heard, not compared with a real one, and not tried in Logic. Evidence: `crates/synth-dsp/src/fx/face_tests.rs`, `scripts/face_circuit.py tested wiring`, `notes/fuzz-da66.md`. Affects: Fuzz-Da66.
- **F-1361** (2027-01-01, measured) ngspice's bipolar transistor isn't Ebers and Moll's once a junction is reversed by more than about 0.08 V: a cubic takes the exponential's place. Leaky germanium pairs then differ by up to 0.2 dB for small sounds from the same transistors written as equations, with which our solver agrees.
  Evidence: `exact` in `scripts/face_circuit.py`. Affects: every germanium circuit that is compared with ngspice; silicon doesn't show it.
- **F-1362** (2027-01-01, measured) Gain, leakage and saturation current of germanium transistors mostly move one thing in a Fuzz Face, the volts at which its second transistor rests: −3.9 to −8.2 V for gains of 40 to 180 and leakage up to 300 µA, with the 8.2 k of the drawings. Pairs that leak little reach the recommended −4.5 V. Fuzz-Da66's default pair rests at −6.5, leaky and biased cold, so soft notes have 13 dB more second harmonic than through a pair at −4.4.
  Evidence: `scripts/face_circuit.py rest`, `notes/fuzz-da66.md` (Gain and leakage). Affects: Fuzz-Da66, which has a poor pair as a position of a switch and no knob for gain or bias; other pedals with germanium transistors.
- **F-1363** (2027-01-01, measured) A Fuzz Face can't be had without its guitar: with a pickup of 2.5 H before it, small sounds come out 8 to 17 dB softer between 100 Hz and 1 kHz than from a source without resistance, and with the guitar's pot letting half the volts through the second harmonic of 10 mV falls from −5.8 to −21.7 dB.
  Evidence: `scripts/face_circuit.py doubts guitar`. Affects: Fuzz-Da66; the Tone Bender and other pedals with a low input.
- **F-1364** (2027-01-01, measured) The germanium Fuzz Face folds back little at 4 steps a sample: −69 dB or less for 0.1 V up to 5 kHz with a pickup. The silicon one has no capacitors that slow it, and folds back at −53 to −33 dB, and −23 at worst. A chord takes 5 to 9 % of a core of an M5 Pro, full-scale noise 16 % on average and 25 % in the slowest block.
  Evidence: `clipping_folds_little_back` and `what_it_costs` in `crates/synth-dsp/src/fx/face_tests.rs`, with `DOUBLINGS=1`, `2` or `3`. Affects: Fuzz-Da66; other fuzzes with fast transistors.
  Its cost is superseded by F-1032 (2027-01-01): the solver's rounds got cheaper.
- **F-1365** (2027-01-01, sourced) No recording of an original Fuzz Face or Rangemaster was found that may be used and has its dry sound: ToneTwist has two copies and an emulation, Wikimedia Commons copies of both, EGFxSet neither.
  Evidence: `notes/fuzz-da66.md` (Recordings). Affects: Fuzz-Da66, which rests on drawings and ngspice only.

## Vocoder

Evidence is `notes/vocoder.md` unless given. "The manual" is the
[Vocoder 2000's service manual](https://archive.org/details/ems_VOCODER-2000_SERVICE_MANUAL) (EMS, May 1977).

- **F-151** (2026-12-29, unverified, sourced) In Logic a third party's effect that needs notes is a MIDI-controlled effect (`aumf`) in an
  instrument slot, and it gets its audio through Side Chain
  ([Native Instruments](https://support.native-instruments.com/hc/en-us/articles/69000879791)). An ordinary effect gets no notes.
  MainStage documents the same routing for its own vocoder ([Apple](https://support.apple.com/en-sg/guide/mainstage/lgsifc36886a/mac)).
  Affects: Talk-77 is two Audio Units.
- **F-152** (2026-12-29, measured) One bundle can hold an `aumf` and an `aufx`, and both work in the offline host: mono or stereo in and out, and a
  stereo side chain on the `aufx`. Both pass auval, the `aufx` with F-74's warning about MIDI. The wrapper needed a patch: it refused every mono layout of a plug-in with a side chain. Not
  tried in Logic or MainStage. Evidence: `scripts/check.sh` (`talke77`), `vendor/README.md`.
- **F-153** (2026-12-29, measured) Component values in the manual fix the lowest band (low-pass, 129 Hz), the highest (high-pass, 6.0 kHz) and one
  between (4.1 kHz), the lift of the treble before the bands (20 dB) and its removal after them (12.5 dB). Our filters match the calculated curves
  within 0.5 dB up to 2.5 kHz and 3.5 dB above 6 kHz. Evidence: `crates/synth-dsp/src/vocoder/tests.rs`.
- **F-154** (2026-12-29, estimate) The other 13 bands sit a third of an octave apart, down to 203 Hz. The manual doesn't say so. At that spacing
  the known band meets its neighbours at about -3.5 dB, and all bands open add up to within 1.6 dB from 250 Hz to 3.3 kHz.
- **F-155** (2026-12-29, measured) On 13 s of speech, the rise and fall of each band in Talk-77's output correlates with the voice's at 0.96 on average with a saw
  chord, 0.95 with a pulse chord, 0.97 with noise and 0.87 with one low note. The excitation alone gives -0.04, and other words from the
  same reading 0.02. This says that the bands' movement survives. It doesn't say that anybody understands the words; nobody has listened.
  Evidence: `plugins/talke77/src/voice/tests.rs`.
- **F-156** (2026-12-29, measured) The circuit's lift suits an excitation like a saw: from band 3 to 15 the output is then within 7 dB of the
  voice's own balance. With a bare narrow pulse it rises by about 20 dB from the low bands to the high ones, and with white noise by 30. So Talk-77 takes 12 dB
  of treble off its own pulse and noise; what comes in at the side is left alone. Whether the original sounded as bright is unknown.
- **F-157** (2026-12-29, measured) Talk-77 takes 0.6 % of one core of an Apple M5 Pro with a voice and four keys, at 48 kHz, and adds no latency. Evidence:
  `scripts/check.sh` (`talke77`).
- **F-158** (2026-12-29, estimate) Set by us, not sourced: the threshold and memory of the voiced/unvoiced switch, the slew knob's range, the highest band's
  trim, the stuffer's threshold and times, and all levels. Affects: any claim that it sounds like an EMS vocoder.

### The full-size vocoder (Talk-E76)

Evidence is `notes/vocoder-full.md` unless given; its Sources table has the links.

- **F-526** (2026-12-30, unverified, sourced) No circuit diagram or service manual of EMS's full-size vocoder was found: its brochure gives figures, a film of a repair shows the front, the
  back and the card frame, and a review of 1977 measured a prototype. Two forum threads that may link more refuse automated readers and were not opened. EMS's octave filter bank, whose circuits are public, is another design: two poles a side. Affects: Talk-E76's
  followers and voiced/unvoiced detector are the Vocoder 2000's.
- **F-527** (2026-12-30, unverified, sourced) The 20 band-passes sit at 205, 249, 303, 367, 444, 539, 653, 791, 958, 1161, 1406, 1703, 2064, 2500, 3030, 3670, 4447, 5388, 6519 and 7888 Hz. The brochure
  leaves out the 19th; on the front in the film its first digit is cut off and the rest is 519, which fits only 6519.
- **F-528** (2026-12-30, measured) Talk-E76's bands peak within 0.5 % of those centres, pass their neighbour's centre at -14.9 to -16.1 dB where the brochure says -16, and fall by 23.5 to 25.4 dB an octave where it says 24. All open they
  add up to within 1.9 dB from 260 Hz to 6.2 kHz and 3.7 dB from 60 Hz to 14 kHz, at 44.1, 48 and 96 kHz. With each band off by up to the brochure's 3 % the ripple is 11.4 dB. Evidence:
  `crates/synth-dsp/src/vocoder/full/tests.rs`.
- **F-529** (2026-12-30, measured) Where the brochure asks for a carrier under -60 dB, the frequency shifter is at -155 dB; it keeps the other side and the unshifted sound at least 92 dB down, from 20 Hz to 20 kHz with shifts of 7, 100 and 1000 Hz at 44.1, 48 and 96 kHz.
  Evidence: `crates/synth-dsp/src/freq_shift/tests.rs`.
- **F-530** (2026-12-30, measured) With the measure and voice of F-155, Talk-E76 scores 0.95 with a chord of ramps or squares, 0.97 with noise and 0.83 with one low note, against Talk-E77's 0.96, 0.95, 0.97 and 0.87; the chord alone gives
  -0.19. Narrow bands ring for longer, and a low note leaves some without a harmonic. Nobody has listened. Evidence: `plugins/talke76/src/voice/tests.rs`.
- **F-531** (2026-12-30, measured) Moving Talk-E77's followers and filters into code shared with Talk-E76 left it as it was: 16 of 16 renders and all 182 parameters are identical. Evidence: `scripts/same_sound.py`, `scripts/parameters.sh`.
- **F-532** (2026-12-30, measured) Talk-E76 takes 0.9 % (1.0 % with the shifter on) of one core of an Apple M5 Pro with a voice and four keys, at 48 kHz, and adds no latency. Evidence: `scripts/check.sh` (`talke76`).
- **F-534** (2026-12-30, measured) Both of Talk-E76's Audio Units pass auval, the `aufx` with F-74's warning about MIDI. They were not installed: a copy of auval registered them in its own process, as Intel code under Rosetta.
  Not run on the Apple silicon build, nor tried in Logic or MainStage. Evidence: `auval -v aumf Tk76 Dpvy` and `auval -v aufx Ti76 Dpvy`.
- **F-533** (2026-12-30, estimate) Set by us, not sourced: how the filters are built and the corners of the outer two, that pins in one column add up, the balance of the bands, the threshold between voiced and unvoiced, how the pitch extractor counts, the
  shifter's method and squelch, and all levels. Affects: any claim that it sounds like the original.
- **F-1431** (2027-01-01, measured, fixed) With a vowel frozen and SPEECH PATH at EQUALISER, Talk-E76's voice went on ringing after a host's reset, up to 4 dB above its level before and for up to 66 ms until 60 dB below it. Now it is silent at once, and what is frozen stays. Evidence: `the_voice_after_a_reset_while_frozen` in `plugins/talke76/src/voice/review.rs`. Fixed in 287b00db.
- **F-1432** (2027-01-01, measured) A frozen vowel survives a host's reset, but not the host switching the plug-in off and on, nor a project that is opened again: the switch is still at FROZEN and nothing is heard, in Talk-E76 and Talk-E77. The manuals say so since 3e876a22; keeping it would mean saving the bands' levels with the project. Evidence: `what_is_frozen` in both `src/voice/review.rs`.

## Doctor Who theme (1980)

"Sourced" below means a cited source says it; nothing here has been compared with the record. Detail and links:
`notes/doctor-who-theme.md`.

- **F-13** (2026-12-28, unverified, sourced) Peter Howell says the CS-80 played only the bass, the ARP Odyssey the opening
  melody and the Jupiter-4 the middle eight. Mark Ayres agrees on those but also gives the CS-80 a share of the chords, so
  the chords are disputed. Evidence: the note's "Who played what in 1980". Affects: a cut-down CS-80 instead of a whole one.
- **F-14** (2026-12-28, unverified, sourced) The "gulp" before the bass notes is backwards reverb: the bass reversed, played
  into reverb, reversed again and set slightly early. It can be done in Logic, so it needs no new part.
- **F-15** (2026-12-28, unverified, sourced) Howell used a Synthi 100, but no source found says for what. "EMS Vocoder 500" is
  not in EMS's product list; the maker is confirmed, the model is not.
- **F-238** (2026-12-29, unverified) Grid-71's patches Vortex Whoosh and Vortex Swirl are our choice of instrument and our own settings: no source found says what the Synthi 100 played (F-15). Evidence: `patches/gride71/songs/`.
- **F-159** (2026-12-29, unverified) Talk-77's patch Vortex Answer is a guess throughout: the sources name the vocoder, and neither what it heard
  nor what it was given to speak with. Evidence: `patches/talke77/songs/doctor-who-answer.json`.
- **F-19** (2026-12-28, estimate) Every piece of gear named for the 1980 theme can be built from public information, in seven
  builds: M for the Odyssey, Jupiter-4 and tape machine, S for the phase unit, L for the vocoder, XL for the CS-80 and
  Synthi 100. The goal is to show the gear, with the theme as the demo. Evidence: the note's gear table and build order.

## Building and checking

- **F-1000** (2027-01-01, measured) `scripts/check.sh phasese68 wahdu82`, two pedals with their tests, jobs and builds, took 54 s of its own work on a Mac that was also busy with other builds.
  Evidence: `scripts/check.sh`, `scripts/choose.py`. Affects: how a branch is checked while it is being written.
- **F-1001** (2027-01-01, measured) cargo's own list of dependencies says enough to choose the checks for a change: a line in `synth-dsp` reaches 44 crates and with them every plug-in, one in `plugins/wahdu82` only that
  plug-in. What cargo doesn't list is what a crate reads from outside its folder (patches, small pictures, the README, and for `synth-kit`'s tests the sounds of two drum machines); those are named in `scripts/choose.py`, and its `--audit` compares them with the files that rustc and the build scripts
  report: none is missing. Affects: a new crate that reads a file elsewhere, which the job `reads` finds.
- **F-1002** (2027-01-01, measured) With other builds on the same Mac, a test's wall-clock time says nothing: `clap::tests::wrong_values_become_right_ones` ran for more than 60 s and passed. Limits that mean speed now count the thread's
  processor time (the least of three goes, with the same 60 ms and 1 s); limits that mean a hang are 120 s or more. Evidence: `processor_time` in `crates/synth-samples/src/lib.rs`, `crates/synth-plugin/src/remote/socket/tests.rs`.
- **F-1003** (2027-01-01, measured) A plain `cargo build` in a second worktree also reuses what another has compiled, now that `.cargo/config.toml` starts rustc through `scripts/rustc.sh`: `synth-schematic` with its dependencies takes 3 s
  with kache and 31 to 35 s without. Not tried on GitHub's machines. Affects: every worktree.
- **F-1460** (2027-01-01, measured) About 45 analysis scripts of eight builds repeat five jobs: cutting and enlarging scans, measuring drum strokes, reading WAV files by hand, the harmonics of a tone through ngspice, and asking whether
  ngspice's steps are fine enough and it has settled. `fxmatch` now does the first three (`sheet`, `hit`) and did the fourth (`drive`). The fifth has no command yet. Evidence: [fxmatch](fxmatch.md). Affects: what to add to `fxmatch` next.
- **F-1461** (2027-01-01, measured) Two readers who typed Roland's CR-78 from the same service notes differ in 59 places over 425 parts that both have: 43 parts that only one has, 7 connections, 4 numbers, 3 values (C565, and both halves of
  VR104, for which two sheets give different values) and the volts of two nodes. Which of the two is right, only the drawing can say. Evidence: `fxmatch.py readings`. Affects: a netlist typed by one reader, which has such slips unseen.
- **F-1462** (2027-01-01, measured) `fxmatch.py readings` named 159 of 160 slips put one at a time into a copy of a 443-part netlist whose nodes had other names, and nothing else with them. The one it missed was inside a chip. Evidence: [fxmatch](fxmatch.md#checked-against-known-answers).
- **F-1463** (2027-01-01, measured) ngspice ends with success when it gives up part of the way ("Timestep too small"), and the wave up to there looked like a whole one to our scripts. `spice.run` now warns and doesn't keep it. Evidence: `Memory` in `scripts/fxmatch_tests.py`.
  Affects: results taken with `scripts/spice.py` before this date, if a wave ended early.
- **F-1464** (2027-01-01, measured) 113 of the 160 files of a much used set of TR-909 samples have a second WAV header where the sound begins, which a reader takes for a click of 44 bytes at the start. `fxmatch` leaves it out and says so. Evidence: `opened` in `scripts/fxmatch_sound.py`.
  Affects: attacks measured on that set.
- **F-1465** (2027-01-01, measured) One stroke settles little: in seven cymbal strokes of a real KR-55, the time to fall by 20 dB is 113 to 204 ms, so a figure from one stroke can be off by nearly half. They are cut from loops, so other drums may have a part in that. Evidence: `fxmatch.py hit`. Affects: every comparison of a drum with one recording.
- **F-1466** (2027-01-01, measured) On a full disk ngspice writes a part of its wave, says nothing and calls that a success. `spice.run` now compares the rows with ngspice's own count and ends with an error. Evidence: `test_a_full_disk` in `scripts/fxmatch_tests.py`.
  Affects: results taken with `scripts/spice.py` while the disk was full.
- **F-1467** (2027-01-01, measured) `learn/checks/against_ngspice.mjs` passed 15 of 38 checks whose ngspice waves were cut at 98 % of their time, as it went on with the last two points. Now it fails all 38. With whole waves their 47 comparisons all agree.
  Evidence: a stand-in for ngspice that cuts its waves. Affects: the articles' comparisons with ngspice.
- **F-1672** (2027-01-01, measured) `check_panel_and_presets` and an effect's `check_panel` play every plug-in at 18 rates from 1.2 to 768 kHz: as it opens, with some of its patches, with every knob up and with the knobs at random. All pass. With each of six known faults put back
  (F-845, F-1670, the three of F-1671 and Drum-K79's claves) the test fails. It adds under 1 s of processor time to most plug-ins; the most are 6.1 s for Desk-E71, 3.5 for Frankensynth-26, 4.0 for Drum-R80, 3.4 for Grid-E71 and 2.9 for Phase-Se68.
  The patches alone aren't enough: four of the six faults need knobs where no patch has them. Nor is it enough to look for what is no number. Desk-E71, Grid-E71, Mono-K78 and Frankensynth-26 make 0 of it where their cables meet, so a filter that runs off there shows only in the level. For these four each patch's level
  at 8, 12.3 and 16 kHz is compared with that at 22.05 kHz, and more than 20 dB fails; a part that runs off and is hardly heard would still get through. Evidence: `crates/synth-plugin/src/rates.rs`. Affects: every new synth and effect.
- **F-1400** (2027-01-01, measured) GitHub's computers run all of `scripts/check.sh`, in parts side by side. The first green run took 23 min 27 s (53062081495); 22 of them went to one job on one core, the TR-808 article's figures, which three computers share since. The full check of the same `main` took 2,176 s on our Mac beside other builds. Evidence: `.github/workflows/tests.yml`, `scripts/parts.py`. Affects: no full check is
  needed on our Mac before a merge.
- **F-1401** (2027-01-01, measured) The same check can give other digits on another computer. `claims.json` of all articles comes out byte for byte the same on GitHub's M1 Macs with node 24 as on ours; on Linux with an ARM processor one value of
  Mono-K78 differs in its last digit, on Linux x64 several do. So the claims run on Macs and the articles' other checks on Linux. `a_sound_is_made_in_a_moment` needs more than its 60 ms of processor time on GitHub's Linux x64; its crate is tested
  on a Mac, with the limit as it was. Ubuntu 24.04's ngspice 45.2 takes `x**3` for |x|³ and fails two tests of `fxmatch`; Homebrew's 47 passes on Linux too. Evidence: `scripts/parts.py` (`MAC_KINDS`, `MAC_TESTS`), GitHub's runs 53055818044 and 53056606682.
  Affects: which computer a new check runs on.
- **F-1402** (2027-01-01, measured) GitHub's Macs are virtual and have no accelerated OpenGL: baseview asked for it and ended the host ("Could not create OpenGL context"), so no panel opened there. Now it asks again without acceleration, and Apple's
  software draws. With that all plug-ins' panel checks and the app's tour of every synth pass there (run 53058030490). On a Mac with a graphics processor nothing changes: the first request succeeds. Evidence: `vendor/baseview/src/gl/macos.rs`. Affects: the
  plug-ins as well, which now open a slow panel where they ended the host before.
- **F-1405** (2027-01-01, measured) cargo 1.100 puts what it makes for each crate into a folder of its own, `build/CRATE/HASH`. `scripts/choose.py --audit` looked in the old places, read no file, and passed. It knows both now, and fails if it has read nothing.
  Affects: the Mac, as soon as its Rust is newer than 1.99.
- **F-1403** (2027-01-01, measured) A fault planted in each of the 21 parts turned that part and "Tests passed" red, by its own message: runs 53059972991 (documents, tests, Windows, `fxmatch`, app, `mac-1`, `mac-3`, `mac-tests`, four articles), 53065256859 (`numbers`, the KR-55 article, the three parts with the
  TR-808's figures), 53068195079 (`mac-2`) and 53068226461 (`together`). A run that a new push ends isn't green either. On Macs with Intel all parts for Macs passed, with what `NOT_ON_INTEL` in `scripts/parts.py` leaves out (53068165592); that run was red in `tests-1`, on Linux, where `synth-host` doesn't
  compile without the app. It is tested in `mac-tests` since, and hasn't run on a Mac with Intel yet. Evidence: the commits named PLANTED, each taken out
  by the next. Affects: trust in a green run.
- **F-1404** (2027-01-01, measured) One full run of 9,490 s of processor time on GitHub's computers (run 53062081495) went to:

  | Job of `scripts/check.sh` | Processor time | Most of it |
  |---|---|---|
  | `learn`, the articles | 2,999 s | the TR-808 article's figures, about 1,300 s |
  | `units`, the crates' tests | 1,978 s | `frankensynth26`, 680 s, and `synth-dsp`, 580 s, in an earlier run |
  | `compile_plugins` | 1,537 s | four Macs compile each its own share |
  | the plug-ins' own checks | about 1,700 s | `deske71`, `samplef83`, `monok78` and `frankensynth26`, 144 to 163 s each |
  | `compile_tests` | 1,024 s | |
  | `fxmatch` | 179 s | |

  Done: a passed check of an article isn't repeated on the same files (F-1407); libraries from elsewhere are kept between runs, which cut the compilers on Linux from about 100 to 65 s; on our Mac the articles and the tools' tests start beside the compilers.
  Not done: the ten longest tests, `frankensynth26`'s cables first; our own crates are compiled again in each part. Evidence: the list at the end of each part's output. Affects: where faster tests pay.
- **F-1406** (2027-01-01, measured) The checks that Ensemble-A74 and Pitch-Ev75 sound wide also passed with a width of 0.0000: the pattern went on into the next number of the line. A fault planted in Ensemble-A74 showed it. Both now read only the width. Evidence:
  `plugins/ensemblea74/checks.sh`, `plugins/pitchev75/checks.sh`. Affects: patterns with `*` in other checks: let them end at the next word.
- **F-1407** (2027-01-01, measured) A passed check of an article is remembered by the content of all it reads: the article's files, `learn/engine`, `learn/checks`, `learn/build.mjs`, the job in `check.sh`, node, ngspice and the kind of computer. One other byte in any of those files
  and it runs again. In the job itself, for Mono-K78: 1 s with nothing changed, and every check again after a change to one value in a drawing, to the engine, and to a check. Evidence: `scripts/articles.py`, `scripts/articles_tests.py`. Affects: an article that reads a file outside `learn` is
  never left out.
- **F-1409** (2027-01-01, measured) The circuits' solver adds differently on ARM than on Intel and Windows (`plus` in `crates/synth-dsp/src/solver/curve.rs`), and a test on one kind of processor doesn't see a fault in the other's sums. With a fault in the ARM branch
  `several_at_once_are_the_same` failed on ARM only, with one in the other branch on x64 only. So every crate is tested on ARM, as on our Mac, and those that name the solver in `tests-x64` too. In the same way a fault for each of the guide's five checks (path, claims, guide, faults, ngspice) made the
  job `guide` fail. All of these were planted on our Mac, x64 under Rosetta, not on GitHub. Evidence: `solves` in `scripts/parts.py`, `test_both_kinds_of_processor` in `scripts/choose_tests.py`. Affects: code that asks which processor it runs on.
- **F-1408** (2027-01-01, sourced) GitHub tests a pull request as a trial merge with `main` at that moment. It makes no new one when `main` moves, and running it again takes the old one. A job that was skipped counts as passed for a required check. Merge queues, which
  would test each merge in turn, are only for organisations' repositories, not for a person's like this one. Evidence:
  [merge queues](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue),
  [events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#pull_request),
  [required checks](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/collaborating-on-repositories-with-code-quality-features/troubleshooting-required-status-checks). Affects: `scripts/tested.py`, CONTRIBUTING.md.

## History

- **F-473** (2026-12-29, estimate) Fitted by us, not read from the drawing. To a recorded unit, where the drawing says otherwise: the pitches of the six oscillators of cymbal and hi-hats, three parts of the cymbal, the congas' slap capacitor. To the same unit, where it says nothing: the noise's 0.6 and 0.12 V,
  the slap transistor's gain backwards, the toms' trimmers, the op-amps' 1 MHz, the claves' second filter 5 % off the first. To the calculation: what the lower transistors' bases hold and how fast the metal pairs follow, 0.23 µF for the open hi-hat's drawn 0.22. Evidence: [drumk79.md](drumk79.md#what-we-set-to-the-recording). Affects: any claim that it sounds like a KR-55.
  Superseded by F-1242 (2027-01-01): the congas have the drawn capacitor and the drawing's own trimmer.
- **F-623** (2026-12-31, measured) At 48 kHz Drum-R80 takes about 14 % of one core of an M5 Pro with every sound on every step, 3.6 % for a beat of bass drum, snare drum and hi-hats, and 0.2 % when nothing sounds; more while the Mac is busy. The cymbal alone takes 4.2 %, the snare drum 2.4 and each hi-hat 1.6. The sound is the same: each sound is at least 166 dB above what differs (`render` in `plugins/drumr80/src/kit/tests.rs`, before and after). `Module` now goes a short way
  for samples that need no holding back, and solves three bending parts by determinants, with one division for six that waited for each other. That was most of it. Two tries, timed once on the same Mac and not kept, saved nothing: the parts' curves worked out together (a third slower than one by one), and one branch a round in place of three. With the formula for the choppers it had been 9 to 10 % with everything.
  Evidence: `cost` in `plugins/drumr80/src/voice/tests.rs`, `the_short_way_gives_what_the_thorough_one_does`. Affects: how many can play at once; what the next synths' circuits will cost.
  Superseded by F-897 (2027-01-01): bass drum, cow bell, cymbal and hi-hats play from their whole circuits.
- **F-329** (2026-12-29, measured) What folds back at 48 kHz: the oscillators' strongest false line is 66 dB below their loudest; the cow bell's is 51 dB below, at 970 Hz beside its 800. Hi-hats and cymbal are within 3 dB in each third of an octave of what they are at eight
  times the rate, down to 30 dB below the strongest. Evidence: `the_oscillators_fold_back_little`, `the_cowbell_folds_back_little`, `cymbal_and_hats_are_as_they_are_at_a_far_higher_rate`.
  Superseded by F-899 (2027-01-01): the cow bell plays from its circuit.
- **F-750** (2026-12-31, estimate) Set by us in Drum-R80, not read from the schematic: R324, drawn without a value, 220 kΩ as R319 beside it; the toms' diodes, taken as germanium; what damps the claves (420k for the printed 390k, with which ours would never stop); the hi-hats' and the cymbal's level, 0.7 of what our circuits give, to meet the table's volts. Parts that changed between production runs have their later values for the noise and the snare drum.
  Fitted to recordings: the closed hi-hat's C63, 0.55 µF for the printed 0.47, and three values round the snare drum's C51 (F-620). Transistors that only follow a voltage are taken as perfect. The rest: F-620, F-751. Affects: any claim that it sounds like a TR-808.
  Superseded by F-891 (2027-01-01): the claves', the hi-hats' and the cymbal's values are others now.
- **F-751** (2026-12-31, measured) Drum-R80's closed hi-hat takes 43 ms to a tenth, for 40 and 48 to 50 in two TR-808s and 50 in the service notes. Its C63 is 0.55 µF for the printed 0.47, chosen by us within an electrolytic capacitor's tolerance. The metal tones differ by up to 10 % between units, so ours stay. Evidence: `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `notes/recordings.md`. Affects: every kit with the closed hi-hat.
  Superseded by F-894 (2027-01-01): C63 is as printed.
- **F-614** (2026-12-31, measured) The cow bell keeps the formula. As a whole circuit it is within 0.2 dB of itself at 768 kHz for 400 ms, where the formula gets up to 2.2 dB too loud from 240 ms on. But its oscillators' edges can't be rounded as they are now, because the transistor is then already pulled down as far as it goes: a false line comes to 45 dB below the
  loudest, for 51 with the formula. It also costs several times as much; how many wasn't settled, as the Mac was busy. Evidence: `the_cowbell_folds_back_little`; the commit "Drum-R80: the cow bell as a whole circuit, tried", which is undone. Affects: whether `Swing` can go.
  Superseded by F-890 (2027-01-01): it plays from its whole circuit.
- **F-613** (2026-12-31, measured) Drum-R80's rim shot, maracas, hi-hats and cymbal now play from whole circuits, with the chopping transistor and its diode in them, in place of the formula (`Swing`). Against the same circuits at 768 kHz the formula was 1 to 5 dB too loud in the hats and the cymbal, most on accents, about 3 in the maracas and under 1 in the rim shot;
  the circuits at 96 kHz are within 0.5 dB in the open hat and the cymbal, and 1.2 in the closed hat; the maracas' first 5 ms can't be compared, as noise differs with the rate. Two values we had set come nearer to the schematic with it: C63 is 0.55 µF (printed 0.47, before 0.63), and the metal sounds are turned down to 0.7 (before 0.6).
  Without that they are 1.2, 1.4 and 1.7 times the service notes' volts for closed hat, cymbal and open hat, where our other sounds are 0.8 to 1.5 times, so a cause is still missing. Loudness against before: within 1.1 dB, but the maracas 2 dB softer and accents on the closed hat 2.3. A capacitance of 3 pF from collector to base is taken, not read from a source.
  Evidence: `render` in `plugins/drumr80/src/kit/tests.rs` at two rates, `sounds_last_as_long_as_the_service_notes_say_and_are_as_loud`. Affects: every kit with these sounds; F-606.
  Superseded by F-890 and F-894 (2027-01-01): the levels and C63 are as in the schematic, and hats and cymbal play from their circuits up to the socket. What it says of the maracas and the rim shot stands.
- **F-742** (2026-12-31, calculated) Not explained: the claves are 7.0 V plain where the table has 2.5 (accented 9.6 for 8), and the cow bell takes 115 ms to a tenth where the table has 50 and a recorded machine 122. The table's 2 V for the accented clap is probably a misprint: we get 9.
  Superseded by F-893 and F-898 (2027-01-01): the claves are explained.
- **F-120** (2026-12-29, measured) String-74's harmonics against 26 of the recorded keys, at the low output with the ensemble on and the level matched, differ by
  0.2 to 1.9 dB rms on 20 of them. The others: the two highest viola and violin keys compared, 3.2 to 4.4 dB, and trumpet's top one, 2.1; the lowest contrabass is 5.3, for a fundamental
  that is nearly absent in the recording. The top keys are also 4 to 7 dB quieter beside the low ones than in the recordings.
  The Commons violin clip agrees with the high output's calculated spectrum within about 2 dB, so High is the default.
  Superseded by F-840 and F-841 (2027-01-01): String-A74 follows the drawings and was compared again.
- **F-737** (2026-12-31, calculated) R324, the rim shot's share, is drawn without a value in the TR-808's service notes (page 9). Roland's table (3 V plain, 10 V accented) leaves 150 to 220 kΩ: 220 gives 2.3 and 9.2 V, 150 gives 3.3 and 13.4, and Drum-R80's 100 gives 4.8 and 18.6, twice too much. The article takes 220, as R319 beside it has. Evidence: `learn/drumr80/claims.json` (`rim`, `r324`). Affects: F-616; whether Drum-R80's R324 should change.
  Superseded by F-752 (2026-12-31): Drum-R80 has 220 kΩ now.
- **F-616** (2026-12-31, estimate) Set by us, not read from the schematic: R324, whose value can't be read in the scan, chosen for the rim shot's level in the table; the toms' diodes, taken as germanium; what damps the claves (420k for the
  printed 390k, with which ours would never stop); the hi-hats' and the cymbal's level, 0.7 of what our circuits give, to meet the table's volts. Parts that changed between production runs have their later values for the noise and the snare drum. Fitted to recordings: the closed hi-hat's C63, 0.55 µF for the printed 0.47, and three values round the snare drum's C51 (F-620).
  Transistors that only follow a voltage are taken as perfect. The rest: F-620, F-615. Affects: any claim that it sounds like a TR-808.
  Superseded by F-750 (2026-12-31): R324 is 220 kΩ now.
- **F-615** (2026-12-31, measured) Drum-R80's closed hi-hat takes 43 ms to a tenth, for 40 and 48 to 50 in two TR-808s and 50 in the service notes. Its C63 is 0.55 µF for the printed 0.47, chosen by us within an electrolytic capacitor's tolerance. The hand clap is still too short, 32 ms for 66 and about 98, and 8 dB weak at 500 Hz. The metal tones differ by up to 10 % between units, so
  ours stay. Evidence: `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `notes/recordings.md`. Affects: every kit with the closed hi-hat.
  Superseded by F-751 and F-747 (2026-12-31): the hand clap plays from its circuit now.
- **F-739** (2026-12-31, calculated) From its drawing the hand clap takes 95 ms to a tenth, within what recordings have (66 and about 98, F-615), where Drum-R80 takes 32. So the plug-in's shortcuts shorten it, not the circuit. One difference seen: R368 hangs at Q73's collector, below R367, where the plug-in takes the voltage from C144. What else is missing wasn't looked for. A plain first clap after a silence has no tail by calculation, because C138 is empty until the first blow. Affects: F-615; Drum-R80's hand clap.
  Superseded by F-747 (2026-12-31): the plug-in was corrected and the other differences found. Measured as F-747 does, the circuit takes 103 ms; the 95 here are of one stroke, in stretches of 10 ms.
- **F-660** (2026-12-31, measured) Desk-E71's filters 1 to 4 play from their parts, solved together for every sample. Against ngspice, which shares no code, from rest: within 1 % of the peak at seven settings with cutoffs of 100 Hz and 1 kHz, and singing with RESPONSE at 10, at 100 Hz, 1 kHz and 5 kHz, within 3 % of its level, 0.2 % of its pitch up
  to 1 kHz and 1.3 % at 5 kHz, harmonics within 1.5 dB. With nothing played, a sweep from 20 Hz to 1 kHz in 20 ms gives a thump of about 0.7 V in both, within 2 % of its peak: what the ladder's capacitors held. In the engine at 48 kHz they sing 0, 2 and 9 cents above their dial at 0.3, 1 and 3 kHz; a loop through a ring modulator is moved by +4, −1 and −9 cents there, against the same patch at eight times the rate. What F-548 assumes, this assumes too, and an Early voltage of 100 V.
  Evidence: `scripts/synthi_lowpass_circuit.py`, `plugins/deske71/src/circuits/tests.rs`, `plugins/deske71/src/voice/tests.rs`. Affects: `notes/deske71.md`.
  Superseded by F-701 (2026-12-31): high notes are nearer to the circuit, since the bases' currents are no longer a mean (F-697).
- **F-677** (2026-12-31, measured) One late step moves a filter that just sings, with a high-pass filter's output added to its input, by −3, −10 and −28 cents at 0.3, 1 and 3 kHz, against the same patch at eight times the rate. The loop through a ring modulator in F-660 no longer says anything: its steady volt had died away behind the ring modulator's capacitors before it was measured. Evidence: `one_late_step_costs_little_in_a_loop`
  in `plugins/deske71/src/voice/tests.rs`. Affects: patches with loops.
  Superseded by F-701 (2026-12-31): measured again with that change.
- **F-227** (2026-12-29, unverified, sourced) Levels, peak to peak (Handbook): oscillator 1 2 V, oscillator 2 square 2 V, triangle 1.5 V and ramp 3 V, oscillator 3 twice that, noise 3 V, ring modulator up to 6 V with its
  inputs 50 dB down, envelope signal and reverberation 5 V, trapezoid and joystick ±3 V and ±1.5 V; the channels open 15 dB a volt. Our rows are within 6 % of these. Evidence: `plugins/gride71/src/voice/tests.rs`.
  Superseded by F-821 (2027-01-01): the oscillators' levels come from their circuits now.
- **F-695** (2026-12-31, unverified) Not sourced, so set by us: the green pin's 68 k and the share it lets through, that a held key keeps the envelope on from OFF 8, the shape of the sine off centre, the tone controls, the springs' chirp, colour and level, and the meter's speed. In the filter: current gains and Early voltage, and that its response transistor shuts at 3 V, the middle of the sheet's 2.5 to 3.5. Affects: any claim that it sounds like a Synthi.
  Superseded by F-823 (2027-01-01): the sine off centre comes from its circuit now.
- **F-823** (2027-01-01, unverified) Not sourced, so set by us: the green pin's 68 k and the share it lets through, that a held key keeps the envelope on from OFF 8, the tone controls, the springs' chirp, colour and level, and the meter's speed. In the filter: current gains and Early voltage, and that its response transistor shuts at 3 V, the middle of the sheet's 2.5 to 3.5. In the ring modulator and the oscillators: what F-800 and F-820 assume. Affects: any claim that it sounds like a Synthi.
  Superseded by F-826 (2027-01-01): the output filters come from their circuit now.
- **F-694** (2026-12-31, measured) Red pins keep both oscillators within 1.5 cents over two octaves, white ones put them 5 to 120 cents off. The ring modulator's inputs are over 40 dB below its product. The filter sings within 15 cents of its dial at 5, and as its circuit does 56 cents flat at 1 kHz. A loop through it and the ring modulator is moved by 0, −2 and −11 cents at 0.5, 1.2 and 2.5 kHz, against the same patch at eight times the rate;
  with the ring modulator a step late it was −45, −92 and −182. Evidence: `plugins/gride71/src/voice/tests.rs`; [matrix.md](matrix.md#loops).
  Superseded by F-801 (2027-01-01): the ring modulator plays from its circuit, which passes no steady voltage, so that loop is gone.
- **F-231** (2026-12-29, measured) In Grid-71 red pins keep both oscillators within 1.5 cents over two octaves, white ones put them 5 to 120 cents off. The filter whistles within 45 cents of its dial. The ring modulator's inputs are over
  40 dB below its product. Loops through the filter are 11, 22 and 38 cents sharp at 0.5, 1.1 and 2.5 kHz, of which the late step costs 8 at most. Evidence: `plugins/gride71/src/voice/tests.rs`; [matrix.md](matrix.md#loops).
  Superseded by F-694 (2026-12-31): the filter is the circuit itself now, and loops through it have no late step.
- **F-233** (2026-12-29, measured) Grid-71 takes 3.2 % of one core of an M5 Pro with its four starting pins and 4.0 % with all 256, at 48 kHz (three runs of 3 s of each, while other builds ran). The difference is what the modules do with louder
  signals; the matrix always adds up every hole. Evidence: `scripts/auhost.m` (`run`).
  Superseded by F-696 (2026-12-31): measured with the solved filter.
- **F-234** (2026-12-29, unverified) Not sourced, so set by us: the green pin's 68 k and the share it lets through, that a held key keeps the envelope on from OFF 8, how RESPONSE runs between its known points, the shape of the sine
  off centre, the filter's input level, the tone controls, the springs' chirp, colour and level, and the meter's speed. Affects: any claim that it sounds like a Synthi.
  Superseded by F-695 (2026-12-31): RESPONSE and the filter's input level come from the circuit now.
- **F-235** (2026-12-29, unverified) Grid-71's 20 patches were set by measuring them and looking at their spectrograms, all to -18 LUFS. Nobody has judged them by ear, and none was compared with a record. Evidence: `patches/gride71/`.
  Superseded by F-698 (2026-12-31): the patches with a filter were set again.
- **F-391** (2026-12-29, measured) A second TB-303, 12-bit samples at C2 without settings, has a square 46.7 % wide and a saw whose 2nd to 5th harmonics are −3.0, −5.3, −7.2 and −8.8 dB from the 1st; Bass-81's are −1.2, −3.9, −6.7 and −9.1. Its 1st harmonic is 1.8 dB stronger, which may be the sampler, and from the 6th up it is brighter (−13 dB for −18 at the 10th), with its filter's setting not known, so nothing was changed. Evidence:
  `notes/recordings.md`.
  Superseded by F-691 (2026-12-31): the circuit plays.
- **F-181** (2026-12-29, measured) Bass-81 takes 0.8 % of one core of an M5 Pro while its pattern plays. Evidence: `cargo test --release -p bassr81 cost -- --ignored --nocapture`.
  Superseded by F-687 (2026-12-31): the circuit plays.
- **F-290** (2026-12-29, measured) A TB-303's square, 64.7 Hz with the resonance at both ends of its knob and accents, matches ours: with only the panel fitted, after a note's first 15 ms harmonics 1 to 13 are within 1.5 dB with no resonance and within 4 dB with much. The square there is
  47.6 % wide, ours 48.1 (F-178). An accent starts 7.8 dB louder than a plain note, within our knob's 11. A step's gate is open for about 3.7 of its 6 clocks, ours 3.5. What each harmonic does was measured on one unit, against a TT-303 in the other channel, from an MP3.
  Evidence: `notes/recordings.md`.
  Superseded by F-691 (2026-12-31): measured again with the circuit.
- **F-289** (2026-12-29, unverified, calculated) An accent does three things. DECAY goes to its shortest, 90 ms, wherever the knob is. The filter's envelope is added to the
  amplifier, up to 126 uA on a plain note's 48, about 11 dB. And it charges 1 uF through 47 k and the second half of the RESONANCE knob, which opens the filter further and
  empties in 100 to 150 ms, so accents in a row climb. On our reading of the schematic the gate doesn't cut what an accent adds to the amplifier, so a short accented note sounds for about 0.2 s, as it does on the recording, and a step that is slid into
  keeps the accent of the one before. That half is 50 k on the schematic and 100 k according to Whittle; ours has 50. Evidence: `crates/synth-dsp/src/accent.rs`.
  Superseded by F-688 (2026-12-31): the circuit plays.
- **F-602** (2026-12-31, measured) Bass-R81's filter, calculated from the parts on the schematic with the transistors' Early effect, agrees with a simulation of every transistor in it: over seven saws at 110 Hz (cutoff 500 Hz to 6 kHz, resonance 0 to full) the level is within 0.10 dB
  and what is left is 36 to 56 dB below the sound. The formula that the plug-in plays is within 2.0 dB, with 16 to 32 dB. It leaves out that the bottom capacitor is 0.018 µF and not half of 0.033, that the amplifier Q21 loads the ladder, and that Q21 bends. Both simulations are ours, from the
  drawing with values on Stinchcombe's page, and share the transistors' gain (210) and Early voltage (100 V, an estimate: no data for the originals was found); neither was compared with a real unit. Evidence: `scripts/bass_filter_circuit.py`, `crates/synth-dsp/src/bass_filter.rs`. Affects: any claim that Bass-R81
  follows the circuit.
  Superseded by F-689 (2026-12-31): Bass-R81 no longer plays the formula.
- **F-300** (2026-12-29, estimate) CUT OFF FREQ sets 270 Hz to 2.5 kHz with the envelope at rest. The service notes' calibration asks for 500 Hz with the knob at its centre; ours gives 503.
  The envelope adds up to about 10 V to that and falls in 90 ms to 1.09 s. The schematic's parts make the shortest 68 ms, but the service notes' 200 ms, to a tenth, are 80, and on a recorded TB-303 an accent's loudness falls as with 100 to 120 ms (0.25 off with 68, 0.13 with 100 and 0.10 with 120, where a plain note is 1).
  90 lies between. ENV MOD never closes: at its lowest a sixth is left, and turning it up also lowers the
  resting point. Evidence: `notes/recordings.md`, `the_original_s_calibration_point_gives_500_hz`, `crates/synth-dsp/src/accent.rs`.
  Superseded by F-684 (2026-12-31): the circuit plays, with C62 at 1.2 µF.
- **F-178** (2026-12-29, estimate) The square is made from the saw by one transistor, so its width changes with pitch and its top sinks. Our shape is from a simulation of
  that stage: 48 % wide at C2 and 4.6 points narrower with each octave, falling to 60 % in 7 ms. Its level, 0.55 of the saw, is uncertain: the sketch in the service notes shows 5 to 8 V, the simulation 3.6.
  Superseded by F-685 (2026-12-31): the whole oscillator, solved in ngspice.
- **F-393** (2026-12-29, unverified) Our choices, not the circuit's: the filter's envelope rises in 0.5 ms; the original's note starts 4 ms after its clock and ours does not; velocity 105 and up is an accent; the pitch wheel bends two semitones; how hard the saw drives the
  diodes. Whittle's unit loses less bass than ours, by several dB at 32 Hz; the recording of F-290 loses 1 dB more than ours at 65 Hz. In that recording an accent opens the filter furthest 40 ms after it starts, ours after 30, and up to 20 % less far; one unit, so it stays. The slide
  and the square at other pitches could not be compared; the saw is in F-391. Affects: any claim that it sounds like a TB-303.
  Superseded by F-686 (2026-12-31): the circuit decides what the filter's envelope and the saw's drive do.
- **F-671** (2026-12-31, measured) Desk-E71's engine takes 0.5 % of one core of an M5 Pro at 48 kHz without pins, 4.8 % with the ten it starts with, 20 % with a pin in every column, so that all modules run, and 32 % with all 5,488. A high-pass filter alone takes about 1.7 % at rest, 3 to 4 % with a sine or singing at 1 kHz, 5.6 % singing at 10 kHz, 7 to 8 % with noise of 2 to 5 V and 19 % with noise of 15 V,
  the most a column holds; a low-pass filter about 4 %. The levels of F-663 stand: solving the high-pass filters moved no patch by more than 0.2 dB. Evidence: `cargo test --release -p deske71 cost -- --ignored --nocapture`, the same with `what_a_high_pass`, `notes/levels.tsv`.
  Superseded by F-676 (2026-12-31): the ring modulators are solved too.
- **F-537** (2026-12-30, estimate) Desk-E71's high-pass filters follow drawing 32/01, solved with its parts. At 96 kHz and up to 5 kHz they sing within 2.5 % of that solution's frequency and 5 % of its level, and what goes through them is within 0.7 dB. At a host's rate of 44.1 kHz they sing 13 to 18 % louder at 15 kHz than at 1 kHz. Two values are ours: the damping transistor shuts at 1 V, the least its maker allows,
  and singing starts at the middle of RESPONSE, where a trimmer would put it. With another transistor the resonance below that point and the loudness past it differ. Affects: patches that whistle.
  Superseded by F-670 (2026-12-31): they play from the circuit, solved part by part.
- **F-662** (2026-12-31, measured) Desk-E71's engine takes 0.5 % of one core of an M5 Pro at 48 kHz without pins, 4.7 % with the ten it starts with, 14.5 % with a pin in every column, so that all modules run, and 27 % with all 5,488. A low-pass filter that is heard takes about 4 % of a core as code, where the solver's lists took 12 %.
  Evidence: `cargo test --release -p deske71 cost -- --ignored --nocapture`.
  Superseded by F-671 (2026-12-31): the high-pass filters are solved too.
- **F-607** (2026-12-31, measured) A model of a hot wire and of charges that free and find each other, fitted to what is published of one Uni-Vibe, reaches the ends of three light sensors' ranges within 14 % and 41 % too much at the bright end of the first; the first sensor's most at 4 Hz is within 5 % at INTENSITY 3 to 10. In figure 9 of the paper the upper
  notch gets up to 6.9 kHz, ours to 5.7. Not fitted, and so the check: when that notch passes 627 to 3792 Hz, 2.3 to 2.6/64 of a turn too late going up and within 1.1/64 going down. Limits: read off drawings, at 2 and 4 Hz only; F-611 has the sound of a real unit. Evidence: `scripts/vibe_lamp.py`, `crates/synth-dsp/src/fx/throb_tests.rs`, `notes/phase-se68.md`. Affects: Phase-Se68, the LA-2A.
  Superseded by F-667 (2026-12-31): fitted again with the oscillator's circuit.
- **F-610** (2026-12-31, estimate) The Uni-Vibe's oscillator, calculated from Keen's drawing with transistors of our choice: 0.86 Hz at the slowest, 3.9 at the fastest, where the paper measured up to 7.6 on its unit; close to a sine up to 2.5 Hz (harmonics under 5 %), and about five times as strong at the fastest.
  The fit asks for 1.8 times. Evidence: `scripts/vibe_lamp.py --oscillator`. Affects: Phase-Se68's slowest speed, and how much we trust its speeds above 4 Hz.
  Superseded by F-665 and F-666 (2026-12-31): the oscillator plays from its circuit, with the parts that give the measured speed.
- **F-659** (2026-12-31, estimate) The Uni-Vibe's oscillator calculated in ngspice from Keen's drawing goes from 0.86 to 4.3 Hz, where the paper measured up to 7.6. One part changed explains both ends: 2.2 k in place of the 4.7 k beside each half of the pedal gives 0.86 to 7.8 Hz. Smaller capacitors reach 7.6 but start at 1.5; supply and transistors change little. No source shows 2.2 k.
  Evidence: `scripts/vibe_circuit.py oscillator`. Affects: Phase-Se68's oscillator, if it gets its circuit; narrows F-610.
  Superseded by F-666 (2026-12-31): the same for the resistor, and the diodes with it; the oscillator has its circuit now.
- **F-609** (2026-12-31, measured) Phase-Se68's notches are at 409 to 419 Hz with the sensors at their mean and at 167 Hz and 9.2 to 9.4 kHz when bright, at 44.1, 48 and 96 kHz; the circuit has 412 Hz, 167 Hz and 9.5 kHz. At full scale a tone of 3.1 kHz folds back 105 dB below itself, one of 5 kHz 77, one of 11 kHz 50. It takes 0.5 to 1 % of one core of an M5 Pro.
  Evidence: `crates/synth-dsp/src/fx/throb_tests.rs`, `cargo run --release -p synth-dsp --example fx_cost`. Not tried in Logic. Affects: Phase-Se68.
  Superseded by F-656 (2026-12-31): the sound path plays from its circuit.
- **F-631** (2026-12-31, estimate) String-A74's brass would gain next to nothing from solving its two transistors, which are taken as linear. The drawn filter calculated both ways, with the drawn bias from 13 V, differs by −46 to −56 dB for one key, −47 and −50 for a chord of three and −37 and −42 for six keys (trumpet, horn); no octave from 125 Hz up
  moves by more than 0.2 dB. With twice the drive it is −32 dB at worst, and 0.3 dB. The drive is an assumption: 0.1 mA a key, as the gate chip is described as transistors with joined bases and collectors, so that 100 kΩ from some 10 V sets it; no data sheet was found. The second transistor rests at 3.8 mA where the synth has 3, which moves the trumpet by 0.6 dB
  at 4 kHz and the horn by 0.3 at 2 kHz, less than the recordings differ (F-120). The rest of its filters are linear as drawn. Evidence: a one-off calculation outside the repo, not checked by the solver. Affects: which synths move to the solver; not this one.
  Superseded by F-649 (2026-12-31): it left out the preamplifier's transistor, which is driven the hardest, and the brass is solved now. A small difference is no reason against it: the aim is the original's circuit.
- **F-472** (2026-12-29, measured) Drum-79 against its circuits calculated with the same values: bass drum and toms within 0.2 dB, 0.6 % and 2 ms; all twelve sounds within 1.7 dB in peak level. Misses: the snare drum's 360 to 720 Hz is 4.9 dB strong at 10 to 30 ms and its first fall takes 54 ms for 38;
  the high conga is 1.4 % sharp under its noise; the closed hi-hat takes 34 ms for 44 to its first mark (33 recorded); the cymbal 87 for 60 (96 recorded); the cow bell's last mark is 158 ms for 142. Evidence: `scripts/drumk79_compare.py`, `level_and_times_are_the_drawn_circuits`, `pitches_are_the_drawn_circuits`.
  Superseded by F-627 (2026-12-31): the snare drum and the congas are solved as whole circuits.
- **F-442** (2026-12-29, measured) Drum-79 costs what Drum-80 does: 376 million instructions a second for a rhythm for 375 for a kit, 1608 for 1621 with everything on every step, 65 for 57 at rest, and 17 MB for 18. Evidence: `/usr/bin/time -l target/auhost`, 1 and 11 s, the difference.
  Superseded by F-628 (2026-12-31): the solver costs more, and Drum-R80 has changed as well.
- **F-622** (2026-12-31, measured) At 48 kHz Drum-R80 takes about 23 % of one core of an M5 Pro with every sound on every step, 5 % for a beat of bass drum, snare drum and hi-hats, and 0.2 % when nothing sounds; up to half as much again while the Mac is busy. The cymbal alone takes 8 %, the snare drum 4 and each hi-hat 3; with the formula for the choppers the cymbal took about 2 and the hats 1 each.
  Evidence: `cost` in `plugins/drumr80/src/voice/tests.rs`. Affects: how many can play at once.
  Superseded by F-623 (2026-12-31): the solver is faster, with the same sound.
- **F-606** (2026-12-31, measured) The `Swing` formula, which chops the noise in Drum-R80, lets the snare drum's wires fade too fast. Against the same circuit with its whole transistor and diode, solved at
  768 kHz, for a plain step with SNAPPY half way up, it is 0.4 dB too loud in the first 20 ms, 1.5 dB too quiet from 60 to 120 ms and 2.5 dB too quiet from there to 400 ms. The solver at 96 kHz is within
  0.12 dB all the way, for 2.5 % of a core against 1.0. The transistor's capacitance from collector to base (3 pF, taken) isn't the reason: between 0.3 and 10 pF the solver's level moves by 0.1 dB to 240 ms, and by 0.35 dB after that.
  This is formula against circuit, not against a real TR-808: C51 and its leak were fitted to recordings with the formula in place (F-448), so they need fitting again if the circuit replaces it.
  Evidence: `the_chopper_as_a_circuit` in `plugins/drumr80/src/kit/snare/tests.rs`. Affects: Drum-R80's wires, and every sound that is chopped by `Swing`.
  Superseded by F-620 (2026-12-31): the wires play from the circuit, and its values are fitted again.
- **F-448** (2026-12-29, measured) Drum-80's snare drum is near a recorded TR-808's in its shells and its wires, to 240 ms. The shells have the parts that the service notes print on page 9 under "portion changed" (C58 0.056 µF, C61 0.015 µF, R191 10 kΩ, R200 0 Ω): 174 and 336 Hz, for 172 to 186 and 327 to 340 in three units. The wires, against the shells and averaged over the three octaves from 1 to 8 kHz, are within 2 dB
  of the one unit recorded with named knobs, in each of eight stretches from 3 to 240 ms with SNAPPY at 25, 50, 75 and 100 %. From 2 to 8 kHz alone they are up to 3 dB strong late on, above 8 kHz up to 4. Before, they stopped where the unit's fall ever more slowly. That comes of the diode D54 before Q48, now with its own curve: the less voltage is left on C51, the slower it empties. It takes 60, 66 and 70 ms to a tenth with SNAPPY at 0, 50 and 100 %, for 57, 61 and 78.
  Fitted by us to that unit: C51 at 0.7 µF for the printed 0.47, 0.3 V lost before it, and 1.5 MΩ across it. On a plain stroke SNAPPY brings in no wires below about 20 %; no recording tells between 0 and 25 %. Heard blind beside that unit at 25, 50 and 75 %, it was closer than before every time, and a pair of identical sides was called the same. Evidence: `the_snare_drums_wires_are_as_loud_and_ring_as_long_as_in_a_recorded_unit`, `through_a_diode_a_small_envelope_still_gets_out`, `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `notes/recordings.md`. Affects: every Drum-80 kit with the snare drum.
  Superseded by F-620 (2026-12-31): the wires play from the whole circuit, with other fitted values.
- **F-617** (2026-12-31, measured) At 48 kHz Drum-R80 takes 20 to 30 % of one core of an M5 Pro with every sound on every step, 5 to 7 % for a beat of bass drum, snare drum and hi-hats, and 0.2 % when nothing sounds; the lower figures are from the quieter Mac. With the formula for the choppers (F-613) the first was 9 to 10 %. The cymbal alone takes 8 %, before about 2, and each hi-hat 3, before about 1.
  No sample goes without an answer with all knobs thrown about at 44.1 to 192 kHz. Not timed in a browser. Evidence: `cost` and `anything_goes_without_blowing_up_allocating_or_going_on_for_ever` in `plugins/drumr80/src/voice/tests.rs`. Affects: Drum-R80 in a browser; the next step is to make it cheaper.
  Superseded by F-622 (2026-12-31): the snare drum's wires are a whole circuit too, measured on a quieter Mac.
- **F-331** (2026-12-29, measured) It takes 3.3 % of one core of an M5 Pro for a kit of its own at 48 kHz, 8.6 % with every sound and accent on every step, and about 1 % at rest, because the pattern may start without a note. Evidence: `scripts/check.sh` (`drumr80`).
  Superseded by F-617 (2026-12-31): most of its sounds now play from whole circuits, which cost more.
- **F-449** (2026-12-29, estimate) Set by us, not read from the schematic: R324, whose value can't be read in the scan, chosen for the rim shot's level in the table; the toms' diodes, taken as germanium; what damps the claves (420k for the
  printed 390k, with which ours would never stop); the hi-hats' and the cymbal's level, 0.6 of what our circuits give, to meet the table's volts. Parts that changed between production runs have their later values for the noise and the snare drum. Fitted to recordings: the closed hi-hat's C63, 0.63 µF for the printed 0.47, and three values round the snare drum's C51 (F-448).
  Transistors that only follow a voltage are taken as perfect. The rest: F-448, F-422. Affects: any claim that it sounds like a TR-808.
  Superseded by F-616 (2026-12-31): with the choppers as circuits two of the values are others.
- **F-422** (2026-12-29, measured) Drum-80's closed hi-hat takes 45 ms to a tenth, for 40 and 48 to 50 in two TR-808s and 50 in the service notes; before, 33. Its C63 is 0.63 µF for the printed 0.47, chosen by us within an electrolytic capacitor's tolerance. The hand clap is still too short, 32 ms for 66 and about 98, and 8 dB weak at 500 Hz. The cymbal needs no correction: with both knobs in the middle
  it takes 604 ms for 563. The metal tones differ by up to 10 % between units, so ours stay. Evidence: `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `notes/recordings.md`. Affects: every Drum-80 kit with the closed hi-hat.
  Superseded by F-615 (2026-12-31): the closed hi-hat plays from its whole circuit, with another value for C63.
- **F-573** (2026-12-30, measured) Bass-R81's filter, calculated from the parts on the schematic as three linked modules, agrees with a simulation of every transistor in it: over seven saws at 110 Hz (cutoff 500 Hz to 6 kHz, resonance 0 to full)
  the level is within 0.12 dB and what is left is 25 to 63 dB below the sound. The formula that the plug-in plays is within 1.7 dB, with 10 to 38 dB. The formula leaves out that the bottom capacitor is 0.018 µF and not half of 0.033, that the amplifier
  Q21 loads the ladder, and that Q21 bends. Both simulations are ours, from the drawing with values on Stinchcombe's page; neither was compared with a real unit. Evidence: `scripts/bass_filter_circuit.py`, `crates/synth-dsp/src/bass_filter.rs`. Affects: any claim that Bass-R81
  follows the circuit; whether it should change over, which is for ears.
  Superseded by F-602 (2026-12-31): with the transistors' Early effect in both simulations they agree more closely.
- **F-574** (2026-12-30, measured) That circuit rings by itself at full resonance only high up: not with the cutoff at 3 kHz and below, but at 5 and 10 kHz. (F-175: a stock TB-303 doesn't.) Evidence: `how_it_rings` in `crates/synth-dsp/src/bass_filter/tests.rs`.
  Superseded by F-603 (2026-12-31): the circuit left out the transistors' Early effect.
- **F-576** (2026-12-30, measured) Bass-R81's voice takes 2.9 to 3.8 % of one core of an M5 Pro with the circuit and 1.1 to 1.4 % with the formula. The filter alone takes 1.5 to 7.3 %, most at full resonance and high cutoff, so eight voices of the like would take 12 to 58 %. Evidence: `the_formula_and_the_circuit` in
  `plugins/bassr81/src/voice/tests.rs`, `cost` in `crates/synth-dsp/src/bass_filter/tests.rs`. Affects: which synths can play from their parts.
  Superseded by F-604 (2026-12-31): measured again with the Early effect, and with eight voices.
- **F-578** (2026-12-30, measured on a ladder with its feedback only) For eight voices, a list of steps that is made at run time from the circuit's matrix takes about 0.4 of the general code's time, and differs by -128 dB; the same steps compiled take 0.1. The list is made in under 0.1 ms on a quiet core.
  Two rounds a sample, all alike; ratios from a busy Mac. Evidence: a trial, not in this repository; `notes/circuit-solver.md` (Faster, while it runs). Affects: F-576's figure for eight voices, and so which polyphonic synths can play from their parts.
  Superseded by F-604 (2026-12-31): built, and measured on the whole filter.
- **F-123** (2026-12-29, unverified, sourced) The CE-1's delay and sweep ranges were found only second-hand. A real CE-3 pedal has been
  recorded with its dry signal, under CC BY 4.0. The Solina's ensemble has now been measured (F-119). Evidence:
  `notes/vintage-choruses.md`.
  Superseded by F-561 and F-562 (2026-12-30): the CE-1's delay is confirmed from its factory schematic.
- **F-345** (2026-12-29, unverified, sourced) The Specification and the Manual are complete for what each module does, its ranges, levels and connections, and not for its circuit. The [schematics scan](https://elektrotanya.com/ems_synthi_100_sch.pdf/download.html)
  (63 pages) and that of the Sequencer 256 are behind a check for people only and were not read. For each module:

  | Module | Sourced | Ours, from the nearest known circuit |
  |---|---|---|
  | 12 oscillators | ranges, waves, 0.5 V an octave, sync, linearity (Specification); dials (Manual) | the waves' exact shape off centre |
  | 2 noises, random voltages | flat within 3 dB from 100 Hz to 10 kHz, low- and high-pass; ±2.5 V, 10 ms to 10 s, variance to 1000:1 | the tone's corner; how the times are spread |
  | 4 low-pass filters | 5 Hz to 20 kHz, 12 dB for the first octave and then 18 dB, Q of 20, 2 ms an octave | the Synthi A's diode ladder with four stages alike (Stinchcombe) |
  | 4 high-pass filters | "similar but complementary" | all of the circuit; that they sing |
  | Octave bank | eight bands from 62.5 Hz to 8 kHz | their width |
  | 3 envelopes | four times of 2 ms to 20 s, two trapezoids a quarter of a cycle apart, 60 dB in even decibels, four modes | nothing that is known to matter |
  | 3 ring modulators | 1.5 V peak to peak, inputs 60 dB down | the curve at overload |
  | 2 reverberations | springs of 35 and 40 ms, 2.4 s, mix by ±2 V | chirp and colour, as in Grid-71; the second pair's slightly longer times |
  | 3 slew limiters, 2 followers, pitch to voltage | 1 ms to 10 s; up to 1 V for 6 dB; a sound's pitch as volts | how they get there |
  | 8 output channels | 0.5 V for 6 dB, tone, pan, off switch | the curve at overload |
  | 2 joysticks, 2 keyboards | ±2 V; five octaves, 4 to 40 notes an octave, velocity, a key's voltage, highest key wins | how one MIDI keyboard is shared between them |
  | Sequencer | 256 events, three layers of two 6-bit voltages and a key, a fourth of keys, both directions, 0.1 to 200 Hz or an outside clock, editing (Specification, Manual, Product list) | the song's clock |
  | Matrices | the names and numbers of all rows and columns (Manual); pins of 10 k (Hinton, search result only) | the green pin's fifth |

  Evidence: `plugins/deske71/src/places.rs`, `plugins/deske71/src/voice.rs`. Affects: any claim that it sounds like a Synthi 100.
  Superseded by F-535 (2026-12-30): the drawings were found and read, and most circuits rebuilt from them.
- **F-349** (2026-12-29, measured) Desk-71's engine takes 0.6 % of one core of an M5 Pro at 48 kHz without pins, 2.1 % with the ten it starts with, 5.5 % with a pin in every column, so that all modules run, and 16 % with all 5,488.
  Targets: 3 %, 6 % and 15 %; only the last is missed. Evidence: `cargo test --release -p deske71 cost -- --ignored --nocapture`.
  Superseded by F-541 (2026-12-30): measured with the new circuits.
- **F-350** (2026-12-29, measured) What folds back in Desk-71 is 73 dB below a ramp or a square at 523 Hz, 63 dB at 2.1 kHz and 60 dB at 4.2 kHz; 65, 59 and 58 dB for one that another starts again; at least 94 dB for a triangle.
  Evidence: `cargo test --release -p deske71 folds -- --ignored --nocapture`.
  Superseded by F-542 (2026-12-30): the oscillators are new.
- **F-357** (2026-12-29, measured) Desk-71's 20 patches play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −2.6 dBTP, and eight hard notes together stay below full scale in all of them. Nobody has judged them by ear.
  Evidence: `notes/levels.tsv`, `scripts/levels.py`.
  Superseded by F-543 (2026-12-30): the patches were tuned to the new circuits.
- **F-541** (2026-12-30, measured) Desk-E71's engine takes 0.5 % of one core of an M5 Pro at 48 kHz without pins, 2.1 % with the ten it starts with, 5.3 % with a pin in every column, so that all modules run, and 17 % with all 5,488.
  Targets: 3 %, 6 % and 15 %; only the last is missed. Through the plug-in, a chord on the patch it opens with takes 2.6 % more instructions than before.
  Evidence: `cargo test --release -p deske71 cost -- --ignored --nocapture`.
  Superseded by F-551 (2026-12-30): measured with the low-pass filters of F-548.
- **F-543** (2026-12-30, measured) After tuning seven of Desk-E71's 20 patches to the new circuits and setting the faders of those that needed it, all play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −2.5 dBTP, and eight hard notes together stay below full scale in
  all of them. Nobody has judged them by ear. Evidence: `notes/levels.tsv`, `scripts/levels.py`.
  Superseded by F-552 (2026-12-30): the patches were set again for the low-pass filters of F-548.
- **F-348** (2026-12-29, measured) One late step puts a loop through a filter and a ring modulator 7, 7 and 10 cents sharp at 0.3, 0.9 and 2.7 kHz, against the same patch at eight times the rate. Random pins with extreme knobs stay finite and within their limits.
  Evidence: `plugins/deske71/src/voice/tests.rs`.
  Superseded by F-550 (2026-12-30): measured with the low-pass filters of F-548.
- **F-544** (2026-12-30, measured) Desk-E71's springs are duller than the Specification: it gives them a "useful frequency range" of 30 Hz to 12 kHz (Drawings, page 6). Ours, against 1 kHz, are 9 dB down at 32 Hz, 6 dB at 4 kHz, 14 dB at 8 kHz and 21 dB at 12 kHz.
  Their colour is Grid-E71's guess. The Specification doesn't say how many decibels "useful" allows, nor whether the chirps reach that high, and the drawings don't name the spring unit, so nothing was changed. F-347 checked the springs' times and decay only.
  Evidence: `crates/synth-dsp/src/springs.rs` (`TOP_HZ`, `FOOT_HZ`), noise through the reverberation at full mix. Affects: any claim that the reverberation sounds like a Synthi 100's.
  Superseded by F-553 (2026-12-30): the springs reach the Specification's range.
- **F-546** (2026-12-30, measured) With transducers that reach from 30 Hz to 12 kHz (`Springs::reaching`), Desk-E71's reverb is, against 1 kHz, 2 dB down at 32 Hz, 2 dB at 4 kHz, 4 dB at 8 kHz and 7 dB at 12 kHz. Eleven patches that lean on it play up to 2.2 dB louder. Grid-E71 and Wire-Om75, which share the springs,
  are the same to the last bit (40 renders). On trial: it goes in only if it is preferred by ear. Affects: F-544.
  Superseded by F-553 (2026-12-30): decided by the Specification, not by ear.
- **F-128** (2026-12-29, measured) Phase-74's delay is within 0.05 ms of its knob from 0.1 to 30 ms, and at 1 ms it cuts more than 20 dB at 0.5, 1.5 and
  9.5 kHz and less than 0.5 dB between. Switching it on at a mix of 15 to 50 % changes the level by 0.2 to 0.8 dB. It costs
  0.28 % of one core at 48 kHz on an M5 Pro. Evidence: `crates/synth-dsp/src/fx/tests.rs`,
  `cargo run --release -p synth-dsp --example fx_cost`.
  Superseded by F-524 (2026-12-30): a plain delay was the wrong model; the six stages were measured.
- **F-129** (2026-12-29, estimate) Assumed in Phase-74, not sourced: digital full scale is the original's clipping level, so full
  sensitivity moves the delay 8.7 times its range at full scale; the follower rectifies both halves of the wave; the sensitivity knob is
  a square law. FAULT (crackles up to 45 a second, and up to 75 % of the delayed sound leaking back) is a guess at an undocumented
  fault. Affects: any claim that it sounds like a 968.
  Superseded by F-520, F-523 and F-525 (2026-12-30): the circuit gives the follower, and FAULT is now measured from the film.
- **F-16** (2026-12-28, unverified) The faulty "phaser" is probably a Countryman 968 (a gear site's identification). Its
  brochure describes a 0.1 to 30 ms controllable delay with an envelope follower, which is a flanger. Whether it is on the
  record is disputed. Affects: one delay block could serve this and the Juno-60's chorus.
  Superseded by F-520 (2026-12-30): the film shows the name plate, and the circuit is a phaser's.
- **F-5** (2026-12-28, unverified) Launchkey default bindings come from Novation's programmer's guides (DAW mode, channel
  16; the MK4 encoder numbers conflict within the guide, so both sets are bound). Not tried on a keyboard.
  Superseded by F-488 and F-493 (2026-12-29): the MK2 was added and recorded.
- **F-426** (2026-12-29, measured) Drum-80's snare drum is near a recorded TR-808's in its shells and its wires. The shells have the parts that the service notes print on page 9 under "portion changed" (C58 0.056 µF, C61 0.015 µF, R191 10 kΩ, R200 0 Ω): 174 and 336 Hz, for 172 to 186 and 327 to 340 in three units; before, 250 and 498. The wires, over 1 to 16 kHz together and against the shells, are within 1.5 dB
  of the one unit recorded with named knobs, at the start and from 40 to 110 ms, with SNAPPY at 50 % or more, and 2 dB strong at the start and 3 dB weak later at 25 %; before, 13 dB too loud at 25 % and 4 to 6 dB weak later with more. It takes 60, 66 and 71 ms to a tenth with SNAPPY at 0, 50 and 100 %, for 57, 61 and 78. Fitted by us to that unit: C51 at 0.63 µF for the
  printed 0.47, and 0.43 V lost before it. Above 8 kHz the wires are up to 3 dB strong, below 2 up to 2.5 weak. On a plain stroke SNAPPY does nothing below 16 %, before 5 %; no recording tells between 0 and 25 %. Heard blind beside that unit at 25, 50, 75 and 100 %, it was closer than before every time (on a pair of identical sides a side was picked too), with the original still ringing slightly longer at 25, 50 and 75. Evidence: `the_snare_drums_wires_are_as_loud_and_ring_as_long_as_in_a_recorded_unit`, `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `notes/recordings.md`. Affects: every Drum-80 kit with the snare drum.
  Superseded by F-448 (2026-12-29): the wires' tail was corrected, and with it the values fitted; SNAPPY did nothing below 22 % there, not 16.
- **F-427** (2026-12-29, estimate) Set by us, not read from the schematic: R324, whose value can't be read in the scan, chosen for the rim shot's level in the table; the toms' diodes, taken as germanium; what damps the claves (420k for the
  printed 390k, with which ours would never stop); the hi-hats' and the cymbal's level, 0.6 of what our circuits give, to meet the table's volts. Parts that changed between production runs have their later values for the noise and the snare drum. The closed hi-hat's C63 and the snare drum's C51, 0.63 µF for the printed 0.47, and 0.43 V lost before C51 are fitted to recordings.
  Transistors that only follow a voltage are taken as perfect. The rest: F-426, F-422. Affects: any claim that it sounds like a TR-808.
  Superseded by F-449 (2026-12-29): the snare drum's fitted values are others.
- **F-161** (2026-12-29, estimate) Filters, calculated from the filter board: 12 dB per octave each, 1 octave per volt, following the keys octave for octave. At the lowest key (65.4 Hz) the low-pass slider covers 27 Hz to 27 kHz before touch and envelope, and
  the high-pass slider 16 Hz to 17 kHz. Touch, brilliance and the sub oscillator move the high-pass a third as far as the low-pass. The resonance goes from a Q of 0.5 to 5 and never oscillates; that the slider does so exponentially is
  assumed. Evidence: the constants in `plugins/twiny77/src/voice.rs`; `the_filters_follow_the_keys_and_stand_where_the_sliders_say`.
  Superseded by F-340 (2026-12-29): slider and lever share the resonance, which was measured.
- **F-162** (2026-12-29, estimate) The filter's envelope starts at IL (down to -5 V), rises to AL (up to +5 V), falls to 0 and returns to IL: 4.15 octaves on the low-pass at full, 1.95 on the high-pass. Attack 1 ms to 1 s, decay and release 10 ms to 10 s,
  the same for the amplifier's ADSR. The shape of the curves is ours: exponential.
  Superseded by F-341 and F-342 (2026-12-29): the amplifier's decay was measured, the rest was not.
- **F-166** (2026-12-29, unverified, sourced) Twin-77's fixed tones are the slider settings that the [owner's manual](https://therogoffs.com/cs80/) charts give as close to the original's (pages 28 to 30). In the original resistors set them,
  a little differently. Read by eye from the scan, to about half a mark. Affects: any claim that a button sounds like the original's.
  Superseded by F-343 (2026-12-29): resistors and a recording replace the charts for the amplifier of 13 tones.
- **F-167** (2026-12-29, unverified) What the manuals did not settle, so ours is a guess: how strong and wide the chorus is and how far it sways, how deep the sub oscillator goes on the level and the wah pedal on the filter, the colours of the tone buttons (the scan is grey), how the original gives keys to voices (ours takes the oldest),
  whether SUSTAIN also lengthens the filter's release (ours lengthens the amplifier's only), and how far apart its voices drift (VOICE SPREAD at 2.5 is up to 3 cents and 0.05 octaves). No recording of a real unit was measured.
  Superseded by F-344 (2026-12-29): a real unit has been measured, and the voices now differ in level too.
- **F-296** (2026-12-29, negative) No recording of a CS-80 was found that can be had without an account, so Twin-77 stays uncompared. A Freesound member offers its raw waves and presets, key by key; that set could settle
  the waves, and perhaps the filters and VOICE SPREAD. Evidence: `notes/recordings.md` (Looked at and not used). Affects: any claim that it sounds like a CS-80.
  Superseded by F-338 to F-341 (2026-12-29): that set was downloaded with an account and measured.
- **F-251** (2026-12-29, unverified) Whether Octa-80, Twin-77, Bass-81, Mono-78, Table-82, Grid-71, Tape-70 and Talk-77 pass clap-validator, or open on Windows
  without OpenGL 3.2, has not been recorded: F-97, F-132 and F-133 came before them. They share the same wrapper code. Affects: `notes/packaging.md`, release.
  Superseded by F-352 and F-356 (2026-12-29): checked for all of them.
- **F-288** (2026-12-29, estimate) CUT OFF FREQ sets 270 Hz to 2.5 kHz with the envelope at rest. The service notes' calibration asks for 500 Hz with the knob at its centre; ours gives 503.
  The envelope adds up to about 10 V to that and falls in 90 ms to 1.09 s. The schematic's parts make the shortest 68 ms, but the service notes' 200 ms, to a tenth, are 87, and on a recorded TB-303 an accent's loudness falls as with 100 to 120 ms (0.25 off with 68, 0.10 with 120, where a plain note is 1).
  90 lies between. ENV MOD never closes: at its lowest a sixth is left, and turning it up also lowers the
  resting point. Evidence: `notes/recordings.md`, `the_original_s_calibration_point_gives_500_hz`, `crates/synth-dsp/src/accent.rs`.
  Superseded by F-300 (2026-12-29): the service notes' figure comes to 80 ms, not 87, because the envelope falls to 0.2 V and not to nothing.
- **F-3** (2026-12-28, unverified) Mono-82's control ranges, curves and drive levels are plausible, not measured from a
  real unit or a reference emulation. Affects: any claim that it sounds like an SH-101.
  Superseded by F-292 (2026-12-29): the pulse and the self-oscillation have been compared with samples.
- **F-223** (2026-12-29, measured) No patch goes over full scale with its demo phrase: the highest true peak of 297 is −1.2 dBTP. Loudness ran from −28.7 to −5.4 LUFS; 49 patches
  had their volume changed, and all but two are now below −14 LUFS. Those two, on Mono-78, use the volume as part of their tone. Eight keys struck together at velocity 127 take
  90 patches over full scale, by up to 8.8 dB. Evidence: `notes/levels.md`, `scripts/levels.py`.
  Superseded by F-299 (2026-12-29): there are more patches, and corrections raised some peaks.
- **F-252** (2026-12-29, measured) A new effect for every synth is added after the older ones, so their parameters keep their ids and order, and runs where it
  belongs: EQ, drive, phase, chorus, echo, reverb. For the phase unit, a Mono-82 note with the four older effects on was the same to the byte before and
  after. Evidence: `ORDER` in `crates/synth-dsp/src/fx.rs`.
  Superseded by F-263 (2026-12-29): the compressor runs second, and an older effect can get a new parameter.
- **F-130** (2026-12-29, measured) Adding the phase unit to every synth's effects leaves the older effects' parameters with their ids and
  their order; it is added after them and runs second. A Mono-82 note with the four older effects on is the
  same to the byte before and after. Evidence: `ORDER` in `crates/synth-dsp/src/fx.rs`.
  Superseded by F-252 (2026-12-29): drive was added before it (F-183), so the phase unit runs third.
- **F-79** (2026-12-28, measured) As CLAP, every synth fails 5 of clap-validator's 44 tests:
  loading a state doesn't tell the host that values changed (three tests), corrupt state aborts the host, and some values read back
  in another format. The same on Mac and under Wine.
  Superseded by F-97 (2026-12-29): all are fixed.
- **F-17** (2026-12-28, estimate) A convincing version needs three new things: an Odyssey style synth, a one-voice CS-80 style
  bass and a modulated delay effect. Logic can stand in for the vocoder and the tape work. A mock-up should test this first.
  Superseded by F-19 (2026-12-28): the goal is to build and show all the gear, not to find the least that plays the theme.
- **F-1** (2026-12-28, measured) nih-plug (ISC) as CLAP, wrapped to AUv2 by clap-wrapper (MIT), works for an instrument:
  notes, CC, pitch bend, state and the egui editor all pass the offline host, with no GPL crate linked.
  Evidence: `scripts/check.sh`.
  Superseded by F-22 (2026-12-28): pitch bend had not been tested, and did not work.
- **F-21** (2026-12-28, measured) Mono-82's panel has the SH-101's sections and controls in the original's order, checked
  against a photo of a grey one from above (commons.wikimedia.org, `SH-101.jpg`) and the drawing in the owner's manual
  (page 3). It leaves out what the synth has no parameter for: the sequencer, the arpeggiator with hold and key transpose,
  the transpose switch, the bender's VCF and LFO MOD sliders, the LFO rate light, the power switch and the sockets. It
  adds a velocity slider, in VCA. The bender's VCO slider counts semitones, 0 to 12. Evidence: `demo/monor82.png`.
  Superseded by F-39 (2026-12-28): the arpeggiator, hold, transpose, bender sliders and LFO light were added.
- **F-18** (2026-12-28, measured) Our plug-ins can't be effects yet: `synth-plugin` declares no audio input, the bundle is typed
  as an instrument, and the host's tempo isn't passed on. Evidence: `crates/synth-plugin/src/lib.rs`, `scripts/Info.plist.in`.
  Affects: a vocoder, a flanger, and an arpeggiator that follows the song.
  Superseded by F-43 (2026-12-28): the tempo is passed on now (F-41).
- **F-38** (2026-12-28, measured) Poly-82's panel has the Juno-60's strip of sections in the original's order, checked against
  [Roland's photo](https://articles.roland.com/wp-content/uploads/2021/02/JUNO-60_LK-TOP_IMG_0031-1536x1024.jpg). It leaves out the arpeggiator (the host's tempo isn't passed on, F-18), key
  transpose, the power switch and the tape controls. Tune sits where the power switch was, velocity where the arpeggiator
  was, and the preset display fills Memory. Evidence: `demo/polyr82.png`.
  Superseded by F-44 (2026-12-28): the reason for leaving out the arpeggiator no longer holds.
- **F-28** (2026-12-28, measured) Mono-70's worst alias on a C7, below 16 kHz at 48 kHz, is 62 dB below the note, on a narrow pulse
  driven hard; the saw is at -71 dB clean and -66 driven. It takes about 0.8 % of one core. Evidence:
  `aliases_stay_far_below_the_note`, `scripts/check.sh`.
  Superseded by F-61 (2026-12-28): the narrow pulse is wider now.
- **F-29** (2026-12-28, unverified) Plausible, not sourced: Mono-70's pulse widths (from a forum post seen only in a search
  result), drive into the filter, the emphasis dial's curve, the glide dial's curve, release with the decay switch
  off (12 ms), and how much fast playing raises the contours. The review heard that rise but gives no figure. The Drift knob is our
  own addition, where the original has its headphone volume. Affects: any claim that it sounds like a Minimoog.
  Superseded by F-60 (2026-12-28): the square, narrow pulse and shark tooth have been measured (F-58).
- **F-56** (2026-12-28, unverified) Duo-78's song patches: Chameleon from a published recipe written on the reissue, with its two-pole
  filter and drive switch, which we don't have; Astradyne and Fade to Grey from descriptions; Gimme! Gimme! Gimme! and the Doctor
  Who melody guessed, though sources name an Odyssey for both. Evidence: `patches/duoa78/songs/`.
  Superseded by F-62 to F-64 (2026-12-28): the Doctor Who patch is now set from measurements, not guessed.
- **F-43** (2026-12-28, measured) Our plug-ins can't be effects yet: `synth-plugin` declares no audio input, and the bundle is
  typed as an instrument. Evidence: `crates/synth-plugin/src/lib.rs`, `scripts/Info.plist.in`. Affects: a vocoder and a flanger.
  Superseded by F-74 (2026-12-28): a wrapper for effects was added.
- **F-78** (2026-12-28, measured) On Windows, opening a panel aborts the host if OpenGL 3.2 can't be had, as with
  Windows' own OpenGL 1.1. Simulated under Wine with Mono-82. With Mesa's software OpenGL all five panels draw. Affects: any test in a VM,
  and release.
  Superseded by F-132 (2026-12-29): the panel now fails politely.
- **F-46** (2026-12-28, unverified, sourced) The CE-1's delay and sweep ranges were found only second-hand, and the Solina
  ensemble's not at all, only how it works. A real CE-3 pedal has been recorded with its dry signal, under CC BY 4.0.
  Evidence: `notes/vintage-choruses.md`. Affects: which effect plug-in follows the Juno-60's chorus.
  Superseded by F-119 and F-123 (2026-12-29): the Solina's ensemble has been measured.
- **F-20** (2026-12-28, measured) `synth-plugin` ignores key pressure, although nih-plug has an event for it, so a CS-80 can't yet
  respond to touch. Not tested: whether Logic and the Audio Unit wrapper pass it on. Evidence: the event match in
  `crates/synth-plugin/src/lib.rs`.
  Superseded by F-168 (2026-12-29): key pressure is passed on, and tested through the wrapper.
- **F-113** (2026-12-29, measured) Frankensynth-26's heaviest combination, Quad-78's oscillators with Duo-78's filter and an oscillator moving the cutoff, takes
  7.9 % of one core of an M5 Pro with eight voices, 8.5 % while other checks run beside it. Across all oscillators and filters the load
  is 5.6 to 7.9 %. Evidence: `scripts/check.sh` (`frankensynth26`).
  Superseded by F-203 (2026-12-29): there are more parts and one more slot.
- **F-138** (2026-12-29, unverified, sourced) Each voice has a pan pot inside the case. The factory sets voices 1 to 4 all the way left and 5 to 8 right, so that split and layered patches come out apart.
  Octa-80 plays one patch, so by our choice its voices alternate between the sides, at eight different places. Hard to one side is 4.6 dB louder
  than the middle, calculated from the pan circuit, and Octa-80 does the same.
  Superseded by F-243 and F-247 (2026-12-29): Octa-80 plays two patches.
- **F-146** (2026-12-29, measured) Differences from the original, by choice: no split, double or balance; CHORD puts the chord's lowest note on the key you press, where the original counts from its low C;
  AUTO is a switch for tuned or untuned, not a tuning run; velocity to the filter and loudness, SPREAD and VARIATION are ours.
  Superseded by F-243 and F-248 (2026-12-29): it has split, double and balance.
- **F-147** (2026-12-29, measured) Octa-80's panel has the OB-Xa's sections, knobs, buttons and lettering style in the original's order, with its blue lines, wooden ends and the levers left of the keys,
  checked against a [photo on Wikimedia Commons](https://commons.wikimedia.org/wiki/File:Oberheim_OBX-a_Front.jpg) and the owner's manual. It leaves out what belongs to split and double, the program
  buttons, WRITE and the cassette controls. The patch display, GATE, LEARN and EFFECTS fill the programmer. SPREAD stands where BALANCE was, and VARIATION and the KEYBOARD section are ours.
  Beside the levers, SAW and SQUARE replace the two buttons for the keyboard's halves. Evidence: `demo/octaob80.png`.
  Superseded by F-249 (2026-12-29): the panel has the controls of split and double.
- **F-193** (2026-12-29, unverified) Not found, so set by us: how unevenly the early diodes bend, the most feedback of each filter, the later filter's limit, the width of oscillator 2's narrow pulse, each oscillator's exact wave and drift (none here), that 8' is the pitch of the MIDI note, and
  the range of MASTER TUNE, where the manuals disagree (2 semitones here). That the highest key wins and envelopes start only once per phrase is from SOS alone. Affects: any claim that it sounds like an MS-20. Nothing was compared with a recording or a real unit.
  Superseded by F-270, F-271 and F-273 (2026-12-29): the narrow pulse and the triangle have been measured.
- **F-189** (2026-12-29, unverified, sourced) The filter was made in two versions. The early one is a Sallen-Key circuit on Korg's own chip, `s^2 + (3 - k)s + 1`, with the diodes in the amplifier that the signal passes through. The later one
  uses an LM13600 with buffers, `s^2 + (2 - k)s + 1`, with the diodes in the feedback. In both the low-pass falls by 12 dB an octave and the high-pass by 6. Source: Stinchcombe. No source found gives a serial number or year for the change.
  Evidence for ours: `small_signals_get_the_circuits_response` holds both to those formulas within 2 %.
  Superseded by F-775 (2026-12-31): a list of serial numbers says something about when each was made.
- **F-192** (2026-12-29, unverified, calculated) RING is an exclusive-or of both oscillators' pulses, and oscillator 2's is square there whatever its wave. A pulse has about 0.66 of the saw's level and the ring modulator 0.55. The diodes limit the early filter's signal at about 2.4 oscillators
  at full level. The portamento's time constant reaches 0.44 s. The sample-and-hold follows its input while the clock is high. Read or calculated by us from the service manual's schematics.
  Superseded by F-776 (2026-12-31): by the parts a pulse is 0.86 of the saw's height, not 0.66.
- **F-273** (2026-12-29, unverified) Not found, so set by us: how unevenly the early diodes bend, the most feedback of each filter, the later filter's limit, drift (none here), that 8' is the pitch of the MIDI note, and the range of MASTER TUNE, where the
  manuals disagree (2 semitones here). That the highest key wins and envelopes start only once per phrase is from SOS alone. The recording has pulses 0.69 to 0.77 of the saw's height where we calculated 0.66 (F-192), 1 dB; one unit, so it stays. Its filter sweeps
  oscillate and pass in a second, too fast to tell a slope or a peak. Affects: any claim that it sounds like an MS-20.
  Superseded by F-780 and F-787 (2026-12-31): the filters, the pulses and MASTER TUNE follow the parts now.
- **F-765** (2026-12-31, calculated, differs from the plug-in) CUTOFF FREQUENCY goes from 13 Hz to 38 kHz in the early circuit and 26 Hz to 20 kHz in the later. Korg's specification and Mono-K78 have 50 Hz to 15 kHz. Not measured on a unit. Affects: F-188.
  Superseded by F-784 (2026-12-31): the plug-in has the circuit's range, and a recording confirms the later one's.
- **F-782** (2026-12-31, sourced) Where Korg's printed figures and the drawings disagree, Mono-K78 keeps the printed ones: cutoffs from 50 Hz to 15 kHz (F-765) and 2 V from end to end at SIGNAL OUT, where the parts give 1.1 V for one saw at C3 with the early filters and 4.9 V with the later. So FILTER TYPE doesn't change the level by the 13 dB that the drawings would.
  Superseded by F-784 (2026-12-31): a recorded unit goes beyond the printed cutoffs; what it says of SIGNAL OUT stands and is repeated there.
- **F-783** (2026-12-31, measured) The resonance against a recording of a real unit, a 1978 MS-20: a triangle at 64 Hz and a square an octave up while its owner turns the low-pass's cutoff down from the top, PEAK unstated. The whistle stands 1.7 dB over the two lowest harmonics, its 2nd and 3rd overtones 21.6 and 25.4 dB below it. Mono-K78's early filter gives 0.4, -21.9 and -26.2 with PEAK at 9 and both oscillators at 0.75 of full level, 1.3 dB rms off over fourteen points from 14 kHz to 760 Hz. The later filter comes no nearer than 3.1 dB. The plug-in before F-780 fits as well (1.4 dB, PEAK 9, full level), so this doesn't tell which has PEAK's scale right: with two loud oscillators the whistle over them was -2.1, +0.5, +2.3 and +5.1 dB at PEAK 7, 7.5, 8 and 9, and is -12.6, -8.8, -5.6 and +0.4 now. With the cutoff at its top the real one whistles at about 19 kHz, above Korg's printed 15 kHz, where ours stops (F-782). Evidence: `lpms20.wav`, `notes/recordings.md`. Affects: F-781, F-782, Rubber Stair, Loose Change.
  Superseded by F-784 (2026-12-31): it took the recorded unit for one with the early filters.
- **F-767** (2026-12-31, calculated, differs from the plug-in) Oscillator 1's pulse is 0.86 of its saw's height by the parts; Mono-K78 has 0.66, the recording 0.69 to 0.77. MASTER TUNE reaches 2.1 semitones each way by the parts, which supports the plug-in's 2 against the specification's 100 cents. Affects: F-192, F-273.
  Superseded by F-780 (2026-12-31): the plug-in has changed; its figures for the parts stand and are repeated there.
- **F-768** (2026-12-31, calculated, differs from the plug-in) At cutoff 5 the early filters begin to whistle at 7.3 on PEAK, the later at 9.1 (low-pass) and 9.3 (high-pass). Mono-K78's begin at about 8.3 and 8.7. The early figure hangs on how the chip's transistors conduct backwards, which is assumed. Affects: F-273.
  Superseded by F-780 (2026-12-31): the plug-in begins where the parts do.
- **F-769** (2026-12-31, calculated) The amplifier is one transistor used as a resistor: nearly even in the envelope's volts down to 2 V (−9 dB), then faster (−18 dB at 1 V). Mono-K78's is even all the way. The later units have a version of their own on the filters' board, not drawn in the article.
  Superseded by F-780 (2026-12-31): the plug-in's amplifier opens as the parts' does.
- **F-776** (2026-12-31, calculated) What stands of F-192, read or calculated from the service manual's schematics: RING is an exclusive-or of both oscillators' pulses, and oscillator 2's is square there whatever its wave; the portamento's time constant reaches 0.44 s; the sample-and-hold follows its input while the clock is high. Mono-K78 has a pulse of 0.66 of the saw's level, a ring modulator of 0.55, and an early filter that limits at about 2.4 oscillators at full level. The parts give 0.86 for the pulse (F-767), a recording 0.69 to 0.77 (F-273). The 0.55 and the 2.4 weren't worked out again. Affects: F-273.
  Superseded by F-780 (2026-12-31): the 2.4 oscillators, 0.55 and 0.66 have been worked out from the parts and changed.
- **F-777** (2026-12-31, calculated) The later units' amplifier, on the filters' board (KLM-307), also cuts the treble, by a shelf that the first board lacks: C9 (0.0047 uF) in series with R42 (100 k) lies across R41 (100 k). At 5 V of envelope it gives 11.2, 6.7 and 6.4 dB at 100, 1000 and 3000 Hz, where the first board's gives 11.4, 11.4 and 10.7. For the orange and yellow ranks its base resistor is R45, 240 k; R44, 330 k, is for green and blue. Mono-K78 has one amplifier for both filters, without this. Heard in the article, not drawn there. Not measured on a unit.
  Superseded by F-780 (2026-12-31): the plug-in has the later units' amplifier.
- **F-176** (2026-12-29, unverified, calculated) CUT OFF FREQ sets 270 Hz to 2.5 kHz with the envelope at rest. The service notes' calibration asks for 500 Hz with the knob at its centre; ours gives 503.
  The envelope adds up to about 10 V to that and falls in 68 ms to 1.07 s. ENV MOD never closes: at its lowest a sixth is left, and turning it up also lowers the
  resting point. Evidence: `the_original_s_calibration_point_gives_500_hz`, `crates/synth-dsp/src/accent.rs`.
  Superseded by F-288, now F-300 (2026-12-29): the shortest decay is longer than the schematic's parts say.
- **F-177** (2026-12-29, unverified, calculated) An accent does three things. DECAY goes to its shortest, 68 ms, wherever the knob is. The filter's envelope is added to the
  amplifier, up to 126 uA on a plain note's 48, about 11 dB. And it charges 1 uF through 47 k and the second half of the RESONANCE knob, which opens the filter further and
  empties in 100 to 150 ms, so accents in a row climb. On our reading of the schematic the gate doesn't cut what an accent adds to the amplifier, so a short accented note sounds for about 0.15 s, and a step that is slid into
  keeps the accent of the one before. That half is 50 k on the schematic and 100 k according to Whittle; ours has 50. Evidence: `crates/synth-dsp/src/accent.rs`.
  Superseded by F-289 (2026-12-29): the same.
- **F-179** (2026-12-29, unverified) Our choices, not the circuit's: the filter's envelope rises in 0.5 ms; the original's note starts 4 ms after its clock and ours does not;
  velocity 105 and up is an accent; the pitch wheel bends two semitones; how hard the saw drives the diodes. Whittle's unit loses less bass than ours, by several dB at 32 Hz.
  Nothing was compared with a recording or a real unit. Affects: any claim that it sounds like a TB-303.
  Superseded by F-290 and F-291 (2026-12-29): parts have been compared with a recording; F-291 has the choices that remain.
- **F-103** (2026-12-29, measured) Against MSFA, all 32 of our voices as a patch file, detune and LFO at 0, keys C2, C4 and C6 at velocity 100: loudness
  over the note agrees within 0.25 dB (median of the voices, after matching the overall level). The spectrum, in half-octave bands, agrees within
  1.1 to 2.2 dB at C2 and C4 and 3.0 to 5.3 dB at C6 (medians). Harmonics of one operator modulating another agree within about 1 dB up to
  level 82; above it both grow irregular and differ more.
  Superseded by F-337 (2026-12-29): MSFA's own low-pass was in the comparison.
- **F-292** (2026-12-29, measured) Parts of Mono-82 agree with samples titled as an SH-101's: modulation takes the pulse from 51 to 4.3 % there and from 50 to 4.9 % here, and the filter's own tone has its 3rd harmonic at −57 dB
  at 579 Hz in both. In another sample, at 289 Hz, it is at −41 and ours still at −57; one sample, so it stays. An LFO there reaches 39.6 Hz; ours stops at the manual's 30, left on one unit's word. The page doesn't say outright that the unit is hardware. The other ranges, curves and drive levels, with
  the filter's slope, the envelopes and the bass at high resonance, stay plausible and unmeasured. Evidence: `notes/recordings.md`. Affects: any claim that it sounds like an SH-101.
  Superseded by F-376 and F-377 (2026-12-29): the filter's slope and its bass at high resonance have been compared too.
- **F-294** (2026-12-29, negative) No usable recording of a Prophet-5 was found, so Poly-78 stays uncompared: the free ones are MP3 demos of finished patches, with no settings or revision. Evidence: `notes/recordings.md` (Looked at and not used). Affects: any claim that it sounds like a Prophet-5.
  Superseded by F-378 (2026-12-29): a lossless set and the patch sheets were found.
- **F-295** (2026-12-29, negative) No usable recording of an OB-Xa was found, so Octa-80 stays uncompared: the free ones are MP3 demos of finished patches, with no settings. Evidence: `notes/recordings.md` (Looked at and not used). Affects: any claim that it sounds like an OB-Xa.
  Superseded by F-379 (2026-12-29): recordings of the OB-8 were found.
- **F-297** (2026-12-29, negative) No usable recording of a PPG Wave was found, so Table-82 stays uncompared: the free ones are MP3 demos of finished sounds, with no settings. Evidence: `notes/recordings.md` (Looked at and not used). Affects: any claim that it sounds like a Wave.
  Superseded by F-380 (2026-12-29): more was looked at, with the same result.
- **F-378** (2026-12-29, negative) No recording of a Prophet-5 that can be used was found without a person to fetch it, so Poly-78 stays uncompared. Free ones are MP3 demos of finished patches; the only lossless set, Principleasure's, sits behind terms to accept. No free emulator of it has a published comparison with a unit.
  The factory patch sheets are published. Evidence: `notes/recordings.md` (Waiting for a person). Affects: any claim that it sounds like a Prophet-5.
  Superseded by F-414 (2026-12-29): the set's links have expired.
- **F-379** (2026-12-29, negative) No usable recording of an OB-Xa was found, so Octa-80 stays uncompared: the free ones are MP3 demos of finished patches, with no settings. Lossless sets exist of its successor, the OB-8, but need a person to fetch them. Evidence: `notes/recordings.md` (Waiting for a person). Affects: any claim
  that it sounds like an OB-Xa.
  Superseded by F-415 (2026-12-29): the set's links have expired.
- **F-381** (2026-12-29, negative) No recording of a Synthi A, AKS or VCS3 was found that can be had without an account or payment, so Grid-71 stays uncompared. Three sets on Freesound have free licences and need a login; one is of the VCS3 manual's own patches. Evidence: `notes/recordings.md` (Waiting for a person). Affects: any claim
  that it sounds like a Synthi.
  Superseded by F-413 (2026-12-29): the three sets were fetched and measured.
- **F-298** (2026-12-29, negative) No recording of a Synthi A, AKS or VCS3 was found that can be had without an account or payment, so Grid-71 stays uncompared. Evidence: `notes/recordings.md` (Looked at and not used). Affects: any claim that it sounds like a Synthi.
  Superseded by F-381 (2026-12-29): the sets behind the account are named.
- **F-328** (2026-12-29, measured) Pitches are within 4 % of what the parts give, the three TUNING knobs at both ends included. Against the service notes' table, thirteen of the sixteen sounds fall to a tenth within a factor of 1.5 of the printed time. The hand clap takes 57 ms for 100, the
  cow bell 130 for 50, the cymbal 354 for 800. Volts are 0.8 to 1.6 times the table's. The figures are in [drum-machine.md](drum-machine.md#against-the-service-notes).
  Nothing was compared with a recording or a real unit.
  Superseded by F-384 and F-385 and F-386 (2026-12-29): it has been compared with recordings of three units.
- **F-276** (2026-12-29, unverified, sourced) Ranges from the service notes, which Hybrid-87 follows: filter and level times 4 ms to 80 s, pitch times 9 ms to 9 s, pitch
  envelope, bender and pressure up to two octaves, LFO pitch up to 600 cents, LFO delay to 10 s, chorus rate 0.098 to 20 Hz. The slowest LFO rate is printed as 0.0004 Hz, against 27 Hz at the
  top; it is taken as a misprint for 0.04. The laws between the ends are not documented, so ours are guesses. Affects: how close a loaded patch comes.
  Superseded by F-387 and F-388 and F-389 (2026-12-29): the times between the ends have been compared with a D-550.
- **F-282** (2026-12-29, measured) Patch files are treated as untrusted: wrong framing, a wrong checksum, a cut message or a patch with a part missing refuses the file, values out of range are brought into it, and no bytes tried make it panic. The
  layout is that of *MIDI*; the checksums of its three examples come out right. All settings come back as written, for a bank of 64. No file from a real unit or a downloaded bank was tried. Evidence:
  `plugins/hybridr87/src/sysex.rs`.
  Superseded by F-390 (2026-12-29): a real bank has been loaded.
- **F-121** (2026-12-29, estimate) Not measured: the 500 Hz bass cut on the strings (the circuit suggests 300 to 500 Hz, the recordings about 650), the bass level
  beside the strings, the crescendo's times, and stereo. This manual sums the three lines to one output, and later units have two whose wiring was not
  found, so ours puts the lines left, centre and right; summed to mono, that is the original's balance. Pitch bend, vibrato on the wheel and keys beyond the 49
  are our additions.
  Superseded by F-392 (2026-12-29): the crescendo's times have been measured.
- **F-291** (2026-12-29, unverified) Our choices, not the circuit's: the filter's envelope rises in 0.5 ms; the original's note starts 4 ms after its clock and ours does not; velocity 105 and up is an accent; the pitch wheel bends two semitones; how hard the saw drives the
  diodes. Whittle's unit loses less bass than ours, by several dB at 32 Hz; the recording of F-290 loses 1 dB more than ours at 65 Hz. In that recording an accent opens the filter furthest 40 ms after it starts, ours after 30, and up to 20 % less far; one unit, so it stays. The saw, the slide
  and the square at other pitches could not be compared. Affects: any claim that it sounds like a TB-303.
  Superseded by F-393 (2026-12-29): the saw has been compared (F-391).
- **F-377** (2026-12-29, measured) Mono-82's sub oscillator is 6 dB too loud at the same slider: it is as high as the saw, the SH-101's 0.52 of it in the two samples with a steady filter; the resonant ones scatter from 0.5 to 0.7. Where the slider stood isn't given. The mixer's resistors in the service notes agree (820 kΩ for the sub, 470 for the saw), and so do three units measured by the makers of the
  emulator Lemus (0.52 to 0.55). By the resistors (680 kΩ) and those units the pulse is 0.65 to 0.69 of the saw, ours as high, so 3 dB too loud; we have not measured that. Not corrected yet. Evidence: `notes/recordings.md` (Proposed corrections). Affects: every Mono-82 patch with sub or pulse.
  Superseded by F-419 (2026-12-29): the sub was corrected.
- **F-384** (2026-12-29, measured) Drum-80 agrees with recordings of three TR-808s in the bass drum's pitch (50 Hz) and its decay at both ends of the knob, the toms' and congas' pitches within 3 % and times within 15 %, and the length of rim shot, claves, maracas and cow bell. Pitches are within 4 % of what the parts give. Against the service
  notes' table, thirteen of the sixteen sounds fall to a tenth within a factor of 1.5 of the printed time, and volts are 0.8 to 1.6 times the table's. The cow bell takes 130 ms for the table's 50, but the recorded one takes 122. Evidence: `notes/recordings.md`, `scripts/against_recording.py struck`,
  [drum-machine.md](drum-machine.md#against-the-service-notes).
  Superseded by F-420 (2026-12-29): the figures were read before the patch had settled.
- **F-389** (2026-12-29, measured) With the cutoff low, the D-550's pulse width has no effect: a saw of width 67 at cutoff 36 is a sine at twice the pitch it is set to, with that pitch 61 to 66 dB below. Ours sounds at the pitch it is set to, an octave lower, with harmonics, and a patch of width 82 is 10 to 21 dB quieter than there. The first patch's ring modulation is
  14 to 20 dB below the whole there and 55 to 71 here. Two patches of one unit. Not corrected yet. Evidence: `notes/recordings.md` (Proposed corrections). Affects: F-277, F-283, dark patches.
  Superseded by F-461 (2026-12-29): the cause was found.
- **F-387** (2026-12-29, measured) Ranges from the service notes, which Hybrid-87 follows: filter and level times 4 ms to 80 s, pitch times 9 ms to 9 s, pitch envelope, bender and pressure up to two octaves, LFO pitch up to 600 cents, LFO delay to 10 s, chorus rate 0.098 to 20 Hz. The slowest LFO rate is printed as 0.0004 Hz, against 27 Hz at the
  top; it is taken as a misprint for 0.04. Between the ends, our law for level times holds: on five factory patches of a D-550, with release times set from 52 to 67, the fall in dB a second times the time in seconds is always 50 to 80 dB. The other laws are guesses. Evidence: `notes/recordings.md`. Affects: how close a loaded patch comes.
  Superseded by F-467 (2026-12-29): most of the laws between the ends have been measured.
- **F-464** (2026-12-29, measured) Hybrid-87's chorus was a third too fast and too strong. On a D-550 it turns 0.51 times a second at a rate of 38, 0.80 at 45, 0.87 at 49, 0.98 at 51, 1.17 at 52 and 1.36 at 55: 1.06 Hz at 51, doubling every 12 steps, within 9 %. It was read from the level of left over right in single harmonics, which only the chorus moves; the method gives back
  our own rates. The delayed sound is 3 dB below the direct one at a balance of 50, and Chorus 1 sweeps by 0.7 of what ours did, fitted to Soundtrack, Spacious Sweep and JX Horns-Strings: on Rich Brass, left out, the pitch wavers by 3.8 cents for the D-550's 3.4 and our former 5.8. Flanger 2 and Dimension are set from one patch each, Chorus 2 follows Chorus 1; the other four kinds are not measured.
  Evidence: `notes/recordings.md`. Affects: every Hybrid-87 patch with a chorus; F-283, F-387.
  Superseded by F-590 to F-593 (2026-12-30): the level of left over right mixed two sweeps at different speeds into one.
- **F-283** (2026-12-29, unverified) Ours, because no source gives them: the tuning of the eight choruses and 32 reverbs, the timing of the chase, the level of the ring product, and the room above one partial
  before the 16 bits clip (sixteen partials in step). Affects: any claim that it sounds like a D-50.
  Superseded by F-467 (2026-12-29): the ring product's level and part of the chorus have been measured.
- **F-425** (2026-12-29, measured, one blind comparison) An envelope that is even in dB, fitted to F-388's figures, was heard as further from the D-550 than Hybrid-87's cubed one on a slow pad (Spacious Sweep, an octave held for 6 s), and the same on a choir pad without a recording to compare with. So the figures miss something that is heard on slow times, and Hybrid-87 keeps its envelope.
  What was measured stands: on a D-550 releases fall evenly in dB (93 dB/s in the first 15 dB, 95 in the next; 30 and 30; 73 and 70; 16 and 17), ours start slowly and end steeply (41 and 41; 21 and 34; 48 and 58; 11 and 15); within 3 dB of the top after 0.11, 0.12 and 0.49 s there, 0.53, 0.48 and 0.76 here. Medians over 17 keys, one unit. The filter's envelope closes
  in 1.2 s for our 2.0 to 2.4, on one patch. Why the ear disagrees is open. Evidence: `notes/recordings.md` (Proposed corrections), `scripts/against_recording.py level`. Affects: every Hybrid-87 patch with a slow envelope, and loaded ones.
  Superseded by F-466 (2026-12-29): with the reverb off and the right lengths the even envelope fits better.
- **F-462** (2026-12-29, five blind cards against a D-550's recordings) A first correction, a faster filter envelope with cutoffs still from middle C and the even level envelope, was heard as closer than ours on Spacious Sweep and Soundtrack and further on Stereo Polysynth. On Spacious Sweep that filter without the even level envelope was preferred to both. A side was also picked on a card whose two were the same, so single cards are weak. The recordings support the notes that the real unit
  is darker in the middle and at the end, but neither pick against: from 0.4 to 1.2 s Stereo Polysynth has 5 to 26 dB less over 3 kHz on the D-550 than on Hybrid-87, and the even envelope is 2 dB from Spacious Sweep's level in the opening, ours 12 to 14 below it. So no measure taken from the recordings ranks all the cards as they were heard. Hybrid-87 keeps its level envelope. Affects: F-388, F-425.
  Superseded by F-466 (2026-12-29): the comparisons were made with our reverb on and one length for all.
- **F-388** (2026-12-29, measured) Hybrid-87's levels move in the wrong shape. A D-550's fall evenly in dB (93 dB/s in the first 15 dB, 95 in the next; 30 and 30; 73 and 70; 16 and 17), ours start slowly and end steeply (41 and 41; 21 and 34; 48 and 58; 11 and 15), because a straight line is cubed. Rises come within 3 dB of the top after 0.11,
  0.12 and 0.49 s there, 0.53, 0.48 and 0.76 here. Medians over 17 keys, one unit. The filter's envelope closes in 1.2 s for our 2.0 to 2.4, on one patch. Not corrected yet. Evidence: `notes/recordings.md` (Proposed corrections), `scripts/against_recording.py level`. Affects: every Hybrid-87 patch with a slow envelope, and loaded ones.
  Superseded by F-425 (2026-12-29): an envelope fitted to these figures was heard as further from the recording on a slow pad.
- **F-421** (2026-12-29, measured) Drum-80's snare drum has the parts that the service notes print on page 9 under "portion changed" (C58 0.056 µF, C61 0.015 µF, R191 10 kΩ, R200 0 Ω). Its shells are at 174 and 336 Hz, for 172 to 186 and 327 to 340 in three TR-808s, and it falls to a tenth in 57 ms for 61 with both knobs in the middle; before, 250 and 498 Hz and 50 ms.
  Its wires are not corrected: with SNAPPY at 25 % they are 10 to 16 dB too loud at 4 kHz against the one unit recorded with named knobs, and at 100 % they are gone sooner, 52 to 61 ms to a tenth for 69 to 78. With SNAPPY at 0 a plain stroke has none, before and now. In a blind comparison the new shells were preferred beside the real unit; the wires' ring was missed,
  and lowering their level alone was refused. Evidence: `snare_drum_and_closed_hi_hat_are_as_in_recorded_units`, `notes/recordings.md`. Affects: F-423, every Drum-80 kit.
  Superseded by F-426 (2026-12-29): the wires were corrected.
- **F-385** (2026-12-29, measured) Drum-80's snare drum is too high and too short: its shells are at 250 and 498 Hz, and at 172 to 186 and 327 to 340 in three TR-808s. Those have the parts that the service notes print on page 9 under "portion changed" (C58 0.056 µF, C61 0.015 µF, R191 10 kΩ, R200 0 Ω), which calculate to 173 and 336 Hz; ours
  has the main schematic's. It falls to a tenth in 41 ms for 61, and SNAPPY at 0 leaves the wires 7 to 23 dB louder than there, by TONE. Not corrected yet. Evidence: `notes/recordings.md` (Proposed corrections). Affects: F-327, every Drum-80 kit.
  Superseded by F-421 (2026-12-29): the tones were corrected, and the wires at SNAPPY 0 were a fault of the measurement.
- **F-386** (2026-12-29, measured) Three more of Drum-80's sounds are too short: the closed hi-hat (29 ms to a tenth, for 40 and 48 to 50 in two units), the cymbal with TONE at 50 % or more (with both knobs in the middle 364 ms on a plain stroke and 506 with an accent, for 563, and 5 dB weak at 1 to 2 kHz) and the hand clap (57 ms for 66 and about 98, and 9 dB weak at 500 Hz). The metal tones differ by up to 10 % between
  units, so ours stay. Not corrected yet. Evidence: `notes/recordings.md` (Proposed corrections).
  Superseded by F-422 (2026-12-29): the hi-hat was corrected, and the cymbal's shortness was a fault of the measurement.
- **F-423** (2026-12-29, estimate) Set by us, not read from the schematic: R324, whose value can't be read in the scan, chosen for the rim shot's level in the table; the toms' diodes, taken as germanium; what damps the claves (420k for the
  printed 390k, with which ours would never stop); the hi-hats' and the cymbal's level, 0.6 of what our circuits give, to meet the table's volts. Parts that changed between production runs have their later values for the noise and the snare drum. The closed hi-hat's C63, 0.63 µF for the printed 0.47, is fitted to recordings.
  Transistors that only follow a voltage are taken as perfect. The rest: F-421, F-422. Affects: any claim that it sounds like a TR-808.
  Superseded by F-427 (2026-12-29): two more values are fitted.
- **F-335** (2026-12-29, measured) Drum-80 passes `auval -v aumu Dr80 Dpvy`, as installed, with no warnings. It has not been opened in Logic or MainStage, played from a keyboard or pads, or listened to. Evidence: `auval`.
  Superseded by F-428 (2026-12-29): two of its sounds have been listened to.
- **F-327** (2026-12-29, estimate) Set by us, not read from the schematic: R324, whose value can't be read in the scan, chosen for the rim shot's level in the table; the toms' diodes, taken as germanium; what damps the claves (420k for the
  printed 390k, with which ours would never stop); the hi-hats' and the cymbal's level, 0.6 of what our circuits give, to meet the table's volts. Parts that changed between production runs have their later values for the noise and the earlier ones for the snare drum.
  Transistors that only follow a voltage are taken as perfect. Affects: any claim that it sounds like a TR-808.
  Superseded by F-423 (2026-12-29): the snare drum has its later parts now, and a value is fitted.
- **F-437** (2026-12-29, measured) Drum-79 against the drawn circuits: bass drum and toms within 0.2 dB, 0.6 % and 2 ms; ten of twelve sounds within 1 dB in peak level and all within 1.7. Misses: the snare drum's 360 to 720 Hz is 4.9 dB strong at 10 to 30 ms and its first fall takes 54 ms for 38;
  the congas are 1.1 % sharp under their noise; the closed hi-hat takes 32 ms for 43 to its first mark (33 recorded); the cymbal 70 for 52 (96 recorded); the cow bell's last mark is 158 ms for 142. Evidence: `scripts/drumk79_compare.py`, `level_and_times_are_the_drawn_circuits`, `pitches_are_the_drawn_circuits`.
  Superseded by F-472 (2026-12-29): the cymbal, the congas and the hi-hats have other values.
- **F-438** (2026-12-29, estimate) Fitted by us, not read from the drawing: what the lower transistors' bases hold and how fast the metal pairs follow, 0.23 µF for the open hi-hat's drawn 0.22, the op-amps' 1 MHz, the claves' second filter 5 % off the first, the noise's 0.6 and 0.3 V, the toms' trimmers.
  Evidence: [drumk79.md](drumk79.md#what-we-fitted). Affects: any claim that it sounds like a KR-55.
  Superseded by F-473 (2026-12-29): more is fitted, and the low noise is 0.12 V.
- **F-441** (2026-12-29, measured) What folds back at 48 kHz: nothing between the cow bell's lines is above −58 dB of the strongest; hi-hats and cymbal are within 2 dB in each third of an octave of what they are at eight times the rate, down to 30 dB below the strongest.
  Evidence: `the_cow_bell_folds_back_little`, `metal_is_as_it_is_at_a_far_higher_rate`.
  Superseded by F-475 (2026-12-29): with the recorded unit's pitches the hi-hats are up to 2.4 dB off.
- **F-470** (2026-12-29, measured) On a Mac each panel that has been opened stays in memory after it is closed: about 30 MB for each synth the app changes to, from 336 MB after 3 s of a tour to 818 MB after 29 s, with
  18 OpenGL views kept. The same before and after F-469. baseview seems to hold one reference too many to its view (`retain` in `gl/macos.rs`). Not fixed. Affects: long sessions with many changes of synth, and
  a DAW whose panels are opened and closed often.
  Superseded by F-476 (2026-12-29): the extra reference was found and removed.
- **F-460** (2026-12-29, measured) Drum-82 passes `auval`, Steinberg's validator, clap-validator and pluginval at strictness 10 on Apple silicon. It has not been opened in Logic or MainStage, and its separate outputs have been tried only in our own test host.
  Evidence: `scripts/release/validate.sh`.
  Superseded by F-480 (2026-12-29): two plug-ins were made of it.
- **F-456** (2026-12-29, measured) Moving the switch while every drum sounds makes no jump larger than the drums' own, and the machine left behind is silent after 20 ms. The hidden machine's settings survive the switch, a saved project, Init and a patch of the other machine.
  Evidence: `moving_the_switch_leaves_no_click_and_no_voice`, `everything_sounds_while_the_switch_goes_back_and_forth`, the drum82 job of `scripts/check.sh`.
  Superseded by F-478 (2026-12-29): there is no switch any more.
- **F-452** (2026-12-29, unverified) Both machines share one pattern because both count 48 ticks to a beat. The DMX's swings of 50 to 71 % are 24, 26, 28, 30, 32 and 34 ticks. The LinnDrum's manual gives no figures for A to F, only that E is an exact triplet, 32 ticks, so its six are taken to be the same.
  Evidence: DMX manual p. 9, LinnDrum manual p. 8 to 11, `swing_has_the_originals_six_and_leaves_triplets_alone`.
  Superseded by F-479 (2026-12-29): each has its own pattern.
- **F-354** (2026-12-29, measured) The app opens every panel under the hardened runtime, signed ad hoc and without any exception to it, on Apple silicon and under Rosetta. Not tried with a Developer ID.
  Evidence: `scripts/release/check-mac.sh`. Affects: notarising.
  Superseded by F-499 (2026-12-29): the app signed with a Developer ID does the same.
- **F-487** (2026-12-29, unverified) The synths and the app should open without a second block once that installer has run, by F-486 and Apple's documentation. Nothing was installed to see it. Evidence: `notes/packaging.md` (Mac).
  Affects: release, `notes/mac-test.md`.
  Superseded by F-500 (2026-12-29): 0.2.0 is signed and notarised, so there is no first block either.
- **F-500** (2026-12-29, unverified) The synths and the app from the signed and notarised installer should open without a warning. Nobody has installed it yet. Evidence: `notes/packaging.md` (Mac). Affects: release,
  `notes/mac-test.md`.
  Superseded by F-504 (2026-12-29): it is installed on one Mac now.
- **F-499** (2026-12-29, measured) Apple's notary accepted the first signed installer, 0.2.0 from 845781a, in about 5 minutes, and macOS's own check accepts it. Its 85 programs hold the same code and data, for both processors, as those of the
  unsigned installer from the same commit; only the signatures differ. The signed app opens every panel on Apple silicon and under Rosetta. Nobody has installed it yet. Evidence: `notes/packaging.md` (What has been checked). Affects: release.
  Superseded by F-505 (2026-12-29): it is installed on one Mac now.
- **F-504** (2026-12-29, unverified) The synths and the app from the signed and notarised installer should open without a warning. 0.2.0 is installed on one Mac, and MainStage plays all 23 synths from it; whether macOS
  warned at any point was not written down. Evidence: `notes/packaging.md` (Mac). Affects: release, `notes/mac-test.md`.
  Superseded by F-509 (2026-12-29): the same for 0.2.1, with what is known of MainStage.
- **F-507** (2026-12-29, measured) The installers of 0.2.1 built from fcb662a pass every check: the Mac one, signed and notarised, on both processors, with all 30 panels in one process and the 3,319 IDs of 0.2.0; the Windows one on
  GitHub's Windows Server 2025. The plug-ins inside the Mac one sound the same as those of 0.2.0 in all 508 renders. Neither has been installed by a person yet. Evidence: `scripts/release/check-mac.sh`; GitHub run 52493474716. Affects: release 0.2.1.
  Superseded by F-508 (2026-12-29): published, and installed on one Mac.
- **F-509** (2026-12-29, unverified) 0.2.1 is installed from its installer on one Mac, over 0.2.0, and seems to work fine in MainStage, by its owner's word. Which synths were opened, and whether macOS showed a warning, was not written down.
  Not tried in Logic, nor by anybody on a Windows PC. Evidence: that Mac's installer records. Affects: release notes 0.2.1, `notes/mac-test.md`.
  Superseded by F-511 (2026-12-29): it was tested briefly in Logic too.
- **F-511** (2026-12-29, unverified) 0.2.1 is installed from its installer on one Mac, over 0.2.0. By its owner's word it seems to work fine in MainStage and was tested briefly in Logic. Not written down: which panels
  opened, whether a project was saved and opened again, whether automation was tried, and whether macOS showed a warning. Never tried in Logic: Talk-E77 and its Insert, Mono-K78 Insert, the drum machines' separate outputs. Nobody has
  played it on a Windows PC. Affects: release notes 0.2.1, `notes/mac-test.md`.
  Superseded by F-512 (2026-12-29): the panels in Logic opened, and no project was saved.
- **F-563** (2026-12-30, unverified, sourced) For most of the pedals and studio units wanted, a schematic, manual, patent or redraw can be had. Seen: Uni-Vibe, FSH-1, CE-1, LA-2A, Pultec EQP-1A (its amplifier), Neve 1073 (its cards as boxes), Fairchild 670.
  Not found: anything on the DigiTech Whammy's program, a maker's document for the Harmonic Percolator, a factory schematic of the Boss HM-2, a free one of the Binson Echorec. Evidence: `notes/next-effects.md`. Affects: what to build next.
  Superseded by F-579 (2026-12-31): the HM-2's service notes and an Echorec's circuit were found.
- **F-568** (2026-12-30, unverified, sourced) The standard pedals are the best documented of all. Drawings with values seen: four Big Muffs, Fuzz Face, Rat, Tube Screamer, Klon, Bluesbreaker, Vox wah, Phase 45, 90 and 100, Electric Mistress, CE-2, DC-2, CS-9, DM-2, Ross, Orange Squeezer, and clones of the MXR 117, BF-2 and Memory Man.
  Not found or not opened: a maker's MXR 117, the A/DA Flanger, the Small Clone, the Micro Synthesizer, the OC-2, the Small Stone. Evidence: `notes/next-effects.md`. Affects: what to build next.
  Superseded by F-579 (2026-12-31): all but the maker's MXR 117 were found.
- **F-549** (2026-12-30, estimate) By that circuit, the lower half of RESPONSE does next to nothing, because the knob runs from −12 to +12 V (31/06, page 36) and only a positive voltage shuts the transistor. From about 4.5 the pass band sinks, 5 to 6 dB by the point where singing begins, at about 5.6 (5.4 to 5.9 for
  a transistor that shuts anywhere from 1.5 to 5 V), and it sings fully from 6.5, 6 % lower than where it began. The input bends at 2 V where ours did at 0.7 V, about 9 dB later, and unevenly, so there are even harmonics. Desk-E71 before: ringing that grew all the way from 0 to 5, singing from about 5.4, a pass band that stayed level, odd harmonics only.
  Evidence: `notes/deske71.md` (Circuits). Affects: patches and saved projects with filters 1 to 4, which sound different at the same setting; Grid-E71's filter, whose RESPONSE is still the earlier law.
  Superseded by F-661 (2026-12-31): with the gate's second diode, which this left out, the lower half of RESPONSE does a little.
- **F-550** (2026-12-30, measured) Desk-E71's low-pass filters are within 0.4 dB of that solved circuit for sines from 50 Hz to 4 kHz and up to 4 V, and singing they are within 3 % of its level, 0.5 % of its pitch up to 1 kHz and 2 % at 5 kHz. In the engine at 48 kHz they sing 0, 5, 18 and 40 cents above their dial at 0.1, 1, 3 and
  6 kHz; at a host's 44.1 kHz, 57 cents at 8 kHz and 74 at 12 kHz. One late step moves a loop through a filter and a ring modulator by +6, −15 and −52 cents at 0.3, 1 and 3 kHz, against the same patch at eight times the rate; F-348 had 7, 7 and 10 with the earlier filter.
  Evidence: `plugins/deske71/src/circuits/tests.rs`, `plugins/deske71/src/voice/tests.rs`.
  Superseded by F-660 (2026-12-31): the filter is the circuit itself now, not a formula close to it.
- **F-551** (2026-12-30, measured) Desk-E71's engine takes 0.5 % of one core of an M5 Pro at 48 kHz without pins, 2.3 % with the ten it starts with, 6.0 % with a pin in every column, so that all modules run, and 18 % with all 5,488. Targets: 3 %, 6 % and 15 %; the second is only just met and the last is missed.
  Evidence: `cargo test --release -p deske71 cost -- --ignored --nocapture`.
  Superseded by F-662 (2026-12-31): measured with the filters solved part by part.
- **F-552** (2026-12-30, measured) RESPONSE was moved in the 15 patches that use filters 1 to 4, to the setting with the same feedback as before, and all 20 patches were levelled again: they play their demo phrases at −18.1 to −17.9 LUFS with true peaks of at most −1.9 dBTP. Nobody has judged them by ear.
  487 renders of the other synths and effects are the same to the last bit. Evidence: `notes/levels.tsv`, `scripts/levels.py`, `scripts/same_sound.py`.
  Superseded by F-663 (2026-12-31): the patches were levelled again.
- **F-1026** (2027-01-01, measured) Desk-E71 went on at full cost for as long as it was open, though nobody heard it. Now the filters, the filter bank and the ring modulators that only shut envelopes hear stand still: 986 and 404 million after a note, and 2,820 and 1,292 with Far Carriage. A note begins with a filter's charge from when it stopped, not from where it would have gone on to: in 18 of 21 patches no third of an octave changes by more than 0.5 dB, and in two of the others only bands 38 dB or more below the sound do, by up to 1.3 dB. In the last, Siren Court, two filters that sing by themselves start at another phase.
  Oscillators and control voltages run on. Evidence: `a_filter_stands_still_while_only_a_shut_envelope_hears_it` in `plugins/deske71/src/voice/tests.rs`. Affects: Desk-E71; F-1028.
  Superseded by F-1029 (2027-01-01): what stands still thumps at the next note, so both go on.
- **F-1028** (2027-01-01, measured) Grid-E71's filter and ring modulator stand still in the same way, and so does the capacitor before the envelope shaper, or the next note would thump: 752 and 389 million after a note, and 1 % more while it plays. A patch that takes the filter's sound elsewhere too, such as Kettle Laboratory, goes on at 690.
  Twenty of the 21 patches change by at least 140 dB below their sound. Telegraph Office changes by 39 dB below it, and no third of an octave by more than 0.04 dB. A filter that sings by itself starts at another phase. Evidence: `the_filter_and_ring_modulator_stand_still_behind_a_shut_envelope` in `plugins/gride71/src/voice/tests.rs`. Affects: Grid-E71.
  Superseded by F-1029 (2027-01-01): what stands still thumps at the next note, so both go on.
- **F-1027** (2027-01-01, measured) Whether a circuit's written code fits hung on the last bit of a number: what is 1 on paper came out as 1 at one sample rate and next to it at another, and a factor of 1 needs no multiplication. String-A74's filters went by the lists at 44.1 kHz so. Numbers within 1e-12 of 1 are 1 now. Evidence: `known` in `crates/synth-dsp/src/steps.rs`, `code_is_current`. Affects: every circuit with written code.
  Superseded by F-1030 (2027-01-01): a number near 1 is no longer rounded.
