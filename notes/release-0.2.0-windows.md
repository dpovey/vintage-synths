# Release notes for the Windows beta of 0.2.0

**A draft: it is not out.** What is below the line goes on its release page, a pre-release titled "Vintage Synths 0.2.0 for Windows, beta" with the tag `v0.2.0-windows-beta` ([how](releasing.md#publish)). Replace
SHA-256 OF THE EXE with the number in the `.sha256` file.

---

**A beta that nobody has played on a real PC.** It was built and tested only on GitHub's computers, which run Windows Server 2025 and have no sound and no graphics card. We have not tried it on Windows 11. It holds the same 23 synths, 5 effects and app as
[the Mac release](https://github.com/dpovey/vintage-synths/releases/tag/v0.2.0), as VST® 3 and CLAP. That page also says how close they are to the originals, and what doesn't work yet.

It is meant for Windows 11 on an Intel or AMD processor. [Live control](https://github.com/dpovey/vintage-synths/blob/main/docs/using.md) doesn't work there yet.

## Windows will warn you

It says "Windows protected your PC", because the file has no signature from a company Windows knows. The warning doesn't mean that something was found in the file, and it doesn't mean that the file was checked
either. If you would rather not go on, wait for a signed version.

First check that your copy is the one we published. In a Command Prompt, run `certutil -hashfile "%USERPROFILE%\Downloads\vintage-synths-0.2.0-windows-unsigned.exe" SHA256`. It must show

`SHA-256 OF THE EXE`

If it shows anything else, delete the file. If it matches, open it, choose *More info*, then *Run anyway*.

If Smart App Control is on, Windows blocks the installer without offering *Run anyway*, and may block the plug-ins. We don't suggest turning it off for this.

## If something is wrong

[Open an issue](https://github.com/dpovey/vintage-synths/issues) with the synth, your Windows version and graphics card, your music software, and what you did. If a panel stays empty or shows a message, a
screenshot helps most.

To uninstall, use Settings > Apps > Installed apps.

VST is a registered trademark of Steinberg Media Technologies GmbH.
