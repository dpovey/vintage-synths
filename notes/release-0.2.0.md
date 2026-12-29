# Release notes for 0.2.0

**A draft: 0.2.0 is not out.** What is below the line goes on the release page, a pre-release titled "Vintage Synths 0.2.0, unsigned beta" ([how](releasing.md#publish)). Replace SHA-256 OF THE PKG with the
number in the `.sha256` file. Leave out the Windows section if its installer isn't there. The links are whole addresses because a release page can't follow a repository's own.

---

Software versions of classic synths, and of effects from them, with panels that look and work like hardware. This is the first release: 23 synths and 5 effects as plug-ins, and an app that
plays the synths without other music software. Free, with the source code under the MIT licence. [See and hear them all](https://github.com/dpovey/vintage-synths#readme).

**It is an unsigned beta, so macOS blocks the installer at first.** What that means and what to do is below. A signed version will follow, and can be installed over this one.

An independent project, not made or endorsed by the makers of the originals.

## What you need

- A Mac with macOS 15 or later, Apple silicon or Intel. We have run them on macOS 27.2 with Apple silicon only; the Intel half was tested under Rosetta, not on an Intel Mac.
- For the plug-ins, music software that takes Audio Units (Logic Pro, MainStage, GarageBand and others), VST® 3 or CLAP. They were made for Logic and MainStage; other programs are untried. Pro Tools
  can't load them.

## macOS blocks the installer

It says that Apple can't check the file for malicious software. That is because we have no certificate from Apple yet, so Apple has never seen the file. The warning doesn't mean that something was found in it, and
it doesn't mean that the file was checked either. Apple advises against going on unless you are certain where a file comes from. If you would rather not, wait for the signed version, or
[build the synths from the source code](https://github.com/dpovey/vintage-synths#build-and-hear-one).

To go on:

1. **Check that your copy is the one we published.** In Terminal, run `shasum -a 256` with the file's name, for example `shasum -a 256 ~/Downloads/vintage-synths-0.2.0-mac-unsigned.pkg`. It must show

   `SHA-256 OF THE PKG`
2. **Open the `.pkg` once.** When macOS refuses, choose Done, not Move to Bin.
3. **Within an hour,** open System Settings from the Apple menu, choose Privacy & Security and scroll down to Security. Beside the installer's name, click **Open Anyway**.
4. If the warning comes back, confirm there that you want to open it, and enter your password. The installer then starts.

[Apple's own instructions](https://support.apple.com/en-au/102445) have a picture of the button. On a Mac that a company or school manages, it may not be there. Leave your Mac's security settings as they are: this lets in one
file only.

We expect the installed synths and the app to open without a second warning. If macOS blocks one of them, please tell us: see "If something is wrong" below.

## Install

The installer lists the synths, effects, formats and the app: untick what you don't want. If your music software doesn't list them, restart it or let it scan for plug-ins again.

In Logic a synth is under AU Instruments > Dpvy, and an effect under Audio Units > Dpvy. Talk-E77 goes in the Instrument slot, from AU MIDI-controlled Effects > Dpvy
([its steps](https://github.com/dpovey/vintage-synths/blob/main/plugins/talke77/README.md#set-it-up)). The app is in Applications > Vintage Synths; if you installed only for yourself, that is the
Applications folder inside your home folder.

## How close to the originals

- **Partly checked against recordings of the originals:** Bass-R81, Drum-K79, Drum-R80, Duo-A78, Grid-E71, Hybrid-R87, Mono-K78, Mono-M70, Mono-R82, Poly-R82, Quad-R78, Sample-F83, String-A74, Twin-Y77,
  Chorus-R82 and Ensemble-A74. [What agreed and what didn't](https://github.com/dpovey/vintage-synths/blob/main/notes/recordings.md).
- **Fitted to measurements of the originals' sounds:** the drums of Drum-Ob80 and Drum-L82.
- **Made from manuals, circuits and descriptions, and not compared with an original:** the others.
- **No sound is copied from an original.** The waves of Table-P82 and the sampled sounds of Hybrid-R87 and Sample-F83 are ours; the drums of Drum-Ob80 and Drum-L82 are ours or free recordings of other drums.
- Frankensynth-26 has no original: it is made of parts of the others.

The end of each manual says what was measured and what was left out.

## Windows

**A beta that nobody has played on a real PC.** It was built and tested on GitHub's computers only, which have no sound and no graphics card. It needs Windows 11 on an Intel or AMD processor, and has VST 3, CLAP and the app.

[Windows will warn you about it too](https://github.com/dpovey/vintage-synths/blob/main/notes/releasing.md#what-the-install-page-says-about-windows). Its SHA-256 is in the `.sha256` file beside it. Live control doesn't work there yet.
To uninstall, use Settings > Apps > Installed apps.

## Known limits

- **Not yet tried in Logic:** Talk-E77 and Talk-E77 Insert, which take a side chain; Mono-K78 Insert, which is played by an audio track; and the separate outputs of the four drum machines. Most of
  the other synths haven't been opened in Logic yet either. All plug-ins pass Apple's validator.
- **Knobs on your controller:** a move made while the synth's window is closed is heard and saved with the project. But your music software records no automation from it, and may not ask you to save.
- **Novation Launchkey MK3 and MK4:** their knobs and faders are bound by the numbers in Novation's guides, and not tried on either keyboard. The MK2's are what one really sends. [Any controller's can be learned](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md#controllers).
- **Changing format:** a project saved with the Audio Unit doesn't find its settings in the VST3 or CLAP version.
- **The app** plays one synth at a time and has no sound input, so the effects, Talk-E77 and Mono-K78 Insert are plug-ins only.

## If something is wrong

[Open an issue](https://github.com/dpovey/vintage-synths/issues) with the synth, the version (choose About on the app's first page), your macOS, your music software and its version, and what you did. If the
sound is wrong, a recording of the original and its settings help most. Please report a security problem [privately](https://github.com/dpovey/vintage-synths/security).

## Uninstall

Close your music software and open `Uninstall.command` in Applications > Vintage Synths. Type y to confirm, and your Mac's password if you installed for everyone. Your projects and settings stay, but the projects miss their synths until you install them again.

VST is a registered trademark of Steinberg Media Technologies GmbH.
