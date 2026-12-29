# The logo

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="logo-on-dark.svg">
  <img src="logo-on-light.svg" width="420" alt="The Vintage Synths logo: an orange line that starts as a triangle wave, shaped like a V, and turns into a sine wave, then the name">
</picture>

| Background | Logo | Symbol alone |
|---|---|---|
| dark | [logo-on-dark.svg](logo-on-dark.svg), [PNG](logo-on-dark.png) | [symbol-on-dark.svg](symbol-on-dark.svg) |
| light | [logo-on-light.svg](logo-on-light.svg), [PNG](logo-on-light.png) | [symbol-on-light.svg](symbol-on-light.svg) |
| any, in one colour | [logo-black.svg](logo-black.svg), [logo-white.svg](logo-white.svg) | [symbol-black.svg](symbol-black.svg), [symbol-white.svg](symbol-white.svg) |

- **Licence:** [MIT](../LICENSE), like the code, so a copy of the project may use it too.
- **Background:** all are transparent. Over a photograph use the white or the black one.
- **Space:** leave half the symbol's height clear on every side.
- **Size:** the logo at least 120 pixels wide. Below that use the symbol.
- **Colours:** orange `#f08a3c` with cream `#f0ece2` on dark, orange `#d96a16` with near-black `#1a1a1b` on light. Don't mix the pairs or stretch the drawing.
- **Lettering:** Jost at weight 600, under the [SIL Open Font Licence](../crates/synth-panel/fonts/Jost-OFL.txt). The files hold its outlines, so nobody needs the font.

## To change it

The symbol is the same path in the eight SVG files here and in [icon.svg](../app/icon/icon.svg), the app's icon, which puts it on a dark tile. Change it in all nine, then:

1. Export the two PNG files again from their SVG, 2400 pixels wide.
2. Run `scripts/icon.py`. It makes the Mac and Windows icons, and the picture for the Mac installer's first page.
