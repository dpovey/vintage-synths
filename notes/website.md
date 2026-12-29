# The website

For whoever changes the site, or a document, picture or recording that it shows. `site/build.py` makes one page from what the repository already has, so a synth's name, picture, description and sounds are changed
where they always were, and the site follows. [Interactive diagram](website-flow.html) from the sources to the page (download it and open it in a browser).

It isn't online yet. Nothing publishes it, and it goes up only after the first release is out.

## To build and see it

```sh
brew install ffmpeg webp
site/build.py              # writes target/site, in about 40 seconds
site/build.py --check      # only fills in the page: under a second, and part of scripts/check.sh
python3 -m http.server -d target/site
```

## What comes from where

| On the page | Source |
|---|---|
| Names, what each is based on, the line about each | the two tables in [README.md](../README.md) |
| Types and their order | the app's menu, `app/src/synths.rs` |
| Pictures and their descriptions for screen readers | `demo/<id>.png`, and the picture's text in the synth's manual |
| Sound clips | `demo/<id>-presets.m4a`, cut into its patches; for the effects, the recordings named in `site/site.json` |
| How close each is to the original, the makers' names, licences | [README.md](../README.md#how-close-to-the-originals) |
| What you need, installing, the macOS warning, known limits | `notes/release-<version>.md` |
| Logo and icon | `logo/`, `app/icon/icon.svg` |
| Version, its file, whether it is out; the first synth; song videos | `site/site.json` |
| The opening, the headings and the part about the app | `site/page.html` |

## When the check fails

It names the file to change. The likely ones:

- **A reel doesn't match its patches:** a patch was added or its phrase changed. Record the synth again with `scripts/demo.py --reel <id>`.
- **A document has no heading of that name:** the page takes sections by their headings. Put the heading back, or change its name in `page()` in `site/build.py`.
- **The README's sentence on recordings has changed:** the page's lists of what was compared with an original are read from it. Change `closeness()` with it.

## The clips

- **Where to cut** is calculated from the phrases in the patches, the same way `scripts/demo.py` recorded them. In 20 clips measured, the first sound came within 10 ms of the calculated time.
- **Only patches in `house/`** are on the page. The others are named after songs, and the page plays no song's melody.
- **Loudness:** every clip is brought to -20 LUFS unless its peaks would pass -1.5 dB. 22 of the 402, mostly drums and basses with high peaks, stay more than 1 dB quieter.
- **The first synth's keys** light from the same phrases, so they can't drift from the sound.

## Choices

- **One page, no framework.** The build is Python's standard library, ffmpeg and cwebp. All 402 clips and the pictures make about 32 MB, but a visit starts with about 200 KB or less: pictures load as they are scrolled to, and a
  clip when it is played.
- **Nothing from elsewhere:** no tracking, cookies, or fonts and scripts from other sites. The lettering is Jost, served with [its licence](../site/fonts/Jost-OFL.txt).
- **One player for the page,** so two clips can't sound at once. Nothing plays by itself.

## A new release

1. Write `notes/release-<version>.md` with the headings of the last one.
2. Change `release` in `site/site.json`: `version`, `file`, `sha256` and `size`. With "unsigned" in the file's name the page calls it an unsigned beta and takes "macOS blocks the installer" from the notes; without it,
   the notes must not have that section.
3. If there is a Windows release, put its tag in `windows`.
4. Set `out` to `true` once the file can be downloaded. Until then the page links to no download.

## A song video

Add it to `videos` in `site/site.json`: `{"title": "", "address": "", "picture": ""}`, with the picture a file in `site/`. The section appears with the first one.
