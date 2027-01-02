# Building, packaging and installing the synths on Mac and Windows

How the installers are made, why this way, and what comes next. To make one, follow [making a release](releasing.md). Prices and
terms were read at their source on 28 Dec 2026.

| | Mac | Windows |
|---|---|---|
| Formats | Audio Unit, VST3, the app, the [pedalboard](pedalboard.md) | VST3, the app, the pedalboard |
| Processor | a file for Apple silicon and one for Intel | x64 |
| System | macOS 15 and later; the files allow macOS 11 | Windows 11; the files allow Windows 10 |
| Installer | `.pkg` | Inno Setup `.exe` |
| Installs | every synth and effect, or the ones and formats you choose; for everyone or one user | the same |
| Made by | `scripts/release/mac.sh`, on a Mac | `scripts/release/windows.sh` and `windows-package.sh`, through a GitHub workflow started by hand |
| Signing | Developer ID, and notarised by Apple | an unsigned beta first, then a [bought certificate](#the-certificate-to-buy) |

**The first release,** [0.2.0](https://github.com/dpovey/vintage-synths/releases/tag/v0.2.0), came out on 29 Dec 2026 as a beta. In a host only its first Audio Unit to be opened shows its panel ([F-501](findings.md)).
[0.2.1](https://github.com/dpovey/vintage-synths/releases/tag/v0.2.1), out the same day, corrects that. [0.3.0](https://github.com/dpovey/vintage-synths/releases/tag/v0.3.0) adds two effects and new circuits for two others.

The [flow diagram](packaging-flow.html) shows each step as it is and as the release needs it (download it and open it in a browser).

## Decided by the owner, 29 Dec 2026

- **The repository is public,** since that day. That makes GitHub's runners free, and Certum's certificate for open source possible.
- **A Windows certificate is bought** (31 Dec 2026): [which one](#the-certificate-to-buy). Until it is issued, Windows stays unsigned and the
  [install page explains the warning](releasing.md#what-the-install-page-says-about-windows).
- **The owner's legal name may show** on the Mac signature.
- **The Mac installer of 0.2.0 is signed and notarised.** Windows joins it on the same page as an unsigned beta.
- **The GitHub workflow is approved,** started by hand only.
- **The test VM may have a sound device.** It has been added.

## What has been checked

On 30 Dec 2026, version 0.3.0 (commit 776e54a): the app and all 30 plug-ins, three of which hold a second unit.

| Check | Mac installer | Windows installer, on GitHub's Windows Server 2025 |
|---|---|---|
| Built | by one command; 381 MB | by one workflow, with Microsoft's compiler; 22 MB; about 20 minutes with its checks |
| Contents | everything there and nothing else, both processors, no library that macOS lacks, no builder's folder | everything there and nothing else |
| Installed and uninstalled | 0.2.1 was installed on one Mac, used in MainStage and briefly in Logic (two synths); 0.3.0 not yet. The uninstaller was tried on a small stand-in, also with a file it could not remove | for one user, one synth alone, and for everyone, and uninstalled each time |
| Audio Units: `auval` | all 33 pass | none on Windows |
| VST3: Steinberg's validator | all pass, both processors | all pass |
| VST3: pluginval, strictest level, with panels | all pass, both processors | all pass |
| CLAP: clap-validator | none fail, both processors | none fail |
| CLAP and VST3 give the same samples | all, both processors | all |
| Panels | the app opens all of them, hardened, both processors; those of all 33 Audio Units open in one process | all are drawn, or say why not without OpenGL; the app's window works |
| Signature | signed, notarised by Apple with its ticket in the file, and accepted by macOS's own check (`spctl`) | none yet |

GitHub's computer has no graphics card, no sound and no music software: Mesa drew the panels. Nobody has yet played the synths on a Windows PC or opened them in a host there.

On a Mac, `windows.sh` and `check-windows.sh` try the same steps with another compiler under Wine 11.23. There the small test host still ends early now and then (the one caught was a fault in
Wine itself), and the test of the app's window fails if somebody uses the mouse meanwhile. Run those again by themselves; GitHub's result is the one that counts.

The Intel half ran under Rosetta: no Intel Mac was used, and no macOS before 27.2. Adding VST3 and CLAP changed nothing for the Audio Units: their IDs are the same, and
all 397 patches of the 22 plug-ins there were then render the same samples as before.

The plug-ins have 3,759 IDs, none of them twice, and all of 0.2.1's are among them.

**A damaged project** opens with the synth's defaults, or with its readable values if only some are wrong. `scripts/check.sh` loads
cut-short, mislabelled and random data, and settings with bytes changed, into every synth.

**Not on Windows:** live control and `scripts/synth`, which use a Unix socket. A named pipe would bring them back (S).

## Formats

Logic, MainStage and GarageBand need the Audio Unit. VST3 reaches most of the rest on both systems. Since 31 Dec 2026
the installers no longer hold CLAPs, which 0.3.0 still did: every program below that takes CLAP takes VST3 too, and they were a third of the Mac download. The other formats are wrapped around the CLAP, so the checks still build and test it.

| Host | Mac | Windows |
|---|---|---|
| Logic, MainStage, GarageBand | [Audio Unit](https://support.apple.com/en-us/102239) | none |
| [Ableton Live 12](https://www.ableton.com/en/live-manual/12/using-plug-ins/) | Audio Unit, VST3 | VST3 |
| [Bitwig](https://www.bitwig.com/modern-foundations/) | VST3, CLAP | VST3, CLAP |
| [REAPER](https://www.reaper.fm/) | Audio Unit, VST3, CLAP | VST3, CLAP |
| [FL Studio](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/basics_externalplugins.htm) | Audio Unit, VST3, CLAP | VST3, CLAP |
| [Fender Studio Pro](https://fenderstudiopromanual.fender.com/en/Content/The_Browser_Topics/Instruments_and_Effects_Tabs.htm) (was Studio One) | Audio Unit, VST3 | VST3 |
| [Reason](https://www.reasonstudios.com/shop/product/reason) | VST3 | VST3 |
| [Pro Tools](https://developer.avid.com/aax/) | AAX only: not reached | AAX only: not reached |

Cubase and Cakewalk could not be confirmed at their makers' sites. Cubase is Steinberg's own host for VST3.

**VST3 licence.** It is clean. The SDK has been [MIT since version
3.8](https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/Index.html), and the copy inside clap-wrapper
0.18.0 carries that licence. nih-plug's own `vst3` feature is still GPL and stays off.

**VST trademark.** Steinberg's [usage
guidelines](https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/Usage+guidelines.html) apply as soon as
we mention VST:

- show the VST Compatible logo on the website, documentation, packaging and About box: it is in the README and on the app's About page;
- write "VST is a registered trademark of Steinberg Media Technologies GmbH.", with ® at first use: in the README, the About page, `THIRD-PARTY.txt`, the release notes and both installers;
- keep VST out of the company name, and don't coin words such as "VSTi".

The logo is Steinberg's own file, [unchanged](https://github.com/steinbergmedia/vst3_doc). The installers' windows have the words without it.

## Mac

- **Intel:** an installer of its own, since 0.5.0. Dean decides when it ends, by [the download counts](one-button-release.md#reading-the-counts). Intel Macs are ending themselves: [macOS 26 is the
  last for Intel](https://developer.apple.com/documentation/macos-release-notes/macos-26_4-release-notes), and Rust already
  gives Intel Macs [its second level of support](https://doc.rust-lang.org/nightly/rustc/platform-support.html).
- **Oldest macOS:** the files are marked for macOS 11, the oldest Rust supports on Apple silicon. We have run only macOS
  27.2. Promise macOS 15, the oldest GitHub offers to test on.
- **Signing:** a Developer ID Application certificate signs the plug-ins and the app, and a Developer ID Installer
  certificate signs the `.pkg`. The signature shows the member's legal name. The script uses them when they are in the keychain
  ([how to make them](releasing.md#once-the-mac-certificates)). Apple took about 5 minutes to accept the first installer, 0.2.0's.
- **Why `.pkg`:** it puts plug-ins in the right folders, offers the choice of synths, and can be
  [notarised and stapled](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow). A
  `.dmg` or zip leaves people to copy files into hidden folders, and a zip can't be stapled.
- **Folders:** `/Library/Audio/Plug-Ins/Components` and `VST3`, or the same under `~/Library`. The app goes in
  Applications.
- **App:** it plays sound and reads MIDI, and needs no microphone permission while it records nothing. It opens every panel under the hardened runtime that
  notarisation requires, without any exception to it.
- **The synth app** takes a voice in for its vocoders, so it has the same exception as the pedalboard below (`app/entitlements.plist`).
- **Pedalboard:** it takes a guitar in, which macOS counts as the microphone. So it is signed with one exception, for sound input (`pedalboard/entitlements.plist`), and its `Info.plist` says why it asks. `BOARD=no` makes an
  installer [without it](releasing.md#before-each-release).
- **Uninstalling:** a `.pkg` has no uninstaller, so ours puts `Uninstall.command` beside the app. It goes by `Installed.txt`, a list that our installer writes, and by
  macOS's records for versions up to 0.3.0. It removes only what is still ours, and keeps the list if it could not remove something.
- **Rescanning:** Logic checks a plug-in again when its version changes. The installer restarts Apple's plug-in registry, as `bundle.sh` does. Other hosts
  rescan at start or from their settings; none was tried.

**A build without the certificates is blocked** on other Macs. An unsigned `.pkg` is rejected by Apple's own check (`spctl`). Since macOS 15
[Control-click no longer gets past this](https://developer.apple.com/news/?id=saqachfa): people must try once, then choose
[Open Anyway](https://support.apple.com/en-au/102445) in System Settings and give a password. The button is there for [about an hour](https://support.apple.com/en-au/guide/mac-help/mh40616/mac) after the try.

**What the signed installer puts on a Mac should open without a warning.** macOS puts a mark on a download, and a host loads a marked plug-in [only if it is
notarised](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) or approved by hand. The installer doesn't pass the mark on to what it installs:

- nothing inside our `.pkg` has it, and none of the 207 other plug-ins on the developer's Mac does;
- Apple's engineers say that plug-ins which never get the mark [are not examined](https://developer.apple.com/forums/thread/666938);
- the process in which Logic runs Audio Units is allowed to load code that Apple hasn't signed (`disable-library-validation`, read on macOS 27.2).

Only a real installation from a download can prove it, on each version of macOS that we promise. Copying the plug-ins by hand from a download would keep the mark, which is one more reason for the `.pkg`.

## Windows

- **Installer:** [Inno Setup](https://jrsoftware.org/isinfo.php). Its [licence](https://jrsoftware.org/files/is/license.txt)
  allows any use, and payment is [requested only of commercial users](https://jrsoftware.org/isorder.php). It handles the
  choice of synths, one user or everyone, and uninstalling. WiX makes MSI files, which suit company deployment, and now has a
  [maintenance fee](https://docs.firegiant.com/wix/osmf/) for some users. NSIS is free but needs more scripting.
- **Folders:** VST3 in [`C:\Program Files\Common
  Files\VST3`](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/Locations+Format/Plugin+Locations.html). For
  one user, it is under `%LOCALAPPDATA%\Programs\Common`. Older versions also put a CLAP in `Common Files\CLAP`; the installer removes ours.
- **Runtime libraries:** [the C runtime is inside each file](https://doc.rust-lang.org/reference/linkage.html), so nothing
  extra is installed.
- **App:** it gets a Start menu entry. Desktop programs ask no permission for sound or MIDI.
- **Without a signature:** SmartScreen shows "Windows protected your PC", and [every new version starts
  again](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation). Where [Smart App
  Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview) is on, unknown unsigned code is
  blocked, so the plug-ins probably won't load.
- **With a signature:** the warning names the signer, but stays until enough people have installed it. An expensive EV
  certificate no longer skips this.

### The certificate to buy

Decided on 31 Dec 2026: we buy one, and don't apply to SignPath. The one that fits is [Certum's Open Source Code Signing in the Cloud](https://shop.certum.eu/open-source-code-signing-on-simplysign.html), read on 31 Dec 2026:

| Signing option | Price | Open to us? | Signer shown |
|---|---|---|---|
| **Certum Open Source, cloud** | €49; those we looked at last a year; the price to renew wasn't on the page | yes: only for individuals, and only for software that isn't sold | "Open Source Developer" and the person's name |
| [SSL.com, individual](https://www.ssl.com/products/software-integrity/code-signing/iv/) | US$129 a year, plus [US$180 a year](https://www.ssl.com/guide/esigner-pricing-for-code-signing/) for 240 signatures, then US$1 each | yes, as far as its page says. It documents signing from GitHub, so it is the one to fall back on | the person's name |
| [Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) | from [US$9.99 a month](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) | only as an Australian organisation; individuals must be in the US or Canada | the organisation |
| [SignPath Foundation](https://signpath.org/terms.html) | free | by application, which it may decline without a reason | SignPath Foundation |

- **We sign about 34 files for each build:** every plug-in, the app, the installer and its uninstaller. Certum allows 5,000 signatures a month, so a build every night fits. SSL.com's 240 a year are 7 builds.
- **Others sign with it on GitHub without a person; we have not tried it.** Certum documents one way only: its program SimplySign Desktop, with a code from its phone app at each sign-in. Other projects run that program on GitHub, keep the secret behind the code there, and calculate the code: [Ghostex describes how](https://github.com/maddada/Ghostex/blob/main/docs/code-signing.md), and a published installer of [Maktaba](https://github.com/Hamza-Labs-Core/Maktaba/releases/tag/v0.3.212) carries such a signature. It can break when that program or GitHub's Windows changes. Then someone types the code for each release.
- **The secret is as powerful as the certificate.** [Certum's terms](https://www.certum.eu/en/wp-content/uploads/2025/08/Terms-of-use-for-nonqualfied-certificates-1.4.pdf) (5.2) have the holder protect the key and control its use. We found no ban on calculating the code there, nor a word that allows it. The secret gets [a GitHub environment of its own](one-button-release.md#where-the-signing-keys-live), and never goes into the repository.
- **The signing is built** (31 Dec 2026), in [the Windows installer workflow](../.github/workflows/windows-installer.yml). A job that compiles nothing signs the plug-ins and the app, then the uninstaller and the installer. Another job, without the secret,
  installs the result and checks each signature and its time. A stand-in certificate has been through all of it; the sign-in to Certum waits for the real one. [What to do once it is there](releasing.md#once-a-year-the-windows-certificate).
- **Everyone can read the certificate:** the name, usually the town, the state and the country. The ones we looked at hold no street or email address. One has no town, so that may be a choice.
- **What Certum asks for:** proof of identity (by webcam, a notary or photos of an ID), a utility bill in the same name, and a public page that shows [the applicant's link with the project](https://support.certum.eu/en/code-signing-required-documents/).
- **It is revoked if the software is sold.**

### The virtual machine as the first Windows test

The VM available is Windows 11 on ARM, in UTM on an Apple silicon Mac. Its settings give it no 3D graphics. A sound device was added on 29 Dec 2026, and Windows
has not been started with it yet. The x64 build should run there under Windows' own emulation: the app directly, and a plug-in inside an x64 host.
Microsoft states that ["an x64 or Arm64EC process can load" x64 code, "whereas an Arm64 process can only load Arm64
binaries"](https://learn.microsoft.com/en-us/windows/arm/arm64ec). Use REAPER for x64.

**Don't make an ARM build yet.** x64 and Arm64EC hosts on ARM can load the x64 one. Look again
if a tester uses a host that runs only as plain ARM64.

| A pass in this VM shows | It can't show |
|---|---|
| the files load on real Windows, not Wine | that they work on an x64 processor |
| the installer, folders and uninstaller work | sound delay, clicks or the load on a real machine |
| SmartScreen's behaviour with an unsigned file | the panel on real graphics drivers: UTM documents [no OpenGL for Windows](https://docs.getutm.app/settings-qemu/devices/display/), so the test uses Mesa's software drawing |
| parameters, presets and projects save and reload | a real MIDI keyboard |

A real x64 PC is still needed before Windows is more than a beta.

## One installer, versions and saved projects

One installer per system means one thing to sign, notarise, test and download. Its cost is that a fix to one synth reissues
the set.

- **Versions:** one version for the set, with a new number for each release ([the scheme](releasing.md#versions)). The installer replaces whatever version is there, so going
  back to an older release works too.
- **Two copies:** the installer for everyone and `bundle.sh` use different folders, so a developer's Mac can hold both, and MainStage may then
  hide the synths ([F-502](findings.md)). `bundle.sh` warns of it. Remove the local copy before testing a release.
- **Updates:** run the new installer over the old. Don't build an updater yet; a "new version" notice in the app could come
  later.
- **Saved projects:** a host finds a synth by its Audio Unit codes, CLAP ID and VST3 ID, and the VST3 ID is computed from the
  CLAP ID. Never change these or a parameter's ID after the first release. A new parameter needs a default that keeps the old sound, and
  [a place after the old ones](#a-parameters-place-in-the-list). `scripts/release/ids.py` compares every ID and each Audio Unit's order with the last
  release's. Test each release by opening a project saved with the previous one.
- **Between formats:** a project saved with the Audio Unit does not open with the VST3.

### A parameter's place in the list

Logic remembers which parameter an automation lane moves by its place in the Audio Unit's list, not by its ID: so say [JUCE's
documentation](https://github.com/juce-framework/JUCE/blob/8.0.0/modules/juce_audio_processors/processors/juce_AudioProcessorParameter.h) and [plug-in
makers](https://forum.juce.com/t/adding-parameters-post-launch-to-a-plugin/47502). We have not tried it ourselves.

clap-wrapper alone lists parameters by their number, which is made from the ID's letters, so a new one would land anywhere and shift what follows it. **A parameter
added after a release is therefore named in the plug-in's `ADDED`,** a list in the order they came. A synth's is that of the effects' parameters, `effects::ADDED`, until it has a new one of its own; then its own list has both. The list of an Audio Unit is then the old ones by
number and the added ones behind them, in the order they came. Our `nih_plug` tells clap-wrapper so through its extension `CLAP_PLUGIN_AUV2_PARAM_ORDERING`. `scripts/check.sh` compares every
Audio Unit with the last release's list, and `ids.py` does so again before a release.

## Automation

| Check | Mac | Windows |
|---|---|---|
| Unit tests, no GPL code, panel, clicks and pitch | `scripts/check.sh`, for every change, [on GitHub](../CONTRIBUTING.md#checked-by-github) | compiled only |
| Installer | `scripts/release/check-mac.sh` takes it apart and tests the files inside, without installing | `scripts/release/check-windows.sh` installs for one user, one synth alone, and for everyone, and uninstalls |
| Audio Unit | `auval` | none |
| VST3 | Steinberg's validator, [pluginval](https://github.com/Tracktion/pluginval) at its strictest level with panels | the same, on GitHub; not under Wine |
| CLAP | [clap-validator](https://github.com/free-audio/clap-validator) | the same |
| CLAP against VST3 | `scripts/formats.cpp`: listed as what it is, and the same samples | the same |
| Little stack | `scripts/release/small-stack.sh`: every format opens, plays and bounces on a thread with 512 kB, what macOS gives one (F-2024) | not checked |
| Panel | the app opens each one, on both processors | `scripts/winhost.c`, with and without OpenGL, and the app, with [Mesa](https://github.com/pal1000/mesa-dist-win) drawing where there is no graphics card |

`scripts/release/tools.sh` fetches all of these at fixed versions into one folder. pluginval is GPL; we run it and don't ship it.

**The Windows workflow** starts by hand only, can read the repository and nothing else, and names its actions by commit. A public repository pays nothing for it.

**Mac installers are made on the account holder's Mac,** so the keys never leave its keychain.

## Licences that ship with the synths

`THIRD-PARTY.txt` goes into both installers and behind About in the app. `scripts/release/licences.sh` makes it: [cargo-about](https://github.com/EmbarkStudios/cargo-about)
lists the crates, and `scripts/release/licences.txt` adds what it can't see: our fonts, the recorded drums, the VST notice, the C++ libraries in clap-wrapper and Rust's standard library. It stops at a
licence outside the allowed ones, and the Mac build stops if the list is old.

The builder's home folder doesn't appear in the files: the scripts map it to `/build`, and the Mac check searches for it.

## Costs and accounts

| Item | Price | Needed? |
|---|---|---|
| Apple Developer Program | [US$99 a year](https://developer.apple.com/programs/whats-included/) | already paid |
| GitHub Actions | nothing for a public repository | yes, for Windows builds |
| Windows certificate from Certum | €49 | to be bought: [why this one](#the-certificate-to-buy) |
| Inno Setup, validators, cargo-about, Mesa | free | yes |
| REAPER for testing | [60-day free trial](https://www.reaper.fm/download.php) | yes |
| Real x64 Windows PC | borrow one, or a tester's | before Windows is more than a beta |

Windows installers are built on GitHub because its runners cost nothing and a Windows PC of our own would need upkeep. Mac ones are built on the developer's Mac because signing happens there.

## Risks

| Risk | Effect | What to do |
|---|---|---|
| No OpenGL 3.2: VMs, remote desktops, bare drivers | no panel, only a message; the sound and the host's own controls work | see it once on real Windows |
| A runner is not a person's PC | faults with real sound, graphics drivers and keyboards stay hidden | test in the VM, then on a PC |
| The panel libraries see little Windows use in our versions | faults in scaling, keyboard or resizing | look for these on the test sheet |
| macOS blocks an installed synth or the app after all | visitors get stuck after installing | row 3 of the [try-out sheet](mac-test.md) |
| Apple's notary refuses something in a later version | that release waits | make a signed build well before the release; the script prints Apple's reasons |
| Certum declines, or stops sign-in by a calculated code | Windows stays unsigned, or someone types a code for each release | the install page explains the warning |
| An ID changes after release | saved projects lose the synth | `scripts/release/ids.py` in the Mac check |
| A parameter's range, options or curve change | saved projects or automation play something else | each plug-in's tests compare it with the last release's (`scripts/release/parameters.txt`) |
| A new parameter shifts the others | automation in Logic moves the wrong control | [the order](#a-parameters-place-in-the-list); the same check |

## What comes next

Sizes are relative to each other.

1. **Try 0.3.0 in Logic (S),** with the [try-out sheet](mac-test.md): only Bass-R81 and Wire-Om75 of 0.2.1 have been opened there, and no project was saved.
2. **Test on Windows (S)** in the VM, with the [test sheet](windows-test.md), then on a real x64 PC. The owner's word is needed before the VM is started.
3. **Sign on GitHub (M),** once the certificate is there: the plug-ins and the app, then the installer with its uninstaller. Unknown: how steady Certum's sign-in is there.
