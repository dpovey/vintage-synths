# Building, packaging and installing the synths on Mac and Windows

Investigated 28 Dec 2026; prices and terms were read at their source that day. **Recommendation:** one installer per
system, holding every synth, the effect plug-ins and the standalone app, with a choice of which to install.

| | Mac | Windows |
|---|---|---|
| Formats | Audio Unit, VST3, CLAP, standalone app | VST3, CLAP, standalone app |
| Processor | one universal file: Apple silicon and Intel | x64 |
| System | macOS 15 and later; the files allow macOS 11 | Windows 11; the files allow Windows 10 |
| Installer | `.pkg`, signed with Developer ID and notarised | Inno Setup `.exe` |
| Installs for | everyone by default, or one user | everyone by default, or one user |
| Signing | the existing Apple membership | unsigned while testing; for the public, depends on whether the repo goes public ([options](#windows)) |

Every part of the route has been tried except Apple's signing and real Windows. All five synths build as VST3 and CLAP for
both systems, and the VST3s pass Steinberg's validator on a Mac. Before a Windows release:

- opening a panel **crashes the host on a machine without OpenGL 3.2**, and must not;
- the standalone app needs its panel on Windows;
- the build must use Microsoft's compiler, be tested on real Windows, and be signed.

The [flow diagram](packaging-flow.html) shows each step today against the proposal. The [Windows test
sheet](windows-test.md) is for whoever tries the first build.

## What the proofs showed

The Windows fixes are on main; the VST3 build, installers and test host are on the branch `proof/packaging`. Windows files were built on a Mac with
[llvm-mingw](https://github.com/mstorsjo/llvm-mingw) and run under Wine 11.23, which imitates Windows and is not Windows.

| Check | Mac | Windows files, under Wine |
|---|---|---|
| All five synths build | yes, Apple silicon and Intel | yes, after three small fixes |
| VST3: Steinberg's validator | 47 of 47, all five | not run |
| VST3: pluginval | passes at its strictest level (10), panels included | passes at level 5 without panels; with panels it timed out, cause unknown |
| CLAP: clap-validator, 44 tests | 5 fail for every synth | the same 5 fail |
| Plays a note, draws its panel, closes | yes (`scripts/check.sh`, with the VST3 part built in) | yes, all five, in a small test host |
| Panel without OpenGL 3.2, simulated | not applicable | **the host is aborted** (Mono-82) |
| Panel through Mesa's software OpenGL | not applicable | yes, all five |
| Installer | unsigned `.pkg`, 79 MB, without the app; contents inspected, not installed | unsigned `.exe`, about 5 MB, without the app; installed for one user and for everyone; uninstalled cleanly for one user, not tried for everyone |
| [Standalone app](app.md) | plays every synth with its panel, on Apple silicon (`scripts/check.sh`); not in the trial installer | an unfinished copy started and opened a sound device, without a panel; the finished one has only been through `cargo check` |

Chorus-82, the first effect plug-in, came after these proofs. It compiles for Windows; none of the other checks has been run on
it, and as a VST3 it must be listed as an effect, not an instrument.

The Intel half passed the same CLAP tests as the Apple silicon half, under Rosetta. No Intel Mac was used.

**The CLAP failures** are the same faults in every synth:

- Loading a project does not tell the host that the values changed (three tests), so a CLAP host may show old ones. The
  Audio Unit and VST3 wrappers read the values again themselves, so those formats are not affected.
- Corrupt saved data aborts the host. The likely cause, from reading nih-plug's code, is that it sets aside as much memory
  as the data asks for, without a limit.
- Some values read back in another form, such as "1.0 s" as "1000 ms". Harmless.

**What was Mac only in our code**

| Part | State on Windows | To do |
|---|---|---|
| Vendored window code (`nih_plug_egui`) | did not compile: a library was listed for Mac only | fixed on main |
| `vendor/clap-wrapper` | VST3 did not link: a system library was missing | fixed on main |
| `remote.rs` (live control) | uses a Unix socket and a Mac folder | off on Windows; a named pipe would restore it (S) |
| `scripts/synth` | the client of that socket | follows `remote.rs` |
| OpenGL set-up in `baseview` | compiles; aborts without OpenGL 3.2 | must fail politely before release (S to M) |
| `bank_build.rs` | works from a Mac; not run on Windows | check in the first Windows build |
| `bundle.sh`, `check.sh` | zsh and Mac tools | keep for Mac; the Windows build needs its own script |
| `auhost.m` | Audio Units only | the branch's `scripts/winhost.c` is a start for Windows |

A release should use Microsoft's compiler. Our Rust code passes `cargo check` for it, now part of
`scripts/check.sh`. The C++ wrapper has not been compiled with it, because Microsoft's headers were not installed.

## Formats

Logic, MainStage and GarageBand need the Audio Unit. VST3 reaches most of the rest on both systems. CLAP costs nothing
more, because the other formats are wrapped around it.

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

- show the VST Compatible logo on the website, documentation, packaging and About box;
- write "VST is a registered trademark of Steinberg Media Technologies GmbH.", with ® at first use;
- keep VST out of the company name, and don't coin words such as "VSTi".

## Mac

- **Intel:** include it. It built without changes and only makes the files larger. It has an end date: [macOS 26 is the
  last for Intel](https://developer.apple.com/documentation/macos-release-notes/macos-26_4-release-notes), and Rust already
  gives Intel Macs [its second level of support](https://doc.rust-lang.org/nightly/rustc/platform-support.html).
- **Oldest macOS:** the files are marked for macOS 11, the oldest Rust supports on Apple silicon. We have run only macOS
  27.2. Promise macOS 15, the oldest GitHub offers to test on.
- **Signing:** a Developer ID Application certificate signs the plug-ins and the app, and a Developer ID Installer
  certificate signs the `.pkg`. The signature is expected to show the member's legal name. Neither certificate is on the
  build Mac yet.
- **Why `.pkg`:** it puts plug-ins in the right folders, offers the choice of synths, and can be
  [notarised and stapled](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow). A
  `.dmg` or zip leaves people to copy files into hidden folders, and a zip can't be stapled.
- **Folders:** `/Library/Audio/Plug-Ins/Components`, `VST3` and `CLAP`, or the same under `~/Library`. The app goes in
  Applications.
- **App:** it plays sound and reads MIDI, and needs no microphone permission while it records nothing. It needs an icon
  (`.icns`). The hardened runtime that notarisation requires has not been tried with it.
- **Uninstalling:** a `.pkg` has no uninstaller. Ship a small script that removes our files and the installer's receipts.
- **Rescanning:** Logic checks a plug-in again when its version changes, and `bundle.sh` restarts Apple's plug-in registry. The
  installer should restart it too. Other hosts rescan at start or from their settings; none was tried.

**An unsigned build is blocked.** Our unsigned `.pkg` is rejected by Apple's own check (`spctl`). Since macOS 15
[Control-click no longer gets past this](https://developer.apple.com/news/?id=saqachfa): people must try once, then choose
[Open Anyway](https://support.apple.com/en-au/guide/mac-help/mh40617/mac) in System Settings and give a password. A host
loads a downloaded plug-in [only if it is
notarised](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) or approved by
hand.

### Steps only the Apple account holder can do

1. In Keychain Access, choose Certificate Assistant > Request a Certificate From a Certificate Authority, and save the request to disk.
2. As the account holder, on Apple's developer site under
   [Certificates](https://developer.apple.com/help/account/certificates/create-developer-id-certificates/), add a
   **Developer ID Application** certificate from that request. Repeat for **Developer ID Installer**. Double-click each
   download to install it.
3. In App Store Connect, under Users and Access > Integrations, [make a team
   key](https://developer.apple.com/help/app-store-connect/get-started/app-store-connect-api/) for notarisation. The key can
   be downloaded only once.
4. Store the key in the keychain with `xcrun notarytool store-credentials`. It asks for the values, so none is typed into a
   script.
5. Back up both certificates with their private keys in a password manager.

## Windows

- **Installer:** [Inno Setup](https://jrsoftware.org/isinfo.php). Its [licence](https://jrsoftware.org/files/is/license.txt)
  allows any use, and payment is [requested only of commercial users](https://jrsoftware.org/isorder.php). It handles the
  choice of synths, one user or everyone, and uninstalling. WiX makes MSI files, which suit company deployment, and now has a
  [maintenance fee](https://docs.firegiant.com/wix/osmf/) for some users. NSIS is free but needs more scripting.
- **Folders:** VST3 in [`C:\Program Files\Common
  Files\VST3`](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/Locations+Format/Plugin+Locations.html)
  and CLAP in [`C:\Program Files\Common Files\CLAP`](https://github.com/free-audio/clap/blob/main/include/clap/entry.h). For
  one user, both are under `%LOCALAPPDATA%\Programs\Common`.
- **Runtime libraries:** build with [Rust's static C runtime](https://doc.rust-lang.org/reference/linkage.html), so nothing
  extra is installed. Not tried: the proof files need two libraries from their own compiler.
- **App:** needs an `.ico` icon and a Start menu entry. Desktop programs ask no permission for sound or MIDI.
- **Without a signature:** SmartScreen shows "Windows protected your PC", and [every new version starts
  again](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation). Where [Smart App
  Control](https://learn.microsoft.com/en-us/windows/apps/develop/smart-app-control/overview) is on, unknown unsigned code is
  blocked, so the plug-ins probably won't load.
- **With a signature:** the warning names the signer, but stays until enough people have installed it. An expensive EV
  certificate no longer skips this.

| Signing option | Price | Open to us? | Signer shown |
|---|---|---|---|
| [SignPath Foundation](https://signpath.org/terms.html) | free | if the project is open source, already released, and built automatically from its repository | SignPath Foundation |
| [Certum Open Source, cloud](https://shop.certum.eu/open-source-code-signing-on-simplysign.html) | €49, probably for a year | if the project is open source; for a named individual; signing needs a code from a phone | "Open Source Developer" and the person's name |
| [Azure Artifact Signing](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart) | from [US$9.99 a month](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) | only as an Australian organisation; individuals must be in the US or Canada | the organisation |
| [SSL.com OV](https://www.ssl.com/products/software-integrity/code-signing/ov/) | US$129 a year, plus a key device or cloud signing | yes, open source or not; not checked whether an individual can buy this one | the certificate holder |

**Which to use.** If the repo goes public: release an unsigned beta there, which gives SignPath the released project it asks
for, then apply; use Certum if SignPath declines. If the repo stays private, both are out: use Artifact Signing if an
Australian organisation can hold it, or pay for a certificate such as SSL.com's.

### The virtual machine as the first Windows test

The VM available is Windows 11 on ARM, in UTM on an Apple silicon Mac. Its settings give it no 3D graphics and no sound
device. The x64 build should run there under Windows' own emulation: the app directly, and a plug-in inside an x64 host.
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

A real x64 PC is still needed before release.

## One installer, versions and saved projects

One installer per system means one thing to sign, notarise, test and download. Its cost is that a fix to one synth reissues
the set.

- **Versions:** one version for the set, from `Cargo.toml`, matching a git tag. Give each release a new middle number: 0.2.0,
  then 0.3.0. Keep the present rule, where every local install raises the last number, for development only: it counts
  separately on each Mac, so the same number can mean different files. By default Apple's installer skips a plug-in when a
  newer version is on disk, so a release numbered 0.1.1 would do nothing on a Mac with a local 0.1.7.
- **Two copies:** the installer for everyone and `bundle.sh` use different folders, so a developer's Mac can hold both.
  Remove the local copy before testing a release.
- **Updates:** run the new installer over the old. Don't build an updater yet; a "new version" notice in the app could come
  later.
- **Saved projects:** a host finds a synth by its Audio Unit codes, CLAP ID and VST3 ID, and the VST3 ID is computed from the
  CLAP ID. Never change these or a parameter's ID after the first release. New parameters are safe if their default keeps
  the old sound. Test each release by opening a project saved with the previous one.
- **Between formats:** a project saved with the Audio Unit does not open with the VST3.

## Automation

| Check | Mac | Windows |
|---|---|---|
| Unit tests, no GPL code | `scripts/check.sh` | the same tests through `cargo` |
| Audio Unit | `auval` and `auhost` | none |
| VST3 | Steinberg's validator, [pluginval](https://github.com/Tracktion/pluginval) | the same |
| CLAP | [clap-validator](https://github.com/free-audio/clap-validator) | the same |
| Panel, clicks and pitch | `auhost` | `winhost.c`, extended to match, with Mesa's software OpenGL |
| Installer | install on the runner, validate, remove | the same |

pluginval is GPL; we run it and don't ship it.

GitHub Actions has [runners for all of this](https://github.com/actions/runner-images). A private repo pays [US$0.062 a
minute for macOS and US$0.010 for Windows](https://docs.github.com/en/billing/reference/actions-runner-pricing), after
[US$12 a month included on the Free plan or US$18 on Pro](https://docs.github.com/en/billing/concepts/product-billing/github-actions).
At a guessed 15 minutes on each system, a run costs US$0.93 on macOS and US$0.15 on Windows, so Free covers about 11 full
runs a month. A public repo pays nothing. Run the full build for releases and by hand, not on every push.

**Signing secrets.** Sign and notarise the Mac installer on the account holder's Mac at first, so the keys never leave its keychain. If
signing moves to GitHub, repository secrets can hold them, but on a private repo the Free, Pro and Team plans [can't require
a person's approval](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments) before a
job uses them.

## Licences that ship with the synths

Put one `THIRD-PARTY.txt` in each installer and behind an About button in the app.
[cargo-about](https://github.com/EmbarkStudios/cargo-about) listed 115 crates for Mono-82 across both systems, all under
permissive licences, including the fonts inside egui. It missed these, which a short fixed list must add:

- our panel fonts: Michroma, Jost and Liberation Sans (OFL);
- C++ inside clap-wrapper: AudioUnitSDK (Apache-2.0), CLAP, clap-wrapper, filesystem, fmt and psl;
- Rust's standard library.

The build should fail when a crate has a licence outside the allowed list. Our builds also contained the builder's home
folder path, 355 times in Mono-82. The branch's `scripts/build-proof.sh` removes it (`--remap-path-prefix`).

## Costs and accounts

| Item | Price | Needed? |
|---|---|---|
| Apple Developer Program | [US$99 a year](https://developer.apple.com/programs/whats-included/) | already paid |
| GitHub Actions | nothing within the allowance above | yes, for Windows builds |
| Windows signing | free to about €49 a year if open source, otherwise from about US$120 a year | before a public release |
| Inno Setup, validators, cargo-about, Mesa | free | yes |
| REAPER for testing | [60-day free trial](https://www.reaper.fm/download.php) | yes |
| Real x64 Windows PC | borrow one, or a tester's | before a public release |

Is paying for a service cheaper than doing it ourselves? Break-even is the developer minutes a month it must save, at A$2 a
minute. Exchange rates are assumed: US$1 is A$1.50, €1 is A$1.75.

| Choice | Cost gap a month | Break-even | Verdict |
|---|---|---|---|
| Windows builds on GitHub, or on our own PC; 30 runs a month | A$0, inside the allowance | 0 minutes | GitHub: any upkeep of a PC costs more |
| Mac builds on GitHub too, or on the developer's Mac; 30 runs a month | A$31 | 15 minutes | the developer's Mac for now, since signing happens there |
| Artifact Signing, or Certum with a code typed for each release | A$8 | 4 minutes | Artifact Signing, but only if an organisation can hold it |

## Risks

| Risk | Effect | What to do |
|---|---|---|
| No OpenGL 3.2: VMs, remote desktops, bare drivers | the host crashes and may lose work | fix before anyone outside tests |
| Corrupt saved data aborts the host | a damaged project crashes the host | limit the size in nih-plug, which needs a vendored copy or a fix upstream |
| Wine hid a Windows fault | rework after the first real test | test in the VM early, then on a PC |
| The panel libraries see little Windows use in our versions | faults in scaling, keyboard or resizing | look for these on the test sheet |
| An ID changes after release | saved projects lose the synth | a check that compares IDs with the last release |

## Plan

Sizes are relative to each other.

1. **Make a missing OpenGL safe (S to M).** The change is in `baseview`, which we don't yet vendor.
2. **Finish the app's panel on Windows (S to M).** Its Windows part, in `app/src/embed.rs`, is an empty stand-in.
3. **Mac release script (M).** Universal build, the VST3 part from the branch, all formats, app, licence list, `.pkg`, signing, notarising. Unknown: the app
   under the hardened runtime. Needs the two certificates.
4. **Windows build with Microsoft's compiler on GitHub (M).** Static runtime, installer, validators. Unknown: the C++ wrapper
   under that compiler. Needs approval to add a workflow.
5. **Test in the VM (S),** with the [test sheet](windows-test.md), then on a real x64 PC.
6. **Fix the CLAP failures (S to M).** Needs a change in nih-plug.
7. **Windows signing (S)** once the choice is made, then the first public release.

Steps 1 and 2 come first. Step 3 doesn't depend on them.

## Decisions for the owner

1. **Will the repo go public?** It opens the cheap Windows signing and makes GitHub's runners free.
2. **If not, is there an Australian organisation that could hold the signing account?** Otherwise a paid certificate is needed.
3. **May we add a GitHub workflow?** It is how the plan gets Microsoft's compiler without our own Windows PC.
4. **Is your legal name on the Mac signature acceptable?** An individual membership is expected to show it.
