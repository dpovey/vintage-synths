# Release notes for 0.3.0

What is below the line is the [release page](https://github.com/dpovey/vintage-synths/releases/tag/v0.3.0), a pre-release titled "Vintage Synths 0.3.0, beta", with the Mac and the Windows installer ([how](releasing.md#publish)).
The website takes some of these sections by their headings. The links are whole addresses because a release page can't follow a repository's own.

---

Software versions of classic synths, and of effects from them, with panels that look and work like hardware. This is a beta: 23 synths and 7 effects as plug-ins, and an app that
plays the synths without other music software, for the Mac and Windows. Free, with the source code under the MIT licence. [See and hear them all](https://github.com/dpovey/vintage-synths#readme).

An independent project, not made or endorsed by the makers of the originals.

**New in 0.3.0:**

- **[Pitch-Ev75](https://github.com/dpovey/vintage-synths/blob/main/plugins/pitchev75/README.md),** an effect: a stereo pitch shifter with delay and feedback, after the Eventide H910 Harmonizer. It widens, shimmers and climbs. Its clean sound is also a PITCH pedal in every synth.
- **[Talk-E76](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke76/README.md),** an effect: a vocoder with 22 bands, a patchboard, a pitch extractor and a frequency shifter, after EMS's full-size Vocoder.
- **Desk-E71 sounds different.** Its oscillators, filters, ring modulators and springs now follow the Synthi 100's own drawings, and its patches were set again. A project saved with it opens with the same settings, but will not sound as it did.
- **Phase-Cm74 sounds different too,** and so does the phase pedal in every synth: its circuit follows the maker's drawing. FAULT is now called FIREWORKS, and recreates the BBC Radiophonic Workshop's broken unit from a 1982 film.
- **Novation Launchkey MK2:** PLAY and STOP run the pattern or sequencer of the eight synths that have one. On the four drum machines the loop button asks for a fill, and REWIND and FAST FORWARD step through the patches while the window is open.
- **Drum-L82 and Drum-Ob80** light only the button you played, not every button of that drum.
- **A filter at full resonance starts to ring by itself** in Mono-R82, Mono-M70, Poly-S78, Poly-R82 and Duo-A78, also with every oscillator off.
- Poly-S78's patch Rule the World Chords II is closer to the record.
- A value typed in as a control shows it now stays the same. Some, such as Grid-E71's times, came back slightly off.

The other synths and effects sound as in 0.2.1. No setting has gone, so projects saved in 0.2.x should open with theirs.

If you have an older version, close your music software and run this installer over it. Choose the same as last time, for everyone or only for you: otherwise both versions are on the Mac, and MainStage may not list the synths.

## What you need

- A Mac with macOS 15 or later, Apple silicon or Intel. We have run them on macOS 27.2 with Apple silicon only; the Intel half was tested under Rosetta, not on an Intel Mac.
- For the plug-ins, music software that takes Audio Units (Logic Pro, MainStage, GarageBand and others), VST® 3 or CLAP. They were made for Logic and MainStage; other programs are untried. Pro Tools
  can't load them.

What the Windows version needs is [with the Windows part](#windows).

## Install

Open the `.pkg`. It is signed, and [Apple has checked it for malicious software](https://support.apple.com/en-au/102445), so macOS should let it open. If macOS blocks your copy, don't go around the block:
delete the file, download it again from this page, and [tell us](https://github.com/dpovey/vintage-synths/issues) if it happens twice.

The installer lists the synths, effects, formats and the app: untick what you don't want. If your music software doesn't list them, restart it or let it scan for plug-ins again.

In Logic a synth is under AU Instruments > Dpvy, and an effect under Audio Units > Dpvy. Talk-E76 and Talk-E77 go in the Instrument slot, from AU MIDI-controlled Effects > Dpvy
([the steps](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke77/README.md#set-it-up)). The app is in Applications > Vintage Synths; if you installed only for yourself, that is the
Applications folder inside your home folder.

To see that your copy is the one we published, run `shasum -a 256` in Terminal with the file's name, for example `shasum -a 256 ~/Downloads/vintage-synths-0.3.0-mac.pkg`. It shows

`a2027295171e5af69614746025e2a56ed66828bf79e7d1adfede050d56ca6ab9`

## How close to the originals

- **Partly checked against recordings of the originals:** Bass-R81, Drum-K79, Drum-R80, Duo-A78, Grid-E71, Hybrid-R87, Mono-K78, Mono-M70, Mono-R82, Poly-R82, Quad-R78, Sample-F83, String-A74, Twin-Y77,
  Chorus-R82 and Ensemble-A74. [What agreed and what didn't](https://github.com/dpovey/vintage-synths/blob/main/notes/recordings.md).
- **Fitted to measurements of the originals' sounds:** the drums of Drum-Ob80 and Drum-L82.
- **Made from manuals, circuits and descriptions, and not compared with an original:** the others.
- **No sound is copied from an original.** The waves of Table-P82 and the sampled sounds of Hybrid-R87 and Sample-F83 are ours; the drums of Drum-Ob80 and Drum-L82 are ours or free recordings of other drums.
- Frankensynth-26 has no original: it is made of parts of the others.

The end of each manual says what was measured and what was left out.

## Windows

**A beta that nobody has played on a real PC.** It was built and tested only on GitHub's computers, which run Windows Server 2025 and have no sound and no graphics card. We have not tried it on Windows 11. It holds
the same 23 synths, 7 effects and app, as VST® 3 and CLAP.

It is meant for Windows 11 on an Intel or AMD processor. [Live control](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md) doesn't work there yet.

**Windows will probably warn you.** It says "Windows protected your PC", because the file has no signature from a company Windows knows. The warning doesn't mean that something was found in the file, and it doesn't
mean that the file was checked either. If you would rather not go on, wait for a signed version.

1. Check that your copy is the one we published. In a Command Prompt, run `certutil -hashfile "%USERPROFILE%\Downloads\vintage-synths-0.3.0-windows-unsigned.exe" SHA256`. It must show
   `f029614f83c69ca4304727ca1875d9e8adf5810fe47bee05a87a5e024cfbc2e5`. If it shows anything else, delete the file.
2. Open it, choose *More info*, then *Run anyway*.

If Smart App Control is on, Windows blocks the installer without offering *Run anyway*, and may block the plug-ins. We don't suggest turning it off for this.

[Tell us](https://github.com/dpovey/vintage-synths/issues) how it went, also if all is well: your Windows version, graphics card and music software, and which synths you played. If a panel stays empty or shows a
message, a screenshot helps most.

## Known limits

- **Only tried briefly in Logic so far,** with two synths of 0.2.1, Bass-R81 and Wire-Om75, whose panels opened. Saving a project there and opening it again has not been tried. The other synths and the effects have not been
  opened in Logic yet. Never tried there at all: Talk-E76, Talk-E77 and their Inserts, which take a side chain; Pitch-Ev75; Mono-K78 Insert, which is played by an audio track; and the separate outputs of the four drum machines. All
  plug-ins pass Apple's validator.
- **Knobs on your controller:** a move made while the synth's window is closed is heard and saved with the project. But your music software records no automation from it, and may not ask you to save.
- **Novation Launchkey MK3 and MK4:** their knobs and faders are bound by the numbers in Novation's guides, and not tried on either keyboard. The MK2's are what one really sends, but its transport buttons haven't been tried with the synths yet, and may start your music software's song instead. [Any controller's can be learned](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md#controllers).
- **Changing format:** a project saved with the Audio Unit doesn't find its settings in the VST3 or CLAP version.
- **The app** plays one synth at a time and has no sound input, so the effects, the vocoders and Mono-K78 Insert are plug-ins only.

## If something is wrong

**The effects are listed in MainStage or Logic, but the synths aren't.** This can happen if another version of the same plug-ins, such as one you built yourself, is also on the Mac.

1. Quit MainStage and Logic. The plug-ins are in /Library/Audio/Plug-Ins/Components if they were installed for everyone, and in the same folder inside your home folder if only for you. If both have Vintage Synths plug-ins, remove the older ones.
2. Open MainStage or Logic, open its Plug-in Manager, select the Vintage Synths plug-ins and click Reset & Rescan Selection.
3. Quit it and open it again.

If they are still missing, use Full Audio Unit Reset in the Plug-in Manager, then quit and open it again. That scans every Audio Unit on the Mac anew, which can take a while.

**Anything else:** [open an issue](https://github.com/dpovey/vintage-synths/issues) with the synth, the version (choose About on the app's first page), your macOS or Windows version, your music software and its version, and what you did. If the
sound is wrong, a recording of the original and its settings help most. Please report a security problem [privately](https://github.com/dpovey/vintage-synths/security).

## Uninstall

**On Windows,** use Settings > Apps > Installed apps.

**On a Mac,** close your music software and open `Uninstall.command` in Applications > Vintage Synths. Type y to confirm, and your Mac's password if you installed for everyone. Your projects and settings stay, but the projects miss their synths until you install them again.

VST is a registered trademark of Steinberg Media Technologies GmbH.
