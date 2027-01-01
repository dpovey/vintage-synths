// The Solina String Ensemble's circuits, redrawn from the diagram in its service manual of 1979 (sheet 015 0260 E), with the numbers printed there.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
// Eminent numbers the parts of each board from 1. Ids here carry a letter for the board in front, which isn't shown.
import { sheet } from '../engine/sheet.js';

const named = id => /^[a-z]/.test(id) ? { name: id.replace(/^[a-z]+/, '') } : {};
const part = t => (id, x, y, v, turn, says, more) => ({ id, ...named(id), t, x, y, v, turn, says, ...more });
const r = part('R'), c = part('C');
const d = (id, x, y, turn, says, more) => ({ id, ...named(id), t: 'D', x, y, turn, says, ...more });
/* The transistors by the types that the circuit diagram prints. The last letter gives the gain's class, and ours has the middle of it. `is`: circuits/types.txt */
const B = { beta: 350 }, C = { beta: 550 }, is = 1.5e-14;
const TYPES = {
  BC169B: [{ ...B, is }, 'fTR4 fTR5 mTR4 mTR5'], BC172C: [{ ...C, is }, 'aTR2 aTR6 rTR1 bTR1 bTR3 bTR4 bTR5 bTR6 bTR7 bTR9 oTR7 oTR8 oTR11'],
  BC107B: [B, 'tTR1'], BC170B: [B, 'tTR10'], BC173B: [B, 'aTR3 tTR9'], BC260B: [B, 'bTR2 mTR1 mTR2 mTR3'],
};
const type = id => { const it = Object.entries(TYPES).find(([, [, ids]]) => ids.split(' ').includes(id)); return it && { kind: it[0], ...it[1][0] }; };
const q = (id, x, y, says, more) => ({ id, ...named(id), t: 'Q', x, y, says, ...type(id), ...more });
const SWING = [13.6, -13.6];   // how far a 741 or a 709 goes with 15 V on either side
const op = (id, x, y, says, more) => ({ id, ...named(id), t: 'A', x, y, says, ...more });
const pot = (id, x, y, v, taper, knob, says, more) => ({ id, ...named(id), t: 'P', x, y, v, taper, knob, at: 0.5, says, ...more });
const w = (id, x, y, turn, sw, when, says, more) => ({ id, name: sw, t: 'W', x, y, turn, sw, when, says, ...more });
const up = (net, x, y) => ({ net, x, y }), gnd = (x, y) => ({ net: 'gnd', x, y }), tag = (name, x, y, side = 'r', text) => ({ tag: name, x, y, side, ...(text ? { text } : {}) });
const pnp = { pnp: true }, mx = { mx: true }, under = { under: true }, back = { back: true };

/* ---- the key: two tones, made into spikes, and the gates that let them through ---- */
const shaper = (y, foot, [cap, r18, dio, r22, r5, r100]) => ({
  parts: [
    c(cap, 4, y, foot === '8′' ? 180e-9 : 100e-9, 'h', 'Lets only the square’s edges through, as spikes. Each tone has a value of its own, from 5.6 nF at the top to 180 nF at the bottom.', { note: 'The name is ours: on the diagram each octave’s part has a number of its own, for each of the twelve notes.' }),
    r(r18, 8, y + 3, 18e3, 'v', 'Empties the capacitor between two edges.'),
    d(dio, 11, y, 'h', 'Passes the spikes that go up and blocks those that go down.'),
    r(r22, 15, y + 3, 22e3, 'v', 'With the one below it, it holds the tone at −12 V between two spikes.'), r(r5, 15, y + 8, 5.6e3, 'v', 'See the one above it.'),
    r(r100, 19, y, 100e3, 'h', 'Pushes the spikes’ current into the gate.'),
  ],
  wires: [`0,${y} 2,${y}`, `6,${y} 9,${y}`, `8,${y} 8,${y + 1}`, `13,${y} 17,${y}`, `15,${y} 15,${y + 1}`, `15,${y + 5} 15,${y + 6}`, `21,${y} 29,${y}`],
  supplies: [up('-12', 8, y + 5), up('-12', 15, y + 10)],
});
const eight = shaper(4, '8′', ['dC8', 'dR18a', 'dD8', 'dR22a', 'dR5a', 'gR99']), four = shaper(26, '4′', ['dC4', 'dR18b', 'dD4', 'dR22b', 'dR5b', 'gR81']);
const gate = 'One of ten transistors in a TDA0470, by our reading of the chip: they share their bases, held at −11.3 V, and their collectors. It passes on the current that the key draws out of its emitter; a spike takes that current over, and for that moment nothing comes through.';
export const key = sheet({
  parts: [
    ...eight.parts, ...four.parts,
    q('gQ8', 26, 0, gate, { name: 'IC414' }), c('gC404', 24, -4, 100e-12, 'h', 'Takes off the sharpest edges.'),
    q('gQ4', 26, 22, `${gate} This one is for the 4′ tone, an octave higher.`, { name: 'IC413' }), c('gC403', 24, 18, 100e-12, 'h', 'Takes off the sharpest edges.'),
    r('gR198', 31, 4, 100e3, 'h', 'Turns the voltage on C279 into the gate’s current: 61 µA while the key is down.'), r('gR180', 31, 26, 100e3, 'h', 'The same for the 4′ gate.', under),
    c('gC279', 39, 18, 15e-6, 'v', 'The key’s own memory. It is filled within some 30 ms when the key goes down, and what is left in it afterwards is the note’s release.'),
    r('gR296', 43, 15, 820, 'h', 'Sets how fast a note starts.'),
    w('KEY', 52, 15, 'h', 'KEY', ['down'], 'The key’s contact.', { name: 'Key', by: 'FINGER' }),
    r('gR431', 58, 15, 47, 'h', 'All 49 keys draw their current through it. A new key makes it jump, and that starts the circuits of the next drawing.'),
    d('gD345', 47, 18, 'v', 'Each key has one, so that one key can’t open another’s gate.', back), r('gR394', 47, 22, 5.6e3, 'v', 'Empties C279 when the key is up.'),
    r('gR435', 52, 27, 2.2e3, 'h', 'Between the slider and the 49 keys.', under), pot('gSUS', 58, 27, 10e3, 'B', 'SUSTAIN LENGTH', 'Where C279 empties to. At one end of its way that is far past the voltage at which the gate shuts, so it gets there soon. At the other it is short of it, and only the gate’s own 100 kΩ empty C279.', { ...mx, name: 'Slider' }),
    r('gR3K3', 58, 32, 3.3e3, 'v', 'Added after 1976: it makes the shortest sustain a little longer.', { name: 'R' }),
    d('gD434', 47, 31, 'v', 'From the sustain suppression. When a new key goes down, it lifts this wire for a moment, and all old notes drop at once.', back),
  ],
  wires: [...eight.wires, ...four.wires, '22,-4 22,0', '22,0 24,0', '26,-4 32,-4', '27,-4 27,-2', '27,2 27,4', '22,18 22,22', '22,22 24,22', '26,18 32,18', '27,18 27,20', '27,24 27,26',
    '33,4 35,4', '33,26 35,26', '35,4 35,26', '35,15 41,15', '39,15 39,16', '45,15 50,15', '47,15 47,16', '54,15 56,15', '60,15 62,15', '47,24 47,29', '47,27 50,27', '54,27 56,27', '58,29 58,30'],
  supplies: [...eight.supplies, ...four.supplies, up('-11.3', 22, -1), up('-11.3', 22, 21), gnd(39, 20), up('-18', 62, 15), up('-15', 58, 25), gnd(58, 34)],
  tags: [tag('SQ 8', 0, 4, 'l', '8′ square'), tag('SQ 4', 0, 26, 'l', '4′ square'), tag('OUT 8', 32, -4, 'r', '8′'), tag('OUT 4', 32, 18, 'r', '4′'), tag('CUT', 47, 33, 'd', 'suppression')],
});

/* ---- the tabs: what each ten keys go through ---- */
const load = 'Turns the current of its ten keys into a voltage.', soft = 'Dulls its ten keys. The higher the keys, the smaller it is.', mix = 'Joins its ten keys with the others.', way = 'Lets several gates share a wire without loading each other.';
const at = (x, side) => side < 0 ? 108 - x : x;
const group = (y, side, [dio, r10, cap, mixer], C, R) => ({
  parts: [d(dio, at(4, side), y, 'h', way, side > 0 ? back : {}), r(r10, at(9, side), y + 3, 10e3, 'v', load), c(cap, at(13, side), y + 3, C, 'v', soft), r(mixer, at(18, side), y, R, 'h', mix)],
  wires: [`${at(0, side)},${y} ${at(2, side)},${y}`, `${at(6, side)},${y} ${at(16, side)},${y}`, `${at(9, side)},${y} ${at(9, side)},${y + 1}`, `${at(13, side)},${y} ${at(13, side)},${y + 1}`, `${at(20, side)},${y} ${at(22, side)},${y}`],
  supplies: [gnd(at(9, side), y + 5), gnd(at(13, side), y + 5)],
});
const rows = [0, 9, 20, 29, 38];
const eights = [[['rD43', 'rR29', 'rC30', 'rR44'], 18e-9, 5.6e3], [['rD41', 'rR27', 'rC28', 'rR42'], 12e-9, 8.2e3], [['rD39', 'rR25', 'rC26', 'rR40'], 10e-9, 10e3], [['rD37', 'rR23', 'rC24', 'rR38'], 4.7e-9, 12e3], [['rD35', 'rR21', 'rC22', 'rR36'], 2.2e-9, 18e3]];
const fours = [[['rD105', 'rR85', 'rC86', 'rR106'], 68e-9, 5.6e3], [['rD103', 'rR83', 'rC84', 'rR104'], 47e-9, 8.2e3], [['rD101', 'rR81', 'rC82', 'rR102'], 22e-9, 5.6e3], [['rD99', 'rR79', 'rC80', 'rR100'], 10e-9, 8.2e3], [['rD97', 'rR77', 'rC78', 'rR98'], 5.6e-9, 10e3]];
const all = [...eights.map((g, i) => group(rows[i], 1, ...g)), ...fours.map((g, i) => group(rows[i], -1, ...g))];
const KEYS = ['lowest 9 keys', 'next 10', 'next 10', 'next 10', 'highest 10'];
export const tabs = sheet({
  parts: [
    ...all.flatMap(g => g.parts),
    c('rC32', 26, 4, 180e-9, 'h', 'Takes off the steady voltage.'), r('rR34', 30, 7, 22e3, 'v', 'Holds the middle at ground.'), r('rR47', 34, 4, 10e3, 'h', 'Joins the lower keys with the upper.'),
    c('rC31', 26, 29, 270e-9, 'h', 'Takes off the steady voltage.'), r('rR33', 30, 32, 22e3, 'v', 'Holds the middle at ground.'), r('rR45', 34, 29, 10e3, 'h', 'Joins the upper keys with the lower.'),
    r('rR46', 42, 16, 6.8e3, 'h', 'The viola’s way out.'), w('VIOLA', 48, 16, 'h', 'VIOLA', ['on'], 'The tab: a switch, and nothing more.'),
    c('rC107', 82, 4, 47e-9, 'h', 'Smaller than the viola’s: it thins the lowest notes.'), r('rR87', 78, 7, 22e3, 'v', 'Holds the middle at ground.'), r('rR111', 74, 4, 10e3, 'h', 'With C112 across it: what is above 3 kHz comes through more easily.', under), c('rC112', 74, 0, 4.7e-9, 'h', 'See R111.'),
    c('rC108', 82, 29, 47e-9, 'h', 'Smaller than the viola’s: it thins the lowest notes.'), r('rR88', 78, 32, 22e3, 'v', 'Holds the middle at ground.'), r('rR109', 74, 29, 18e3, 'h', 'With C110 across it: what is above 9 kHz comes through more easily.', under), c('rC110', 74, 25, 1e-9, 'h', 'See R109.'),
    w('VIOLIN', 60, 16, 'h', 'VIOLIN', ['on'], 'The tab: a switch, and nothing more.'),
  ],
  wires: [...all.flatMap(g => g.wires), '22,-3 22,9', '22,4 24,4', '28,4 32,4', '30,4 30,5', '36,4 38,4', '22,20 22,42', '22,29 24,29', '28,29 32,29', '30,29 30,30', '36,29 38,29', '38,4 38,29', '38,16 40,16', '44,16 46,16', '50,16 58,16', '54,16 54,20',
    '86,0 86,9', '86,4 84,4', '80,4 76,4', '78,4 78,5', '76,0 76,4', '72,0 72,4', '72,4 70,4', '86,20 86,38', '86,29 84,29', '80,29 76,29', '78,29 78,30', '76,25 76,29', '72,25 72,29', '72,29 70,29', '70,4 70,29', '70,16 62,16'],
  supplies: [...all.flatMap(g => g.supplies), gnd(30, 9), gnd(30, 34), gnd(78, 9), gnd(78, 34)],
  tags: [...rows.flatMap((y, i) => [tag(`8-${5 - i}`, 0, y, 'l', `8′, ${KEYS[i]}`), tag(`4-${5 - i}`, 108, y, 'r', `4′, ${KEYS[i]}`)]), tag('8 LOW', 22, -3, 'u', 'to the brass'), tag('8 HIGH', 22, 42, 'd', 'to the brass'), tag('STRINGS', 54, 20, 'd', 'to the amplifier')],
});

/* ---- trumpet and horn: a preamplifier and a resonance, or two ---- */
const horn = (id, x, y, says) => w(id, x, y, 'h', 'BRASS', ['horn'], says, { name: 'HORN' });
export const brass = sheet({
  parts: [
    r('fR90', 4, 0, 120e3, 'h', 'From the lower 19 keys, before the tabs: the brass is there whether VIOLA is on or not.'), r('fR89', 4, 6, 120e3, 'h', 'From the upper 30 keys.', under), c('fC91', 11, 3, 220e-9, 'h', 'Keeps the bias away from the keys.'),
    r('fR113', 15, -2, 100e3, 'v', 'With R92, the first transistor’s bias.'), r('fR92', 15, 8, 8.2e3, 'v', 'See R113.'), q('fTR4', 20, 3, 'Makes the keys’ sum louder, some 20 times at most.'),
    r('fR114', 21, -3, 10e3, 'v', 'Its load.'), r('fR93', 21, 8, 470, 'v', 'Sets its gain, with R114.'),
    c('fC115', 25, 0, 220e-9, 'h', 'Keeps the bias away from the next stage.'), r('fR94', 31, 0, 10e3, 'h', 'Into the second stage.'),
    r('fR116', 36, -5, 27e3, 'v', 'With R95 and R117, the second transistor’s bias.'), c('fC96', 34, 9, 10e-9, 'v', 'Dulls it a little.'), r('fR95', 39, 5, 5.6e3, 'v', 'See R116.'), r('fR117', 41, -6, 47e3, 'h', 'Feedback that keeps the bias steady.'),
    q('fTR5', 44, 0, 'The heart of the brass. The capacitors between its collector and its emitter make it resonate, for the trumpet at some 4 kHz.'),
    r('fR139', 45, 9, 470, 'v', 'Its emitter’s resistor.'), r('fR147', 45, -10, 1e3, 'v', 'Its load, in two halves.'), r('fR151', 45, -15, 1e3, 'v', 'See R147.'), c('fC138', 49, -8, 0.47e-6, 'v', 'Brings the emitter’s signal to the middle of the load.'),
    c('fC148', 57, -3, 47e-9, 'h', 'With R141, C149 and what HORN adds, the resonance.'), c('fC118', 57, 5, 120e-9, 'h', 'Joined to C148 by HORN.', under), c('fC150', 57, -11, 100e-9, 'h', 'To the tabs.'),
    r('fR140', 61, -7, 100e3, 'v', 'Holds the tabs at ground, so that they don’t click.'), r('fR152', 66, -11, 22e3, 'h', 'The brass’s way out.'), w('TRUMPET', 74, -11, 'h', 'BRASS', ['trumpet'], 'The tab for the plain circuit.'), horn('HORNa', 74, -15, 'One of the HORN tab’s four contacts: it lets the sound out, as TRUMPET does.'),
    r('fR140a', 62, 1, 100e3, 'v', 'Holds C118 at rest while HORN is off.'), c('fC149', 65, 1, 47e-9, 'v', 'See C148.'), r('fR141', 71, 1, 220, 'v', 'See C148.'),
    w('HORNb', 75, 1, 'v', 'BRASS', ['horn'], 'Puts C118 beside C148.', { name: 'HORN' }), horn('HORNc', 82, -3, 'Puts C157 beside C149.'), r('fR0', 82, 1, 100e3, 'h', 'Holds C157 at rest while HORN is off.', { name: 'R', ...under }), c('fC157', 88, 1, 120e-9, 'v', 'With HORN on, beside C149: the resonance falls to some 2 kHz.'),
    horn('HORNd', 45, 15, 'Lets the sound’s top out through C158.'), r('fR1', 45, 19, 100e3, 'h', 'Holds C158 at rest while HORN is off.', { name: 'R', ...under }), r('fR2', 53, 15, 2.2e3, 'h', 'See C158.', { name: 'R' }), c('fC158', 59, 15, 12e-9, 'h', 'Takes off the top while HORN is on.'),
  ],
  wires: ['0,0 2,0', '0,6 2,6', '6,0 7,0 7,6 6,6', '7,3 9,3', '13,3 18,3', '15,0 15,3', '15,3 15,6', '21,-1 21,1', '21,0 23,0', '21,5 21,6', '27,0 29,0', '33,0 42,0', '36,-3 36,0', '34,0 34,7', '39,-6 39,0', '39,0 39,3', '43,-6 45,-6', '45,-8 45,-2', '45,-13 45,-12', '45,-12 49,-12 49,-10', '49,-6 49,4', '45,2 45,7', '45,4 49,4',
    '45,-3 55,-3', '54,-11 54,-3', '54,-3 54,5', '54,-11 55,-11', '54,5 55,5', '59,-11 64,-11', '61,-11 61,-9', '68,-11 72,-11', '70,-11 70,-15 72,-15', '76,-15 78,-15 78,-11', '76,-11 80,-11',
    '59,-3 80,-3', '62,-3 62,-1', '62,3 62,5', '59,5 75,5 75,3', '65,-3 65,-1', '71,-3 71,-1', '71,3 71,9', '49,4 49,9 71,9', '75,-3 75,-1', '84,-3 88,-3 88,-1', '80,1 79,1 79,-3', '84,1 85,1 85,-3',
    '41,0 41,19', '41,15 43,15', '41,19 43,19', '47,15 51,15', '47,19 49,19 49,15', '55,15 57,15', '61,15 63,15'],
  supplies: [up('+13', 15, -4), gnd(15, 10), up('+13', 21, -5), gnd(21, 10), up('+13', 36, -7), gnd(34, 11), gnd(39, 7), up('+13', 45, -17), gnd(45, 11), gnd(61, -5), up('+13', 65, 3), up('+13', 88, 3), gnd(63, 15)],
  tags: [tag('8 LOW', 0, 0, 'l', 'lower keys'), tag('8 HIGH', 0, 6, 'l', 'upper keys'), tag('BRASS', 80, -11, 'r', 'to the amplifier')],
});

/* ---- the amplifier whose gain is the crescendo ---- */
export const amplifier = sheet({
  parts: [
    r('aR58', 4, 7, 5.6e3, 'v', 'With R59, what the tabs work into.'), c('aC49', 8, 4, 47e-6, 'h', 'Keeps steady voltages apart.'), r('aR59', 12, 7, 2.2e3, 'v', 'See R58.'), c('aC50', 16, 7, 1e-9, 'v', 'Against radio.'),
    op('aIC60', 26, 5, 'Makes the strings and the bass louder by one more than R65 over what TR3 lets through to ground.', { name: 'IC60', gbw: 3e6, up: true, limits: SWING }),
    r('aR65', 26, 11, 68e3, 'h', 'The feedback.'), c('aC67', 22, 18, 1e-6, 'v', 'In series with TR3. Below some 600 Hz it is in the way more than TR3 is, so the gain falls off towards the bass: this is what thins the strings.'),
    q('aTR3', 21, 24, 'The volume. No supply is on it: it stands upside down, its collector at ground, and the current into its base opens it like a tap between ground and C67.', { ...mx, flip: true, br: 3.4, note: 'The print says “select”. How well it works upside down decides how loud and how thin the strings are. Its reverse gain isn’t given: recordings of two instruments fit 2.8 and 4.6 best, and we took 3.4.' }),
    r('aR145', 15, 24, 220e3, 'v', 'Keeps a little gain when TR3 is shut, so that the strings never fall quite silent.'),
    c('aC66', 34, 18, 68e-9, 'v', 'With the trimmer, it moves TR3’s base with the sound: less distortion.'), { id: 'aR68', name: 'R68', t: 'R', x: 28, y: 24, v: 1e6, at: 0.5, trim: true, turn: 'h', says: 'Trimmer “min. distortion”.' },
    r('aR73', 28, 29, 220e3, 'h', 'With R72, the crescendo’s voltage becomes TR3’s base current.', under), c('aC74', 32, 32, 10e-9, 'v', 'Smooths it.'), r('aR72', 36, 29, 220e3, 'h', 'See R73.', under),
    r('aR55', 39, 5, 22e3, 'h', 'With the parts to its right: a filter that takes off what is above some 12 kHz, for the delay lines’ sake.'), r('aR56', 46, 5, 22e3, 'h', 'See R55.'), r('aR71', 53, 5, 1e3, 'h', 'Keeps the transistor from oscillating.'), c('aC75', 50, 8, 220e-12, 'v', 'See R55.'), c('aC54', 50, 14, 1.5e-9, 'h', 'See R55.'),
    q('aTR2', 58, 5, 'Repeats the voltage with more current.'), r('aR53', 59, 17, 10e3, 'v', 'Its load.'),
    // the brass's own way in
    r('aR156', 4, 38, 100e3, 'v', 'Holds the tabs at ground.'), c('aC153', 8, 35, 1e-6, 'h', 'Keeps the bias away from the tabs.'), r('aR154', 12, 30, 100e3, 'v', 'With R142, the bias.'), r('aR142', 12, 40, 8.2e3, 'v', 'See R154.'), q('aTR6', 17, 35, 'Makes the brass louder, and bends it: it is driven harder than any other transistor here.'), r('aR155', 18, 29, 10e3, 'v', 'Its load.'), r('aR143', 18, 40, 470, 'v', 'Sets its gain, with R155.'),
    c('aC145', 23, 32, 47e-6, 'h', 'Keeps the bias away from the amplifier.', under), r('aR144', 27, 36, 100e3, 'v', 'Holds C145 at rest.'), r('aR76', 8, 17, 22e3, 'v', 'Brings the brass to the amplifier’s other input. There its gain is R65 over R76 whatever TR3 does: the crescendo doesn’t touch it.'),
  ],
  wires: ['0,4 6,4', '4,4 4,5', '10,4 23,4', '12,4 12,5', '16,4 16,5', '23,6 22,6 22,16', '22,11 24,11', '28,11 34,11', '29,5 37,5', '34,5 34,16', '20,20 20,22', '22,20 20,20', '20,20 15,20 15,22', '20,26 20,28', '23,24 26,24', '24,24 24,29 26,29', '34,20 34,24 30,24', '30,29 34,29', '32,29 32,30', '38,29 41,29',
    '41,5 44,5', '42,5 42,14 48,14', '48,5 51,5', '50,5 50,6', '55,5 56,5', '59,7 59,15', '52,14 59,14', '59,10 63,10',
    '-3,35 6,35', '4,35 4,36', '10,35 15,35', '12,32 12,35', '12,35 12,38', '18,31 18,33', '18,37 18,38', '18,32 21,32', '25,32 27,32 27,34', '27,33 30,33 30,46 0,46 0,20 8,20 8,19', '8,15 8,13 22,13'],
  supplies: [gnd(4, 9), gnd(12, 9), gnd(16, 9), gnd(20, 28), gnd(15, 26), gnd(32, 34), gnd(50, 10), up('+25', 59, 3), up('-15', 59, 19), gnd(4, 40), up('+13', 12, 28), gnd(12, 42), up('+13', 18, 27), gnd(18, 42), gnd(27, 38)],
  tags: [tag('STRINGS', 0, 4, 'l', 'strings, bass'), tag('BRASS', -3, 35, 'l', 'brass'), tag('FADE', 41, 29, 'r', 'crescendo'), tag('DRY', 63, 10, 'r', 'to the ensemble')],
});

/* ---- what a new key sets off ---- */
const finger = (n, y, id) => [w(`KEY ${n}`, 8, y, 'h', `KEY ${n}`, ['down'], `The contact of ${n === 1 ? 'one key' : 'another'}.`, { name: 'Key', by: `FINGER ${n}` }), r(`tR${id}`, 3, y + 3, 820, 'v', 'In each key’s circuit, as in the drawing above.', { name: 'R296' }), c(`tC${id}`, 3, y + 9, 15e-6, 'v', 'The key’s memory. While it fills, the key draws much more current than later.', { name: 'C279' }), r(`tG${id}`, 8, y + 6, 50e3, 'v', 'The two gates of the key.', { name: 'Gates', trim: true, note: 'Stands for both gates’ 100 kΩ side by side.' })];
export const trigger = sheet({
  parts: [
    ...finger(1, 0, 'a'), ...finger(2, 17, 'b'),
    r('tR431', 18, 6, 47, 'v', 'All keys’ current goes through it. A new key fills its C279 with several thousandths of an ampere, and that makes some tenths of a volt here.'), c('tC426', 23, 3, 470e-9, 'h', 'Passes only a jump.'), r('tR429', 27, 6, 47e3, 'v', 'Lets the jump die away again.'),
    r('tR430', 31, 3, 1e3, 'h', 'In front of the comparator.'), r('tR428', 31, 9, 1e3, 'h', 'In front of the comparator.', under), r('tR421', 35, 12, 1e6, 'v', 'Holds this input a little higher, so that the comparator rests at −25 V.'),
    op('tIC427', 40, 6, 'A 709 used as a comparator, which only says which of its two inputs is higher: its output is near −25 V or near ground. For a moment after each new key it goes up to ground, lifts the sustain wire through a diode, and all keys that are no longer held drop at once.', { name: 'IC427', gbw: 3e6, up: true, limits: [-1.4, -23.6] }),
    q('tTR2', 17, 15, 'Holds the keys’ rail at −18 V, and passes their current on to its collector.', { ...pnp }),
    r('tR417', 9, 40, 1e3, 'v', 'With the two below, it sets the rail’s voltage.'), pot('tR422', 9, 45, 2.2e3, 'B', null, 'Trimmer: the rail’s voltage.', { at: 0.945, trim: true }), r('tR423', 9, 50, 1.2e3, 'v', 'See R417.'), c('tC420', 14, 49, 220e-6, 'v', 'Keeps the base still.'),
    r('tR418', 18, 26, 10e3, 'v', 'The current of one key is enough to make 1 V here.'), d('tD415', 23, 28, 'v', 'With the other, it stops the voltage across R418 at 1.3 V, however many keys are down.'), d('tD416', 23, 23, 'v', 'See D415.'),
    r('tR419', 28, 25, 1e3, 'h', 'Into TR1’s base.'), q('tTR1', 33, 25, 'On as long as any key is down. A second key makes no difference to it.'),
    r('tR166', 34, 18, 47e3, 'v', 'Pulls the line up while no key is down.'), r('tR164', 39, 21, 4.7e3, 'h', 'Into TR10’s base.'), d('tD173', 43, 25, 'v', 'Keeps TR10’s base from going far below ground.', back), q('tTR10', 47, 21, 'On while no key is down. The first key turns it off, and its collector jumps up to half of the 25 V.'),
    r('tR165', 48, 15, 4.7e3, 'v', 'Its load.'), r('tR5', 52, 21, 4.7e3, 'v', 'It halves the jump. It belongs to the GATE socket, and is there whether anything is plugged in or not.', { name: 'R5' }), c('tC174', 56, 18, 680e-9, 'h', 'Passes only the jump.'), r('tR175', 62, 18, 5.6e3, 'h', 'Into TR9’s base.'), d('tD176', 66, 22, 'v', 'Empties C174 when TR10 turns on again.', back),
    q('tTR9', 70, 18, 'Empties the crescendo’s capacitor, for a few milliseconds.'), r('tR167', 74, 14, 100, 'h', 'Keeps that current within bounds.'), c('tC168', 78, 18, 22e-6, 'v', 'The crescendo itself: it fills through the slider, in about a second.'),
    pot('tCRE', 82, 10, 25e3, 'A', 'CRESCENDO', 'At one end it takes its voltage from C168, and the strings swell. At the other it takes it from the supply side, and nothing swells.', { name: 'Slider', down: true, note: 'The print says “25k log”.' }), r('tR69', 86, 5, 5.6e3, 'h', 'Fills the capacitor.'), d('tD70', 78, 5, 'h', 'Holds the top of the slider at 15.6 V.', back),
  ],
  wires: ['3,0 6,0', '3,0 3,1', '3,5 3,7', '3,6 6,6 6,4 8,4', '3,17 6,17', '3,17 3,18', '3,22 3,24', '3,23 6,23 6,21 8,21', '10,0 18,0 18,4', '14,0 14,17 10,17', '18,3 21,3', '25,3 29,3', '27,3 27,4', '18,8 18,13', '18,9 29,9', '27,8 27,9', '33,3 35,3 35,5 37,5', '33,9 35,9', '35,9 35,10', '35,7 37,7', '35,7 35,9', '43,6 46,6',
    '9,42 9,43', '9,47 9,48', '11,45 14,45', '15,15 14,15 14,47', '18,17 18,24', '18,20 25,20 25,25 26,25', '23,20 23,21', '23,25 23,26', '23,30 23,32', '30,25 31,25', '34,20 34,23', '34,21 37,21', '41,21 45,21', '43,21 43,23', '48,17 48,19', '48,18 52,18', '52,18 54,18', '52,18 52,19', '58,18 60,18', '64,18 68,18', '66,18 66,20', '71,16 71,14 72,14', '76,14 82,14 82,12', '78,14 78,16', '80,5 84,5', '82,5 82,8', '84,10 88,10', '88,5 90,5'],
  supplies: [gnd(3, 11), up('-11.9', 8, 8), gnd(3, 28), up('-11.9', 8, 25), gnd(35, 14), up('-25', 9, 38), gnd(9, 52), gnd(14, 51), up('-25', 18, 28), up('-25', 23, 32), up('-25', 34, 27), up('+15', 34, 16), gnd(43, 27), gnd(48, 23), gnd(52, 23), up('+25', 48, 13), gnd(66, 24), gnd(71, 20), gnd(78, 20), up('+15', 76, 5), up('+25', 90, 5)],
  tags: [tag('CUT', 46, 6, 'r', 'suppression'), tag('FADE', 88, 10, 'r', 'crescendo')],
});

/* ---- the bass: the lowest of the keys that are down ---- */
const low = (n, x, tone, [R47, R100, R1, C15, D, R15, Dk], last) => ({
  parts: [
    d(D, x, 3, 'v', 'Lets this key’s tone pull current through the row of transistors.'), r(R47, x - 2, 9, 47e3, 'v', 'Brings in the tone, a square wave.'), r(R100, x + 3, 9, 100e3, 'v', 'From the key: only while it is down, or not long let go, does current flow here.'),
    r(R1, x + 3, 15, 1e3, 'v', 'Fills the capacitor when the key goes down.'), c(C15, x + 8, 15, 15e-6, 'v', 'Holds the key for a while after it is let go, so that the note can fade away.'),
    w(`BASS KEY ${n}`, x + 3, 22, 'v', `BASS KEY ${n}`, ['down'], last ? 'The contact of the highest key that the bass listens to.' : 'Each key has a second contact, for the bass.', { name: 'Key', by: `FINGER ${n}` }),
    r(R15, x + 12, 22, 1.5e3, 'v', 'Empties the capacitor when another key goes down.'), d(Dk, x + 12, 27, 'v', 'See the resistor above it.', back),
  ],
  wires: [`${x},0 ${x},1`, `${x},5 ${x},6`, `${x - 2},7 ${x - 2},6 ${x + 3},6 ${x + 3},7`, `${x + 3},11 ${x + 3},13`, `${x + 3},12 ${x + 8},12 ${x + 8},13`, `${x + 3},17 ${x + 3},20`, `${x + 3},19 ${x + 12},19 ${x + 12},20`, `${x + 12},24 ${x + 12},25`, `${x + 3},24 ${x + 3},34`, `${x + 12},29 ${x + 12},31`],
  supplies: [gnd(x + 8, 17)], tags: [tag(`TONE ${n}`, x - 2, 11, 'd', tone)],
});
const lows = [low(1, 16, 'low C', ['bR69', 'bR67', 'bR66', 'bC63', 'bD64', 'bR68', 'bD70']), low(2, 38, 'C♯', ['bR89', 'bR85', 'bR84', 'bC80', 'bD81', 'bR86', 'bD90']), low(3, 60, 'G', ['bR55', 'bR58', 'bR60', 'bC56', 'bD62', 'bR57', 'bD54'], true)];
const pass = 'Passes on what comes from the keys to its right, unless a lower key pulls its base down.', shut = 'From the next lower key. While that is down, it shuts the transistor, and no higher key is heard.', lying = { turn: 'h' };
export const lowest = sheet({
  parts: [
    ...lows.flatMap(g => g.parts),
    r('bR47', 4, 0, 10e3, 'h', 'All of the row’s current comes through it, and becomes a voltage.'), c('bC12', 7, 3, 1e-6, 'v', 'To the clipper.'),
    q('bTR7', 10, 1, 'The end of the row. It is always open.', lying), r('bR65', 10, 7, 220e3, 'v', 'Keeps the transistor above it open.'),
    q('bTR9', 32, 1, pass, lying), r('bR82', 32, 7, 220e3, 'v', 'Keeps the transistor above it open.'), d('bD83', 28, 7, 'v', shut),
    q('bTR6', 54, 1, `${pass} Between this one and the one to its left, seventeen more are left out here, as on Eminent’s diagram.`, lying), r('bR59', 54, 7, 220e3, 'v', 'Keeps the transistor above it open.'), d('bD61', 50, 7, 'v', shut),
    d('bD53', 8, 37, 'v', 'Limits the voltage across R52 to half a volt.'), r('bR52', 13, 37, 10e3, 'v', 'The keys’ current makes a voltage here for as long as one of the twenty is down.'),
    r('bR49', 3, 34, 47e3, 'h', 'In front of the comparator.'), r('bR51', 3, 40, 47e3, 'h', 'In front of the comparator.', under), r('bR40', 6, 30, 1e6, 'v', 'Holds this input a little lower, so that the comparator rests at −25 V.'),
    op('bIC43', -4, 37, 'A 709 as a comparator: near ground while one of the twenty keys is down, at −25 V when none is.', { name: 'IC43', gbw: 3e6, up: true, mx: true, limits: [-1.4, -23.6] }), r('bR50', 20, 45, 47, 'h', 'To the other keys’ capacitors.', under),
  ],
  wires: [...lows.flatMap(g => g.wires), '6,0 8,0', '7,0 7,1', '12,0 30,0', '34,0 52,0', '56,0 60,0', '10,3 10,5', '32,3 32,5', '28,5 28,4 32,4', '28,9 28,12 24,12', '54,3 54,5', '50,5 50,4 54,4', '50,9 50,12 46,12',
    '5,34 63,34', '28,31 72,31', '22,45 72,45 72,31', '6,32 6,34', '8,34 8,35', '13,34 13,35', '8,39 8,40', '13,39 13,40', '5,40 13,40', '10,40 10,42', '1,34 -1,34 -1,36', '1,40 -1,40 -1,38', '-7,37 -11,37', '-9,37 -9,45 18,45'],
  supplies: [gnd(2, 0), up('-5', 10, 9), up('-5', 32, 9), up('-5', 54, 9), up('-25', 6, 28), up('-18', 10, 42), ...lows.flatMap(g => g.supplies)],
  tags: [...lows.flatMap(g => g.tags), tag('LOW TONE', 7, 5, 'l', 'to the clipper'), tag('BASS OFF', -11, 37, 'l', 'envelope')],
});

/* ---- its two octaves, its envelope and its filter ---- */
const half = (x, y, [Cx, C, Ra, D, Rb, Rc, name, text]) => ({
  parts: [c(Cx, x + 2, y, C, 'h', 'Lets only the square’s edges through, as spikes.'), r(Ra, x + 6, y + 3, 100e3, 'v', 'Empties the capacitor.'), d(D, x + 10, y, 'h', 'Passes the spikes that go up.'), r(Rb, x + 14, y + 3, 100e3, 'v', 'Holds this end at ground between two spikes.'), r(Rc, x + 18, y, 10e3, 'h', 'Joins the two registers.'), w(name, x + 24, y, 'h', name, ['on'], text)],
  wires: [`${x + 4},${y} ${x + 8},${y}`, `${x + 6},${y} ${x + 6},${y + 1}`, `${x + 12},${y} ${x + 16},${y}`, `${x + 14},${y} ${x + 14},${y + 1}`, `${x + 20},${y} ${x + 22},${y}`, `${x + 26},${y} 68,${y}`], supplies: [gnd(x + 6, y + 5), gnd(x + 14, y + 5)],
});
const cello = half(30, 7, ['rC1', 6.8e-9, 'rR13', 'rD2', 'rR14', 'rR3', 'CELLO', 'The tab for the 8′ bass, as high as the key.']), contra = half(38, 52, ['rC4', 10e-9, 'rR15', 'rD5', 'rR16', 'rR16a', 'CONTRABASS', 'The tab for the 16′ bass, an octave below the key.']);
export const bass = sheet({
  parts: [
    ...cello.parts, ...contra.parts,
    op('bIC4', 0, 1, 'A 709 with no feedback: whatever comes in, a square wave of 24 V comes out.', { name: 'IC4', gbw: 3e6, up: true, limits: [23.6, 1.4] }), r('bR7', -8, 5, 8.2e3, 'h', 'Holds the input at half the supply.', under), r('bR8', -8, 9, 8.2e3, 'h', 'Holds the other input there too.', under), r('bR3', -14, -4, 47, 'v', 'With C5, it keeps the bass’s square waves out of the supply.'), c('bC5', -18, 2, 220e-6, 'v', 'See R3.'), r('bR6', -14, 2, 1e3, 'v', 'With R3 and R14, 13.4 V.'), r('bR14', -14, 12, 1.2e3, 'v', 'See R6.'), c('bC13', -10, 13, 220e-6, 'v', 'Keeps it still.'),
    r('bR10', 8, 4, 2.2e3, 'v', 'With R15, it halves the square.'), r('bR15', 8, 10, 2.2e3, 'v', 'See R10.'), d('bD16', 12, 7, 'h', 'The 8′ gate: only what is above the envelope’s voltage gets through.'), r('bR17', 16, 10, 100e3, 'v', 'Brings in the envelope’s voltage.'), c('bC34', 20, 7, 1e-6, 'h', 'Takes off the steady voltage.'),
    r('bR19', 10, 26, 100e3, 'h', 'Into the transistor that drives the divider.'), q('bTR1', 15, 26, 'Turns the square upside down, for the divider.'), r('bR22', 16, 21, 2.2e3, 'v', 'Its load.'), c('bC24', 20, 23, 2.7e-9, 'h', 'Passes each edge down to the divider as a short dip.'),
    r('bR20', 31, 20, 3.3e3, 'v', 'With R23 and R21, what feeds the divider.'), r('bR23', 24, 26, 3.3e3, 'v', 'See R20.'), r('bR21', 40, 26, 3.3e3, 'v', 'See R20.'),
    q('bTR5', 25, 38, 'One half of the divider: always one of the two is on. Each dip turns both round, so the wave has half the frequency.', { ...mx, cj: 8e-12 }), q('bTR4', 39, 38, 'The other half.', { cj: 8e-12 }),
    r('bR35', 29, 30, 22e3, 'h', 'Holds the other half on or off.'), c('bC36', 29, 33, 2.2e-9, 'h', 'Remembers for a moment which half was on.', under), r('bR35a', 32, 37, 10e3, 'v', 'Keeps TR4 shut when it should be.'),
    r('bR38', 34, 44, 22e3, 'h', 'Holds the other half on or off.'), c('bC37', 34, 47, 2.2e-9, 'h', 'Remembers for a moment which half was on.', under),
    d('bD27', 24, 52, 'h', 'The 16′ gate: only what is above the envelope’s voltage gets through.'), r('bR32', 28, 55, 100e3, 'v', 'Brings in the envelope’s voltage.'), c('bC30', 33, 52, 1e-6, 'h', 'Takes off the steady voltage.'),
    q('bTR2', 51, 22, 'Shut while a bass key is down. When the last one goes up it opens, and the envelope’s voltage rises: the note fades out, in a time that SUSTAIN LENGTH doesn’t change.', pnp), r('bR25', 47, 19, 33e3, 'v', 'With R28, TR2’s bias.'), r('bR28', 47, 27, 47e3, 'v', 'See R25.'), r('bR11', 52, 27, 22e3, 'v', 'Sets how fast a note ends.'),
    c('bC29', 57, 35, 22e-6, 'v', 'The bass’s envelope. At 0 V the bass is loudest; near 12 V both gates are shut.'), r('bR33', 62, 35, 8.2e3, 'v', 'Sets how fast a note starts.'), q('bTR3', 61, 41, 'Open while a bass key is down.'), r('bR31', 52, 41, 150e3, 'h', 'From the comparator of the drawing above.'), r('bR26', 56, 45, 220e3, 'v', 'With R31, TR3’s bias.'),
    r('rR17', 0, 71, 100e3, 'v', 'Holds the tabs at ground.'), c('rC7', 4, 68, 1e-6, 'h', 'Keeps the bias away from the tabs.'), r('rR6', 8, 65, 10e3, 'v', 'With R18, half of 13 V.'), r('rR18', 8, 71, 10e3, 'v', 'See R6.'),
    r('rR8', 12, 68, 47e3, 'h', 'With R9, C10 and C19, a low-pass filter at some 210 Hz, with a small peak there: it rounds the spikes.'), r('rR9', 19, 68, 47e3, 'h', 'See R8.'), r('rR12', 26, 68, 1e3, 'h', 'Keeps the transistor from oscillating.'), c('rC19', 23, 71, 5.6e-9, 'v', 'See R8.'), c('rC10', 24, 77, 47e-9, 'h', 'See R8.'), q('rTR1', 31, 68, 'Repeats the voltage with more current.'), r('rR20', 32, 81, 10e3, 'v', 'Its load.'),
    c('rC11', 36, 73, 10e-6, 'h', 'Takes off the steady voltage.'), pot('bVOL', 40, 75, 5e3, 'A', 'VOLUME BASS', 'The bass’s own volume.', { name: 'Slider', note: 'The print doesn’t say how its resistance is spread along the way. We took a logarithmic one, as CRESCENDO has.' }), r('rR57', 46, 75, 10e3, 'h', 'Joins the bass to the strings.'), c('rC48', 52, 75, 220e-9, 'h', 'See R57.'),
  ],
  wires: [...cello.wires, ...contra.wires, '-14,-2 -14,-1', '-14,-1 -14,0', '-14,-1 -18,-1 -18,0', '-14,4 -14,10', '-14,7 -11,7', '-11,5 -11,9', '-11,5 -10,5', '-11,9 -10,9', '-14,7 -18,7', '-10,11 -10,10 -14,10', '-6,5 -5,5 -5,0 -3,0', '-9,0 -5,0', '-6,9 -3,9 -3,2', '3,1 8,1 8,2', '8,6 8,8', '8,7 10,7', '14,7 18,7', '16,7 16,8', '22,7 30,7',
    '6,1 6,26 8,26', '12,26 13,26', '16,23 16,24', '16,23 18,23', '22,23 40,23', '31,22 31,23', '24,23 24,24', '40,23 40,24', '24,28 24,36', '40,28 40,36', '24,30 27,30', '26,30 26,33 27,33', '31,30 35,30 35,38 37,38', '31,33 35,33', '32,33 32,35', '40,34 43,34 43,44 36,44', '43,44 43,47 36,47', '32,44 28,44 28,38 27,38', '32,47 28,47 28,44',
    '24,34 19,34 19,52 22,52', '26,52 31,52', '28,52 28,53', '35,52 38,52', '52,18 52,20', '47,21 47,22', '47,22 49,22', '47,22 47,25', '47,29 47,41 50,41', '45,31 47,31', '52,24 52,25', '52,29 52,33', '52,31 62,31 62,33', '57,31 57,33', '62,37 62,39', '54,41 59,41', '56,41 56,43',
    '68,7 68,61 -4,61 -4,68 2,68', '0,68 0,69', '6,68 10,68', '8,67 8,68', '8,68 8,69', '14,68 17,68', '16,68 16,77 22,77', '21,68 24,68', '23,68 23,69', '28,68 29,68', '26,77 32,77', '32,70 32,79', '32,73 34,73', '38,73 40,73', '42,75 44,75', '48,75 50,75', '54,75 57,75'],
  supplies: [...cello.supplies, ...contra.supplies, up('+25', -14, -6), gnd(-18, 4), gnd(-14, 14), gnd(-10, 15), gnd(8, 12), up('+25', 16, 19), gnd(16, 28), up('+25', 31, 18), gnd(24, 40), gnd(40, 40), gnd(32, 39), up('+25', 47, 17), gnd(57, 37), gnd(62, 43), up('+25', 56, 47), gnd(0, 73), up('+13', 8, 63), gnd(8, 73), gnd(23, 73), up('+15', 32, 66), gnd(32, 83), gnd(40, 77)],
  tags: [tag('LOW TONE', -9, 0, 'u', 'lowest tone'), tag('HALF', -18, 7, 'l', '13.4 V'), tag('HALF', 52, 18, 'u', '13.4 V'), tag('S', 16, 12, 'd', 'envelope'), tag('S', 28, 57, 'd', 'envelope'), tag('S', 52, 33, 'd', 'envelope'), tag('BASS OFF', 45, 31, 'l', 'a key?'), tag('STRINGS', 57, 75, 'r', 'to the amplifier')],
});

/* ---- the two sweeps, and three phases of each ---- */
const amp741 = (id, x, y, says, more) => op(id, x, y, says, { name: `IC${id.replace(/\D/g, '')}`, gbw: 1e6, limits: SWING, ...more });
const wobble = (y, [IC, C, R1, P, Rt, Rb, Rs, Rd, Ra, Ca, Rb2, Cb, Rf, Rc, Cc, IC2], v, what) => ({
  parts: [
    amp741(IC, 10, y, `Makes a square wave: its output flips each time ${C.slice(1)} has followed it far enough. This is ${what}.`), c(C, 4, y + 5, v.C, 'v', 'Sets the speed, with the resistors above.'), r(R1, 8, y - 6, v.R, 'h', 'Fills and empties the capacitor.'),
    { id: P, name: P.slice(1), t: 'R', x: 14, y: y - 6, v: 1e6, at: v.at, trim: true, turn: 'h', says: `Trimmer: ${what}’s speed.`, note: 'We turned it until the speed was that of a recorded unit.' },
    r(Rt, 12, y + 7, 56e3, 'h', 'With the one to its left, it decides how far the capacitor has to go.'), r(Rb, 7, y + 10, 15e3, 'v', 'See the one to its right.'),
    r(Rs, 21, y, v.Rs, 'h', 'Makes the square smaller, with the one after it.'), r(Rd, 24, y + 3, 6.8e3, 'v', 'See the one before it.'),
    r(Ra, 28, y, v.F, 'h', 'From here to the amplifier: a low-pass filter that leaves nearly a sine of the square.'), c(Ca, 31, y + 3, v.Ca, 'v', 'Part of the filter.'), r(Rb2, 35, y, v.F, 'h', 'Part of the filter.'), c(Cb, 38, y + 3, v.Cb, 'v', 'Part of the filter.'), r(Rc, 42, y, v.F, 'h', 'Part of the filter.'), c(Cc, 51, y - 4, v.Cc, 'h', 'Part of the filter.'), r(Rf, 46, y - 8, v.F, 'h', 'Part of the filter.'),
    amp741(IC2, 51, y + 1, 'Its output is the sweep’s first phase.'),
  ],
  wires: [`7,${y - 1} 4,${y - 1}`, `4,${y - 6} 4,${y - 1}`, `4,${y - 1} 4,${y + 3}`, `4,${y - 6} 6,${y - 6}`, `10,${y - 6} 12,${y - 6}`, `16,${y - 6} 17,${y - 6} 17,${y}`, `13,${y} 19,${y}`, `7,${y + 1} 7,${y + 8}`, `7,${y + 7} 10,${y + 7}`, `14,${y + 7} 17,${y + 7} 17,${y}`,
    `23,${y} 26,${y}`, `24,${y} 24,${y + 1}`, `30,${y} 33,${y}`, `31,${y} 31,${y + 1}`, `37,${y} 40,${y}`, `38,${y} 38,${y + 1}`, `44,${y} 48,${y}`, `46,${y} 46,${y - 4} 49,${y - 4}`, `38,${y} 38,${y - 8} 44,${y - 8}`, `48,${y - 8} 56,${y - 8} 56,${y + 1}`, `53,${y - 4} 56,${y - 4}`, `54,${y + 1} 60,${y + 1}`],
  supplies: [gnd(4, y + 7), gnd(7, y + 12), gnd(24, y + 5), gnd(31, y + 5), gnd(38, y + 5)],
});
const fast = wobble(0, ['cIC98', 'cC100', 'cR101', 'cP71', 'cR97', 'cR99', 'cR68', 'cR96', 'cR65', 'cC95', 'cR64', 'cC94', 'cR61', 'cR93', 'cC92', 'cIC88'], { C: 68e-9, R: 2.2e6, at: 0.585, Rs: 5.6e3, F: 680e3, Ca: 56e-9, Cb: 180e-9, Cc: 5.6e-9 }, 'the fast sweep');
const slowly = wobble(30, ['cIC47', 'cC46', 'cR43', 'cP48', 'cR50', 'cR49', 'cR45', 'cR42', 'cR44', 'cC40', 'cR39', 'cC38', 'cR35', 'cR37', 'cC30', 'cIC26'], { C: 680e-9, R: 1.8e6, at: 0.61, Rs: 8.2e3, F: 1e6, Ca: 120e-9, Cb: 680e-9, Cc: 56e-9 }, 'the slow sweep');
const joins = 'Adds the fast sweep to the slow one.', third = 'Turns the sum of the other two upside down. Three sines a third of a turn apart add up to nothing, so what is left is the third phase.';
export const sweeps = sheet({
  parts: [
    ...fast.parts, ...slowly.parts,
    r('cR90', 48, 7, 10e3, 'v', 'Holds the + input at ground.'),
    r('cR84', 62, 1, 470e3, 'h', 'With C83 and R82, it makes the fast sweep’s second phase, about a third of a turn away.', under), amp741('cIC78', 71, 2, 'Gives the fast sweep’s second phase.'), c('cC83', 71, -3, 47e-9, 'h', 'See R84.'), r('cR82', 71, -7, 820e3, 'h', 'See R84.'), r('cR79', 68, 8, 10e3, 'v', 'Holds the + input at ground.'),
    c('cC59', 59, 14, 15e-6, 'h', 'Keeps steady voltages out.'), r('cR34', 65, 14, 22e3, 'h', joins), c('cC23', 81, 9, 15e-6, 'h', 'Keeps steady voltages out.'), r('cR22', 87, 9, 22e3, 'h', joins),
    r('cR33', 48, 38, 10e3, 'v', joins), r('cR31', 44, 38, 22e3, 'v', joins),
    r('cR20', 62, 31, 820e3, 'h', 'With C13 and R16, it makes the slow sweep’s second phase.', under), amp741('cIC15', 71, 32, 'Gives the slow sweep’s second phase, with the fast one’s added.'), c('cC13', 71, 27, 220e-9, 'h', 'See R20.'), r('cR16a', 71, 23, 1.5e6, 'h', 'See R20.', { name: 'R16', note: 'The diagram gives this number to two resistors; the picture of the board has 10 here.' }), r('cR25', 68, 40, 10e3, 'v', joins), r('cR21', 64, 40, 22e3, 'v', joins),
    r('cR12', 82, 32, 33e3, 'h', third), r('cR16', 87, 24, 33e3, 'v', third), r('cR11', 95, 27, 33e3, 'h', third), amp741('cIC3', 95, 33, third), r('cR7', 88, 40, 27e3, 'v', 'Holds the + input at ground.'), r('cR6', 92, 40, 10e3, 'v', 'Holds the + input at ground.'), c('cC2', 96, 40, 680e-9, 'v', 'Keeps it still.'),
    r('cR28', 56, 41, 220, 'v', 'To the first delay line’s clock.'), r('cR19', 77, 41, 220, 'v', 'To the second line’s clock.'), r('cR9', 101, 41, 220, 'v', 'To the third line’s clock.'),
  ],
  wires: [...fast.wires, ...slowly.wires, '48,2 48,5', '56,1 56,14 57,14', '61,14 63,14', '67,14 69,14', '64,1 68,1', '64,1 64,-7 69,-7', '64,-3 69,-3', '73,-7 77,-7 77,2', '73,-3 77,-3', '74,2 77,2', '77,2 77,9 79,9', '83,9 85,9', '89,9 91,9', '68,3 68,6',
    '48,32 48,36', '42,36 48,36', '64,31 68,31', '64,31 64,23 69,23', '64,27 69,27', '73,23 77,23 77,32', '73,27 77,27', '74,32 80,32', '68,33 68,38', '62,38 68,38', '56,22 56,18 87,18 87,22', '84,32 92,32', '87,26 87,32', '89,32 89,27 93,27', '97,27 101,27 101,33', '98,33 101,33', '92,34 92,38', '88,38 96,38', '56,31 56,39', '77,32 77,39', '101,33 101,39', '56,43 56,45', '77,43 77,45', '101,43 101,45'],
  supplies: [...fast.supplies, ...slowly.supplies, gnd(48, 9), gnd(68, 10), gnd(48, 40), gnd(44, 40), gnd(68, 42), gnd(64, 42), gnd(88, 42), gnd(92, 42), gnd(96, 42)],
  tags: [tag('FAST 1', 69, 14, 'r', 'fast, first phase'), tag('FAST 1', 42, 36, 'u', 'fast, 1st'), tag('FAST 2', 91, 9, 'r', 'fast, second phase'), tag('FAST 2', 62, 38, 'l', 'fast, 2nd'), tag('SWEEP 1', 56, 45, 'd'), tag('SWEEP 2', 77, 45, 'd'), tag('SWEEP 3', 101, 45, 'd')],
});

/* ---- one of the three delay lines, with its clock and its filter ---- */
const twin = (x, s, [TR, R5, D3, R4, D13, Rc]) => [
  q(TR, x, 14, 'One half of the clock: always one of the two is on.', { ...pnp, ...(s > 0 ? mx : {}), cj: 8e-12 }), r(R5, x + 3 * s, 11, 5.6e3, 'v', 'Shuts its transistor quickly.'), d(D3, x + 7 * s, 14, 'h', 'Protects the transistor’s base from the high voltage on the other side.', s > 0 ? {} : back),
  r(R4, x + 11 * s, 11, 1.5e3, 'v', 'With the diode above it, it lets the capacitor charge only as high as the wire at the top.'), d(D13, x + 11 * s, 4, 'v', 'The higher the wire above it, the longer the capacitor takes to run down, and the slower the clock.', back), r(Rc, x - s, 26, 1e3, 'v', 'Its load. The wave on it steps the delay line.'),
];
export const line = sheet({
  parts: [
    r('mR26', 2, 3, 3.3e3, 'v', 'The sweep’s load.'), c('mC27', 6, 3, 100e-9, 'v', 'Keeps the clock out of the sweep.'), c('mC25', 10, 0, 220e-6, 'h', 'Passes the sweep and keeps the steady voltages apart.'), r('mR16', 16, 0, 680, 'h', 'The sweep comes in here.'),
    r('mR10', 20, -4, 10e3, 'v', 'Holds the wire up. The clock’s own current flows into it through the two diodes, so the faster the clock, the higher the wire, and the slower the clock: it steadies itself.'), c('mC22', 24, 3, 220e-9, 'v', 'Keeps the wire still between two steps of the clock.'), d('mD9', 67, 4, 'v', 'Starts the clock when the power comes on.', back),
    r('mR8', 18, 8, 100, 'h', 'Keeps the clock out of the supply.', under), c('mC1', 23, 11, 220e-6, 'v', 'See R8.'),
    ...twin(28, 1, ['mTR2', 'mR2', 'mD3', 'mR4', 'mD13', 'mR20']), ...twin(62, -1, ['mTR1', 'mR12', 'mD11', 'mR14', 'mD15', 'mR7']),
    c('mC18', 33, 21, 560e-12, 'h', 'Shuts the other transistor, for as long as it takes to run down.'), r('mR19', 39, 26, 39e3, 'v', 'Runs C18 down. It sets the clock’s middle speed.'), c('mC5', 57, 21, 560e-12, 'h', 'Shuts the other transistor, for as long as it takes to run down.'), r('mR6', 51, 26, 39e3, 'v', 'Runs C5 down.'),
    r('mR34', 9, 36, 1e3, 'h', 'Keeps the clock out of the sound’s supply.'), c('mC33', 13, 39, 33e-6, 'v', 'See R34.'), r('mR31', 20, 39, 18e3, 'v', 'With R29, the line’s bias.'), r('mR29', 20, 48, 22e3, 'v', 'See R31.'), r('mR28', 4, 44, 10e3, 'h', 'The sound comes in here.', under), c('mC24', 10, 44, 10e-6, 'h', 'Keeps the bias away from the amplifier.', under), c('mC23', 16, 48, 1e-9, 'v', 'With R28, it takes off what is too high for the line.'),
    { id: 'mIC', name: 'TCA350Y', t: 'L', x: 30, y: 44, stages: 185, says: '185 little capacitors in a row, with a transistor between each two. At every step of the clock each hands its charge on to the next, like a chain of people passing buckets. So the sound comes out 185 steps later than it went in. Slower steps, longer delay; and while the delay grows, the pitch is a little flat.', note: 'We don’t have its data sheet. The number of stages is the one in Eminent’s patent. Our model passes the sound on without loss or noise, and gives it out for half of each cycle. Its supply pins aren’t drawn.' },
    r('mR32', 40, 38, 1e3, 'v', 'With R35, TR3’s bias.'), r('mR33', 45, 38, 1e3, 'v', 'Sets TR3’s current.'), q('mTR3', 44, 42, 'A steady current for the last transistor in the chip.', pnp), r('mR35', 40, 50, 15e3, 'v', 'See R32.'),
    r('mR36', 49, 44, 22e3, 'h', 'This filter and the next one take the clock’s steps off the sound, and all above some 6 kHz with them.'), r('mR52', 56, 44, 22e3, 'h', 'See R36.'), r('mR51', 63, 44, 1e3, 'h', 'Keeps the transistor from oscillating.'), c('mC44', 60, 47, 47e-12, 'v', 'See R36.'), c('mC37', 61, 51, 8.2e-9, 'h', 'See R36.'), q('mTR5', 68, 44, 'Repeats the voltage with more current.'), r('mR49', 69, 56, 10e3, 'v', 'Its load.'),
    r('mR50', 26, 64, 22e3, 'h', 'See R36.'), r('mR48', 33, 64, 22e3, 'h', 'See R36.'), r('mR45', 40, 64, 1e3, 'h', 'Keeps the transistor from oscillating.'), c('mC47', 37, 67, 560e-12, 'v', 'See R36.'), c('mC46', 38, 72, 2.7e-9, 'h', 'See R36.'), q('mTR4', 45, 64, 'Repeats the voltage with more current.'),
    pot('mP39', 46, 77, 2.2e3, 'B', null, 'Trimmer: this line’s volume beside the other two.', { at: 0.7, trim: true }), c('mC42', 51, 77, 330e-9, 'h', 'Takes off the steady voltage.'), r('mR41', 55, 80, 10e3, 'v', 'Holds this end at ground.'), r('mR38', 60, 77, 15e3, 'h', 'Joins the three lines.', { note: 'The board has a second one of 15 kΩ, R17, which is not connected on the sheet: the line between its point B and this one’s point A is the board’s edge, not a wire. So it isn’t drawn.' }),
  ],
  wires: ['0,0 8,0', '2,0 2,1', '6,0 6,1', '12,0 14,0', '18,0 67,0', '20,-2 20,0', '24,0 24,1', '39,0 39,2', '51,0 51,2', '67,0 67,2', '67,6 67,8', '20,8 67,8', '23,8 23,9', '27,8 27,12', '31,8 31,9', '59,8 59,9', '63,8 63,12', '30,14 33,14', '31,13 31,14', '37,14 39,14', '39,13 39,14', '39,6 39,9', '60,14 57,14', '59,13 59,14', '53,14 51,14', '51,13 51,14', '51,6 51,9',
    '39,14 39,18 48,18 48,21 55,21', '51,14 51,16 42,16 42,21 35,21', '39,21 39,24', '51,21 51,24', '27,16 27,24', '27,21 31,21', '63,16 63,24', '59,21 63,21', '27,22 23,22 23,33 28,33 28,41', '63,22 68,22 68,31 32,31 32,41',
    '5,36 7,36', '11,36 20,36 20,37', '13,36 13,37', '20,41 20,46', '20,44 25,44', '0,44 2,44', '6,44 8,44', '12,44 20,44', '16,44 16,46', '35,44 47,44', '45,44 45,44', '40,36 45,36', '40,35 40,36', '40,40 40,42', '40,42 42,42', '40,42 40,48', '51,44 54,44', '52,44 52,51 59,51', '58,44 61,44', '60,44 60,45', '65,44 66,44', '69,46 69,54', '63,51 69,51',
    '69,53 72,53 72,61 22,61 22,64 24,64', '28,64 31,64', '29,64 29,72 36,72', '35,64 38,64', '37,64 37,65', '42,64 43,64', '46,66 46,75', '40,72 46,72', '48,77 49,77', '53,77 58,77', '55,77 55,78', '62,77 64,77'],
  supplies: [gnd(2, 5), gnd(6, 5), up('+21', 20, -6), gnd(24, 5), up('+21', 16, 8), gnd(23, 13), gnd(27, 28), gnd(39, 28), gnd(51, 28), gnd(63, 28), up('+21', 5, 36), gnd(13, 41), gnd(20, 50), gnd(16, 50), gnd(40, 52), up('+21', 69, 42), gnd(60, 49), gnd(69, 58), up('+21', 46, 62), gnd(37, 69), gnd(46, 79), gnd(55, 82)],
  tags: [tag('SWEEP', 0, 0, 'l', 'sweep'), tag('DRY', 0, 44, 'l', 'sound'), tag('CHIP +', 40, 35, 'u', 'from R34'), tag('CHIP +', 20, 36, 'r', 'to R33'), tag('WET', 64, 77, 'r', 'to the output')],
});

/* ---- the way out: with the ensemble or without, loud or soft ---- */
export const output = sheet({
  parts: [
    c('oC4', 4, 0, 100e-9, 'h', 'Holds back steady voltages.'), r('oR2', 8, 3, 100e3, 'v', 'Holds this end at ground.'), r('oR1', 12, 0, 470e3, 'h', 'Makes the plain sound as loud as that of the three lines.'), w('MODa', 18, 0, 'h', 'MODULATION', ['off'], 'The ensemble’s button: one side of the switch.', { name: 'MODULATION' }),
    c('oC131', 4, 8, 1e-6, 'h', 'Holds back steady voltages.'), r('oR133', 8, 11, 47e3, 'v', 'Holds this end at ground.'), w('MODb', 18, 8, 'h', 'MODULATION', ['on'], 'The other side. With the ensemble on, nothing of the plain sound comes through.', { name: 'MODULATION' }),
    r('oR130', 24, 3, 15e3, 'v', 'The three lines’ sum works into it.'), r('oR120', 28, 0, 56e3, 'h', 'After it, the expression pedal’s light-dependent resistor can short the sound to ground.'), c('oC126', 34, 0, 47e-6, 'h', 'Keeps steady voltages apart.'), r('oR127', 38, 5, 100e3, 'v', 'Holds the input at ground.'),
    op('oIC129', 44, 1, 'The output amplifier: eight times.', { name: 'IC129', gbw: 1e6, up: true, limits: SWING }), r('oR132', 44, 7, 68e3, 'h', 'With R128, the gain.'), r('oR128', 40, 10, 10e3, 'v', 'See R132.'), r('oR137', 52, 1, 100, 'h', 'Protects the amplifier.'), c('oC146', 58, 1, 100e-6, 'h', 'Takes off the steady voltage.'), pot('oVOL', 63, 3, 5e3, 'A', 'VOLUME', 'The last of the sliders.', { name: 'Slider', note: 'The print doesn’t say how its resistance is spread along the way. We took a logarithmic one, as CRESCENDO has.' }),
    c('oC195', 12, 20, 220e-12, 'h', 'With R179, C180 and the transistor: only what is above some 18 kHz.'), r('oR179', 16, 24, 27e3, 'v', 'See C195.'), c('oC180', 20, 20, 220e-12, 'h', 'See C195.'), r('oR169', 24, 17, 120e3, 'v', 'Bias.'), r('oR181', 24, 23, 120e3, 'v', 'Bias.'), r('oR170', 28, 20, 1e3, 'h', 'Keeps the transistor from oscillating.'), q('oTR8', 33, 20, 'Repeats the voltage with more current.'), r('oR178', 34, 30, 2.2e3, 'v', 'Its load.'), c('oC177', 50, 27, 1e-6, 'h', 'Takes off the steady voltage.'), r('oR192', 56, 27, 10e3, 'h', 'Adds the very top to the soft output.'),
    c('oC188', 4, 42, 1e-6, 'h', 'Keeps the bias away.'), r('oR191', 8, 39, 47e3, 'v', 'Bias.'), r('oR187', 8, 45, 47e3, 'v', 'Bias.'), r('oR172', 12, 42, 22e3, 'h', 'From here to the second transistor: a steep low-pass filter at some 900 Hz.'), c('oC162', 22, 50, 27e-9, 'h', 'See R172.'), r('oR163', 19, 42, 22e3, 'h', 'See R172.'), c('oC134', 23, 45, 1.5e-9, 'v', 'See R172.'), r('oR161', 26, 42, 1e3, 'h', 'Keeps the transistor from oscillating.'), q('oTR7', 31, 42, 'Repeats the voltage with more current.'), r('oR135', 32, 53, 10e3, 'v', 'Its load.'),
    r('oR160', 38, 47, 22e3, 'h', 'See R172.'), r('oR182', 45, 47, 22e3, 'h', 'See R172.'), c('oC186', 49, 50, 6.8e-9, 'v', 'See R172.'), c('oC171', 49, 55, 12e-9, 'h', 'See R172.'), r('oR185', 52, 47, 1e3, 'h', 'Keeps the transistor from oscillating.'), q('oTR11', 57, 47, 'Repeats the voltage with more current.'), r('oR184', 58, 60, 2.2e3, 'v', 'Its load.'), c('oC183', 63, 52, 1e-6, 'h', 'Takes off the steady voltage.'), r('oR193', 69, 52, 10e3, 'h', 'Adds the bottom to the soft output.'),
    c('oC196', 4, 66, 100e-9, 'h', 'Holds back steady voltages.'), r('oR189', 12, 66, 56e3, 'h', 'With R197, a little of everything.', under), c('oC190', 12, 62, 820e-12, 'h', 'See R189.'), r('oR197', 20, 66, 33e3, 'h', 'See R189.', under), r('oR194', 76, 60, 10e3, 'v', 'The three ways work into it.'),
  ],
  wires: ['0,0 2,0', '6,0 10,0', '8,0 8,1', '14,0 16,0', '0,8 2,8', '6,8 16,8', '8,8 8,9', '20,0 26,0', '20,8 22,8 22,0', '24,0 24,1', '30,0 32,0', '36,0 41,0', '38,0 38,3', '41,2 40,2 40,8', '40,7 42,7', '46,7 48,7 48,1', '47,1 50,1', '54,1 56,1', '60,1 63,1', '65,3 80,3',
    '68,3 68,14 0,14 0,66 2,66', '0,20 10,20', '0,42 2,42', '14,20 18,20', '16,20 16,22', '22,20 26,20', '24,19 24,20', '24,20 24,21', '30,20 31,20', '34,22 34,28', '16,26 16,27 34,27', '34,27 48,27', '52,27 54,27', '58,27 74,27 74,66',
    '6,42 10,42', '8,41 8,42', '8,42 8,43', '14,42 17,42', '15,42 15,50 20,50', '21,42 24,42', '23,42 23,43', '28,42 29,42', '32,44 32,51', '24,50 32,50', '32,47 36,47', '40,47 43,47', '41,47 41,55 47,55', '47,47 50,47', '49,47 49,48', '54,47 55,47', '58,49 58,58', '51,55 58,55', '58,52 61,52', '65,52 67,52', '71,52 74,52', '6,66 10,66', '8,66 8,62 10,62', '14,62 16,62 16,66', '14,66 18,66', '22,66 74,66', '74,56 80,56', '76,56 76,58'],
  supplies: [gnd(8, 5), gnd(8, 13), gnd(24, 5), gnd(38, 7), gnd(40, 12), gnd(63, 5), up('+13', 24, 15), gnd(24, 25), up('+13', 34, 18), gnd(34, 32), up('+13', 8, 37), gnd(8, 47), gnd(23, 47), up('+13', 32, 40), gnd(32, 55), gnd(49, 52), up('+13', 58, 45), gnd(58, 62), gnd(76, 62)],
  tags: [tag('DRY', 0, 0, 'l', 'plain'), tag('WET', 0, 8, 'l', 'three lines'), tag('HIGH', 80, 3, 'r', 'HIGH OUTPUT'), tag('LOW', 80, 56, 'r', 'LOW OUTPUT')],
});
