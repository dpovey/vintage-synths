# Hybrid-87

Short sampled attacks joined to digital waves, with chorus and reverb built in. A patch plays two tones, upper and lower, and each tone joins two
partials in one of seven structures. Sixteen voices of one tone, or eight of both. Based on the Roland D-50, whose patch files it loads.

![Hybrid-87's dark panel: a green display with buttons under and beside it, a small joystick, and the structures drawn on the right](../../demo/hybrid87.png)

[Hear every patch](../../demo/hybrid87-presets.m4a). Bindings, wheels, effects and scripts work [the same in every synth](../../docs/using.md).

**The sampled sounds are ours.** The original's belong to Roland and are not in Hybrid-87, so a patch made for a D-50 will not sound the same here. Its
hundred places hold sounds of the same kinds (struck, plucked, blown and bowed attacks, loops, and loops that play several in turn), all calculated
when the synth starts.

## Playing

- **Patches:** press a PATCH BANK button and then a PATCH NUMBER, type the two digits, or press INCREMENT and DECREMENT. A click on the display lists them
  all. INTERNAL holds the synth's own patches, CARD the 64 of a file you have loaded or written yourself.
- **The stick** balances the partials of the chosen tone sideways, and the two tones up and down. UPPER and LOWER choose the tone.
- **CHASE** answers each key after a delay: with the other tone in Dual, with the same tone in Whole. It does nothing in the split and solo modes.
- **CLEAN:** without it, the synth computes at the original's sample rate and rounds to its 16 bits, so high notes have the false tones and
  the edge of 1987. With it, the same patch has neither.

## Editing

![Hybrid-87 with its editor open: both partials of the upper tone, their envelopes drawn, and the tone's and patch's settings](../../demo/hybrid87-editor.png)

**In the drawer:** EDITOR opens it under the keys, with every value of one tone and of the patch. UPPER and LOWER change the tone. Drag a box up or
down; double-click it for its default.

**On the panel**, as on the original:

1. Press U-TONE EDIT, L-TONE EDIT or PATCH EDIT.
2. Press a PATCH BANK button for the group printed under it, and a PATCH NUMBER button for the page. A page has three values.
3. Click a value on the display. Drag it, press INCREMENT or DECREMENT, or type a number and press ENTER.
4. EXIT goes back to playing.

TONE DETUNE, KEY MODE, SPLIT POINT, TONE BALANCE and TUNE/FUNCTION go straight to those values.

| Button | What it does |
|---|---|
| COMPARE | plays the patch as it was; again, as you have changed it |
| COPY | copies the chosen tone over the other one |
| UNDO | takes back COPY, INIT or a change of patch; again, brings it back |
| INIT | starts from a plain patch |
| WRITE | keeps the patch on the card, over what was there: press a bank and then a number. The card holds what a [patch file](#patch-files) does |

A partial set to a sampled sound has no filter, no pulse width and no level modulation, as in the original. In a structure with ring modulation, partial 2
takes some of its modulation from partial 1.

## Patch files

DATA TRANSFER and then 1 loads the original's SysEx files (`.syx`); 2 saves the card as one. From a shell: `scripts/synth load FILE.syx`.

- A file with one patch is played. A file with more goes on the card, which is saved with the project.
- A file that is cut short, has a wrong checksum or lacks part of a patch is refused whole.
- Reverbs that a file carries are ignored; the 32 rooms are ours, in the same order.
- The two separate key modes, for playing the tones from two MIDI channels, load as Dual and Dual Solo.
- Neither a file nor the card has room for volume, master tune, effects, or the CLEAN, CHASE and PORTAMENTO switches: they stay as they are when you
  choose such a patch. The names of the original's tones are not kept.
- Patches sent as SysEx over MIDI are ignored.

## Launchkey 61

Faders: the levels of upper partials 1 and 2 and lower partials 1 and 2, their four cutoffs, and volume. Knobs: tone balance, partial balance of the upper and lower tone, resonance of
partial 1 in each, chorus balance of each, and reverb balance.

## What differs from the original

- The sampled sounds, as above.
- A seventeenth note takes the place of the oldest. With two tones, the ninth does.
- The display calls middle C C3.
- The size of many settings is documented only at their ends. Between them, and in the chorus, reverb and chase, the amounts are ours.

It is built from the manuals, the service notes and published descriptions, not from anybody's code. Its sound has not been compared with a real unit, and
no patch file from one has been tried. Where the numbers come from: [findings](../../notes/findings.md#hybrid-87-based-on-the-roland-d-50).
[The signal's path, box by box](../../notes/hybrid87-flow.html): download it and open it in a browser.
