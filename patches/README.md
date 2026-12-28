# Patch library

One JSON file per patch, in `<synth>/<bank>/`. They are built into the synth and listed when you click its display,
one column per bank. To try a file without rebuilding: `scripts/synth patch FILE.json`.

## Song patches

### Poly-78

| Song | Patch | Settings come from |
|---|---|---|
| Let's Go, The Cars | Let's Go Sync | the factory sheet for the preset used |
| Everybody Wants to Rule the World, Tears for Fears: chords | Rule the World Chords | a published recipe |
| Everybody Wants to Rule the World: repeated note from 1:05 | Rule the World Pulse | a published recipe |
| Everything in Its Right Place, Radiohead | Right Place Keys | a published recipe |
| Burning Down the House, Talking Heads | House Fire Lead | descriptions; the amounts are ours |
| In the Air Tonight, Phil Collins | Night Air Pad | our guess |
| Bette Davis Eyes, Kim Carnes | Film Star Eyes | our guess |

### Mono-70

| Song | Patch | Settings come from |
|---|---|---|
| Flash Light, Parliament: bass | Flash Fun Bass | a published recipe, for another synth |
| Cars, Gary Numan: riff | Motorway Riff | a published analysis by ear; some amounts are ours |
| Shine On You Crazy Diamond, Pink Floyd: solo of Part III | Crazy Shine Lead | descriptions; the filter is ours |
| Autobahn, Kraftwerk: bass | Long Road Bass | our guess |

### Poly-82

| Song | Patch | Settings come from |
|---|---|---|
| Time After Time, Cyndi Lauper: pad | Time After Time Pad | the factory sheet for the preset used (patch 61) |
| Last Christmas, Wham!: strings | Last Christmas Strings | a published recipe |
| Last Christmas: bell | Last Christmas Bell | a published recipe |
| Take On Me, a-ha: lead | Take On Me Lead | our guess; the Juno-60 itself is documented |

### Duo-78

| Song | Patch | Settings come from |
|---|---|---|
| Chameleon, Herbie Hancock: bass | Colour Change Bass | a published recipe, for the reissue with its other filter |
| Astradyne, Ultravox: solo | Star Dyne Solo | descriptions; the amounts are ours |
| Fade to Grey, Visage: slide in the introduction | Grey Swoop | the player's description; the amounts are ours |
| Gimme! Gimme! Gimme!, ABBA: lead line | After Midnight Lead | our guess |
| Doctor Who theme (1980), Peter Howell: opening melody, as on the record | Vortex Melody | measurements of the title music and of Howell playing it |
| The same, as he demonstrated it in 1982 | Vortex Melody Bright | measurements of Howell playing it |

### Quad-78

| Song | Patch | Settings come from |
|---|---|---|
| Rio, Duran Duran: arpeggio | Rio Arpeggio | descriptions; the amounts are ours |
| I Sing Rain, Gary Numan: arpeggio | Rain Arpeggio | a description; the amounts are ours |
| Doctor Who theme (1980), Peter Howell: arpeggios in the middle eight | Vortex Arpeggio | descriptions; every setting is ours |
| The same: chords under the middle eight | Vortex Chords | our guess |

Its house bank includes the original's ten presets, from the factory sheet: Bass, Clav, Force, Piano, Sax, Strings, Synth, Trombone,
Trumpet and Voice. The rest are ours.

### Digi-83

| Song | Patch | Settings come from |
|---|---|---|
| Take On Me, a-ha: bass | Take On Bass | the name of the factory voice; the settings are ours |
| Take My Breath Away, Berlin: bass | Breath Away Bass | the name of the factory voice; the settings are ours |
| What's Love Got to Do with It, Tina Turner: harmonica solo | Throwaway Harp | descriptions; the settings are ours |
| The same: flute-like opening | Uneven Whistle | the name of the factory voice; the settings are ours |
| Falling (Twin Peaks theme): electric piano | Northwest Tines | the name of the factory voice; the settings are ours |
| Versace on the Floor, Bruno Mars: electric piano | Marble Floor | a description; the settings are ours |
| Axel F, Harold Faltermeyer: marimba | Detroit Marimba | the synth is only believed to be the one used; the settings are ours |
| Who Wants to Live Forever, Queen: opening | Live Orchestra | the name of the factory voice and its algorithm; the settings are ours |

The original's factory voices are not included, and none of ours was converted from one. If you have them as a file, Digi-83 loads it.
The numbers at the front of these files give each voice its button.

Only Duo-78's two Doctor Who patches have been measured against a recording of their song. Each file has the sources, which effects are from the
recipe and which are ours, and how to play it.

## Format

| Key | Meaning |
|---|---|
| `name` | shown on the display; unique within the synth |
| `values` | parameter id to plain value; anything left out is at its default. `scripts/synth get` lists the ids and ranges. The effects are `fx_...`; a patch without them turns them off. What a mix means: [Effects](../README.md#effects) |
| `after` | song, artist, year and part |
| `basis` | `factory sheet`, `published recipe`, `measured` (from a recording), `described` or `guess` |
| `sources`, `notes` | links, and what is known, what is ours and how to play it |
| `demo` | a phrase for `scripts/demo.py`, written as for `scripts/synth play`. Our own notes, not the song's tune |

Only `name` and `values` are required. To add a patch: set the synth by ear, run `scripts/synth save FILE.json "Name"`,
add the other keys, then run `scripts/check.sh`, which rejects unknown ids, values out of range and repeated names.
Write settings yourself from sheets, recipes or your ears; don't convert other people's patch files.
