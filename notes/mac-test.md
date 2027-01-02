# Mac try-out sheet

For the owner, before a release is published. It needs a Mac, Logic, MainStage and the Launchkey MK2 61. The scripts have already checked every plug-in in every format; this is what they can't:
the installer itself, Logic, and your ears.

Test the signed installer of 0.5.0 for your Mac's processor, such as `vintage-synths-0.5.0-mac-apple-silicon.pkg`, by the way a visitor takes it: the [release notes](release-0.5.0.md#install) have the steps. A Mac that never had the synths is best. On one that has them from `scripts/bundle.sh`, save a small project with Mono-R82 first, close Logic, then remove those copies, or Logic
may open them instead. In the source code's folder:

```sh
for p in $(ls plugins); do scripts/bundle.sh $p --uninstall; done
```

When you are done, [go back to your own copies](#back-to-your-own-copies). Your settings stay through all of this: they are in `~/Library/Application Support/vintage-synths`, which neither script nor uninstaller touches,
and patches you made are in your projects.

## Must pass before publishing

| | Do | It passes if | Result |
|---|---|---|---|
| 1 | Put the `.pkg` somewhere private, such as Google Drive, and download it with Safari, so that macOS treats it as a stranger's. Then open it. Write down the words of any window that comes before the installer's own | the installer starts, with our logo on its first page, and macOS blocks nothing. A click on the padlock at the top right of its window shows your certificate | |
| 2 | Choose to install for all users, and install everything | it ends with "successful" | |
| 3 | While you do the rows below, watch for warnings. **No script could test this** | macOS doesn't warn about the app or a synth | |
| 4 | Open Vintage Synths from Applications > Vintage Synths. Play each of the 32 synths from the Launchkey for a moment | every panel opens, every synth sounds, and About says 0.5.0 | |
| 5 | In MainStage, open Table-P82, then Poly-S78, then five others, without quitting it in between | all of their panels show: in 0.2.0 only the first did | |
| 6 | Only on a Mac that had 0.3.0: install over it with the same choice, for everyone or only for you. Open a project or concert that you saved with 0.3.0 | the synths are listed, and it sounds as it did, apart from the seven synths that the release notes name; Grid-E71 is much louder. No CLAP of ours is left | |
| 7 | In Logic, make a track with Mono-R82 (AU Instruments > Dpvy). Play it, change three controls, record a few notes and an automation move | it plays without clicks or delay you notice | |
| 8 | On a second track, put each of the other 31 synths in the Instrument slot in turn and play a few notes: most have never been opened in Logic | each panel opens at its full size, and the synth sounds | |
| 9 | On an audio track, put each of the 36 effects that aren't vocoders in an Audio FX slot in turn | each panel opens, and each changes the sound | |
| 10 | Save, quit Logic, open the project again | the three controls, the notes and the automation are as before | |
| 11 | In that project, close Mono-R82's window. Turn the Launchkey's first knob, CUTOFF, until you hear it change. Save (if Logic thinks nothing has changed, move a region first), quit, and open the project again | it sounds as you left it, and CUTOFF is where you turned it | |
| 12 | If you saved a project with your old copies: open it | it opens and sounds as it did | |
| 13 | Last of all, after the sections below: close Logic and open `Uninstall.command` | the app is gone, and so are ours in `/Library/Audio/Plug-Ins`. The project opens in Logic without its synth, and nothing else is missing | |

## Vintage Pedalboard, if the installer has it

No script could test the first two: only a signed app that was downloaded asks as a visitor's does.

- [ ] Open it from Applications > Vintage Synths and press **Let the guitar in**. macOS asks whether it may use the microphone, and says that it is to hear the guitar
- [ ] Allow it, with the volume low and the headphones off your ears. Play: the level of your input moves. Press **Turn the sound on**: you hear the guitar
- [ ] Put a few pedals in another order while you play, quit, and open it again: the board is as you left it
- [ ] Refuse the microphone once, if you like (System Settings > Privacy & Security > Microphone): it says what to do, and doesn't hang

## Listen longest to these

Not heard by you yet, as far as we know:

- [ ] Octa-R81, Drum-R83, Digi-C84, Organ-H55, Organ-Vo66, Mono-Ob74, Drum-R78, Drum-K66 and Drum-R81, the new synths
- [ ] The 31 new effects: most for a guitar; Comp-Te62, Comp-Ad72, Comp-Ur70, Eq-Pu61 and Plate-Et57 for a voice, and Chorus-R79, Echo-R77 and Rotor-Le63 for a synth
- [ ] Grid-E71, Mono-K78, String-A74, Bass-R81 and Drum-R80, which changed most since 0.3.0
- [ ] Desk-E71, Pitch-Ev75, Talk-E76, Wire-Om75, Sample-F83 and Hybrid-R87's own 27 patches

## In Logic, if you have time

- [ ] **Knobs and faders:** the Launchkey MK2 in Basic mode, on MIDI channel 1, moves the controls that [each manual](../README.md) names. A control waits until the knob reaches its value. In the app the ninth fader is the volume. In Logic it does
  nothing until you teach it: right-click VOLUME, then move the fader.
- [ ] **Glow:** right-click a key on a panel and click the box. Played keys light up, also after closing and opening the window.
- [ ] **Talk-E77,** never tried in Logic: [its five steps](../plugins/talke77/README.md#set-it-up), with a voice as Side Chain. Chords should speak.
- [ ] **Talk-E77 Insert,** never tried in Logic: on the voice's track, with a synth's track as Side Chain and the patch Borrowed Voice. The synth should speak.
- [ ] **Talk-E76,** never tried in Logic: [its five steps](../plugins/talke76/README.md#set-it-up), with a voice as Side Chain. Chords should speak.
- [ ] **Talk-E76 Insert,** never tried in Logic: as Talk-E77 Insert, with the patch Through the Wall. The synth should speak.
- [ ] **Mono-K78 Insert,** never tried in Logic: [its five steps](../plugins/monok78/README.md#play-it-with-another-sound), on a bass or guitar track with the patch Second Player. The synth should follow the notes.
- [ ] **Separate outputs,** never tried in Logic: add Drum-R80 as a multi-output instrument and set OUTPUTS to APART. Each drum should come out of its own output.

If one of the last four fails, the release can still go out: its notes say that they are untried. Write down which step failed. What passes, here and in row 8, comes out of the notes' known limits, the README and the manuals.

## Back to your own copies

After `Uninstall.command`, with Logic closed, in the source code's folder:

```sh
for p in $(ls plugins); do scripts/bundle.sh $p --install; done
```

Uninstall first: with both there, Logic may open either one.
