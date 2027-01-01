# Hybrid-R87

Short sampled attacks joined to digital waves, with chorus and reverb built in. Sixteen voices, or eight of two layers. Based on the Roland D-50, whose
patch files it loads.

![Hybrid-R87's dark panel: a green display with buttons under and beside it, a small joystick, and the structures drawn on the right](../../demo/hybridr87.png)

[Play it in your browser](https://dpovey.github.io/vintage-synths/hybridr87/), or [hear every patch](../../demo/hybridr87-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

**The sampled sounds are ours.** The original's belong to Roland and are not in Hybrid-R87, so a patch made for a D-50 will not sound the same here. Its
hundred places hold sounds of the same kinds (struck, plucked, blown and bowed attacks, loops, and loops that play several in turn), all calculated
when the synth starts.

## What a patch is made of

- A **partial** is one sound: a digital wave (S on the panel) with its own filter, or a sampled sound (P). Each has a level envelope.
- A **tone** is two partials, joined by one of the seven **structures** drawn on the panel: both side by side, or the first with the ring modulation (R) of
  both. A tone also has a pitch envelope, three LFOs, an equaliser and a chorus.
- A **patch** has two tones, upper and lower, and one reverb. KEY MODE says which keys play them:

| Key mode | What a key plays | Voices |
|---|---|---|
| Whole | the upper tone | 16 |
| Dual | both tones | 8 |
| Split | the upper tone from the split point up, the lower below it | 8 of each |
| Solo forms of these | the same, one note at a time | 1 of each solo tone |

A note too many takes the place of the oldest.

## Playing

- **Patches:** INTERNAL offers the synth's own patches, CARD those of the card: 64 places for the patches you load or write. Press a PATCH BANK button and
  then a PATCH NUMBER, press the same two digits on the number keys, or step with INCREMENT and DECREMENT. A click on the display lists them.
- **The stick:** left and right set the balance of the two partials in the chosen tone, up and down that of the two tones. UPPER and LOWER choose the tone.
- **CHASE** answers each key after a delay: with the other tone in Dual, with the same tone in Whole. It does nothing in the other key modes.
- **CLEAN:** without it, the synth computes at the original's sample rate and rounds to its 16 bits, so high notes have the false tones and
  the edge of 1987. With it, the same patch has neither.

## Editing

![Hybrid-R87 with its editor open: both partials of the upper tone, their envelopes drawn, and the tone's and patch's settings](../../demo/hybridr87-editor.png)

**In the drawer:** EDITOR opens it under the keys, with every value of one tone and of the patch that the stick and the panel's fader and switches don't
set. UPPER and LOWER change the tone. Drag a box up or down; double-click it for its default.

**On the panel**, as on the original:

1. Press U-TONE EDIT, L-TONE EDIT or PATCH EDIT.
2. The names printed under the PATCH BANK buttons are groups of settings, such as TVF 1, the filter of partial 1. Press one, and then a PATCH NUMBER button for
   the page. A page has up to three settings.
3. Click a setting on the display. Drag it, press INCREMENT or DECREMENT, or type a number and press ENTER.
4. EXIT goes back to playing.

TONE DETUNE, KEY MODE, SPLIT POINT, TONE BALANCE and TUNE/FUNCTION each open the page with that setting.

| Button | What it does |
|---|---|
| COMPARE | plays the patch as it was when you chose it; again, as you have changed it |
| COPY | copies the chosen tone over the other one |
| UNDO | takes back COPY, INIT or a choice of patch, but not a single setting or WRITE; again, brings it back |
| INIT | starts from a plain patch |
| WRITE | keeps the patch on the card, over what was there: press a bank and then a number. Press WRITE again to leave it. Some settings [have no room there](#patch-files) |

A partial set to a sampled sound has no filter, no pulse width and no level modulation, as in the original. In a structure with ring modulation, partial 2
takes some of its modulation from partial 1.

## Patch files

Press DATA TRANSFER and then 1 to load one of the original's SysEx files (`.syx`), or 2 to save the card as one. From a shell: `scripts/synth load FILE.syx`. On Windows, loading, saving and `scripts/synth` don't work yet.

- A file with one patch is played. A file with more, up to 64, replaces the whole card. The card is saved with the project.
- A file that is cut short, has a wrong checksum or lacks part of a patch is refused whole.
- A patch keeps the number of its reverb, but the 32 reverbs are ours, in the same order. Reverbs that a file carries are ignored.
- The original can also play its two tones from two MIDI channels. Patches with those key modes, Separate and Separate Solo, load as Dual and Dual Solo.
- Neither a file nor the card has room for volume, master tune, effects, or the CLEAN, CHASE and PORTAMENTO switches: they stay as they are when you
  choose such a patch. Loading also drops the names of the original's tones.
- Patches sent as SysEx over MIDI are ignored.

## Launchkey 61

Faders: the levels of upper partials 1 and 2 and lower partials 1 and 2, their four cutoffs, and volume. Knobs: tone balance, partial balance of the upper and lower tone, resonance of
partial 1 in the upper and lower tone, chorus balance of the upper and lower tone, and reverb balance. In a host, the MK2's ninth fader [has to be learned](../../docs/using.md#controllers).

## What differs from the original

- The sampled sounds, as above.
- The display calls middle C C3.
- The size of many settings is documented only at their ends. Between them, waves, levels, LFOs and half of the chorus types follow recordings of one D-550. The reverb, the chase and
  the other chorus types are ours. The two tones of a note start together; on the D-550 they are 2 to 4 ms apart.

It is built from the manuals, the service notes and published descriptions, not from anybody's code. The original's
factory bank loads with every setting in place. Against [eight of its patches on a D-550](../../notes/recordings.md#hybrid-r87-and-the-d-550), ours is 2 to 5 dB off in octave bands, 4 on average. Where the numbers come from: [findings](../../notes/findings.md#hybrid-r87-based-on-the-roland-d-50).
[The signal's path, box by box](../../notes/hybridr87-flow.html): download it and open it in a browser.
