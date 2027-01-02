# One-button releases: the plan

For whoever builds or approves this. Written 31 Dec 2026. Built so far: the installers without CLAP, the two small ones for the Mac, and the tests on each push. Until the rest is, [making a release](releasing.md) holds.

**The result:** GitHub makes a signed build of all three installers (Mac with Apple silicon, Mac with Intel, Windows) each night that `main` has changed, or when asked. You download it, try it, and press **Publish release**. Those very files go out, and the website follows by itself.

**[The flow, step by step](one-button-release-flow.html)** (download it and open it in a browser; select a box for today and the plan side by side).

Three pieces, each useful without the next:

| Piece | What you get | Size | Main unknown |
|---|---|---|---|
| 1. Two small Mac installers, one for each processor, without CLAP | 17 or 20 MB in place of 399 MB | M | none left: Apple's notary accepts them |
| 2. Every push is tested and built for both systems | faults on either system show the same day | M | none left for the tests: GitHub's Macs run all of the Mac check. The installers are still to be added |
| 3. The signed build and the button | releases without the 11 manual steps | L | signing on GitHub |

## Why the Mac installer is so big

Measured on the published 0.3.0 installers: 399 MB for the Mac, 23 MB for Windows (F-618).

- **Each plug-in is in it six times:** as Audio Unit, VST3 and CLAP, each for Apple silicon and Intel.
- **Every copy is compressed by itself.** Most of a plug-in is code that all 30 share: the smallest effect is 13.4 MB, the largest synths about 15 MB. The installer has a separate part for each plug-in and format, so nothing shared is ever saved.
- Windows has one processor, stores one file for both of its formats, and compresses everything together.

| Mac installer | Download | Installed |
|---|---|---|
| 0.3.0 | 399 MB | 1,359 MB |
| Without CLAP, otherwise the same | about 271 MB | 921 MB |
| Without CLAP, compressed together | about 33 MB | 921 MB |
| **The same, for Apple silicon only** | **17 MB** | 450 MB |
| **The same, for Intel only** | **20 MB** | 477 MB |

The last two are the finished installers, signed and approved by Apple, with one effect more than 0.3.0 (F-638). A plug-in's Audio Unit and VST3 are nearly the same file, so they stand side by side in the archive.

**How:** each installer carries one such archive. A script in it unpacks only the plug-ins and formats that were ticked: each tick installs an empty marker that the script reads. That changes four things:

- Apple asks for [two rounds of notarisation](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) from custom installers. We do the same: first the plug-ins and the app, then the installer.
- macOS no longer knows which files belong to us, so the script writes a list, `Installed.txt`, and `Uninstall.command` reads that.
- The script must leave the old version in place if unpacking fails, and work for one user as well as for everyone.
- It clears macOS's records of the older installers' files, so that an old uninstaller's list doesn't count twice.

One plug-in file holding all synths would shrink the installed size too, but is a much larger change (L).

## Apple silicon and Intel apart

Decided on 31 Dec 2026: an installer for each, and no date on which Intel ends. The download counts say when to talk about it.

- **The page has two Mac buttons,** Apple silicon first. It can't choose for the visitor, since Safari doesn't say which processor a Mac has. A line beside them says where to look: Apple menu, About This Mac, then "Chip" (Apple silicon) or "Processor" (Intel).
- **The wrong one says so.** The Apple silicon installer refuses an Intel Mac. The Intel one warns on Apple silicon but goes on, for those who run their music program under Rosetta.
- **Both put their files where 0.3.0 did,** so each replaces 0.3.0 and the other one.
- **Someone who moves to a new Mac** with Apple's Migration Assistant brings the Intel files along, which don't load there without Rosetta. The release notes say to install again.

### Testing the Intel one

GitHub's Intel Macs have installed it, removed it and opened one synth in Apple's validator (F-639). Every plug-in's full checks still ran under Rosetta only. macOS 27 is [the last with all of Rosetta](https://developer.apple.com/news/?id=w5ngl9k2).

| When | Where the Intel installer is checked |
|---|---|
| Until GitHub retires its Intel Macs, in [the second half of 2027](https://github.blog/changelog/2025-09-19-github-actions-macos-13-runner-image-is-closing-down/) | there, on `macos-15-intel`, by [the Mac installers workflow](../.github/workflows/mac-installers.yml); the full checks are still to be moved there |
| After that | under Rosetta, on a Mac that stays on macOS 27, or on an old Intel Mac |
| With neither | nowhere: it still comes out, and the page says that it is untested |

### Reading the counts

GitHub counts the downloads of each file. The draft of a release lists those of the release before it, by installer.

- **Ours must stay out of them.** Each build of the website downloads the release's files to compare their checksums. GitHub gives each file's SHA-256 without a download, so the website compares that instead. The one real download after the button stays: it is one for each file.
- **They count downloads, not people,** and some take the wrong file.
- **They are small so far:** 11 to 19 for each file, ours included.

**Dean decides when Intel ends,** with the counts to hand and no fixed rule. It ends by itself only if Apple's or Rust's tools can no longer build it.

## CLAP goes

Decided on 31 Dec 2026, and done in the scripts. The next release is the first without it.

No program in [our table](packaging.md#formats) needs it: Bitwig, REAPER and FL Studio take VST3 as well.

- **Who loses something:** anyone who saved a project with a CLAP version. The project won't find its synth, and settings don't move to the VST3 by themselves. The release notes say so, since nothing carries them over.
- **The installers remove the CLAP files that ours put there,** by their exact names. Otherwise an old version stays in the program's list.
- **It stays inside.** The Audio Unit and VST3 are wrapped around it, and the VST3's ID is calculated from the CLAP's. Those IDs never change. Several checks load the CLAP; they go on building it, and it isn't shipped.
- The README and the website go on naming it until that release, because 0.3.0 has it.

## What happens on each push

Tests, which run now, then all three installers unsigned, which are still to be built. All on GitHub's computers. This costs nothing: the repository is public, so [its minutes are free](https://docs.github.com/en/actions/concepts/billing-and-usage).

- **On `main` one run at a time.** While it goes, only the newest push waits; those between are skipped. `main` got about 147 changes in three days, so a run for each would never catch up, and stopping a run at each push would mean that none finishes.
- **On a pull request** the same tests run on the branch as it would be merged, and a new push stops the older run. [How a branch is checked and merged](../CONTRIBUTING.md#checked-by-github).
- A change to documents only checks the documents.
- These runs have no access to the signing keys. Pull requests from others neither.

[The workflow](../.github/workflows/tests.yml) splits `scripts/check.sh` into parts that run side by side:

| Part | Checks | Computer |
|---|---|---|
| `documents` | documents, the website's sources, the tools' own tests | Linux |
| `tests-1` to `tests-3` | the crates' tests | Linux, ARM: the processor of our Mac |
| `tests-dsp-1` to `-3` | those of `synth-dsp`, which are as long as all the others; each has a third of them | Linux, ARM |
| `tests-x64`, `tests-x64-dsp-1` to `-4` | again those of the crates that use the circuits' solver, which adds differently for Intel and Windows | Linux, x64 |
| `windows` | everything compiles for Windows; no GPL code | Linux |
| `fxmatch` | the tool that compares effects with their circuits | Linux |
| `learn-NAME`, one for each article | its drawings, figures, and the solver against ngspice. The TR-808's figures have three parts of their own | Linux, ARM |
| `mac-1`, `mac-2` | the plug-ins: built and handed over, then their panels, their sound, CLAP against VST3 | Mac |
| `mac-tests` | the crates whose tests need a Mac | Mac |
| `app` | the app and every synth's panel in it | Mac |
| `app-then` | some of the plug-ins' own checks, with the plug-ins that `mac-1` and `mac-2` have built | the same Mac, when `app` is done |
| `numbers` | every number in the articles, and the guide | Mac. One for this and `together`: GitHub gives us five at a time |
| `together` | all plug-ins in one process, the order of their parameters, and some of the plug-ins' own checks. It waits until the others have built the plug-ins, not until they have checked them | the same Mac |

### What GitHub can't check

Nothing in `scripts/check.sh` needs our Mac any more: `scripts/check.sh --mac` says so, and would run what does. What was never in that script stays on a Mac with a person at it.

| | Apple silicon | Intel |
|---|---|---|
| The plug-ins' own checks, the app, the crates that need a Mac | on each run | when asked: start the workflow with "The Mac parts on Macs with Intel" |
| The crates' tests | on each run | on each run for those with the circuits' solver, on Linux. The others' not at all; the Mac-only ones when asked |
| A sound made within 60 ms of processor time | on each run | no: those Macs are too slow for the limit |
| The articles' numbers, to the last digit | on each run | no: some of three articles' come out different. Nothing of them is in a plug-in |
| The guide's pages | on each run | no: they are in the same part as the numbers |
| How a panel looks with a graphics processor | no: GitHub's Macs have none, so Apple's software draws | no, for the same reason |
| Logic and MainStage: loading, automation, an old project | no: they aren't there | no |
| Real MIDI keyboards and controllers, sound devices, how it sounds | no | no |
| Installing and removing, and Apple's `auval` on one synth | [the Mac installers workflow](../.github/workflows/mac-installers.yml), started by hand | the same |

## The build you try

It starts each night if `main` has changed and its last tests passed, or by hand under Actions. Every push would be too often: Apple allows [75 notarisations a day](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow), and each build needs three: one for the plug-ins of both processors, and one for each Mac installer.

1. **It gets a number of its own.** The builds are 0.4.1, 0.4.2 and so on: one more than the highest draft or release with the same middle number. Logic and MainStage remember a plug-in by its version, so two different builds must never share one.
   If you publish the third, the release is 0.4.3: gaps are harmless. Numbers from 100 up stay for local installs, so the build stops at 99.
   A script sets the number in the build's own copy of `Cargo.toml` and `Cargo.lock`. The source at the tag goes on saying 0.4.0, and the script makes the same build from it.
2. **It is built** on a Mac and a Windows computer, from the same commit.
3. **A separate job signs and notarises the two for the Mac.** It compiles nothing and runs no library's code. Another job signs for Windows: it is built, and waits for [the certificate](packaging.md#the-certificate-to-buy).
4. **The finished files are checked,** in jobs without the keys, since signing changes them. Each Mac installer is checked on a Mac with its own processor. `ids.py` fails if a saved project would lose its synth. `same_sound.py` compares each patch with the last release's published Audio Units, played on the same computer.
   A different sound doesn't stop the build; the patches that changed are listed in the draft.
5. **The three files go into a draft release,** with the notes, the checksums, the list of changed sounds and the last release's download counts. [Only people who can push](https://docs.github.com/en/rest/releases/releases) see drafts in the list. The newest three stay, so the one you are trying doesn't vanish overnight.

The notes are `notes/release-0.4.md`, one file for each middle number. Whoever adds something that players notice adds its line in the same change, so they are ready when you are. The version, file names and checksums in it are blanks, filled in for the draft and for the website. (`site/build.py` now wants a file for the exact version, with the file names in it.)

The README may not say that something is "newer than the installers", as it does of Phase-Se68 now: the build fails on that, since nobody would correct it after the button.

**Before you try one,** remove the plug-ins that `scripts/bundle.sh` has put on that Mac. Otherwise Logic may open those.

## The button

On the draft's page: Edit, then **Publish release**. It is GitHub's own button, so there is nothing of ours to break, and nothing is built again. GitHub adds the tag, on the commit that was built.

That starts the last workflow, which:

1. stops if the version is lower than the one on the website, and deletes the other drafts, so that nobody can publish an older one later;
2. downloads the three files as a visitor would and compares their checksums;
3. commits to `main`: the version in the README and `site/site.json`, the new `ids.txt`, `0.5.0` in `Cargo.toml` and `Cargo.lock`, and an empty `notes/release-0.5.md`;
4. builds the website **from the released commit**, with the new version filled in, so that work merged since then waits for its own release.

It runs on `main` and is told the tag. GitHub lets only `main` publish our website, and a repaired workflow can then be run again for the same release. If a step fails, the release is still out and the website still offers the last one.

**`website.yml` changes with it:** it always builds from the released tag. Today it builds whatever is on `main`, so even going back to an old version by hand would publish new work.

**When a release turns out bad:** put the last version back in `site.json`, which rebuilds the website from that tag. Then fix the fault on `main` and publish the next build. That build has everything merged since, so "only the last number rises for a repair" no longer holds.

## Where the signing keys live

Decided on 31 Dec 2026: on GitHub, as a second pair. They are needed at step 5.

| | On GitHub (chosen) | On the Mac, as now |
|---|---|---|
| Builds at night, with the Mac asleep | yes | no |
| Who can sign | anyone who can push to `main` | anyone at the Mac |
| If the keys leak | revoke them: installers signed with them stop installing | the same |
| Work for each build | none | someone runs a script that fetches the build, signs it and makes the draft |

If on GitHub:

- **Give it a pair of certificates of its own.** Revoking those leaves everything signed on the Mac working.
- **It needs a notary key as well,** also its own. If that leaks, revoke it in App Store Connect; released installers don't depend on it.
- Keep them in a GitHub environment that [only `main` can use](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments), and only the signing job names it. The Windows secret has another, so neither job can reach the other's keys.
- The Windows job also installs Certum's program, whose checksum is fixed.
- The Mac job uses GitHub's own actions only, fixed to exact versions, and [a temporary keychain](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications).

GitHub could also start jobs on our own Mac, but advises that this ["should almost never be used for public repositories"](https://docs.github.com/en/actions/reference/security/secure-use).

## Order of work

Each step ends with its check, and the next waits for it.

| | Step | Size | Done when |
|---|---|---|---|
| 1 | Done. Try the archive with Apple: 0.3.0's files in a new installer, notarised, not published | S | Apple accepts it, its log names the plug-ins or we know why not, each plug-in carries its own notarisation, and it installs from a download without a warning |
| 2 | Built and tested, except that an old project is still to be opened in Logic. The two small installers, without CLAP; the uninstaller, the checks, the notes and the page's two buttons with them; the website compares checksums without a download | M | each under 25 MB; `check-mac.sh` passes for both; installed over 0.3.0, no CLAP is left and an old project opens; the uninstaller leaves nothing; the wrong installer refuses or warns; a build of the website leaves the counts as they were |
| 3 | The same for Windows: no CLAP. Done | S | `check-windows.sh` passes, over an older CLAP too |
| 4 | The tests are done. Still to come: all unsigned installers on each push, the Intel one checked on `macos-15-intel` | M | a fault put in on purpose turns the run red; the Mac checks that can't run on GitHub are listed, for each processor |
| 5 | Numbers, notes for each middle number, signing, the draft | M | a downloaded draft passes `check-mac.sh`, and its number is right in Logic |
| 6 | What follows the button | M | a run that publishes nothing shows the right website and the right commit, with newer work on `main` left out; an older draft is refused |
| 7 | The first release with it | S | you try, press, and nobody does anything else |

Steps 1 to 3 don't need the others: the next release can be small even if it is still made by hand.

## What could go wrong

- **GitHub's Macs have no Logic, no graphics processor and no ears.** [What that leaves for our Mac](#what-github-cant-check) stays a step before you press.
- **A Mac build takes longer there.** On ours both installers take about 7 minutes with Apple's answers. On theirs one takes 7 to 10 minutes without signing.
- **GitHub may refuse the draft.** Its own key [can't make a release](https://docs.github.com/en/rest/releases/releases) on a commit that changes a workflow. Step 5 tries that case. If it is refused, the build waits for the next commit.
- **Apple doesn't look into the archive.** Its log of our installer names only the installer itself (F-638). That is why the plug-ins are notarised first, in a ZIP, where it names each one.
- **Only you hear it.** The checks compare sound with the last release; none says whether it is good. [The Mac sheet](mac-test.md) stays what you follow when you try a build.

## To decide

Nothing now: steps 1 and 2 were approved on 31 Dec 2026.

Before step 5, the Apple account's holder makes the second pair of certificates and a notary key: [steps 1 to 7](releasing.md#once-the-mac-certificates) again. They then go into GitHub's settings.

The Windows certificate was bought from [Certum](packaging.md#the-certificate-to-buy) on 31 Dec 2026 and isn't issued yet. Its sign-in secret [goes into GitHub's settings](releasing.md#once-a-year-the-windows-certificate) too, in an environment of its own.
