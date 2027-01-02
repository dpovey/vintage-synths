# The logo

Vintage Sims is the name of the whole project. The two apps in it are Vintage Synths and Vintage Pedalboard.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="logo-on-dark.svg">
  <img src="logo-on-light.svg" width="420" alt="The Vintage Sims logo: an orange line that starts as a triangle wave, shaped like a V, and turns into a sine wave, then the name">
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
- **Colours:** orange `#f4801f` with cream `#f1efe6` on dark, red `#b52312` with near-black `#16181a` on light. They are the step buttons' of Drum-R80. Don't mix the pairs or stretch the drawing.
- **Lettering:** Michroma, which many of the panels have, with its strokes made 2.4 units thicker, so that it holds beside the symbol. It is under the [SIL Open Font Licence](../crates/synth-panel/fonts/Michroma-OFL.txt). The files hold its outlines, so nobody needs the font.

## To change it

The symbol is the same path in the eight SVG files here and in [icon.svg](../app/icon/icon.svg), the app's icon, which puts it on a dark tile. Change it in all nine, then:

1. Export the two PNG files again from their SVG, 2400 pixels wide.
2. Run `scripts/icon.py`. It makes the Mac and Windows icons, and the picture for the Mac installer's first page.
