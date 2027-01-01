// The Korg MS-20's sound circuits, redrawn from pages 4 and 5 of its service manual and from the drawing of its later filter board, KLM-307, with the numbers printed there.
// The inside of the KORG35 isn't in the manual: it is redrawn from figure 1 of Tim Stinchcombe's study, after what Korg gave out in 2000.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
// Korg numbers the parts of each board from 1. Here the ids of the second board (KLM-128) begin with s, the third's (KLM-129) with e, the later filter's with k, the chips' insides with h and l.
import { sheet } from '../engine/sheet.js';

const named = id => /^[a-z]/.test(id) ? { name: id.replace(/^[a-z]+/, '').replace(/([A-Z]\d+)[a-d]$/, '$1') } : {};
const part = t => (id, x, y, v, turn, says, more) => ({ id, ...named(id), t, x, y, v, turn, says, ...more });
const r = part('R'), c = part('C');
const d = (id, x, y, turn, says, more) => ({ id, ...named(id), t: 'D', x, y, turn, says, ...more });
const q = (id, x, y, says, more) => ({ id, ...named(id), t: 'Q', x, y, says, ...more });
const op = (id, x, y, says, more) => ({ id, ...named(id), t: 'A', x, y, gbw: 3e6, says, ...more });
const pot = (id, x, y, v, taper, knob, says, more) => ({ id, ...named(id), t: 'P', x, y, v, taper, knob, at: 0.5, says, ...more });
const fet = (id, x, y, kind, says, more) => ({ id, ...named(id), t: 'J', x, y, ...FETS[kind], says, note: 'Its curve isn’t in the manual; ours is a middling one for its type.', ...more });
const FETS = { O: { idss: 1.0e-3, vp: -1.3 }, GR: { idss: 4e-3, vp: -2.4 }, chip: { idss: 3e-3, vp: -1.5 } };
const FET = { gbw: 3e6 };   // TL081 and CA3140: 3 to 4 MHz
const up = (net, x, y) => ({ net, x, y }), gnd = (x, y) => ({ net: 'gnd', x, y }), tag = (name, x, y, side = 'r', text) => ({ tag: name, x, y, side, ...(text ? { text } : {}) });
const pnp = { pnp: true }, mx = { mx: true }, under = { under: true }, rails = { rails: true };

/* ---- 1. from a voltage to a current: linear for the keys, exponential for everything else ---- */
const scale = 'One of eight resistors of 100 kΩ, matched to 0.1 %. SCALE chooses how many are in the way: one for 4′, two for 8′, four for 16′, all eight for 32′. Twice the resistance, half the current, an octave lower.';
const foot = (on, x, when) => ({ id: `SW-2${on}`, name: 'SCALE', t: 'W', x, y: 7, sw: 'SCALE', when: [when], says: `Closed at ${when}: it passes the current round the resistors to its right.` });
export const pitch = sheet({
  parts: [
    ...['R25', 'R27', 'R26', 'R24', 'R23', 'R22', 'R21', 'R20'].map((id, i) => r(id, 4 + 5 * i, 10, 100e3, 'h', scale, under)),
    foot('a', 7, '4′'), foot('b', 12, '8′'), foot('c', 22, '16′'),
    op('IC3', 49, 11, 'Holds its − input at 0 V. All the current that the keys’ voltage pushes through the resistors must then go through the left transistor.', FET),
    c('C5', 52, 8, 100e-12, 'v', 'Keeps the amplifier from ringing.'),
    q('Q6a', 56, 8, 'Half of a matched pair. It carries the keys’ current.'),
    q('Q6b', 62, 8, 'The other half draws the oscillator’s current. With both bases at 0 V it is a copy of the keys’; each 18 mV between the bases doubles or halves it. So the keys act in hertz for each volt, and modulation in octaves for each volt.', mx),
    r('R28', 55, 11, 10e3, 'h', 'Between the amplifier and the pair’s emitters.', under),
    d('D5', 59, 14, 'v', 'Protects the pair: it conducts only if the emitters would go above ground.'),
    r('R18', 64, 11, 100, 'v', 'With R19, it cuts the trimmer’s ±15 V to ±3 mV.'),
    r('R19', 67, 8, 470e3, 'h', 'From the trimmer.', under),
    pot('VR1', 72, 8, 100e3, 'B', null, 'Trimmer: tunes the oscillator, over some four semitones.', { ...mx, trim: true, name: 'VR1', at: 0.198 }),
    r('R203', 37, 17, 220e3, 'v', 'With R201: 68 mV, the source of a trickle of current.'), r('R201', 37, 21, 1e3, 'v', 'See R203.'),
    r('R202', 41, 19, 10e6, 'h', 'Lets 7 nA into the input, a thousandth of what a low key sends at 8′. It must make up for some small loss; the manual doesn’t say for what.', under),
    op('IC4b', 46, -4, 'Adds what modulates the pitch, and turns it upside down.', { name: 'IC4' }),
    r('R39', 46, -8, 110e3, 'h', 'Sets how much modulation there is: a little over 1 octave for each volt.'),
    r('R37', 43, 0, 33e3, 'v', 'Balances the input’s small currents.'),
    r('R40', 52, -4, 5.11e3, 'h', 'With R38, it divides the modulation by 52, so that a volt becomes about the 18 mV that an octave takes.', under),
    r('R38', 57, -2, 100, 'v', 'See R40. It also serves the second oscillator’s pair, which hangs on the same wire.'),
    r('R44', 38, -5, 100e3, 'h', 'From the EG1 knob.', under), pot('VR16', 33, -5, 100e3, 'A', 'EG1/EXT', 'How far envelope 1 moves the pitch, or what is patched into its place.'),
    r('R43', 38, 2, 100e3, 'h', 'From the MG knob.', under), pot('VR15', 33, 2, 100e3, 'A', 'MG/T.EXT', 'Vibrato: how far the modulation generator moves the pitch, or what is patched into its place.'),
    r('R36', 38, -12, 10e6, 'h', 'So large that the tuning knob moves the pitch by only a semitone or two.', under), pot('VR11', 33, -12, 100e3, 'B', 'MASTER TUNE', 'Tunes both oscillators.'),
  ],
  wires: ['0,10 2,10', '6,10 7,10', '11,10 12,10', '16,10 17,10', '21,10 22,10', '26,10 27,10', '31,10 32,10', '36,10 37,10', '41,10 46,10', '7,9 7,10', '12,9 12,10', '22,9 22,10', '7,5 57,5 57,6', '44,5 44,10', '46,12 46,13',
    '52,10 52,11', '52,11 53,11', '52,6 52,5', '54,8 54,-4', '57,10 57,11 61,11 61,10', '59,11 59,12', '61,6 61,4', '64,8 64,9', '64,8 65,8', '69,8 70,8', '37,19 39,19', '43,19 44,19 44,10',
    '43,-5 42,-5 42,-8 44,-8', '48,-8 50,-8 50,-4', '49,-4 50,-4', '43,-3 43,-2', '54,-4 57,-4', '35,-5 36,-5', '40,-5 42,-5', '35,2 36,2', '40,2 41,2 41,-5', '35,-12 36,-12', '40,-12 41,-12 41,-5'],
  supplies: [gnd(46, 13), gnd(59, 16), gnd(64, 13), up('+15', 72, 6), up('-15', 72, 10), up('+15', 37, 15), gnd(37, 23), gnd(43, 2), gnd(57, 0), gnd(33, -3), gnd(33, 4), up('+15', 33, -14), up('-15', 33, -10)],
  tags: [tag('KEYS', 0, 10, 'l', 'keys’ voltage'), tag('I1', 61, 4, 'u', 'to C2'), tag('EG1', 33, -7, 'l', 'envelope 1'), tag('TOTAL', 33, 0, 'l', 'MG')],
});

/* ---- 2. the first oscillator, and the shapes made of its saw ---- */
const wave = (k, y, when) => ({ id: `SW-1${k}`, name: 'WAVE FORM', t: 'W', x: 61, y, turn: 'h', sw: 'WAVE 1', when: [when], says: 'One position of the first oscillator’s WAVE FORM switch.' });
export const oscillator = sheet({
  parts: [
    c('C2', 18, 0, 6200e-12, 'v', 'The heart of the oscillator. The pitch’s current pulls its lower end down from the supply; when that has fallen to 7.5 V, it is emptied at once and starts again. Smaller: higher.'),
    fet('Q5', 17, 15, 'O', 'Keeps the pair’s collector at a steady voltage while C2 moves. Its gate is at ground.'),
    r('R15', 18, 11, 10e3, 'v', 'Shares the voltage with Q5. At high notes it adds a little to each cycle.'),
    r('R17', 4, 4, 427, 'v', 'With R16, half of the supply: where the reset begins.'), r('R16', 4, 10, 427, 'v', 'See R17.'),
    q('Q2', 7, 6, 'Wired as a diode. It holds Q3’s base 0.6 V above half the supply, so that Q3 conducts when C2 is down to that half, at any temperature.', { ...mx, cj: 8e-12 }),
    q('Q3', 14, 6, 'Conducts when C2 has fallen far enough, and starts the reset.', { cj: 8e-12 }),
    q('Q4', 12, -1, 'Switched on by Q3, it lifts Q3’s base, which switches it on harder: the reset takes itself over until C2 is empty.', { ...pnp, ...mx, cj: 8e-12, store: 1e-10, leak: 3e8, note: 'The charge that it stores (we took 100 pF) and what leaks through it between resets (20 nA) aren’t in the manual.' }),
    d('D4', 11, 3, 'v', 'In the way of the reset’s current.'),
    fet('Q1', 22, 8, 'GR', 'Repeats the saw without taking current from C2.'),
    r('R14', 23, 13, 10e3, 'v', 'Load of the follower.'),
    c('C1', 27, 10, 10e-6, 'h', 'Takes off the steady voltage, so that the saw is as far above ground as below.'),
    r('R13', 30, 13, 10e3, 'v', 'Puts the saw’s middle at ground.'),
    r('R10', 37, -5, 300e3, 'v', 'With R11, the highest voltage that PW can choose.'), r('R11', 37, 4, 100e3, 'v', 'See R10.'),
    pot('VR9', 43, 4, 1e6, 'B', 'PW', 'Where the comparator switches: at the saw’s middle for a square, above its top for no pulse at all.'), r('R12', 43, 8, 1e3, 'v', 'Below the knob.'),
    op('IC2a', 49, 0, 'Used as a comparator: high while the saw is below the knob’s voltage. It also goes to the ring modulator.', { ...rails, name: 'IC2' }),
    r('R2', 54, 0, 100e3, 'h', 'With R1, it cuts 27 V down to the size of the other waves.'), r('R1', 57, 3, 6.8e3, 'v', 'See R2.'),
    r('R4', 46, 11, 100e3, 'h', 'The saw’s way to the switch.'),
    d('D2', 36, 18, 'h', 'Passes the upper half of the saw, to be turned upside down.'),
    r('R8', 40, 18, 100e3, 'h', 'With R9, a gain of −1 for the upper half.'),
    d('D3', 36, 22, 'h', 'Passes the lower half of the saw, to be repeated as it is.', { back: true, ...under }),
    r('R5', 41, 24, 100e3, 'v', 'Keeps the input at ground during the upper half.'),
    op('IC2b', 46, 19, 'Folds the saw in its middle: a triangle. Each diode drops half a volt first, so its tip is flat.', { name: 'IC2' }), r('R9', 46, 15, 100e3, 'h', 'See R8.'),
    r('R6', 53, 19, 10e3, 'h', 'With R7, it moves the triangle up to around ground.', under), r('R7', 57, 16, 100e3, 'v', 'See R6.'),
    wave('a', -5, 'noise'), wave('b', 0, 'pulse'), wave('c', 11, 'saw'), wave('d', 19, 'triangle'),
    pot('VR13', 74, 8, 100e3, 'A', 'VCO 1 LEVEL', 'The first oscillator’s level.'), r('R75', 79, 8, 100e3, 'h', 'Its way into the mixer.', under),
  ],
  wires: ['4,2 4,-4', '4,-4 18,-4', '4,6 4,8', '6,8 4,8', '6,4 6,3 9,3 9,6', '9,6 12,6', '11,-3 11,-4', '11,5 11,6', '15,4 15,-1 14,-1', '18,-4 18,-2', '18,2 18,8', '15,8 20,8', '18,8 18,9', '23,6 23,4', '15,15 14,15 14,16', '18,17 18,19',
    '23,10 23,11', '23,10 25,10', '29,10 33,10', '30,10 30,11', '33,-1 33,22', '33,-1 46,-1', '37,-3 37,1', '37,1 37,2', '37,1 43,1 43,2', '45,4 46,4 46,1', '52,0 52,-3', '56,0 57,0 57,1', '57,0 59,0', '33,11 44,11', '48,11 59,11',
    '33,18 34,18', '42,18 43,18', '42,18 42,15 44,15', '48,15 50,15 50,19', '49,19 51,19', '33,22 34,22', '38,22 41,22', '41,22 41,20 43,20', '55,19 59,19', '57,18 57,19', '57,-5 59,-5', '63,-5 65,-5', '65,-5 65,19', '63,0 65,0', '63,11 65,11', '63,19 65,19', '65,6 74,6', '76,8 77,8', '81,8 83,8'],
  supplies: [up('+15', 11, -4), gnd(4, 12), up('+18', 23, 4), gnd(14, 16), gnd(23, 15), gnd(30, 15), up('+15', 37, -7), gnd(37, 6), gnd(43, 10), gnd(57, 5), gnd(41, 26), up('+15', 57, 14), gnd(74, 10)],
  tags: [tag('I1', 18, 19, 'd', 'from Q6'), tag('PULSE 1', 52, -3, 'u', 'to the ring modulator'), tag('WHITE', 57, -5, 'l', 'white noise'), tag('MIX', 83, 8, 'r', 'to the mixer')],
});

/* ---- 3. the second oscillator's shapes, the ring modulator, the mixer ---- */
const wave2 = (k, y, ...when) => ({ id: `SW-4${k}`, name: 'WAVE FORM', t: 'W', x: 58, y, turn: 'h', sw: 'WAVE 2', when, says: 'One position of the second oscillator’s WAVE FORM switch.' });
const nand = (id, x, y, says) => ({ id, name: 'IC1', t: 'N', x, y, high: 15, mid: 7.5, says: `${says} A quarter of a 4011: its output is low only when both inputs are high.` });
export const ring = sheet({
  parts: [
    op('IC6a', 12, 5, 'A comparator: high while the saw is below its + input.', { ...rails, name: 'IC6' }),
    r('R70', 5, 8, 100e3, 'v', 'With R69: 2.7 V, near the saw’s top, for the narrow pulse.'), r('R69', 5, 12, 22e3, 'v', 'See R70.'),
    { id: 'SW-4e', name: 'WAVE FORM', t: 'W', x: 8, y: 13, sw: 'WAVE 2', when: ['square', 'ring'], says: 'The switch’s second half. It grounds the + input for the square and for the ring modulator, so that the comparator switches at the saw’s middle.' },
    r('R63', 19, 5, 100e3, 'h', 'With R64, it cuts the pulse down to size.'), r('R64', 22, 8, 6.8e3, 'v', 'See R63.'),
    d('D8', 15, 9, 'v', 'Keeps the comparator’s negative half away from the 4011.'), r('R68', 15, 17, 100e3, 'v', 'Pulls the input down when D8 doesn’t conduct.'),
    d('D1', 12, 24, 'h', 'The same for the first oscillator’s pulse.'), r('R3', 16, 27, 100e3, 'v', 'See R68.'),
    nand('IC1a', 24, 19, 'The first of four.'), nand('IC1b', 32, 15, 'The second.'), nand('IC1c', 32, 23, 'The third.'), nand('IC1d', 40, 19, 'The last. High when just one of the two pulses is high: an exclusive-or, which is what multiplying two squares comes to.'),
    r('R65', 46, 19, 47e3, 'h', 'With R66 and R67, it brings the gates’ 15 V down to the size of the other waves.'), r('R66', 50, 22, 100e3, 'v', 'Pulls towards −15 V, so that the wave is around ground.'), r('R67', 54, 22, 4.7e3, 'v', 'See R65.'),
    r('R62', 30, 0, 100e3, 'h', 'The saw’s way to the switch, as R4 is for the first oscillator’s.', { note: 'Both of Korg’s circuit diagrams show a plain wire here. The manual’s picture of the board has an R62 in this place, but gives no value. Ours is the first oscillator’s; with a wire, this saw would be three times as loud.' }),
    wave2('a', 0, 'saw'), wave2('b', 5, 'square', 'narrow'), wave2('c', 19, 'ring'),
    pot('VR14', 70, 9, 100e3, 'B', 'VCO 2 LEVEL', 'The second oscillator’s level.', { note: 'The print has a linear track here, marked B, and an audio one, marked A, for the first oscillator’s.' }), r('R77', 75, 9, 100e3, 'h', 'Its way into the mixer.', under),
    r('R90', 75, 14, 100e3, 'h', 'For what is patched into EXT SIGNAL IN.', under), r('R74', 79, 14, 33e3, 'v', 'Balances the input’s small currents.'),
    op('IC8a', 82, 10, 'The mixer: it adds the currents of the three resistors at its − input.', { ...rails, name: 'IC8' }), r('R73', 82, 5, 100e3, 'h', 'As large as the three at the input, so each comes out as loud as it goes in.'),
  ],
  wires: ['2,4 9,4', '4,4 4,0 28,0', '32,0 56,0', '5,10 8,10', '8,10 8,6 9,6', '8,10 8,11', '15,5 17,5', '15,5 15,7', '21,5 22,5 22,6', '22,5 56,5', '15,11 15,15', '15,14 29,14', '19,14 19,18 21,18', '9,24 10,24', '14,24 29,24', '16,24 16,25', '19,24 19,20 21,20',
    '27,19 28,19', '29,16 28,16 28,22 29,22', '35,15 36,15 36,18 37,18', '35,23 36,23 36,20 37,20', '43,19 44,19', '48,19 56,19', '50,19 50,20', '54,19 54,20', '60,0 62,0', '60,5 62,5', '60,19 62,19', '62,0 62,19', '62,7 70,7', '72,9 73,9', '77,9 78,9', '78,9 79,9',
    '78,14 78,5 80,5', '77,14 78,14', '78,5 78,3', '79,11 79,12', '84,5 86,5 86,10', '85,10 88,10'],
  supplies: [up('+15', 5, 6), gnd(5, 14), gnd(8, 15), gnd(22, 10), gnd(15, 19), gnd(16, 29), up('-15', 50, 24), gnd(54, 24), gnd(70, 11), gnd(79, 16)],
  tags: [tag('SAW 2', 2, 4, 'l', 'saw of VCO 2'), tag('PULSE 1', 9, 24, 'l', 'pulse of VCO 1'), tag('MIX', 78, 3, 'u', 'from VCO 1'), tag('EXT', 73, 14, 'l', 'EXT SIGNAL IN'), tag('MIXED', 88, 10, 'r', 'to the filters')],
});

/* ---- 4 and 5. the early filters, on the KORG35 ---- */
const FROM35 = 'Not in the service manual: from Stinchcombe’s figure 1, after Korg’s own answer.';
/** The two filters differ in what hangs on the chip's pins 3 to 5. */
function early(k, name, n, own) {
  const id = x => `${k}${x}`, inside = { note: FROM35 };
  return sheet({
    boxes: [{ x0: -4, y0: 0, x1: 32, y1: 22, text: `KORG35 (${n.chip})` }],
    parts: [
      q(id('Q2'), 8, 11, 'Used as a resistor. It is turned on hard but carries only the small current of the sound, and then it resists: the less, the more current its base gets.', { turn: 'h', ...inside }),
      q(id('Q3'), 16, 11, 'The second resistor, like Q2. Both bases share one wire.', { turn: 'h', ...inside }),
      q(id('Q1'), 5, 18, 'Used as a diode: only its base and collector are connected. It sits where Q2 and Q3 have the same junction, so half of its voltage’s changes with temperature cancel theirs.', { ...mx, open: [3], ...inside }),
      r(id('R3'), 11, 18, 470e3, 'v', 'Brings about 30 µA, shared by the three bases. It sets how high the cutoff can go.', inside),
      r(id('R1'), -1, 16, 47e3, 'h', 'With R2, it cuts the control voltage by 60, to the millivolts that a junction takes.', { ...under, ...inside }), r(id('R2'), 2, 19, 680, 'v', 'See R1.', inside),
      { ...fet(id('Q4'), 24, 10, 'chip', 'Repeats the voltage at pin 5 without loading it.'), note: `${FROM35} Its curve isn’t known; ours is a middling one.` },
      r(id('R4'), 25, 5, 10e3, 'v', 'Load of Q4.', inside), q(id('Q5'), 29, 8, 'Helps Q4: it brings the current that the output takes.', { ...pnp, ...inside }),
      r(id('R5'), 28, 12, 820, 'h', 'Lifts the output a little above the input, by the two transistors’ steady voltage.', { ...under, ...inside }), r(id('R6'), 25, 15, 10e3, 'v', 'To the negative supply.', inside),
      r(n.bias[0], 11, 25, 15e3, 'h', `With ${n.bias[1]}, it puts the foot of the control voltage’s divider at −0.2 V.`, under), r(n.bias[1], 2, 28, 220, 'v', `See ${n.bias[0]}.`),
      op(n.amp, 39, 9, 'Makes the sound 58 times larger: Q2 and Q3 work as resistors only for a few millivolts.', { name: n.amp.slice(0, -1) }),
      r(n.fb, 39, 4, 270e3, 'h', 'Sets the gain, with the resistor below.'),
      d(n.d1, 39, 0, 'h', 'With its twin, it limits the wave to about a quarter of a volt each way. This is the filter’s growl: sound and peak are squashed together here, in the middle of the loop.'), d(n.d2, 39, -3, 'h', `See ${n.d1}.`, { back: true }),
      c(n.cg, 35, 15, 10e-6, 'v', 'Lets the steady voltage through without gain.'), r(n.rg, 35, 19, 4.7e3, 'v', 'With the resistor above, a gain of 58.', n.rg === 'R101' ? { note: 'Hardly legible in the high-pass; the same place in the low-pass reads 4.7 kΩ.' } : {}),
      c(n.co, 47, 9, 33e-6, 'h', 'Takes off the steady voltage.'),
      pot(n.peak, 57, 13, 10e3, 'B', `${name} PEAK`, 'PEAK: how much of the output returns to pin 4.', mx), r(n.pr, 54, 11, 2.2e3, 'v', 'Bends the knob’s travel: most of the peak comes in the first half.'),
      r(n.fr, 24, -5, 5.6e3, 'h', 'With the resistor to ground, it cuts what returns by 26, back to millivolts.', under), c(n.fc, 24, -9, 0.001e-6, 'h', 'Lets a little more return at high notes, where the amplifier begins to lag.'),
      r(n.fg, 8, -2, 220, 'v', `See ${n.fr}.`),
      c(n.c4, 12, -2, 0.0033e-6, 'v', 'One of the filter’s two capacitors. It doesn’t go to ground but to the returning sound, which is what makes a peak.'),
      op(n.sum, -9, 22, 'Adds what moves the cutoff, 22 times larger.', { name: 'IC12' }), r(n.sf, -9, 17, 100e3, 'h', 'Sets its gain.', under), r(n.sg, -15, 24, 4.7e3, 'v', `See ${n.sf}.`), r(n.sl, -12, 32, 10e3, 'v', 'The sum’s load: it makes a volt of modulation into 8 mV.'),
      r(n.rc, -23, 15, 470e3, 'h', 'From the cutoff knob.', under), pot(n.pc, -28, 15, 100e3, 'B', `${name} CUTOFF`, 'CUTOFF FREQUENCY.'),
      r(n.re, -23, 22, 100e3, 'h', 'From the envelope’s knob: about two octaves for each volt.', under), pot(n.pe, -28, 22, 100e3, 'A', `${name} EG2`, 'How far envelope 2 moves the cutoff, or what is patched into its place.'),
      r(n.rt, -23, 29, 100e3, 'h', 'From the modulation knob: about two octaves for each volt.', under), pot(n.pt, -28, 29, 100e3, 'A', `${name} MG`, 'How far the modulation generator moves the cutoff, or what is patched into its place.'),
      r(n.ra, -23, 36, 1e6, 'h', 'From the trimmer.', under), pot(n.pa, -28, 36, 100e3, 'B', null, 'Trimmer: at PEAK 10 the filter whistles by itself, and must do so at 500 Hz with the cutoff knob at 5.', { trim: true, at: n.trim }),
      ...own.parts(id),
    ],
    wires: ['10,10 14,10', '8,13 8,14 16,14 16,13', '7,18 8,18 8,14', '4,16 1,16', '2,16 2,17', '11,16 11,14', '18,10 22,10', '25,7 25,8 27,8', '30,6 30,5', '30,10 36,10', '25,12 26,12', '30,12 30,10', '25,12 25,13', '2,21 2,26', '2,25 9,25', '20,10 20,24',
      '36,8 35,8 35,-3 37,-3', '35,4 37,4', '35,0 37,0', '41,4 43,4', '41,0 43,0', '41,-3 43,-3 43,9', '42,9 45,9', '35,8 35,13', '49,9 59,9', '57,9 57,11', '54,13 55,13', '54,13 50,13 50,-5 26,-5', '22,-5 8,-5 8,-4', '22,-9 21,-9 21,-5', '26,-9 27,-9 27,-5', '12,-5 12,-4', '12,0 12,10',
      '-12,21 -13,21 -13,17 -11,17', '-13,21 -15,21 -15,22', '-7,17 -5,17 -5,22 -6,22', '-5,17 -5,16 -3,16', '-12,23 -12,30', '-12,30 -20,30', '-20,15 -20,36', ...[15, 22, 29, 36].flatMap(y => [`-26,${y} -25,${y}`, `-21,${y} -20,${y}`]), ...own.wires],
    supplies: [up('+15', 11, 20), up('+15', 25, 3), up('+15', 30, 5), gnd(2, 30), gnd(35, 21), gnd(57, 15), gnd(8, 0), gnd(-15, 26), gnd(-12, 34), up('+15', -28, 13), up('-15', -28, 17), gnd(-28, 24), gnd(-28, 31), up('+15', -28, 34), up('-15', -28, 38), ...own.supplies],
    tags: [tag('EG2', -28, 20, 'l', 'envelope 2'), tag('TOTAL', -28, 27, 'l', 'MG'), ...own.tags],
  });
}
export const high = early('h', 'HIGH-PASS', { chip: 'IC9', bias: ['R105', 'R103'], amp: 'IC8b', fb: 'R99', d1: 'D10', d2: 'D9', cg: 'C16', rg: 'R101', co: 'C14', peak: 'VR19', pr: 'R92', fr: 'R106', fc: 'C27', fg: 'R107', c4: 'C26', sum: 'IC12a', sf: 'R93', sg: 'R98', sl: 'R96', rc: 'R91', pc: 'VR20', re: 'R78', pe: 'VR17', rt: 'R79', pt: 'VR18', ra: 'R76', pa: 'VR7', trim: 0.356 }, {
  parts: () => [
    c('C15', 20, 26, 0.001e-6, 'v', 'The sound comes in here, through the capacitor that is grounded in the low-pass: high notes pass at once, low ones leak away through Q3.'),
    r('R104', 20, 32, 47, 'v', 'With R100, it cuts the sound by 430, to a few millivolts.'), r('R100', 15, 30, 20e3, 'h', 'From the mixer.', under),
  ],
  wires: ['-7,10 6,10', '25,17 25,24', '13,25 16,25', '20,28 20,30', '17,30 20,30', '13,30 11,30'],
  supplies: [gnd(-7, 10), gnd(20, 34)],
  tags: [tag('RAIL', 25, 24, 'd', 'filters’ −13 V'), tag('RAIL', 16, 25, 'r', '−13 V'), tag('MIXED', 11, 30, 'l', 'mixer'), tag('HP OUT', 59, 9, 'r', 'to the low-pass')],
});
export const low = early('l', 'LOW-PASS', { chip: 'IC10', bias: ['R115', 'R112'], amp: 'IC11a', fb: 'R117', d1: 'D20', d2: 'D21', cg: 'C31', rg: 'R116', co: 'C32', peak: 'VR22', pr: 'R127', fr: 'R113', fc: 'C30', fg: 'R111', c4: 'C29', sum: 'IC12b', sf: 'R94', sg: 'R97', sl: 'R95', rc: 'R129', pc: 'VR21', re: 'R130', pe: 'VR24', rt: 'R131', pt: 'VR23', ra: 'R128', pa: 'VR8', trim: 0.356 }, {
  parts: () => [
    r('R108', -12, 10, 2.2e3, 'h', 'With R109, it cuts the sound by 48, to a few millivolts.'), r('R109', -9, 13, 47, 'v', 'See R108.'),
    c('C28', 20, 26, 0.001e-6, 'v', 'The filter’s other capacitor. It is a third of C29: with that, PEAK needs less gain to reach a whistle than with two alike.'),
    r('R110', 29, 31, 470, 'h', 'Keeps the filters’ negative supply apart from the rest.', under), c('C25', 25, 34, 220e-6, 'v', 'See R110.'),
  ],
  wires: ['-10,10 6,10', '-9,10 -9,11', '-14,10 -16,10', '25,17 25,32', '25,31 27,31', '13,25 16,25 16,31 25,31'],
  supplies: [gnd(-9, 15), gnd(20, 28), up('-15', 31, 31), gnd(25, 36)],
  tags: [tag('HP OUT', -16, 10, 'l', 'high-pass'), tag('LP OUT', 59, 9, 'r', 'to the amplifier'), tag('RAIL', 16, 25, 'r', '−13 V')],
});

/* ---- 6. the later filters, on the KLM-307 ---- */
/** On the main board; the later drawing gives these parts no number. */
const main = name => name ? { name } : { name: ' (no number in this drawing)', ...under };
/** The two halves are one circuit but for where the sound comes in, and a few values. */
function late(name, n, own) {
  const ota = (id, x, says) => ({ id, name: n.ota, t: 'G', x, y: 20, up: true, signs: true, ee: -15, says: `${says} Half of an LM13600: its output is a current, in proportion to the current at its foot.` });
  return sheet({
    parts: [
      ota(n.a, 12, 'With C4’s place below, it is the first of two filters in a row.'.replace('C4', n.c1)), ota(n.b, 38, 'The second filter.'),
      r(n.ra, 9, 24, 220, 'v', 'To ground.'), r(n.rb, 3, 16, 220, 'h', 'Cuts the signals at this input by 46: the chip takes only some 20 mV before it bends.'), r(n.rc, 17, 16, 10e3, 'h', 'Returns the output, which makes a filter of the chip and its capacitor.'),
      { id: n.ba, name: n.ota, t: 'B', x: 19, y: 20, says: 'The chip’s own follower. It keeps the second filter from loading the first.', note: 'Ours is ideal; in the chip it is two transistors, and can draw less current than it can give.' }, c(n.c1, 16, 23, 0.0022e-6, 'v', 'The first capacitor. Its foot is on what returns through PEAK, not at ground.'),
      r(n.rd, 22, 23, n.vd, 'v', 'Load of the follower.', n.nd ? { note: n.nd } : {}), r(n.re, 26, 20, 10e3, 'h', 'Into the second filter.', under), r(n.rf, 32, 24, 220, 'v', 'See the resistor before it.'),
      r(n.rg, 30, 16, 220, 'h', 'See the first filter’s.'), r(n.rh, 43, 16, 10e3, 'h', 'Returns the second filter’s output.'), { id: n.bb, name: n.ota, t: 'B', x: 45, y: 20, says: 'The follower of the second half.', note: 'Ours is ideal; in the chip it is two transistors, and can draw less current than it can give.' },
      c(n.c2, 42, 23, 0.0022e-6, 'v', n.says2), r(n.ri, 48, 23, n.vi, 'v', 'Load of the follower.', n.ni ? { note: n.ni } : {}), c(n.co, 52, 20, 33e-6, 'h', 'Takes off the steady voltage.'),
      r(n.rj, 56, 23, 8.2e3, 'v', 'To the PEAK knob.'), pot(n.peak, 60, 30, 10e3, 'B', `${name} PEAK`, 'PEAK: how much of the output returns.', { ...main('PEAK'), ...mx }), r(n.rk, 56, 30, 2.2e3, 'v', 'Bends the knob’s travel.', main()),
      op(n.lim, 28, 41, 'Makes what returns up to five times larger, and limits it. The limit is in the return, not in the sound’s way: a loud sound keeps its shape and pushes the peak aside.', { ...mx, name: n.limName }),
      r(n.rl, 27, 37, 10e3, 'h', 'Sets its gain, with the resistor and the trimmer to ground.'),
      ...[0, 1, 2].map(i => d(n.ds[i], 21 + 6 * i, 30, 'h', 'Three diodes in a row, each way: together they conduct from about a volt and a half.', { back: true, ...(i ? {} : {}) })), ...[0, 1, 2].map(i => d(n.ds[3 + i], 21 + 6 * i, 33, 'h', 'See the row above.')),
      r(n.rm, 38, 46, 2.2e3, 'v', 'See the resistor over the amplifier.'), r(n.trim, 38, 50, 2.2e3, 'v', 'Trimmer: how much returns, and so where on PEAK the whistle begins.', { at: 0.5, trim: true }),
      q(n.q1, 24, 2, 'One half of a pair of PNP transistors. Its current is what feeds the feet of both amplifiers, and doubles for each 18 mV.', { ...pnp, name: n.pair }), q(n.q2, 31, 2, 'The other half. It carries a fixed 32 µA.', { ...pnp, ...mx, name: n.pair }),
      r(n.rn, 21, 5, 2.2e3, 'v', 'To ground, like the other base’s.'), r(n.ro, 25, 7, n.vo, 'v', 'Limits the current: the highest cutoff.', n.no ? { note: n.no } : {}), r(n.rp, 8, 11, 10e6, 'h', 'Takes off what leaks.', under),
      d(n.dg, 21, -1, 'h', 'Keeps the pair’s emitters from going below ground.', { note: 'The print shows it this way round, conducting towards the emitters.' }), r(n.rq, 38, -1, 4.7e3, 'h', 'Between the amplifier and the pair.'),
      op(n.ctl, 47, 1, 'Holds the other half at its fixed current, whatever its base does.', { up: true, ...mx, name: n.limName }), c(n.cc, 42, 4, 0.001e-6, 'v', 'Keeps the amplifier from ringing.'), r(n.rr, 51, 10, 470e3, 'v', 'The fixed current: 15 V across 470 kΩ.'),
      r(n.rs, 54, -2, 2.2e3, 'v', 'The sum’s load: it makes a volt of modulation into some 40 mV.'),
      r(n.xa, 60, -13, 1e6, 'h', 'From the trimmer.', main()), pot(n.pa, 66, -13, 100e3, 'B', null, 'Trimmer: the filter must whistle at 500 Hz with the cutoff knob at 5.', { ...main('FC ADJ'), ...mx, trim: true, at: 0.5, ...(n.na ? { note: n.na } : {}) }),
      r(n.xc, 60, -6, 270e3, 'h', 'From the cutoff knob.', main()), pot(n.pc, 66, -6, 100e3, 'B', `${name} CUTOFF`, 'CUTOFF FREQUENCY.', { ...main('CUTOFF'), ...mx }),
      r(n.xt, 60, 1, 47e3, 'h', 'From the modulation knob.', main()), pot(n.pt, 66, 1, 100e3, 'A', `${name} MG`, 'How far the modulation generator moves the cutoff.', { ...main('T.EXT'), ...mx, ...(n.nt ? { note: n.nt } : {}) }),
      r(n.xe, 60, 8, 47e3, 'h', 'From the envelope’s knob.', main()), pot(n.pe, 66, 8, 100e3, 'A', `${name} EG2`, 'How far envelope 2 moves the cutoff.', { ...main('EXT CUTOFF'), ...mx }),
      ...own.parts,
    ],
    wires: ['5,16 15,16', '1,16 0,16 0,17', '7,16 7,19 9,19', '9,21 9,22', '19,16 22,16 22,21', '15,20 17,20', '21,20 22,20', '22,20 24,20', '16,20 16,21', '28,20 32,20 32,21 35,21', '32,21 32,22', '35,19 34,19 34,16', '32,16 41,16', '28,16 27,16 27,17', '45,16 48,16 48,21', '41,20 43,20', '47,20 48,20', '48,20 50,20', '42,20 42,21',
      '54,20 63,20', '56,20 56,21', '56,25 56,28', '56,28 60,28', '56,32 58,32 58,30', '16,25 16,41 25,41', '16,30 19,30', '23,30 25,30', '29,30 31,30', '35,30 38,30', '16,33 19,33', '23,33 25,33', '29,33 31,33', '35,33 38,33', '16,37 25,37', '29,37 38,37', '38,30 38,44', '31,40 38,40', '31,42 56,42 56,32',
      '25,0 25,-1', '30,0 30,-1', '23,-1 36,-1', '19,-1 18,-1 18,0', '22,2 21,2 21,3', '25,4 25,5', '25,9 25,11', '12,18 12,11', '10,11 38,11 38,18', '6,11 5,11 5,12', '40,-1 42,-1 42,2', '42,1 44,1', '42,6 42,7', '30,4 30,7 51,7 51,2 50,2', '51,7 51,8', '50,0 51,0',
      '33,2 34,2 34,-6 57,-6', '54,-6 54,-4', '57,-13 57,8', ...[-13, -6, 1, 8].flatMap(y => [`57,${y} 58,${y}`, `62,${y} 64,${y}`]), ...own.wires],
    supplies: [gnd(0, 17), gnd(9, 26), up('-15', 22, 25), gnd(32, 26), gnd(27, 17), up('-15', 48, 25), gnd(60, 32), gnd(38, 52), gnd(18, 0), gnd(21, 7), gnd(5, 12), gnd(51, 0), up('-15', 51, 12), gnd(54, 0), up('+15', 66, -15), up('-15', 66, -11), up('+15', 66, -8), up('-15', 66, -4), gnd(66, 3), gnd(66, 10), ...own.supplies],
    tags: [tag('TOTAL', 66, -1, 'r', 'MG'), tag('EG2', 66, 6, 'r', 'envelope 2'), ...own.tags],
  });
}
const names = o => ({ xa: `${o}R1M`, xc: `${o}R270`, xt: `${o}R47a`, xe: `${o}R47b`, pa: `${o}FCA`, pc: `${o}CUT`, pt: `${o}TEXT`, pe: `${o}EG`, peak: `${o}PEAK`, rk: `${o}R2K2` });
export const lateHigh = late('HIGH-PASS', { ...names('kh'), ota: 'IC1', a: 'kIC1a', b: 'kIC1b', ba: 'kIC1c', bb: 'kIC1d', ra: 'kR1', rb: 'kR2', rc: 'kR3', c1: 'kC1', rd: 'kR4', vd: 4.7e3, re: 'kR5', rf: 'kR6', rg: 'kR7', rh: 'kR8', c2: 'kC2', says2: 'The second capacitor. The sound comes in at its foot, so only high notes pass: one capacitor in the sound’s way, 6 dB for each octave.', ri: 'kR9', vi: 47e3, ni: 'The print says 47 kΩ here and 4.7 kΩ for its twin R4. We drew what it says; our follower is ideal, so it makes no difference to the curves.', co: 'kC11', rj: 'kR10', lim: 'kIC2a', limName: 'IC2', rl: 'kR11', ds: ['kD1', 'kD2', 'kD3', 'kD4', 'kD5', 'kD6'], rm: 'kR12', trim: 'kVR1', q1: 'kQ1a', q2: 'kQ1b', pair: 'Q1', rn: 'kR13', ro: 'kR17', vo: 8.2e3, rp: 'kR18', dg: 'kD7', rq: 'kR14', ctl: 'kIC2b', cc: 'kC3', rr: 'kR16', rs: 'kR15', na: 'The print joins both its ends to +15 V. The low-pass’s goes from +15 to −15 V, and so does ours: with both at +15 V it couldn’t adjust.', nt: 'The print marks it B, a linear track, and the low-pass’s A.' }, {
  parts: [], wires: ['42,25 42,27 45,27'], supplies: [], tags: [tag('MIXED', 45, 27, 'r', 'mixer'), tag('HP OUT', 63, 20, 'r', 'to the low-pass')],
});
export const lateLow = late('LOW-PASS', { ...names('kl'), ota: 'IC3', a: 'kIC3a', b: 'kIC3b', ba: 'kIC3c', bb: 'kIC3d', ra: 'kR20', rb: 'kR21', rc: 'kR22', c1: 'kC4', rd: 'kR23', vd: 10e3, re: 'kR24', rf: 'kR25', rg: 'kR26', rh: 'kR27', c2: 'kC5', says2: 'The second capacitor, the same as the first and grounded.', ri: 'kR28', vi: 10e3, co: 'kC7', rj: 'kR29', lim: 'kIC4a', limName: 'IC4', rl: 'kR30', ds: ['kD8', 'kD9', 'kD10', 'kD11', 'kD12', 'kD13'], rm: 'kR31', trim: 'kVR2', q1: 'kQ2a', q2: 'kQ2b', pair: 'Q2', rn: 'kR32', ro: 'kR36', vo: 3.2e3, no: 'The print says 3.2 kΩ, which isn’t a standard value; its twin R17 in the high-pass is 8.2 kΩ. It only sets the highest cutoff: 19.7 kHz, or 18.5 with 8.2 kΩ.', rp: 'kR37', dg: 'kD14', rq: 'kR33', ctl: 'kIC4b', cc: 'kC6', rr: 'kR35', rs: 'kR34' }, {
  parts: [r('kR19', 3, 19, 10e3, 'h', 'The sound comes in here.', under)], wires: ['5,19 7,19', '1,19 -1,19', '42,25 42,26'], supplies: [gnd(42, 26)], tags: [tag('HP OUT', -1, 19, 'l', 'high-pass'), tag('LP OUT', 63, 20, 'r', 'to the amplifier')],
});

/* ---- 7. the amplifier ---- */
export const amplifier = sheet({
  parts: [
    r('R123', 4, 4, 6.2e3, 'h', 'With R121, it cuts the sound by 29, to a few millivolts.'), r('R121', 8, 7, 220, 'v', 'See R123.'),
    q('Q19', 12, 5, 'The whole of the volume control. It has no supply: the sound is its only current, and it resists that the less, the more current its base gets. Korg selected it by colour rank.', { turn: 'h' }),
    r('R120', 17, 7, 100e3, 'v', 'Lets the base’s current flow off.'), c('C35', 22, 4, 10e-6, 'h', 'Keeps that steady current out of the amplifier.'),
    op('IC11b', 30, 5, 'Holds its − input at 0 V and turns Q19’s current into the output.', { ...rails, name: 'IC11' }), r('R118', 30, 0, 180e3, 'h', 'Sets how loud.'), c('C34', 30, -3, 100e-12, 'h', 'Rounds off what is above about 9 kHz.'),
    c('C33', 38, 5, 1e-6, 'h', 'Takes off the steady voltage.'), r('R119', 43, 5, 1e3, 'h', 'Before the knob.'), pot('VR12', 47, 8, 10e3, 'B', 'VOLUME', 'VOLUME.', { name: 'VOLUME', note: 'The manual’s first diagram gives it no value; the later board’s drawing has 10 kΩ.' }),
    r('R126', 12, 11, 680e3, 'v', 'Turns the envelope into the base’s current. Korg fitted 680 kΩ or, as R124, 1 MΩ, by Q19’s rank.', { note: 'Shown with a transistor of the orange or yellow rank.' }),
    r('R125', 7, 15, 100e3, 'h', 'From envelope 2.'), r('R122', 17, 18, 1e6, 'v', 'Takes off what is left at the end.'),
    d('D22', 22, 15, 'h', 'Lets a voltage at INITIAL GAIN open the amplifier without a key.', { back: true }),
  ],
  wires: ['0,4 2,4', '6,4 10,4', '8,4 8,5', '14,4 20,4', '17,4 17,5', '24,4 27,4', '27,6 26,6 26,7', '25,4 25,-3 28,-3', '25,0 28,0', '32,0 35,0', '32,-3 35,-3 35,5', '33,5 36,5', '40,5 41,5', '45,5 47,5 47,6', '49,8 52,8', '12,7 12,9', '12,13 12,15', '9,15 20,15', '3,15 5,15', '17,15 17,16', '24,15 26,15'],
  supplies: [gnd(8, 9), gnd(17, 9), gnd(26, 7), gnd(47, 10), gnd(17, 20)],
  tags: [tag('LP OUT', 0, 4, 'l', 'low-pass'), tag('EG2 VCA', 3, 15, 'l', 'envelope 2'), tag('GAIN', 26, 15, 'r', 'INITIAL GAIN'), tag('OUT', 52, 8, 'r', 'SIGNAL OUT')],
});

/* ---- 8. the modulation generator ---- */
export const generator = sheet({
  parts: [
    op('IC14', 20, 8, 'With C22, an integrator: a steady current in gives a steady slope out.', FET), c('C22', 20, 3, 0.1e-6, 'h', 'What the current fills and empties. Smaller: faster.'),
    pot('VR26', 11, 7, 1e6, 'B', 'WAVE FORM', 'One track for both directions. Its upper part slows the fall, its lower part the rise; together they are always 1 MΩ, so the shape changes from saw to triangle to the other saw and the speed hardly, but for the slowest settings of FREQUENCY.'),
    fet('Q17', 8, 0, 'O', 'Closed while the wave falls: the current then goes through the track’s upper part.', { turn: 'h', junction: true }), fet('Q18', 8, 12, 'O', 'Closed while the wave rises.', { turn: 'h', junction: true }),
    r('R149', 28, 8, 20e3, 'h', 'With R150, the two heights at which the comparator turns: a fifth of its own ±13.5 V.', under), r('R150', 35, 4, 100e3, 'h', 'See R149.'),
    op('IC15a', 35, 9, 'The comparator. When the triangle reaches one end, it turns over, and with it the current.', { up: true, ...rails, name: 'IC15' }), op('IC15b', 47, 10, 'The comparator’s opposite, for the other switch.', { ...rails, name: 'IC15' }),
    r('R151', 24, -4, 10e6, 'h', 'To Q17’s gate.'), r('R153', 18, 18, 10e6, 'h', 'To Q18’s gate.'), r('R152', 55, 5, 4.7e3, 'h', 'For the lamp.'), d('LED1', 60, 5, 'h', 'The lamp beside the FREQUENCY knob.', { note: 'Drawn as an ordinary diode; a lamp takes about a volt more.' }),
    r('R147', 40, 22, 2.2e3, 'v', 'Above the knob.'), pot('VR25', 40, 26, 10e3, 'B', 'FREQUENCY', 'What share of the comparator’s voltage drives the integrator: the speed.', mx), r('R148', 40, 30, 48, 'v', 'Below the knob: the slowest speed.'), r('R154', 24, 26, 8.2e3, 'h', 'To the two switches.'),
    r('R144', 25, 12, 1e3, 'v', 'Guards the output.'), d('D14', 45, 14, 'h', 'Only the upper half goes to the socket.'), r('R145', 49, 14, 4.3e3, 'h', 'With R146, 13 V becomes 5.'), r('R146', 53, 17, 2.7e3, 'v', 'See R145.'),
  ],
  wires: ['13,7 17,7', '17,9 16,9 16,10', '10,-1 11,-1 11,5', '6,-1 4,-1', '4,-1 4,26 22,26', '6,11 4,11', '10,11 11,11 11,9', '8,2 8,3 2,3 2,-4 22,-4', '8,14 8,18 16,18', '15,7 15,3 18,3', '22,3 25,3 25,10', '23,8 25,8', '25,8 26,8', '30,8 32,8', '31,8 31,4 33,4', '37,4 40,4 40,20', '38,9 40,9', '40,9 44,9', '32,10 32,11', '44,11 44,12', '50,10 52,10', '52,10 52,-4 26,-4',
    '52,5 53,5', '57,5 58,5', '40,14 43,14', '51,14 56,14', '53,14 53,15', '20,18 40,18', '38,26 26,26', '25,14 25,19 47,19'],
  supplies: [gnd(16, 10), gnd(32, 11), gnd(44, 12), up('-15', 62, 5), gnd(53, 19), gnd(40, 32)],
  tags: [tag('MG', 47, 19, 'r', 'triangle'), tag('MG RECT', 56, 14, 'r', 'rectangle')],
});

/* ---- 9. sample and hold ---- */
export const hold = sheet({
  parts: [
    r('sR10', 3, 9, 100e3, 'v', 'Holds the input at ground when nothing is patched.'), r('sR5', 7, 6, 10e3, 'h', 'Guards the input.'), op('sIC2a', 14, 5, 'Repeats what is patched in, with the strength to fill C1.', { name: 'IC2' }), r('sR4', 21, 5, 470, 'h', 'Limits the current into C1.'),
    fet('sF1', 28, 6, 'GR', 'The switch. With its gate left alone it conducts; with the gate pulled down it doesn’t.', { turn: 'h', name: 'F1' }), r('sR3', 24, 8, 1e6, 'v', 'Holds the gate at the sound’s own voltage, so that the switch is closed.'),
    d('sD1', 28, 13, 'v', 'Pulls the gate down when the clock is low. When it is high, it lets go.'), c('sC1', 32, 8, 0.1e-6, 'v', 'Holds the voltage.'),
    op('sIC1', 39, 4, 'Reads C1 without emptying it: its input is a field-effect transistor.', { gbw: 4e6, name: 'IC1' }), r('sR7', 46, 4, 1e3, 'h', 'Guards the output.'),
    op('sIC2b', 20, 20, 'Compares the clock with 1.4 V.', { ...rails, name: 'IC2' }), r('sR6', 14, 16, 10e3, 'v', 'With R9: 1.4 V.'), r('sR9', 14, 24, 1e3, 'v', 'See R6.'),
    r('sR8', 10, 21, 10e3, 'h', 'Guards the input.'), r('sR38', 5, 18, 220e3, 'v', 'With R13, it holds the clock at 4.7 V when nothing is patched: the switch is closed, and the output follows the input.'), r('sR13', 5, 24, 100e3, 'v', 'See R38.'),
  ],
  wires: ['0,6 5,6', '3,6 3,7', '9,6 11,6', '11,4 10,4 10,1 18,1 18,5', '17,5 19,5', '23,5 26,5', '24,5 24,6', '24,10 28,10', '28,8 28,11', '30,5 36,5', '32,5 32,6', '36,3 35,3 35,0 43,0 43,4', '42,4 44,4', '48,4 50,4', '23,20 28,20 28,15', '14,18 14,22', '14,19 17,19', '12,21 17,21', '1,21 8,21', '5,20 5,21', '5,21 5,22'],
  supplies: [gnd(3, 11), gnd(32, 10), up('+15', 14, 14), gnd(14, 26), up('+15', 5, 16), gnd(5, 26)],
  tags: [tag('SH IN', 0, 6, 'l', 'IN'), tag('SH OUT', 50, 4, 'r', 'OUT'), tag('CLOCK', 1, 21, 'l', 'CLOCK')],
});

/* ---- 10. the external signal processor: amplifier, envelope and trigger ---- */
export const follower = sheet({
  parts: [
    r('eR51', 4, 8, 2.2e3, 'h', 'Guards the input.'), pot('eVR7', 9, 6, 1e6, 'B', 'SIGNAL LEVEL', 'Part of it is the input’s resistor, the rest the feedback: with R53 beside it, the gain goes from almost nothing to about 220.', { down: true }),
    op('eIC7a', 17, 7, 'The first amplifier.', { ...rails, name: 'IC7' }), r('eR53', 17, 3, 1e6, 'h', 'Holds the output’s steady voltage.'), c('eC17', 17, -1, 100e-12, 'h', 'Rounds off the highest notes.'),
    c('eC16', 25, 7, 1e-6, 'h', 'Takes off the steady voltage.'), c('eC15', 31, 7, 1e-6, 'h', 'See C16.'), r('eR50', 36, 7, 10e3, 'h', 'With R49, a gain of 22.'), op('eIC7b', 43, 8, 'The second amplifier.', { ...rails, name: 'IC7' }), r('eR49', 43, 4, 220e3, 'h', 'See R50.'),
    r('eR47', 51, 8, 22e3, 'h', 'With R46, the socket gets a ninth.'), r('eR46', 56, 11, 2.7e3, 'v', 'See R47.'),
    d('eD4', 6, 18, 'v', 'Passes only the upper halves.'), r('eR48', 6, 22, 1e3, 'v', 'How fast the envelope rises.'), c('eC1', 6, 27, 1e-6, 'v', 'Keeps the height of the last waves. Larger: smoother, and slower.'), r('eR3', 9, 27, 22e3, 'v', 'Empties C1: how fast the envelope falls.'),
    op('eIC1a', 17, 23, 'Doubles C1’s voltage, and doesn’t load it.', { ...rails, name: 'IC1' }), r('eR4', 17, 18, 100e3, 'h', 'With R2, a gain of 2.'), r('eR2', 13, 28, 100e3, 'v', 'See R4.'),
    r('eR11', 23, 28, 2.7e3, 'v', 'With R35, the socket gets half.'), r('eR35', 23, 32, 2.7e3, 'v', 'See R11.'),
    op('eIC1b', 30, 24, 'Compares the envelope with the knob: its output drops while the envelope is higher.', { ...rails, name: 'IC1' }), r('eR19', 30, 28, 100e3, 'h', 'Moves the knob’s voltage a little each time, so that a wavering sound gives one trigger, not many.'),
    r('eR21', 30, 36, 3.3e3, 'h', 'See R19.', under), pot('eVR3', 40, 36, 10e3, 'B', 'THRESHOLD', 'How loud the sound has to be for a trigger.', { ...mx, down: true }), r('eR20', 40, 32, 680, 'v', 'Above the knob.'), r('eR1', 40, 40, 820, 'v', 'Below the knob: the lowest threshold.'),
    d('eD1', 39, 24, 'h', 'Only the upper half goes to the socket.'), r('eR9', 44, 24, 4.3e3, 'h', 'With R34, 13 V becomes 5.'), r('eR34', 49, 27, 2.7e3, 'v', 'See R9.'),
  ],
  wires: ['0,8 2,8', '6,8 9,8', '9,4 9,-4 28,-4 28,7', '11,6 14,6', '14,8 13,8 13,9', '13,6 13,-1 15,-1', '13,3 15,3', '19,3 22,3', '19,-1 22,-1 22,7', '20,7 23,7', '27,7 29,7', '33,7 34,7', '38,7 40,7', '40,9 39,9 39,10', '39,7 39,4 41,4', '45,4 47,4 47,14 6,14 6,16', '46,8 47,8', '47,8 49,8', '53,8 59,8', '56,8 56,9',
    '6,24 14,24', '6,24 6,25', '9,24 9,25', '14,22 13,22', '15,18 13,18 13,26', '19,18 21,18 21,23', '20,23 27,23', '23,23 23,26', '20,30 23,30', '27,25 26,25 26,36 28,36', '26,28 28,28', '32,28 35,28 35,24', '33,24 37,24', '32,36 38,36', '41,24 42,24', '46,24 52,24', '49,24 49,25'],
  supplies: [gnd(13, 9), gnd(39, 10), gnd(56, 13), gnd(6, 29), gnd(9, 29), gnd(13, 30), gnd(23, 34), up('+15', 40, 30), gnd(40, 42), gnd(49, 29)],
  tags: [tag('EXT IN', 0, 8, 'l', 'SIGNAL IN'), tag('AMP OUT', 59, 8, 'r', 'AMP OUT'), tag('ENV', 20, 30, 'l', 'ENV OUT'), tag('TRIG', 52, 24, 'r', 'TRIG OUT')],
});

/* ---- 11. the external signal processor: from a pitch to a voltage ---- */
const inv = (id, x, first) => ({ id, name: 'IC4', t: 'I', x, y: 30, ...mx, high: 15, up: 7.5, down: 7.5, says: first ? 'Six inverters in a row make clean pulses of exactly 0 and 15 V, whose mean is then the pitch.' : 'One of six inverters; see the first.', ...(first ? { note: 'The drawing doesn’t give their supply. We took +15 V and ground.' } : {}) });
const compare = (id, x, y, says) => ({ id, name: 'IC2', t: 'K', x, y, says: `${says} A quarter of a 339: it can only pull down.` });
export const tracker = sheet({
  parts: [
    r('eR33', 4, 8, 10e3, 'h', 'Guards the input.'), compare('eIC2a', 11, 9, 'Makes a square of the sound. The drawing doesn’t give its supply; we took +15 and −15 V.'), r('eR30', 7, 16, 1e3, 'v', 'With R29, a gap of a seventh of a volt between on and off, so that noise doesn’t count.'), r('eR29', 12, 13, 220e3, 'h', 'See R30.'), r('eR28', 15, 5, 10e3, 'v', 'Pulls up.'),
    compare('eIC2b', 22, 10, 'The square’s opposite.'), r('eR31', 26, 5, 10e3, 'v', 'Pulls up.'),
    c('eC4', 30, 10, 220e-12, 'h', 'Passes only the jump upwards.'), c('eC3', 30, 22, 220e-12, 'h', 'The same for the opposite square: so there are two pulses in each cycle, and less to smooth out.'), r('eR15', 33, 13, 22e3, 'v', 'Ends the pulse after some microseconds.'), r('eR13', 33, 19, 22e3, 'v', 'See R15.'),
    d('eD3', 36, 10, 'h', 'Only upward jumps count.'), d('eD2', 36, 22, 'h', 'See D3.'), r('eR14', 42, 10, 47e3, 'h', 'Into the transistor.'), r('eR12', 42, 22, 47e3, 'h', 'Into the transistor.'), r('eR10', 40, 16, 10e3, 'h', 'Keeps the transistor off between pulses.', under),
    q('eTR2', 50, 16, 'Empties C2 at every jump of the sound.'), c('eC2', 54, 16, 12000e-12, 'v', 'Times the pulse. Larger: longer pulses, and a higher voltage for the same note.'), r('eR16', 57, 8, 220e3, 'v', 'Fills C2.'), r('eR23', 63, 10, 22e3, 'h', 'Helps to fill C2 while the pulse lasts, and holds it down after.'),
    compare('eIC2c', 63, 14, 'High from each jump until C2 is full enough: a pulse that is always as long, whatever the note.'), r('eR17', 55, 27, 2.2e6, 'h', 'With R24, R25 and VR2, how full.', under), r('eR24', 63, 18, 100e3, 'h', 'See R17.', under), r('eVR2', 63, 24, 100e3, 'h', 'Trimmer: the pulse’s length, so that the voltage fits the oscillators.', { at: 0.352, trim: true, down: true }), r('eR25', 69, 24, 100e3, 'h', 'See R17.'),
    compare('eIC2d', 85, 15, 'Always pulls down: its inputs are on the supplies. It gives R25 the same low voltage, with the same drift, as the others give.'), r('eR26', 85, 10, 15e3, 'h', 'Its load.'),
    r('eR27', 72, 14, 10e3, 'h', 'With R32, it moves ±15 V to between 5 and 15 V, for the inverters.'), r('eR32', 78, 14, 4.7e3, 'h', 'See R27.', under),
    ...[70, 65, 60, 55, 50, 45].map((x, i) => inv(`eIC4${'abcdef'[i]}`, x, !i)),
    r('eR37', 39, 30, 10e3, 'h', 'With C11 and C6, the filter that takes the mean.'), r('eVR6c', 34, 30, 100e3, 'h', 'Two of the four tracks of the LOW CUT knob: the deeper the notes it lets through, the slower the voltage follows.', { at: 0.5, taper: 'C', down: true, knob: 'LOW CUT', name: 'VR6' }), r('eVR6d', 28, 30, 100e3, 'h', 'See the other VR6.', { at: 0.5, taper: 'C', down: true, knob: 'LOW CUT', name: 'VR6' }), r('eR54', 23, 30, 10e3, 'h', 'See R37.'),
    c('eC11', 31, 34, 0.056e-6, 'v', 'See R37.'), c('eC6', 19, 33, 0.056e-6, 'v', 'See R37.'), op('eIC3', 14, 31, 'Repeats the mean, and closes the filter’s loop.', { ...mx, up: true, gbw: 3e6, name: 'IC3' }), r('eR36', 6, 31, 470, 'h', 'Guards the output.'),
    pot('eVR4', 2, 35, 10e3, 'A', 'CV ADJUST', 'Tunes what is played to the oscillators.', mx), r('eR38', 2, 39, 1e3, 'v', 'Below the knob.'),
  ],
  wires: ['0,8 2,8', '6,8 8,8', '8,10 7,10 7,14', '7,13 10,13', '14,13 15,13', '14,9 15,9', '15,9 19,9', '15,7 15,22 28,22', '19,11 18,11 18,12', '25,10 28,10', '26,7 26,10', '32,10 34,10', '38,10 40,10', '32,22 34,22', '38,22 40,22', '33,10 33,11', '33,21 33,22', '33,15 33,16', '33,16 33,17', '29,16 38,16', '44,10 46,10 46,22 44,22', '42,16 46,16', '46,16 48,16', '51,14 51,13 60,13', '54,13 54,14',
    '57,10 57,13', '57,10 61,10', '65,10 68,10 68,18 65,18', '66,14 68,14', '68,14 70,14', '60,15 59,15 59,27 57,27', '59,18 61,18', '59,24 61,24', '65,24 67,24', '71,24 88,24 88,10 87,10', '74,14 76,14', '75,14 75,30 72,30', '80,14 82,14', '81,14 81,12', '82,14 82,10 83,10', '82,16 82,17', '68,30 67,30', '63,30 62,30', '58,30 57,30', '53,30 52,30', '48,30 47,30', '43,30 41,30', '37,30 36,30', '32,30 30,30', '31,30 31,32', '26,30 25,30', '21,30 17,30', '19,30 19,31',
    '31,36 31,38 17,38', '17,32 17,38', '17,38 10,38 10,31', '11,31 8,31', '4,31 2,31 2,33', '0,35 -2,35'],
  supplies: [up('+15', 15, 3), gnd(7, 18), gnd(18, 12), up('+15', 26, 3), up('-15', 29, 16), up('-15', 51, 18), up('-15', 54, 18), up('+15', 57, 6), up('+15', 53, 27), up('+15', 81, 12), up('-15', 82, 17), gnd(19, 35), gnd(2, 41)],
  tags: [tag('TRACK', 0, 8, 'l', 'from the band filter'), tag('F-V', -2, 35, 'l', 'F-V CV OUT')],
});
