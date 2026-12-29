# Release notes for 0.2.1

What is below the line is the [release page](https://github.com/dpovey/vintage-synths/releases/tag/v0.2.1), a pre-release titled "Vintage Synths 0.2.1, beta", with the Mac and the Windows installer ([how](releasing.md#publish)).
The website takes some of these sections by their headings. The links are whole addresses because a release page can't follow a repository's own.

---

Software versions of classic synths, and of effects from them, with panels that look and work like hardware. This is a beta: 23 synths and 5 effects as plug-ins, and an app that
plays the synths without other music software, for the Mac and Windows. Free, with the source code under the MIT licence. [See and hear them all](https://github.com/dpovey/vintage-synths#readme).

An independent project, not made or endorsed by the makers of the originals.

**New in 0.2.1: every panel opens.** In 0.2.0 on the Mac, only the first of our Audio Units that you opened in MainStage showed its panel. All 30 now open together in one program, in our tests. The synths and effects sound
the same, sample for sample, and settings saved in 0.2.0 open unchanged. On Windows only the version number is new.

If you have 0.2.0, close your music software and run this installer over it. Choose the same as last time, for everyone or only for you: otherwise both versions are on the Mac, and MainStage may not list the synths.

## What you need

- A Mac with macOS 15 or later, Apple silicon or Intel. We have run them on macOS 27.2 with Apple silicon only; the Intel half was tested under Rosetta, not on an Intel Mac.
- For the plug-ins, music software that takes Audio Units (Logic Pro, MainStage, GarageBand and others), VST® 3 or CLAP. They were made for Logic and MainStage; other programs are untried. Pro Tools
  can't load them.

What the Windows version needs is [with the Windows part](#windows).

## Install

Open the `.pkg`. It is signed, and [Apple has checked it for malicious software](https://support.apple.com/en-au/102445), so macOS should let it open. If macOS blocks your copy, don't go around the block:
delete the file, download it again from this page, and [tell us](https://github.com/dpovey/vintage-synths/issues) if it happens twice.

The installer lists the synths, effects, formats and the app: untick what you don't want. If your music software doesn't list them, restart it or let it scan for plug-ins again.

In Logic a synth is under AU Instruments > Dpvy, and an effect under Audio Units > Dpvy. Talk-E77 goes in the Instrument slot, from AU MIDI-controlled Effects > Dpvy
([its steps](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke77/README.md#set-it-up)). The app is in Applications > Vintage Synths; if you installed only for yourself, that is the
Applications folder inside your home folder.

To see that your copy is the one we published, run `shasum -a 256` in Terminal with the file's name, for example `shasum -a 256 ~/Downloads/vintage-synths-0.2.1-mac.pkg`. It shows

`2c9685f3543c76ad9e7a0bc18cdb45dc75583b29e08105a140c6a8a226c0861a`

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
the same 23 synths, 5 effects and app, as VST® 3 and CLAP.

It is meant for Windows 11 on an Intel or AMD processor. [Live control](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md) doesn't work there yet.

**Windows will probably warn you.** It says "Windows protected your PC", because the file has no signature from a company Windows knows. The warning doesn't mean that something was found in the file, and it doesn't
mean that the file was checked either. If you would rather not go on, wait for a signed version.

1. Check that your copy is the one we published. In a Command Prompt, run `certutil -hashfile "%USERPROFILE%\Downloads\vintage-synths-0.2.1-windows-unsigned.exe" SHA256`. It must show
   `a52bc78ed81cb2078e6ad980426d27f994d85c8fa13c1a8b7f85a66b74ff32c3`. If it shows anything else, delete the file.
2. Open it, choose *More info*, then *Run anyway*.

If Smart App Control is on, Windows blocks the installer without offering *Run anyway*, and may block the plug-ins. We don't suggest turning it off for this.

[Tell us](https://github.com/dpovey/vintage-synths/issues) how it went, also if all is well: your Windows version, graphics card and music software, and which synths you played. If a panel stays empty or shows a
message, a screenshot helps most.

## Known limits

- **Only tried briefly in Logic so far,** with two synths, Bass-R81 and Wire-Om75, whose panels opened. Saving a project there and opening it again has not been tried. The other synths and the effects have not been
  opened in Logic yet. Never tried there at all: Talk-E77 and Talk-E77 Insert, which take a side chain; Mono-K78 Insert, which is played by an audio track; and the separate outputs of the four drum machines. All
  plug-ins pass Apple's validator.
- **Knobs on your controller:** a move made while the synth's window is closed is heard and saved with the project. But your music software records no automation from it, and may not ask you to save.
- **Novation Launchkey MK3 and MK4:** their knobs and faders are bound by the numbers in Novation's guides, and not tried on either keyboard. The MK2's are what one really sends. [Any controller's can be learned](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md#controllers).
- **Changing format:** a project saved with the Audio Unit doesn't find its settings in the VST3 or CLAP version.
- **The app** plays one synth at a time and has no sound input, so the effects, Talk-E77 and Mono-K78 Insert are plug-ins only.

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
