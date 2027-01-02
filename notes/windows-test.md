# Windows test sheet

For anyone trying the synths on Windows for the first time. No music software is needed beforehand. Write what happened
beside each step; a photo or screenshot of anything odd helps most.

The developer sends the test kit as one zip, to download inside Windows.

## The test kit

- `vintage-synths-` and the version, `-windows.exe`, or `-windows-unsigned.exe` without a signature: the installer. It comes from the run of the [Windows installer workflow](../.github/workflows/windows-installer.yml)
- `software-opengl`, a folder with three files from [Mesa](https://github.com/pal1000/mesa-dist-win): `opengl32.dll`, `libgallium_wgl.dll` and `dxil.dll`, from its x64 folder.
  `scripts/release/tools.sh` fetches them into `mesa/x64`. Always use all three: without `dxil.dll` the program closes when a panel opens

## Before you start

**In our VM (Windows 11 on ARM, in UTM on a Mac)**

1. Ask the VM's owner before starting or changing it.
2. The Mac needs at least 35 GB free, because the VM's disk file grows as it is used. Check in System Settings > General >
   Storage. Stop the test if it falls below 28 GB.
3. A sound device has been added in UTM, and Windows hasn't been started since. Check that Settings > System > Sound lists an output. Without one,
   everything except hearing the synths can still be tested.
4. Use x64 programs throughout. An ARM64 program can't load our plug-ins.

**On an ordinary PC:** nothing to prepare. Leave out the `software-opengl` steps. If a panel says it can't be shown, or the program
closes as it opens, note that, then try again with those files.

Write down:

| | |
|---|---|
| Windows version (Settings > System > About) | |
| System type on that page (x64 or ARM) | |
| Graphics card | |
| Version in the installer's title | |

## 1. Install

1. Double-click the installer. Windows will probably warn "Windows protected your PC": choose More info > Run anyway. Note
   whether it did. If there is no "Run anyway", stop and note the exact words.
2. Choose "Install for all users", then "Everything": both apps, and every synth and effect.
3. Check that `C:\Program Files\Common Files\VST3` has a folder for each of the 70 plug-ins, and that `C:\Program Files\Common Files\CLAP` has
   none of ours.

## 2. The app

1. In the VM only: copy the three `software-opengl` files into the app's folder, `C:\Program Files\Vintage Synths`.
   Windows asks for permission: choose Continue.
2. Open Vintage Synths from the Start menu. Pick each synth in turn.

| Synth | The whole panel shows, with sharp lettering | Clicking a key on the panel makes a sound | A knob or slider follows the mouse and changes the sound | Another preset loads from the list |
|---|---|---|---|---|
| Bass-R81 | | | | |
| Drum-K66 | | | | |
| Drum-K79 | | | | |
| Drum-R78 | | | | |
| Drum-R80 | | | | |
| Drum-Ob80 | | | | |
| Drum-L82 | | | | |
| Drum-R81 | | | | |
| Drum-R83 | | | | |
| Mono-K78 | | | | |
| Mono-R82 | | | | |
| Poly-S78 | | | | |
| Organ-H55 | | | | |
| Mono-M70 | | | | |
| Organ-Vo66 | | | | |
| Poly-R82 | | | | |
| Duo-A78 | | | | |
| Quad-R78 | | | | |
| Octa-Ob80 | | | | |
| Mono-Ob74 | | | | |
| Octa-R81 | | | | |
| Twin-Y77 | | | | |
| Digi-Y83 | | | | |
| Digi-C84 | | | | |
| Hybrid-R87 | | | | |
| Table-P82 | | | | |
| Grid-E71 | | | | |
| Desk-E71 | | | | |
| Frankensynth-26 | | | | |
| String-A74 | | | | |
| Wire-Om75 | | | | |
| Sample-F83 | | | | |

3. On the first page choose About. Does it say the version you installed? Close it.
4. If there is no sound, check the sound output chosen in Windows and, if it offers one, in the app.
5. Close the app and open it again. Does it start normally?
6. On a PC with a MIDI keyboard: plug it in and play. Does the sound feel late? A VM can't answer this.

7. With a guitar and an audio interface: open Vintage Pedalboard from the Start menu too, and go through [what to try](pedalboard.md#what-to-try-with-a-guitar).

## 3. A plug-in in REAPER

1. Download **Windows x64** from [reaper.fm](https://www.reaper.fm/download.php), not the arm64ec version. The trial is free
   for 60 days. In its installer choose "Portable install", into a new folder.
2. In the VM only: copy the three `software-opengl` files into that folder, beside `reaper.exe`.
3. Start REAPER. Choose Insert > Virtual instrument on new track, and search for "Mono-R82". There should be one
   entry, a VST3.
4. If REAPER asks about an audio device, choose Yes and pick WASAPI. Add the VST3. Does the panel open? Choose View > Virtual MIDI keyboard and play some notes.
5. Move three controls and note their positions. Save the project, close REAPER, open the project again. Are the three
   controls where you left them, in the panel and in the sound?
6. Close and open the synth's window five times. Resize it from its bottom-right corner. In Windows' display settings change
   Scale to 150% and open it again: is it still sharp, and do the controls follow the mouse? Set Scale back.
7. Click a control in the synth, then press the space bar. REAPER should start or stop.
8. Repeat steps 4 to 7 with one other synth.
9. Add the VST3 of Chorus-R82 as an effect on the synth's track. Is it listed among the effects, not the instruments? Does it widen the sound?

## 4. Uninstall

1. Close REAPER and the app. In Settings > Apps > Installed apps, uninstall Vintage Sims 0.5.0.
2. Check that the VST3 folder from section 1 no longer holds our synths. If `C:\Program Files\Vintage Synths` is still there, it
   should hold only the three Mesa files.
3. In the VM, delete the REAPER folder and shut the VM down. Check the Mac's free space again.

## Results

| Section | Passed, failed or not tried | Notes |
|---|---|---|
| 1. Install | | |
| 2. App | | |
| 3. REAPER | | |
| 4. Uninstall | | |

A pass in the VM does not clear sound delay, real graphics drivers or a real MIDI keyboard. Those need an ordinary x64 PC.
