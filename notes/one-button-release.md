# One-button releases: the plan

For whoever builds or approves this. Written 31 Dec 2026. Built so far: the installers without CLAP. Until the rest is, [making a release](releasing.md) holds.

**The result:** GitHub makes a signed build of both installers each night that `main` has changed, or when asked. You download it, try it, and press **Publish release**. Those very files go out, and the website follows by itself.

**[The flow, step by step](one-button-release-flow.html)** (download it and open it in a browser; select a box for today and the plan side by side).

Three pieces, each useful without the next:

| Piece | What you get | Size | Main unknown |
|---|---|---|---|
| 1. A small Mac installer, without CLAP | about 33 MB in place of 399 MB | M | whether Apple's notary accepts it |
| 2. Every push is tested and built for both systems | faults on either system show the same day | M | how much of the Mac check runs on GitHub's Macs |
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
| **Without CLAP, compressed together** | **about 33 MB** | 921 MB |

The 33 MB is measured: the signed app, Audio Units and VST3s of 0.3.0 in one `tar.xz`. It unpacks in 3 seconds, and the signature still verifies. The installer's own text and pictures come on top.

**How:** the installer carries that one archive. A script in it unpacks only the plug-ins and formats that were ticked: each tick installs an empty marker that the script reads. That changes four things:

- Apple asks for [two rounds of notarisation](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) from custom installers. We do the same: first the plug-ins and the app, then the installer.
- macOS no longer knows which files belong to us, so the script writes a list, and `Uninstall.command` and `check-mac.sh` read that.
- The script must leave the old version in place if unpacking fails, and work for one user as well as for everyone.
- It clears macOS's records of the older installers' files, so that an old uninstaller's list doesn't count twice.

**If Apple refuses it,** separate installers for Apple silicon and Intel halve the download, at the price of a question that visitors must answer. One plug-in file holding all synths would shrink the installed size too, but is a much larger change (L).

## CLAP goes

Decided on 31 Dec 2026, and done in the scripts. The next release is the first without it.

No program in [our table](packaging.md#formats) needs it: Bitwig, REAPER and FL Studio take VST3 as well.

- **Who loses something:** anyone who saved a project with a CLAP version. The project won't find its synth, and settings don't move to the VST3 by themselves. The release notes say so, since nothing carries them over.
- **The installers remove the CLAP files that ours put there,** by their exact names. Otherwise an old version stays in the program's list.
- **It stays inside.** The Audio Unit and VST3 are wrapped around it, and the VST3's ID is calculated from the CLAP's. Those IDs never change. Several checks load the CLAP; they go on building it, and it isn't shipped.
- The README and the website go on naming it until that release, because 0.3.0 has it.

## What happens on each push

Tests, then both installers unsigned, on GitHub's computers. This costs nothing: the repository is public, so [its minutes are free](https://docs.github.com/en/actions/concepts/billing-and-usage).

- One run at a time. While it goes, only the newest push waits; those between are skipped. `main` got about 147 changes in three days, so a run for each would never catch up, and stopping a run at each push would mean that none finishes.
- A change to documents only checks the documents.
- These runs have no access to the signing keys. Pull requests from others neither.

## The build you try

It starts each night if `main` has changed and its last tests passed, or by hand under Actions. Every push would be too often: Apple allows [75 notarisations a day](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow), and each build needs two.

1. **It gets a number of its own.** The builds are 0.4.1, 0.4.2 and so on: one more than the highest draft or release with the same middle number. Logic and MainStage remember a plug-in by its version, so two different builds must never share one.
   If you publish the third, the release is 0.4.3: gaps are harmless. Numbers from 100 up stay for local installs, so the build stops at 99.
   A script sets the number in the build's own copy of `Cargo.toml` and `Cargo.lock`. The source at the tag goes on saying 0.4.0, and the script makes the same build from it.
2. **It is built** on a Mac and a Windows computer, from the same commit.
3. **A separate job signs and notarises the Mac one.** It compiles nothing and runs no library's code. Windows stays unsigned until SignPath has accepted us.
4. **The finished files are checked,** in a job without the keys, since signing changes them. `ids.py` fails if a saved project would lose its synth. `same_sound.py` compares each patch with the last release's published Audio Units, played on the same computer.
   A different sound doesn't stop the build; the patches that changed are listed in the draft.
5. **Both files go into a draft release,** with the notes, the checksums and the list of changed sounds. [Only people who can push](https://docs.github.com/en/rest/releases/releases) see drafts in the list. The newest three stay, so the one you are trying doesn't vanish overnight.

The notes are `notes/release-0.4.md`, one file for each middle number. Whoever adds something that players notice adds its line in the same change, so they are ready when you are. The version, file names and checksums in it are blanks, filled in for the draft and for the website. (`site/build.py` now wants a file for the exact version, with the file names in it.)

The README may not say that something is "newer than the installers", as it does of Phase-Se68 now: the build fails on that, since nobody would correct it after the button.

**Before you try one,** remove the plug-ins that `scripts/bundle.sh` has put on that Mac. Otherwise Logic may open those.

## The button

On the draft's page: Edit, then **Publish release**. It is GitHub's own button, so there is nothing of ours to break, and nothing is built again. GitHub adds the tag, on the commit that was built.

That starts the last workflow, which:

1. stops if the version is lower than the one on the website, and deletes the other drafts, so that nobody can publish an older one later;
2. downloads both files as a visitor would and compares their checksums;
3. commits to `main`: the version in the README and `site/site.json`, the new `ids.txt`, `0.5.0` in `Cargo.toml` and `Cargo.lock`, and an empty `notes/release-0.5.md`;
4. builds the website **from the released commit**, with the new version filled in, so that work merged since then waits for its own release.

It runs on `main` and is told the tag. GitHub lets only `main` publish our website, and a repaired workflow can then be run again for the same release. If a step fails, the release is still out and the website still offers the last one.

**`website.yml` changes with it:** it always builds from the released tag. Today it builds whatever is on `main`, so even going back to an old version by hand would publish new work.

**When a release turns out bad:** put the last version back in `site.json`, which rebuilds the website from that tag. Then fix the fault on `main` and publish the next build. That build has everything merged since, so "only the last number rises for a repair" no longer holds.

**Later, one more press:** SignPath wants [each release approved by hand](https://signpath.org/terms.html). It comes before you try the build, since signing changes the file.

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
- Keep them in a GitHub environment that [only `main` can use](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments), and only the signing job names it.
- That job uses GitHub's own actions only, fixed to exact versions, and [a temporary keychain](https://docs.github.com/en/actions/how-tos/deploy/deploy-to-third-party-platforms/sign-xcode-applications).

GitHub could also start jobs on our own Mac, but advises that this ["should almost never be used for public repositories"](https://docs.github.com/en/actions/reference/security/secure-use).

## Order of work

Each step ends with its check, and the next waits for it.

| | Step | Size | Done when |
|---|---|---|---|
| 1 | Try the archive with Apple: 0.3.0's files in a new installer, notarised, not published | S | Apple accepts it, its log names the plug-ins or we know why not, each plug-in carries its own notarisation, and it installs from a download without a warning |
| 2 | The small installer, without CLAP; the uninstaller and the checks with it | M | under 40 MB; `check-mac.sh` passes; installed over 0.3.0, no CLAP is left and an old project opens; the uninstaller leaves nothing |
| 3 | The same for Windows: no CLAP. Done | S | `check-windows.sh` passes, over an older CLAP too |
| 4 | Tests and both unsigned installers on each push | M | a fault put in on purpose turns the run red; the Mac checks that can't run on GitHub are listed |
| 5 | Numbers, notes for each middle number, signing, the draft | M | a downloaded draft passes `check-mac.sh`, and its number is right in Logic |
| 6 | What follows the button | M | a run that publishes nothing shows the right website and the right commit, with newer work on `main` left out; an older draft is refused |
| 7 | The first release with it | S | you try, press, and nobody does anything else |

Steps 1 to 3 don't need the others: the next release can be small even if it is still made by hand.

## What could go wrong

- **GitHub's Macs may not do every check.** They have no Logic, and the tests with windows, Apple's `auval` and the Intel half haven't been tried there. What fails there stays a step on the Mac before you press.
- **A Mac build takes longer there.** On ours it is about 5 minutes and as much again for Apple. On theirs it hasn't been measured.
- **GitHub may refuse the draft.** Its own key [can't make a release](https://docs.github.com/en/rest/releases/releases) on a commit that changes a workflow. Step 5 tries that case. If it is refused, the build waits for the next commit.
- **Acceptance may prove little.** Apple names disk images, installers and ZIPs as what it reads, not `tar.xz`. It may accept the installer without having looked into the archive. That is why the plug-ins are notarised first.
- **Only you hear it.** The checks compare sound with the last release; none says whether it is good. [The Mac sheet](mac-test.md) stays what you follow when you try a build.

## To decide

**Start with the rest of the small installer (steps 1 and 2)?** Recommended: it helps every visitor at once.

Before step 5, the Apple account's holder makes the second pair of certificates and a notary key: [steps 1 to 7](releasing.md#once-the-mac-certificates) again. They then go into GitHub's settings.
