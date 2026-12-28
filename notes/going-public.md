# Before the repository goes public

Checked 29 Dec 2026: every file on `main`, and everything in the history of `main` and the 16 other branches on GitHub. For the owner, who decides what is left,
and for whoever wonders later why something was kept. This is not legal advice.

**Nothing found has to be removed first.** No keys, passwords or paths of a private computer are in any version of any file, no GPL code is in the tree or its
history, and a fresh clone builds and plays. Six decisions are left.

## Decisions

| | Question | Recommended | If it is skipped |
|---|---|---|---|
| 1 | Publish with panels that look like the originals? | Yes, while it is free. Ask a lawyer before anything is sold | They are published as they are. The likely trouble is a maker's request to change or remove a panel; Roland is the likeliest |
| 2 | Keep the settings that come from printed sheets and one other person's patch? | Yes | They are published as they are |
| 3 | Leave the author's address on the commits? | Yes: the author's public repository gigsteady already has it | It is public with the first clone, for good |
| 4 | Leave the history as it is? | Yes | A full clone stays at about 300 MB. After publication a rewrite also breaks other people's clones |
| 5 | Delete the 15 merged branches on GitHub? | Yes. Not `proof/packaging`: it is not merged, and the installers need it | Visitors see 16 old branches. Nothing private is in them |
| 6 | Turn on GitHub's private vulnerability reporting once public? | Yes | Somebody who finds a hole can only report it in public |

### 1. Panels that look like the originals

Each panel has our name, but by the project's own rule it follows the original's arrangement, case, controls and style of lettering.
A maker can claim that look itself, apart from its name.

- **Roland has done so.** It [applied to protect the look of the TB-303 and the TR-808](https://cdm.link/2019/02/roland-303-808-trademarks/) in 2019 (European filings
  018016159 and 018016158). Whether they were granted could not be confirmed. They concern Bass-81 and Drum-80.
- **It has acted against software.** The iOS version of ReBirth, which imitated the TB-303, TR-808 and TR-909, [left the App Store in 2017 after a claim by Roland](https://en.wikipedia.org/wiki/ReBirth_RB-338).
- **Not checked:** the other makers' registrations.
- **If a maker objects:** each panel's look is a file of its own in `crates/synth-panel/src/draw/`, so one can change without touching the sound.

*For a lawyer:* were the two filings granted, and where? Does a free download count as use in trade? Does selling or a donation button change the answer?

### 2. Settings from other people

Digi-83 and Hybrid-87 have none of the originals' factory patches. These do hold a maker's published settings, typed in from manuals:

| Where | What | From |
|---|---|---|
| Quad-78, house bank | the original's ten presets | service notes and owner's manual |
| Twin-77, tone buttons | 22 tones | charts in the owner's manual |
| Poly-82, Time After Time Pad | patch 61 | owner's manual |
| Poly-82, two Last Christmas patches | patches 13 and 15, changed | owner's manual and an article |
| Poly-78, Let's Go Sync | sheet 3-2 | factory patch sheets |
| Mono-78, Steel Yard | the cables and three filter settings | [a repository without a licence](https://github.com/nbirnel/korg-ms-20-patches) |

Each file names its source. They are knob positions, with no code or sound in them. Mono-78's Clockwork Thrush takes only its idea from the same repository as Steel Yard. To be stricter, replace Steel Yard first, since a private person wrote it, and then Quad-78's
ten, since they are a complete set.

*For a lawyer:* is a list of knob positions protected, alone or as a set of ten or 22?

### 3. The author's address

All commits carry a personal email address.

| Option | What it does | What it breaks |
|---|---|---|
| Leave it | nothing changes | nothing |
| [GitHub's private address](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-email-preferences/setting-your-commit-email-address) from now on | new commits hide it | nothing, but the old commits still show it |
| Rewrite the history | hides it everywhere in this repository | the same as in decision 4 |

### 4. The size of the history

Measured on 29 Dec, on throwaway copies:

| | Git data |
|---|---|
| `git clone` | 305 MB, 37 s |
| `git clone --depth 1`, which the README gives | 96 MB, 15 s |
| `git clone` after removing the old WAV recordings from the history | 147 MB |

A rewrite saves about half. It gives nearly every commit a new number, so every branch and working copy in use would have to be moved over by hand, and commit numbers quoted in these notes would lead nowhere. If it is ever done, the
time is before publication, with no other work in progress.

### 6. A way to report a vulnerability

[Private vulnerability reporting](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/configuring-private-vulnerability-reporting-for-a-repository)
is a switch in a public repository's settings and needs no address. The parts that read what comes from outside are patch files, saved projects and the live-control socket. Once it is on, add a `SECURITY.md` that points to it.

## What was checked

| | Result | How |
|---|---|---|
| Secrets | none | gitleaks over all branches, and a search of every version of every file for keys, addresses and home folders |
| Names of people | the author, authors of the vendored code, and musicians and engineers quoted from published interviews | the same search, and reading the documents and commit messages |
| Pictures and sound files | nothing private in their metadata | every version read. `demo/app.png` named two connected instruments, both ordinary products; the new one names none, the old one stays in the history |
| Vendored code | MIT, ISC, Apache 2.0, and one header in the public domain. On `proof/packaging`, also Steinberg's SDK (MIT) | licence files; `scripts/check.sh` fails on linked GPL code |
| Copied code | none found | the history, for GPL notices; the comments and findings, for where each method comes from. A search can't prove that nobody ever copied a line |
| Fonts | all under the Open Font Licence, each with its text | `crates/synth-panel/fonts` |
| The voice in `demo/talk77-voice.wav` | may be published: H. G. Wells, The Time Machine, read by Cliff Stone for LibriVox | [the recording's page](https://archive.org/details/thetimemachineversion_7_2105_librivox) marks it as public domain |
| Recordings of the originals | none in the repository; they were measured outside it | list of every file there ever was |
| DX7 voices | Digi-83's 32 share at most 27 % of their settings with any of Yamaha's eight factory banks or the other 27 banks tried. Those factory voices share a median of 79 % with their nearest neighbour | comparison of the operators' settings, the algorithm and the feedback |
| D-50 patches and samples | no patch file or Roland sample in any version. Not compared with the factory bank, which we don't have | file list, the sources noted in each patch, `crates/synth-dsp/src/hybrid/sounds.rs` |
| Songs | no melody written out as notation or MIDI file; the patches say that their phrases and patterns are our own. Not compared with the songs by ear | patch files |
| Names | makers' names appear in descriptions only, never as a plug-in's name or on a panel | the plug-ins' code and pictures |
| Claims of accuracy | each manual of a synth or effect with an original says what was compared with one | all manuals and the README |
| Clean start | From a fresh clone, with no caches: the app builds in 81 s on an M5 Pro and gives out sound, measured and not heard; a plug-in then builds in 18 s and plays in the test host | [the README's steps](../README.md#build-and-hear-one). A Mac without Rust or the command line tools was not tried |

## What was fixed

- **Installing failed on a Mac that never had a plug-in,** because its folder doesn't exist yet. `scripts/bundle.sh` now makes it.
- **README:** the steps from nothing to a first sound, the independence notice at the top, a heading for how close the synths are, and where the vocoder's voice comes from.
- **Licence text** beside `vendor/nih_plug_egui`, which had none.
- **`demo/app.png`** taken again: it lacked two synths.
- **CONTRIBUTING:** what may be sent, and under which licence.
- References to private work in `vendor/` and one plan.

No issue templates: CONTRIBUTING says in three lines what a report needs. They can come when reports lack it.
