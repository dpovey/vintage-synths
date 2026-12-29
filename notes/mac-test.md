# Mac try-out sheet

For the owner, before a release is published. It needs a Mac, Logic and a Launchkey 61. The scripts have already checked every plug-in in every format; this is what they can't:
the installer itself, Logic, and your ears.

Test the signed installer. A Mac that never had the synths is best. On one that has them from `scripts/bundle.sh`, save a small project with Mono-R82 first, close Logic, then remove those copies, or Logic
may open them instead. In the source code's folder:

```sh
for p in $(ls plugins); do scripts/bundle.sh $p --uninstall; done
```

## Must pass before publishing

| | Do | It passes if | Result |
|---|---|---|---|
| 1 | Send the `.pkg` to the Mac with AirDrop or download it, so that macOS treats it as a stranger's. Open it, choose to install for all users, and install everything | no warning about the developer; it ends with "successful" | |
| 2 | Open Vintage Synths from Applications > Vintage Synths. Play each of the 23 synths from the Launchkey for a moment | every panel opens, every synth sounds, and About says 0.2.0 | |
| 3 | In Logic, make a track with Mono-R82 (AU Instruments > Dpvy). Play it, change three controls, record a few notes and an automation move | it plays without clicks or delay you notice | |
| 4 | On a second track, put each of the other 22 synths in the Instrument slot in turn and play a few notes: most have never been opened in Logic | each panel opens at its full size, and the synth sounds | |
| 5 | On an audio track, put Tape-70, Ensemble-A74, Phase-Cm74 and Chorus-R82 in an Audio FX slot in turn | each panel opens, and each changes the sound | |
| 6 | Save, quit Logic, open the project again | the three controls, the notes and the automation are as before | |
| 7 | If you saved a project with your old copies: open it | it opens and sounds as it did | |
| 8 | Last of all, after the sections below: close Logic and open `Uninstall.command` | the app is gone, and so are ours in `/Library/Audio/Plug-Ins`. The project opens in Logic without its synth, and nothing else is missing | |

## Listen longest to these

Not heard by you yet, as far as we know:

- [ ] Desk-E71
- [ ] Wire-Om75
- [ ] Sample-F83
- [ ] Hybrid-R87's own 27 patches: they were set again to match a new filter and envelope, and not heard since

## In Logic, if you have time

- [ ] **Knobs and faders:** the Launchkey's move the controls that [each manual](../README.md) names.
- [ ] **Glow:** right-click a key on a panel and click the box. Played keys light up, also after closing and opening the window.
- [ ] **Talk-E77,** never tried in Logic: [its five steps](../plugins/talke77/README.md#set-it-up), with a voice as Side Chain. Chords should speak.
- [ ] **Talk-E77 Insert,** never tried in Logic: on the voice's track, with a synth's track as Side Chain and the patch Borrowed Voice. The synth should speak.
- [ ] **Mono-K78 Insert,** never tried in Logic: [its five steps](../plugins/monok78/README.md#play-it-with-another-sound), on a bass or guitar track with the patch Second Player. The synth should follow the notes.
- [ ] **Separate outputs,** never tried in Logic: add Drum-R80 as a multi-output instrument and set OUTPUTS to APART. Each drum should come out of its own output.

If one of the last four fails, the release can still go out: its notes say that they are untried. Write down which step failed. What passes comes out of the notes' known limits, the README and its manual.
