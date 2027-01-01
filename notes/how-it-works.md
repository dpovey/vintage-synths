# How each synth works: the articles

One article for each original that a synth here is based on: how its circuits work, what makes it special, its history, with sources. The trial is the
TB-303, in [`learn/bassr81`](../learn/bassr81/article.html); the second is the TR-808, in [`learn/drumr80`](../learn/drumr80/article.html); the third is the MS-20, in [`learn/monok78`](../learn/monok78/article.html); the fourth is the Solina, in [`learn/stringa74`](../learn/stringa74/article.html); the fifth is the KR-55, in [`learn/drumk79`](../learn/drumk79/article.html); the sixth is the VCS3 with the Synthi A, in [`learn/gride71`](../learn/gride71/article.html); the seventh is the Synthi 100, in [`learn/deske71`](../learn/deske71/article.html). `node learn/build.mjs bassr81` makes the page, and the checks take the same name. The steps as a diagram:
[how-it-works-flow.html](how-it-works-flow.html) (download it and open it in a browser).

A tutorial that teaches a beginner to read these drawings, “How to make music with circuits”, is in `learn/guide`; its plan is [tutorial.md](tutorial.md).

## What an article has

| Part | Rule |
|---|---|
| Lead, facts, contents | as an encyclopedia has them; the article is about the original, not the plug-in |
| What makes it special | three or four things, each linked to the circuit that does it |
| Circuits | our own drawing of the service manual's, one for each block. Touch a part to read what it does and change it; touch a wire to see its voltage |
| Hear the drawings | a phrase calculated from the drawings, with the reader's changes |
| History | only what a source that we opened says. Quotes are short and exact. Papers from the time and people who were there come before later articles; Wikipedia only where nothing better was found |
| Well-known songs | three to six records with the machine, each named by a source we opened: the people who made it first, lists on websites last. Songs that are often named without evidence, or with evidence against, are said to be so. The titles link to an upload by the artist or label. A short sample of each, played on our plug-in, is to follow |
| Where the sources disagree | what each says, what we took, what decided it, and whether it is settled or open |
| How ours differs, how it was checked | including what was not checked |
| References | numbered, by first use, with the page where one is needed |

No scans, pictures or passages from a manual: facts and our own drawings only.

## What keeps it true

- **The plug-in's circuit.** Parts, values and connections are written once, in [`circuits`](../circuits/README.md). The plug-in's sound is made from that list, and `learn/checks/parts.mjs` holds the drawing to it. Circuits from before this rule are in [its to-do list](../circuits/to-do.txt); write the list first for a new one.
- **The drawing is the netlist.** Connections follow from where wires touch, so what is seen is what is calculated. `learn/checks/faults.mjs` finds loose ends, shorts and words on top of each other.
- **Two simulators.** The page's own solver is compared with ngspice (`learn/checks/against_ngspice.mjs`), and the TR-808's drums at the page's own steps with finer ones.
- **The manual's test points.** The manual says what a technician should measure. The drawing must give that. A figure that a trimmer sets proves nothing.
- **Calculated numbers aren't typed.** `claims.mjs` works them out, and the build puts them in the text. The build stops if a drawing, the solver or a figure has changed since. `scripts/check.sh` runs all of `learn/checks`.
- **The build fails** on a reference that isn't defined or isn't used, and on a link that goes nowhere.
- **A second reader** compares each drawing with the scan, and each sentence with its source.

The trial shows why the test points and the second reader matter. The print has two resistors at a tenth of what its own test point needs. The second reader found an amplifier's inputs the wrong way round and about twenty sentences to correct, some credited to the wrong source. In the TR-808 it found two wrong connections among 629 parts, one of which no simulator could show, and about forty sentences and notes to correct. In the KR-55 it found two resistors missing among 417 parts and about twenty sentences and notes to correct.

## Risks

- **No originals to measure.** Transistor values are typical ones, and some verdicts hang on them. The article says which.
- **Scans that can't be read.** Then a value is decided by elimination or by a test point, and marked.
- **Sources that vanish.** We keep a copy for checking, outside the repository.
- **Articles that go out of step** when a finding changes. Calculated numbers can't; sentences can, so a finding that changes one names it under "Affects".

## Three kinds of synth

The names are our plug-ins'; [names.md](names.md) has the originals.

| Kind | What the circuit part shows | Which |
|---|---|---|
| **Drawn** | every block that makes the sound, from its parts | Bass-R81, Drum-R80, Mono-K78, String-A74, Drum-K79, Grid-E71 and Desk-E71 (done), Mono-M70, Mono-Ob74, Organ-H55, Organ-Vo66, Phase-Se68, Phase-Cm74, Chorus-R82 |
| **Chips in the middle** | one voice from its parts; a filter or oscillator chip is drawn from its data sheet, or as what is published of it, and marked so | Duo-A78, Quad-R78, Octa-R81, Octa-Ob80, Mono-R82, Poly-R82, Poly-S78, Twin-Y77, Table-P82 |
| **Digital** | the algorithm as a diagram that runs, sample by sample; then the converters and filters from their parts | Digi-Y83, Hybrid-R87, Sample-F83, Drum-L82, Drum-Ob80 |

Wire-Om75, Talk-E76, Talk-E77, Tape-70 and Pitch-Ev75 come last: parts of their circuits aren't published or their plug-ins aren't of one machine. Frankensynth-26 has no original.

## Order

Sizes are relative to the trial, which was an L because it included the engine: the next one like it is an M.

| Step | Articles | Why then | Size each | What could go wrong |
|---|---|---|---|---|
| 1 | TR-808 (done) | the service notes describe the circuits, and our plug-in already sounds from its parts. Ten small circuits, so good for learning | M | many short drawings; noise sources need a random input |
| 2 | MS-20, Solina and KR-55 (done) | schematics are among our sources; much is already read | M | each hides something: the MS-20's early filter was on a chip that the manual doesn't draw |
| 3 | Synthi A and Synthi 100 (done) | one article for the shared modules, one for the desk | L | the Synthi 100's drawings are incomplete |
| 4 | Jupiter-4, Jupiter-8, OB-Xa, Odyssey | one voice each, chips as blocks | M | potted modules in the Odyssey |
| 5 | Minimoog, Prophet-5, Juno-60, SH-101 | the best known, so worth waiting for good scans: find and check those first | M | [circuit-solver.md](circuit-solver.md) lists no schematic for them among our sources |
| 6 | DX7, D-50, LinnDrum, DMX, Fairlight CMI, PPG Wave | needs a second kind of figure: an algorithm that runs | L for the first, then M | custom chips known only from outside |
| 7 | CS-80, the effects, the rest | the CS-80 has the most parts of all | L | custom chips |

## Where it goes

Each article gets a page on the website beside the synth's own, linked from it as "How it works". It goes up with a release, like all else there. The page is one file of about 300 KB that needs no server. It is at `<id>/how-it-works/` once `articles` under `learn` in `site/site.json` names it; the guide's parts are beside it there, at `learn/<part>/`.

## Not decided

- Whether the articles replace the plug-ins' own [schematic pages](schematics.md). Those are drawn from the plug-in's code; these from the manual. For now they stay apart.
- Whether to fit the articles with sound clips of our plug-in beside the calculated sound.
