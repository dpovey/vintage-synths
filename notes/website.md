# The website

For whoever changes the site, or a document, picture or recording that it shows. `site/build.py` makes a front page, a page for each synth and effect, the guide and the articles on the originals, from what the repository already has, so a synth's name, picture, description and sounds are changed
where they always were, and the site follows. [Interactive diagram](website-flow.html) from the sources to the page (download it and open it in a browser).

It is at [dpovey.github.io/vintage-synths](https://dpovey.github.io/vintage-synths/), and [changes with a release](#publishing), not with each change on main.

## To build and see it

```sh
brew install ffmpeg webp node
web/build.sh               # the synths for a browser, into target/web: web/README.md says what it needs
site/build.py              # writes target/site, in about 40 seconds
site/build.py --check      # only fills in the pages: about a second, and part of scripts/check.sh
python3 -m http.server -d target/site
```

## What comes from where

| On the page | Source |
|---|---|
| Names, what each is based on, the line about each | the two tables in [README.md](../README.md) |
| Types and their order | the app's menu, `app/src/synths.rs` |
| Pictures and their descriptions for screen readers | `demo/<id>.png`, and the picture's text in the synth's manual |
| A synth's own page, `<id>/`: its manual, and its panel to play where the picture is | `plugins/<id>/README.md`, in `site/manual.html` |
| The guide, `learn/<part>/`, and the articles, `<id>/how-it-works/` | [`learn/`](how-it-works.md); `learn` in `site/site.json` says which are published |
| Sound clips | `demo/<id>-presets.m4a`, cut into its patches; for the effects, the recordings named in `site/site.json` |
| How close each is to the original, the makers' names, licences | [README.md](../README.md#how-close-to-the-originals) |
| What you need, installing, known faults and limits, Windows | `notes/release-<version>.md` |
| The synths to play in the browser, at `play/` | [`web/`](../web/README.md), and the synths' own code; `site/build.py` adds the link back |
| Logo and icon | `logo/`, `app/icon/icon.svg` |
| The release's version and files; the first synth; song videos | `site/site.json` |
| The opening, the headings and the part about the app | `site/page.html` |

## When the check fails

It names the file to change. The likely ones:

- **A reel doesn't match its patches:** a patch was added or its phrase changed. Record the synth again with `scripts/demo.py --reel <id>`.
- **A document has no heading of that name:** the page takes sections by their headings. Put the heading back, or change its name in `page()` in `site/build.py`.
- **The README's sentence on recordings has changed:** the page's lists of what was compared with an original are read from it. Change `closeness()` with it.

- **A manual has a picture or code where the site doesn't expect it:** the pages know paragraphs, lists, tables and pictures of `demo/` in a paragraph of their own. Move the picture, or teach `manual()` in `site/build.py`.
- **A page of `learn/` links to one that isn't published:** a page names an article, or the guide's contents a part, that `learn` in `site/site.json` leaves out. Add it there, or take the link out.
- **A page of `learn/` has something the site doesn't publish:** a recording, a frame, or a path on somebody's computer. The articles link to records and hold none of their sound.
- **A manual has no link to play it:** each synth's has one, for readers on GitHub. The synth's own page leaves it out.

## The clips

- **Where to cut** is calculated from the phrases in the patches, the same way `scripts/demo.py` recorded them. In 20 clips measured, the first sound came within 10 ms of the calculated time.
- **Only patches in `house/`** are on the page. The others are named after songs, and the page plays no song's melody.
- **Loudness:** every clip is brought to -20 LUFS unless its peaks would pass -1.5 dB. 22 of the 419, mostly drums and basses with high peaks, stay more than 1 dB quieter.
- **The first synth's keys** light from the same phrases, so they can't drift from the sound.

## Choices

- **No framework.** The build is Python's standard library, ffmpeg and cwebp. All 419 clips and the pictures make about 43 MB, the synths for a browser 129 MB more (about 6 MB each, fetched when one is chosen), but a visit starts with about 200 KB or less: pictures load as they are scrolled to, and a
  clip when it is played.
- **Nothing from elsewhere:** no tracking, cookies, or fonts and scripts from other sites. Titles are in Michroma, as on many panels, and text in Saira, served with their licences ([Michroma's](../site/fonts/Michroma-OFL.txt), [Saira's](../site/fonts/Saira-OFL.txt)). Michroma is wide and has one weight, so it isn't for text. The apps use the same two.
- **One player for the page,** so two clips can't sound at once, and a clip silences the panel. Nothing plays by itself.

## A new release

1. Publish the files on GitHub first. The page links to them, and is made only if they are there.
2. Push one commit to main with both:
   - `notes/release-<version>.md`, with the headings of the last one. "Known fault on the Mac", "Windows" and "macOS blocks the installer" are for the releases that need them: without the section, its part of the page
     goes too. The check stops at a heading it doesn't know, so that a warning can't go missing.
   - `release` in `site/site.json`: `version`, `beta`, and for each file (`mac` for Apple silicon, `intel`, `windows`) its `tag`, name, `bytes` and `sha256`. The notes must have the same names and numbers. No Windows file: `"windows": null`.
3. That push starts the run: watch it under Actions > Website. It compares `site.json` with the names, sizes and checksums that GitHub gives for the files. It doesn't download them: that would count as a visitor's download. If anything differs it stops, and the site stays as it was.
   If what you then correct isn't `release` itself, push it and start the workflow by hand on main: no run starts by itself for it.

"unsigned" in the Mac file's name says that macOS will block it; then the notes must have that section, and otherwise not. `"out": false` takes the downloads off the page, but the site isn't published like that.

## Publishing

[The workflow](../.github/workflows/website.yml) makes the site and puts it on GitHub Pages at [dpovey.github.io/vintage-synths](https://dpovey.github.io/vintage-synths/). New work goes up with the release that ships it,
so the workflow runs by itself only when a push to main changes `release` in `site/site.json`.

Four jobs first build the synths for the browser. They and the page are made from main as it is at that commit, so whatever was merged since the release was built goes up too: publish soon after building, and merge nothing in between.

**A correction between releases,** such as a wrong sentence, goes up by hand: Actions > Website > Run workflow, on main. That publishes everything on main as well, so look at what has been merged since the last release first. Run on another branch, it only tries the build.

To take the site down, choose Unpublish site in the repository's settings, under Pages.

## A song video

Add it to `videos` in `site/site.json`: `{"title": "", "address": "", "picture": ""}`, with the picture a file in `site/`. The section appears with the first one, at the next release or run by hand.
