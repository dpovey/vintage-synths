# Windows test sheet

For anyone trying the synths on Windows for the first time. No music software is needed beforehand. Write what happened
beside each step; a photo or screenshot of anything odd helps most.

**Not ready to use yet.** The test kit must first contain a Windows app that shows the synth panels ([plan, steps 2 and
3](packaging.md#plan)).

## The test kit

- `vintage-synths-unsigned.exe`, the installer
- `software-opengl`, a folder with two files from [Mesa](https://github.com/pal1000/mesa-dist-win): `opengl32.dll` and
  `libgallium_wgl.dll`, from its x64 folder

## Before you start

**In our VM (Windows 11 on ARM, in UTM on a Mac)**

1. Ask the VM's owner before starting or changing it.
2. The Mac needs at least 35 GB free, because the VM's disk file grows as it is used. Check in System Settings > General >
   Storage. Stop the test if it falls below 28 GB.
3. The VM has no sound device. With the VM shut down, its owner adds one in UTM: Edit > New > Sound. Without it, everything except
   hearing the synths can still be tested.
4. Use x64 programs throughout. An ARM64 program can't load our plug-ins.

**On an ordinary PC:** nothing to prepare. Leave out the `software-opengl` steps, unless a panel fails to open.

Write down:

| | |
|---|---|
| Windows version (Settings > System > About) | |
| System type on that page (x64 or ARM) | |
| Graphics card | |
| Version in the installer's title | |

## 1. Install

1. Double-click the installer. Windows should warn "Windows protected your PC". Choose More info > Run anyway. If there is no
   "Run anyway", stop and note the exact words.
2. Choose "Install for all users", then every synth, VST3, CLAP and the app.
3. Check that `C:\Program Files\Common Files\VST3` has one folder for each synth, and `C:\Program Files\Common Files\CLAP` one
   file for each.

## 2. The app

1. In the VM only: copy the two `software-opengl` files into the app's folder, `C:\Program Files\Vintage synths`.
2. Open Vintage synths from the Start menu. Pick each synth in turn.

| For each synth | Mono-82 | Poly-78 | Mono-70 | Poly-82 | Duo-78 |
|---|---|---|---|---|---|
| The whole panel shows, with sharp lettering | | | | | |
| Clicking a key on the panel makes a sound | | | | | |
| A knob or slider follows the mouse and changes the sound | | | | | |
| Another preset loads from the list | | | | | |

3. Close the app and open it again. Does it start normally?
4. If you have a MIDI keyboard, plug it in and play. Say whether the sound feels late.

## 3. A plug-in in REAPER

1. Download **Windows x64** from [reaper.fm](https://www.reaper.fm/download.php), not the arm64ec version. The trial is free
   for 60 days. In its installer choose "Portable install", into a new folder.
2. In the VM only: copy the two `software-opengl` files into that folder, beside `reaper.exe`.
3. Start REAPER. Choose Insert > Virtual instrument on new track, and search for "Mono-82". There should be a VST3 and a CLAP
   entry.
4. Add the VST3. Does the panel open? Choose View > Virtual MIDI keyboard and play some notes.
5. Move three controls and note their positions. Save the project, close REAPER, open the project again. Are the three
   controls where you left them, in the panel and in the sound?
6. Close and open the synth's window five times. Resize it from its bottom-right corner.
7. Repeat steps 4 to 6 with the CLAP version, then the VST3 of one other synth.

## 4. Uninstall

1. Close REAPER and the app. In Settings > Apps > Installed apps, uninstall Vintage synths.
2. Check that both folders from section 1 no longer hold our synths. If `C:\Program Files\Vintage synths` is still there, it
   should hold only the two Mesa files.
3. In the VM, delete the REAPER folder and shut the VM down. Check the Mac's free space again.

## Results

| Section | Passed, failed or not tried | Notes |
|---|---|---|
| 1. Install | | |
| 2. App | | |
| 3. REAPER, VST3 | | |
| 3. REAPER, CLAP | | |
| 4. Uninstall | | |

A pass in the VM does not clear sound delay, real graphics drivers or a real MIDI keyboard. Those need an ordinary x64 PC.
