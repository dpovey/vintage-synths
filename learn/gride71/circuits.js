// The EMS VCS3's and Synthi A's circuits, redrawn from EMS's service manual (section 1, pages 5 to 27), with the part numbers printed there.
// Where its sheets of issue 2 or 3, at the manual's end, or a second scan of the same sheets differ, `note` says so.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
import { sheet } from '../engine/sheet.js';

const part = t => (id, x, y, v, turn, says, more) => ({ id, t, x, y, v, turn, says, ...more });
const r = part('R'), c = part('C');
/** Small silicon diodes are the engine's; DK10 is a germanium one, which conducts from about 0.2 V. */
const DK10 = { is: 4e-7, nn: 1.5 }, GE = 'A germanium diode. Its curve isn’t in the manual; ours is a typical one.';
const d = (id, x, y, turn, says, more) => ({ id, t: 'D', x, y, turn, says, ...more });
const back = { back: true };
/** Typical current gains, as the manual gives none. */
const BETA = { '2N5172': 250, BC169C: 400, '2N4288': 250, ME9002: 60, '2C746': 200, TAB101: 100 };
const q = (kind, id, x, y, says, more) => ({ id, t: 'Q', x, y, beta: BETA[kind], kind, says, ...(kind === '2N4288' ? { pnp: true } : {}), ...more });
/** A transistor whose base and emitter are used the wrong way round: from some 7 V on they let current through, at nearly the same voltage however much. */
const BREAKS = 6.8;
const zener = (id, x, y, says, more) => ({ ...q('2N5172', id, x, y, says, more), flip: true, breaks: BREAKS, open: [1], note: `At which voltage it breaks through isn’t in the manual; we took ${BREAKS} V at 1 mA.`, ...more });
const pot = (id, x, y, v, taper, knob, says, more) => ({ id, t: 'P', x, y, v, taper, knob, at: 0.5, says, ...more });
const trim = (id, x, y, v, at, says, more) => ({ id, t: 'P', x, y, v, taper: 'B', trim: true, at, says: `Trimmer: ${says}`, ...more });
const up = (net, x, y) => ({ net, x, y }), P = (x, y) => up('+12', x, y), M = (x, y) => up('-9', x, y), gnd = (x, y) => up('gnd', x, y);
const tag = (name, x, y, side = 'r', text) => ({ tag: name, x, y, side, ...(text ? { text } : {}) });
const mx = { mx: true }, under = { under: true }, fast = { cj: 8e-12 };

/* ---- the pinboard: two rows, two columns, four holes ---- */
const pin = (n, x, y, row, col) => [r(`pin ${n}`, x, y, 2700, 'h', `A pin in row ${row}, column ${col}. The resistor sits inside the pin.`, { ...under, label: 'pin' }),
  { id: `hole ${n}`, t: 'W', x: x + 4, y, turn: 'h', sw: n, when: ['in'], name: ' ', says: `The hole at row ${row}, column ${col}. The pin joins the two.` }];
export const board = sheet({
  parts: [
    r('R293', 6, 4, 2700, 'h', 'On the way from oscillator 1’s sine to row 3.'), r('R294', 6, 14, 2700, 'h', 'On the way from oscillator 2’s triangle to row 4.'),
    r('R292', 6, 0, 3300, 'h', 'Joins oscillator 1’s sawtooth to the same row. While its LEVEL is at 0, as here, this is a way to 0 V for the sine.', { note: 'The older sheets have no such resistors: there every wave has a row of its own.' }),
    r('R295', 6, 18, 2700, 'h', 'Joins oscillator 2’s square to the same row. While its LEVEL is at 0, as here, this is a way to 0 V for the triangle.', { ...under, note: 'See R292.' }),
    ...pin('a', 14, 6, 3, 'E'), ...pin('b', 28, 6, 3, 'H'), ...pin('c', 14, 16, 4, 'E'), ...pin('d', 28, 16, 4, 'H'),
    r('R103', 21, 26, 10e3, 'v', 'Input of the ring modulator, column E. Every column has such a resistor to 0 V, which is what the pins’ currents meet in.'),
    r('R84', 35, 24, 8200, 'v', 'Input of the filter, column H, with R85.'), r('R85', 35, 28, 2200, 'v', 'See R84. The filter gets what is across this one.'),
  ],
  wires: ['2,4 4,4', '2,14 4,14', '2,0 4,0', '8,0 8,4', '2,18 4,18', '8,18 8,14', '8,4 24,4', '10,4 10,6 12,6', '24,4 24,6 26,6', '8,14 24,14', '10,14 10,16 12,16', '24,14 24,16 26,16', '20,6 21,6', '21,6 21,24', '20,16 21,16', '34,6 35,6', '35,6 35,22', '34,16 35,16', '21,22 23,22', '35,26 37,26'],
  supplies: [gnd(21, 28), gnd(35, 30), gnd(2, 0), gnd(2, 18)],
  tags: [tag('SINE', 2, 4, 'l', 'oscillator 1'), tag('TRI', 2, 14, 'l', 'oscillator 2'), tag('E', 23, 22, 'r', 'column E'), tag('H', 37, 26, 'r', 'to the filter')],
});

/* ---- oscillator 1: from a voltage to a ramp ---- */
export const one = sheet({
  parts: [
    r('R301', 14, 3, 220e3, 'v', 'A trickle of current that moves the pitch a little.', { note: 'Only on the later sheet. Issue 2 has a resistor R177 to 0 V at this wire instead, without its value.' }),
    r('R305', 10, 9, 47, 'v', 'With R176, what the frequency’s currents flow into.', { note: 'Issue 2 has a trimmer here, PR16.' }), r('R176', 10, 13, 1000, 'v', 'Each microampere that comes in raises the base of Q59 by a millivolt. 18 of them are an octave.'),
    trim('PR15', 6, 20, 100e3, 0.447, 'sets the pitch, for 261 Hz at 6 on the dial.'), r('R178', 11, 20, 220e3, 'h', 'From the trimmer.'),
    pot('VR15', 2, 26, 10e3, 'B', 'FREQUENCY 1', 'FREQUENCY, a dial with a vernier. The voltage at its wiper falls as the pitch rises.', { down: true }),
    r('R290', 6, 26, 24e3, 'h', 'Sets how far a turn of the dial goes.', { note: 'The print gives no value: S.O.T., selected on test. The manual names 8 to 22 kΩ for its twin in oscillator 2. We took what gives three octaves from 6 to 8, as the manual asks.' }),
    r('R180', 11, 26, 47e3, 'h', 'From the dial.', under), r('R179', 11, 31, 12e3, 'h', 'From column I of the pinboard. A lower voltage there means a higher pitch.', under),
    c('C57', 17, 13, 1e-9, 'h', 'Keeps the loop of Q59 and Q61 from ringing.'),
    q('2C746', 'Q59', 20, 18, 'Half of a matched pair. Q61 holds its current steady, so its emitter follows its base at a fixed distance.'),
    r('R181', 21, 7, 68e3, 'v', 'Sets the steady current of Q59: a tenth of a milliampere.'),
    q('2N4288', 'Q61', 24, 11, 'Pushes as much current into R182 as it takes to leave Q59 its tenth of a milliampere.'),
    zener('Q63', 27, 7, 'A transistor as a zener diode: it holds Q61’s emitter some 7 V below the supply.'),
    q('2C746', 'Q60', 34, 18, 'The other half. Its base is at 0 V. Each 18 mV by which Q59’s base goes down doubles its current: an octave.', mx),
    r('R182', 33, 23, 1200, 'v', 'Draws the current of both, and of Q61.'),
    q('ME9002', 'Q62', 32, 6, 'Conducts when the switch on the right turns over, and empties C59.', fast),
    c('C59', 38, 11, 15e-9, 'h', 'The heart of the oscillator. Q60’s current fills it, and the ramp climbs. Smaller: higher.'),
    q('BC169C', 'Q64', 41, 15, 'With Q65 an amplifier that holds the left end of C59 still, so that the right end does all the moving.'),
    r('R183', 42, 4, 120e3, 'v', 'Load of Q64.'), c('C58', 38, 4, 33e-12, 'v', 'Keeps the two transistors from ringing.'),
    q('BC169C', 'Q65', 44, 8, 'Repeats the ramp with some strength behind it.'), r('R184', 49, 17, 8200, 'v', 'Load of Q65.', { note: 'Oscillators 2 and 3 have no such resistor.' }),
    d('D30', 45, 15, 'v', 'Makes the ramp a little lower for the outputs.', { ...DK10, note: GE }), r('R185', 45, 30, 4700, 'v', 'Draws the current of D30.'),
    r('R191', 52, 5, 10e3, 'h', 'From the ramp to the switch.', under), r('R192', 56, 1, 22e3, 'v', 'From the switch’s own output back to its input. It holds the switch over until C59 is empty.'),
    r('R193', 56, 9, 10e3, 'v', 'With PR17, it decides how high the ramp goes: Q67 conducts once the ramp has pulled the middle of these resistors up to 0 V.'),
    { ...r('PR17', 56, 13, 10e3, 'v', 'Trimmer: sets the height of the ramp, and so how evenly it can be folded into a sine.'), trim: true, at: 0.35 },
    q('ME9002', 'Q67', 60, 5, 'With Q68, a switch that snaps over, since each switches the other on harder.', fast),
    r('R195', 61, 10, 5600, 'v', 'Draws Q67’s emitter down as far as D32 allows.'), d('D32', 66, 10, 'v', 'Holds the emitter at −0.6 V.', back),
    r('R194', 61, -4, 2700, 'v', 'Keeps Q68 off while Q67 is off.'),
    q('2N4288', 'Q68', 70, -2, 'See Q67. Its collector goes from about 0 to nearly +12 V while C59 is emptied.', { ...fast, store: 2e-11 }),
    d('D31', 66, 1, 'h', 'Lets Q68 conduct only so far that it can stop again quickly.', { ...DK10, ...back, ...under, note: 'The service manual’s newer sheet has a plain wire here, which would join base and collector. On its issue 2 the diode is there. Its type isn’t; we took the germanium one. A silicon diode would conduct too late to help Q68 stop.' }),
    r('R196', 71, 10, 8200, 'v', 'Pulls the switch’s output down again.'), d('D33', 77, 10, 'v', 'Holds it at −0.2 V.', { ...DK10, ...back, note: GE }),
    r('R186', 52, -9, 8200, 'h', 'From the switch to the base of Q62.'),
    r('R187', 52, 26, 10e3, 'h', 'With R188, it moves the ramp down to around 0 V.'), r('R188', 55, 30, 47e3, 'v', 'See R187.'),
    q('2N5172', 'Q66', 59, 26, 'Follower for the sawtooth.'), r('R189', 60, 21, 470, 'v', 'Protects Q66 if the output is shorted.'), r('R190', 60, 30, 2700, 'v', 'Load of Q66.'),
    pot('VR13', 69, 30, 5e3, 'A', 'SAW LEVEL', 'Level of the sawtooth.'), r('R292', 74, 30, 3300, 'h', 'Joins the sawtooth to the sine on row 3 of the pinboard.', { note: 'On issue 2 the two have a row each.' }),
  ],
  wires: ['14,5 14,31', '14,6 10,6 10,7', '14,13 15,13', '19,13 21,13', '14,18 18,18', '13,20 14,20', '8,20 9,20', '8,26 9,26', '13,26 14,26', '13,31 14,31', '8,31 9,31', '21,9 21,16', '21,11 22,11', '25,7 25,9', '25,13 25,20', '21,20 33,20', '33,20 33,21', '36,18 37,18',
    '33,16 33,8', '33,11 36,11', '40,11 45,11', '45,11 49,11', '33,15 39,15', '42,6 42,13', '38,6 42,6', '45,10 45,13', '33,4 33,-1 49,-1 49,15', '30,6 30,-9 50,-9', '45,17 45,28', '45,26 50,26', '49,26 49,29', '54,26 57,26', '55,26 55,28', '60,23 60,24', '60,28 69,28', '49,5 50,5', '54,5 56,5', '56,5 58,5', '56,3 56,7', '61,-2 61,3', '61,-2 68,-2', '61,1 64,1', '68,1 71,1', '71,0 71,8', '71,8 77,8', '61,7 61,8', '61,8 66,8', '71,3 79,3 79,-9 54,-9', '56,-9 56,-1', '71,30 72,30', '76,30 77,30'],
  supplies: [P(14, 1), gnd(10, 15), P(6, 18), M(6, 22), P(2, 24), M(2, 28), P(21, 5), P(28, 5), gnd(37, 18), M(33, 25), P(42, 2), P(38, 2), gnd(42, 17), P(45, 6), M(49, 19), M(45, 32), M(56, 15), M(61, 12), gnd(66, 12), P(61, -6), P(71, -4), M(71, 12), gnd(77, 12), M(55, 32), P(60, 19), M(60, 32), gnd(69, 32)],
  tags: [tag('COL I', 8, 31, 'l', 'column I'), tag('RAMP', 49, 2, 'r', 'ramp'), tag('FOLD', 49, 29, 'd', 'to the sine'), tag('ROW 3', 77, 30, 'r', 'row 3')],
});

/* ---- oscillator 1: the ramp folded into a triangle, and the triangle rounded ---- */
const rounds = 'Four diodes in a row each way. The further the output goes, the better they conduct, and the smaller the amplifier’s gain gets: that rounds the triangle’s tips.';
export const sine = sheet({
  parts: [
    q('2N4288', 'Q69', 4, 10, 'Folds the ramp. On its lower half this transistor has no volts left between its two ends, and its collector goes up with the ramp. On the upper half it has some, and its collector goes down: a triangle.'),
    r('R198', 5, 5, 9100, 'v', 'With R199, it decides where the fold comes.', { note: 'The newer sheet writes R193 here, which exists twice then; issue 2 has R198.' }), c('C1', 3, 14, 33e-12, 'h', 'Takes the sharpness off the fold.', { ...under, note: 'Issue 2 has a C61 from the collector to 0 V instead.' }),
    r('R199', 5, 20, 22e3, 'v', 'See R198.'), r('R200', 10, 14, 15e3, 'h', 'From the triangle to the amplifier.'),
    q('2N5172', 'Q70', 17, 14, 'With Q71 and Q72 an amplifier. What goes in at its base comes out upside down at Q72.'), q('2N5172', 'Q71', 24, 14, 'See Q70.', mx),
    r('R204', 30, 14, 10e3, 'h', 'Balances the base currents.'), r('R202', 21, 19, 5600, 'v', 'The pair’s current.'), r('R203', 23, 3, 1000, 'v', 'Load of Q71.'),
    q('2N4288', 'Q72', 27, 6, 'The amplifier’s output.'),
    ...['D34', 'D35', 'D36', 'D37'].map((id, i) => d(id, 37, 11 + 4 * i, 'v', rounds)), ...['D38', 'D39', 'D40', 'D41'].map((id, i) => d(id, 41, 11 + 4 * i, 'v', rounds, back)),
    r('R206', 45, 13, 68e3, 'v', 'Leads round the first four diodes, so that they begin to bend later than the others.'), c('C62', 50, 17, 1e-9, 'v', 'Takes the sharp edge off the ramp’s jump, and a little of the highest notes.'), r('R207', 54, 17, 27e3, 'v', 'The amplifier’s gain where the diodes don’t conduct yet.'),
    pot('VR38', 4, 29, 10e3, 'B', 'SHAPE 1', 'SHAPE: pushes the triangle off the middle, so that one half is rounded and the other flattened.'), r('R197', 9, 29, 68e3, 'h', 'From SHAPE.'), r('R201', 18, 29, 47e3, 'v', 'Puts the triangle’s middle at the diodes’ middle.'),
    r('R205', 59, 11, 2700, 'v', 'Load of Q72.'), r('R208', 63, 8, 220, 'h', 'Protects Q72.'),
    pot('VR14', 67, 11, 5e3, 'A', 'SINE LEVEL', 'Level of the sine.'), r('R293', 72, 11, 2700, 'h', 'Joins the sine to the sawtooth on row 3.'),
  ],
  wires: ['1,10 2,10', '1,10 1,14', '0,10 1,10', '5,7 5,8', '5,12 5,18', '5,14 8,14', '12,14 15,14', '18,12 18,10', '18,16 23,16', '21,16 21,17', '26,14 28,14', '23,5 23,12', '23,6 25,6', '28,8 61,8', '37,8 37,9', '41,8 41,9', '45,8 45,11', '45,15 45,17 37,17', '37,13 41,13', '37,21 41,21', '50,8 50,15', '54,8 54,15', '59,8 59,9', '37,25 37,26', '41,25 41,26', '50,19 50,26', '54,19 54,26 14,26', '14,14 14,29', '18,26 18,27', '6,29 7,29', '11,29 14,29', '65,8 67,8 67,9', '69,11 70,11', '74,11 75,11'],
  supplies: [P(5, 3), M(5, 22), P(18, 10), M(21, 21), gnd(32, 14), P(23, 1), P(28, 4), P(4, 27), M(4, 31), M(18, 31), M(59, 13), gnd(67, 13)],
  tags: [tag('FOLD', 0, 10, 'l', 'ramp'), tag('ROW 3', 75, 11, 'r', 'row 3')],
});

/* ---- oscillator 2: a ramp folded into a triangle, and cut into a square ---- */
export const two = sheet({
  parts: [
    r('R225', 3, 8, 15e3, 'h', 'From the ramp.', { ...under, note: 'Issue 2 has 12 kΩ, as oscillator 3 has.' }), r('R226', 5, 14, 36e3, 'h', 'From SHAPE.', under), pot('VR18', 0, 14, 10e3, 'B', 'SHAPE 2', 'SHAPE: moves the ramp up or down, and so the place of the fold and the width of the pulse.'),
    r('R227', 7, 17, 18.3e3, 'v', 'Puts the fold in the ramp’s middle when SHAPE is there.', { note: 'The newer print has 27 kΩ, with which the triangle would be even at 2 on the dial. The manual asks for an even one at 5, which takes 18.3 kΩ. The older print’s 15 kΩ, with 12 for R225, are nearly even too.' }),
    q('2N5172', 'Q83', 10, 8, 'With Q84 and Q85 an amplifier that turns the ramp upside down.'), q('2N5172', 'Q84', 17, 8, 'See Q83.', mx), r('R229', 14, 14, 8200, 'v', 'The pair’s current.'),
    r('R230', 16, -2, 1800, 'v', 'Load of Q84.'), q('2N4288', 'Q85', 20, 1, 'The amplifier’s output.'), c('C66', 18, 4, 330e-12, 'h', 'Keeps the amplifier from ringing.', under),
    r('R228', 14, -9, 18e3, 'h', 'With R225, the amplifier’s gain.'), r('R231', 24, 8, 2700, 'v', 'Load of Q85.'),
    q('2N4288', 'Q86', 31, 4, 'Folds the ramp. While it has volts left, its collector goes the opposite way to its base. When it has none, the collector goes along.'),
    r('R233', 32, -2, 15e3, 'v', 'With R234 and R232, both slopes of the triangle.'), r('R234', 32, 14, 33e3, 'v', 'See R233.'), r('R232', 36, 14, 27e3, 'v', 'See R233.'),
    q('2N5172', 'Q87', 40, 10, 'Follower for the triangle.'), r('R235', 41, 5, 470, 'v', 'Protects Q87.'), r('R236', 41, 15, 2700, 'v', 'Load of Q87.'),
    pot('VR16', 50, 15, 5e3, 'A', 'TRIANGLE LEVEL', 'Level of the triangle.'), r('R294', 55, 15, 2700, 'h', 'Joins the triangle to the square on row 4.', { note: 'On issue 2 the two have a row each, as oscillator 3’s still have.' }),
    r('R237', 32, 30, 10e3, 'h', 'From the ramp, turned over, to the square.'), r('R238', 36, 33, 36e3, 'v', 'Sets where Q88 turns over.'),
    q('2N5172', 'Q88', 40, 30, 'Conducts while the ramp is below a certain height, since the ramp comes to it upside down: the square.'), r('R239', 41, 25, 3900, 'v', 'Load of Q88.'),
    r('R240', 45, 28, 2200, 'h', 'With R241, it moves the square down to around 0 V.'), r('R241', 48, 31, 8200, 'v', 'See R240.'),
    q('2N5172', 'Q89', 52, 28, 'Follower for the square.'), r('R242', 53, 23, 470, 'v', 'Protects Q89.'), r('R243', 53, 33, 2700, 'v', 'Load of Q89.'),
    pot('VR17', 61, 33, 5e3, 'A', 'SQUARE LEVEL', 'Level of the square.'), r('R295', 66, 33, 2700, 'h', 'Joins the square to the triangle on row 4.', { note: 'See R294.' }),
  ],
  wires: ['0,8 1,8', '5,8 8,8', '7,8 7,15', '2,14 3,14', '7,8 7,-9 12,-9', '11,6 11,4', '11,10 16,10', '14,10 14,12', '19,8 20,8', '16,0 16,6', '16,1 18,1', '20,4 29,4', '21,3 21,4', '16,-9 26,-9 26,4', '24,4 24,6', '28,4 28,30 30,30', '32,0 32,2', '32,6 32,12', '32,10 38,10', '36,10 36,12', '41,7 41,8', '41,12 41,13', '41,12 50,12 50,13', '52,15 53,15', '34,30 38,30', '36,30 36,31', '41,27 41,28', '41,28 43,28', '47,28 50,28', '48,28 48,29', '53,25 53,26', '53,30 53,31', '53,30 61,30 61,31', '63,33 64,33', '68,33 69,33 69,15 57,15', '69,24 71,24'],
  supplies: [P(0, 12), M(0, 16), M(7, 19), P(11, 4), gnd(20, 8), M(14, 16), P(16, -4), P(21, -1), M(24, 10), P(32, -4), M(32, 16), gnd(36, 16), P(41, 3), M(41, 17), gnd(50, 17), M(36, 35), gnd(41, 32), P(41, 23), M(48, 33), P(53, 21), M(53, 35), gnd(61, 35)],
  tags: [tag('RAMP', 0, 8, 'l', 'ramp'), tag('ROW 4', 71, 24, 'r', 'row 4')],
});

/* ---- the noise generator ---- */
export const noise = sheet({
  parts: [
    r('R278', 11, 0, 47e3, 'v', 'Gives Q107 its current, together with Q108’s base.'), r('R279', 11, 5, 2700, 'v', 'From Q107 to the next stage.'),
    q('2N5172', 'Q107', 10, 10, 'Passes the noise of Q106 on, and as much steady current as the loop through R280 asks.'),
    zener('Q106', 10, 16, 'The source of the noise: a transistor whose emitter is pushed so far above its base that it breaks through. The current comes in avalanches, each of them a little different.', { breaks: 9, note: 'EMS chose each of these by its noise. At which voltage ours breaks through we chose, so that the last stage rests near the middle of its range: 9 V at 1 mA, and nearly 8 V with the few microamperes that it gets here.' }),
    c('C71', 6, 13, 16e-6, 'v', 'Keeps the loop from working against the noise.'), { ...r('PR22', 6, 17, 10e3, 'v', 'Trimmer: how much of the noise the loop is allowed to hold back, and so its level.'), trim: true, at: 0.5 },
    r('R280', 12, -6, 470e3, 'h', 'Brings the output’s average back to Q107, so that the stages rest at the right voltage.'),
    q('2N4288', 'Q108', 17, 3, 'Second stage.'), r('R282', 18, 12, 1000, 'v', 'Load of Q108.'), r('R281', 22, 9, 1000, 'h', 'To the last stage.', under),
    q('2N5172', 'Q109', 27, 9, 'Last stage.'), c('C72', 23, 5, 330e-12, 'h', 'Keeps the three stages from singing.'), r('R284', 28, 2, 1000, 'v', 'Load of Q109.'), r('R283', 28, -4, 330, 'v', 'With R284 the load of Q109. R280 takes its voltage between the two.'),
    r('R285', 36, 1, 2700, 'h', 'The low way: C73 keeps the high notes out.'), c('C73', 40, 5, 47e-9, 'v', 'See R285.'), r('R287', 52, 1, 2700, 'h', 'See R285.'),
    r('R286', 36, 13, 2700, 'h', 'The high way: C74 keeps the low notes out.', under), c('C74', 52, 13, 47e-9, 'h', 'See R286.', under),
    pot('VR27', 48, 7, 10e3, 'B', 'NOISE COLOUR', 'COLOUR: shorts one of the two ways to 0 V, or neither. Clockwise it is the low way.'),
    c('C75', 59, 7, 100e-6, 'h', 'Keeps the steady voltage back.', { note: 'The clean sheet at the manual’s end has 80 µF.' }), pot('VR26', 65, 10, 5e3, 'A', 'NOISE LEVEL', 'Level of the noise.'),
  ],
  wires: ['11,2 11,3', '11,7 11,8', '11,3 15,3', '11,12 11,14', '6,-6 10,-6', '6,-6 6,11', '6,10 8,10', '18,5 18,10', '18,9 20,9', '24,9 25,9', '18,5 21,5', '25,5 34,5', '28,4 28,5', '28,5 28,7', '28,-2 28,0', '28,-1 24,-1 24,-6 14,-6', '34,1 34,13', '38,1 50,1', '40,1 40,3', '48,1 48,5', '48,9 48,13', '38,13 50,13', '54,1 56,1 56,13 54,13', '56,7 57,7', '61,7 65,7 65,8', '50,7 51,7', '67,10 68,10'],
  supplies: [P(11, -2), gnd(8, 16), gnd(6, 19), P(18, 1), M(18, 14), M(28, 11), P(28, -6), gnd(40, 7), gnd(51, 7), gnd(65, 12)],
  tags: [tag('ROW 7', 68, 10, 'r', 'row 7')],
});

/* ---- the filter: diodes as resistors ---- */
const steps = 'One of the ladder’s fourteen diodes. The same current runs through all of them. The smaller it is, the more they resist, and the sooner the capacitors between the two sides short the high notes.';
export const ladder = sheet({
  parts: [
    trim('PR6', 2, -26, 100e3, 0.612, 'sets the pitch, for 261 Hz at 5 on the dial.'), r('R74', 7, -26, 47e3, 'h', 'From the trimmer.'),
    pot('VR3', 2, -19, 10e3, 'B', 'FILTER FREQUENCY', 'FREQUENCY, a dial with a vernier. The voltage at its wiper falls as the filter opens.', { down: true }), r('R75', 7, -19, 82e3, 'h', 'From the dial.', under),
    r('R76', 7, -13, 10e3, 'h', 'From column N of the pinboard. A lower voltage there opens the filter.', under), r('R77', 10, -9, 1000, 'v', 'What the control currents flow into: each microampere is a millivolt at Q20’s base.'), c('C31', 14, -9, 10e-6, 'v', 'Smooths the control voltage: the frequency follows with a delay of 10 ms.'),
    q('2N5172', 'Q20', 19, -18, 'Follower: moves the emitters of the three transistors with its base.'), r('R78', 20, -24, 1800, 'v', 'Load of Q20.'), c('C54', 16, -24, 10e-9, 'v', 'Keeps Q20 and Q21 from singing.'),
    q('2N4288', 'Q21', 25, -21, 'Gives Q20 strength: it holds the line below at Q20’s emitter voltage whatever Q24 draws.'), r('R86', 23, -9, 1500, 'v', 'The steady load of Q20 and Q21.'),
    q('2N5172', 'Q24', 52, 10, 'Turns the control voltage into the ladder’s current. Each 18 mV lower at its emitter doubles it: an octave.'), r('R288', 57, 9, 1e6, 'v', 'A trickle that keeps the ladder awake at the lowest frequencies.'),
    q('BC169C', 'Q22', 49, 2, 'With Q25 it shares the ladder’s current between the two sides, as the signal asks.'), q('BC169C', 'Q25', 57, 2, 'The other side of the pair. The resonance comes back here.', mx),
    r('R84', 34, 2, 8200, 'h', 'From column H of the pinboard.'), r('R85', 37, 5, 2200, 'v', 'With R84, it makes the input smaller.'), c('C32', 40, 2, 16e-6, 'h', 'Keeps steady voltages back.'),
    r('R82', 44, -1, 150e3, 'v', 'With R83, it holds Q22’s base at 1.5 V.'), r('R83', 44, 5, 27e3, 'v', 'See R82.'),
    ...['D16', 'D15', 'D14', 'D13', 'D12', 'D11', 'D10'].map((id, i) => d(id, 50, -2 - 4 * i, 'v', steps)), ...['D23', 'D22', 'D21', 'D20', 'D19', 'D18', 'D17'].map((id, i) => d(id, 56, -2 - 4 * i, 'v', steps)),
    ...['C36', 'C35', 'C34', 'C33'].map((id, i) => c(id, 53, -4 - 4 * i, 1e-7, 'h', 'One of the four capacitors across the ladder. Smaller: higher.')),
    q('2N5172', 'Q23', 52, -30, 'Holds the ladder’s top at 7.5 V.'), r('R80', 46, -33, 1000, 'v', 'With R79, it sets the ladder’s top.'), r('R79', 46, -26, 4700, 'v', 'See R80.'), r('R81', 62, -26, 8200, 'v', 'Keeps Q23 conducting.'),
    r('R87', 62, -1, 100e3, 'v', 'With R88, it holds Q25’s base at 1.75 V.'), r('R88', 70, 2, 22e3, 'h', 'Brings the output back to the ladder’s other side, where it works against the input. At the cutoff the ladder has delayed it so far that it helps the input instead.'),
    c('C37', 66, 5, 100e-6, 'v', 'Lets only the sound to Q26.', { note: 'The clean sheet at the manual’s end has 80 µF.' }),
    { id: 'Q26', t: 'J', x: 67, y: 9, ...mx, idss: 3e-3, vp: -3, kind: '2N5163', says: 'A field-effect transistor as a resistor to 0 V. While it conducts, it takes the returning sound away, and the filter is a plain one. The further it closes, the more comes back: resonance.', note: 'The manual sorts them by the voltage at which they close, 2.5 to 3.5 V; ours closes at 3 V. Its current isn’t given; we took 3 mA.' },
    r('R89', 72, 12, 220e3, 'v', 'Pulls the gate towards 0 V.'), r('R90', 76, 12, 220e3, 'v', 'From RESPONSE.'), pot('VR2', 76, 18, 10e3, 'B', 'RESPONSE', 'RESPONSE: the resonance. Clockwise the gate goes towards −9 V, and Q26 closes.', { ...mx, down: true }),
    c('C38', 82, 9, 47e-9, 'h', 'Gives the gate a little of the sound, which makes Q26 a straighter resistor.'), r('R100', 86, 5, 68e3, 'v', 'With R91, a thirty-ninth part of the output.'), r('R91', 86, 13, 1800, 'v', 'See R100.'),
  ],
  wires: ['4,-26 5,-26', '9,-26 10,-26 10,-11', '4,-19 5,-19', '9,-19 10,-19', '4,-13 5,-13', '9,-13 10,-13', '10,-18 17,-18', '10,-12 14,-12 14,-11', '20,-22 20,-21', '20,-21 20,-20', '16,-22 16,-21 23,-21', '20,-16 20,-12', '26,-19 26,-12', '20,-12 26,-12', '26,-12 26,12 53,12', '23,-12 23,-11', '50,4 56,4', '53,4 53,8', '53,6 57,6 57,7', '31,2 32,2', '36,2 38,2', '37,2 37,3', '42,2 47,2', '44,1 44,2', '44,2 44,3',
    ...[-4, -8, -12, -16].flatMap(y => [`50,${y} 51,${y}`, `55,${y} 56,${y}`]), '50,-16 47,-16', '56,-16 59,-16', '50,-28 62,-28', '46,-31 46,-28', '46,-30 50,-30', '59,2 68,2', '62,1 62,2', '66,2 66,3', '72,2 89,2', '86,2 86,3', '86,7 86,11', '69,9 80,9', '84,9 86,9', '72,9 72,10', '76,9 76,10', '76,14 74,14 74,18', '76,16 76,15 81,15', '76,20 76,21'],
  supplies: [P(2, -28), M(2, -24), P(2, -21), M(2, -17), gnd(10, -7), gnd(14, -7), P(20, -26), P(16, -26), P(26, -23), M(23, -7), gnd(50, 10), gnd(57, 11), gnd(37, 7), P(44, -3), gnd(44, 7), P(53, -32), P(46, -35), M(46, -24), M(62, -24), P(62, -3), gnd(66, 11), gnd(72, 14), gnd(81, 15), M(76, 21), gnd(86, 15)],
  tags: [tag('COL N', 4, -13, 'l', 'column N'), tag('COL H', 31, 2, 'l', 'column H'), tag('LEFT', 47, -16, 'l', 'left side, to the amplifier'), tag('RIGHT', 59, -16, 'r', 'right side, to the amplifier'), tag('OUT', 89, 2, 'r', 'from the amplifier')],
});
export const amplifier = sheet({
  parts: [
    q('BC169C', 'Q27', 4, 14, 'First pair: takes the difference between the ladder’s two sides.'), q('BC169C', 'Q28', 15, 14, 'See Q27.', mx),
    r('R92', 5, 3, 15e3, 'v', 'Load of Q27.'), r('R94', 14, 3, 15e3, 'v', 'Load of Q28.'), r('R93', 5, 20, 68e3, 'v', 'Q27’s steady current.'), r('R95', 14, 20, 68e3, 'v', 'Q28’s steady current.'), r('R93X', 10, 17, 10e3, 'h', 'What the difference has to drive its current through: it sets the pair’s gain.', { ...under, note: 'The print has the number R93 twice, or R93X.' }),
    q('2N4288', 'Q29', 8, 10, 'Second pair.'), q('2N4288', 'Q30', 19, 10, 'Second pair. The output is taken here.'), r('R96', 9, 4, 2700, 'v', 'Q29’s steady current.'), r('R98', 20, 4, 2700, 'v', 'Q30’s steady current.'), r('R97', 17, 7, 470, 'h', 'Sets the second pair’s gain.', under),
    r('R99', 20, 18, 15e3, 'v', 'Load of Q30.'), q('2N5172', 'Q31', 25, 14, 'Follower.'), r('R101', 26, 8, 470, 'v', 'Protects Q31.'), r('R102', 26, 20, 2700, 'v', 'Load of Q31.'),
    c('C39', 34, 17, 16e-6, 'h', 'Keeps the steady voltage back.'), pot('VR1', 38, 20, 5e3, 'A', 'FILTER LEVEL', 'Level of the filter.'),
  ],
  wires: ['1,14 2,14', '5,5 5,12', '5,10 6,10', '5,16 5,18', '14,5 14,12', '14,16 14,18', '5,17 8,17', '12,17 14,17', '14,10 17,10', '17,14 17,23', '9,6 9,8', '20,6 20,8', '9,7 15,7', '19,7 20,7', '20,12 20,16', '20,14 23,14', '26,10 26,12', '26,16 26,18', '26,17 32,17', '31,17 31,14', '36,17 38,17 38,18', '40,20 41,20'],
  supplies: [P(5, 1), P(14, 1), M(5, 22), M(14, 22), P(9, 2), P(20, 2), M(9, 12), M(20, 20), P(26, 6), M(26, 22), gnd(38, 22)],
  tags: [tag('LEFT', 1, 14, 'l', 'left side'), tag('RIGHT', 17, 23, 'd', 'right side'), tag('OUT', 31, 14, 'u', 'to the ladder'), tag('ROW 10', 41, 20, 'r', 'row 10')],
});

/* ---- the ring modulator ---- */
const pair = 'One of four transistors on the chip. Which of a pair conducts depends on input A; what flows through the pair depends on input B.';
export const ring = sheet({
  parts: [
    q('2N5172', 'Q33', -15, 19, 'Follower for input B.'), r('R107', -19, 22, 10e3, 'v', 'What the pins’ currents meet in.'), r('R109', -14, 14, 470, 'v', 'Protects Q33.'), r('R110', -14, 24, 6800, 'v', 'Load of Q33.'),
    q('2N5172', 'Q32', -15, 36, 'Follower for input A.'), r('R103', -19, 39, 10e3, 'v', 'What the pins’ currents meet in.'), r('R104', -14, 31, 470, 'v', 'Protects Q32.'), r('R105', -14, 41, 6800, 'v', 'Load of Q32.'),
    c('C43', 0, 21, 47e-9, 'h', 'A little of B, to undo what leaks through.'), r('R111', 5, 21, 220e3, 'h', 'See C43.'), trim('PR8', 11, 21, 100e3, 0.5, 'which of the chip’s inputs gets the little of B.', mx),
    c('C42', 0, 27, 2.5e-6, 'h', 'Input A to the chip.'), r('R108', 5, 27, 6800, 'h', 'With R123, it makes A fifteen times smaller.'), c('C44', 0, 32, 2.5e-6, 'h', 'Input B to the lower pair.'), r('R112', 5, 32, 6800, 'h', 'With R115, it makes B a little over three times smaller.'),
    c('C41', 0, 38, 47e-9, 'h', 'A little of A, to undo what leaks through.', under), r('R106', 5, 38, 220e3, 'h', 'See C41.', under), trim('PR9', 17, 38, 100e3, 0.5, 'which of the lower pair gets the little of A.', mx), r('R115', 27, 35, 2700, 'v', 'Holds Q34’s base at 0 V, and makes B smaller.'),
    trim('PR11', 20, 21, 100e3, 0.5, 'balances the chip’s upper transistors.'), r('R122', 25, 17, 470, 'v', 'Holds the bases of the outer two at rest.'), r('R123', 25, 25, 470, 'v', 'The same for the inner two, which get input A.'), r('R121', 30, 19, 2200, 'v', 'With R124, it makes the 1.1 V at which the bases rest.'), r('R124', 30, 23, 220, 'v', 'See R121.'),
    q('TAB101', 'T1', 34, 10, pair, { name: ' ' }), q('TAB101', 'T2', 41, 10, pair, { ...mx, name: ' ' }), q('TAB101', 'T3', 49, 10, pair, { name: ' ' }), q('TAB101', 'T4', 56, 10, pair, { ...mx, name: ' ' }),
    r('R113', 63, 0, 47e3, 'v', 'Load of the first and third.'), r('R114', 58, 0, 33e3, 'v', 'Load of the second and fourth.'),
    q('2C746', 'Q34', 36, 32, 'With Q35 a matched pair: input B divides the current of Q36 between the chip’s two pairs.'), q('2C746', 'Q35', 53, 32, 'See Q34. Its base stays still.', mx), r('R116', 57, 35, 2700, 'v', 'Holds Q35’s base at 0 V.'),
    r('R117', 37, 38, 1000, 'v', 'Makes the lower pair’s curve straighter.'), r('R118', 52, 38, 1000, 'v', 'See R117.'), trim('PR10', 45, 44, 1000, 0.5, 'balances the lower pair.', { turn: 'h', ...under }), r('R119', 45, 48, 220, 'h', 'Lies across PR10.', under),
    q('2N5172', 'Q36', 65, 46, 'A steady current of about 0.1 mA for all six.', mx), r('R120', 64, 51, 10e3, 'v', 'Sets the current of Q36.'), r('R125', 70, 43, 27e3, 'v', 'With R126 and D24, it sets Q36’s base.'), r('R126', 70, 49, 1800, 'v', 'See R125.'), d('D24', 70, 53, 'v', 'Follows Q36 as it gets warm.'),
    q('2N4288', 'Q37', 70, 3, 'Makes the product large.'), r('R127', 71, -2, 220, 'v', 'With R128, the gain of Q37: five and a half.'), r('R128', 71, 9, 1200, 'v', 'Load of Q37.'), c('C45', 75, 6, 16e-6, 'h', 'Keeps the steady voltage back.'), pot('VR6', 79, 9, 5e3, 'A', 'RING LEVEL', 'Level of the ring modulator.'),
  ],
  wires: ['-21,19 -17,19', '-19,19 -19,20', '-14,16 -14,17', '-14,21 -2,21', '-14,21 -14,22', '-6,21 -6,32 -2,32', '-21,36 -17,36', '-19,36 -19,37', '-14,33 -14,34', '-14,38 -2,38', '-14,38 -14,39', '-4,38 -4,27 -2,27',
    '2,21 3,21', '7,21 9,21', '2,27 3,27', '7,27 45,27 45,10', '2,32 3,32', '7,32 34,32', '2,38 3,38', '7,38 15,38', '17,32 17,36', '27,32 27,33', '17,40 17,42', '55,32 59,32', '57,32 57,33',
    '32,10 32,15', '11,15 58,15 58,10', '11,15 11,19', '20,15 20,19', '11,23 11,27', '20,23 20,27', '22,21 22,22', '25,19 25,23', '25,21 30,21', '43,10 47,10', '35,12 40,12', '50,12 55,12', '37,12 37,30', '52,12 52,30',
    '35,8 35,3 68,3', '50,8 50,3', '40,8 40,5 58,5', '55,8 55,5', '58,5 58,2', '63,2 63,3', '71,0 71,1', '71,5 71,7', '71,6 73,6', '77,6 79,6 79,7', '81,9 82,9',
    '37,34 37,36', '52,34 52,36', '37,40 37,48 43,48', '37,44 43,44', '47,44 52,44', '47,48 52,48 52,40', '45,42 64,42 64,44', '64,48 64,49', '67,46 70,46', '70,45 70,47'],
  supplies: [P(-14, 12), M(-14, 26), gnd(-19, 24), P(-14, 29), M(-14, 43), gnd(-19, 41), gnd(27, 37), gnd(22, 22), P(30, 17), gnd(30, 25), gnd(57, 37), P(63, -2), P(58, -2), P(71, -4), M(71, 11), gnd(79, 11), M(64, 53), P(70, 41), M(70, 55)],
  tags: [tag('COL F', -21, 19, 'l', 'column F'), tag('COL E', -21, 36, 'l', 'column E'), tag('BASE', 17, 42, 'd', 'to the base of Q35'), tag('BASE', 59, 32, 'r', 'from PR9'), tag('ROW 13', 82, 9, 'r', 'row 13')],
  boxes: [{ x0: 31, y0: 6, x1: 59, y1: 13.4, text: 'IC4' }],
});

/* ---- the envelope shaper: a trapezoid ---- */
const lamp = r('L2', 78, 38, 1200, 'v', 'The lamp that shows when the envelope is on.', { note: 'A lamp of 24 V and 20 mA. Ours always has the resistance it has when it glows; a cold one has about a tenth.' });
export const trapezoid = sheet({
  parts: [
    trim('PR12', 2, 4, 100e3, 0.83, 'the longest DECAY.'), r('R129', 7, 4, 47e3, 'h', 'From the trimmer.'), pot('VR8', 2, 11, 10e3, 'B', 'DECAY', 'DECAY: clockwise Q38 takes more of the current, and less is left for the fall.'), r('R131', 7, 11, 56e3, 'h', 'From DECAY.', under),
    r('R132', 7, 17, 10e3, 'h', 'From column L of the pinboard. A higher voltage there makes the fall longer.', under), r('R130', 10, 21, 1000, 'v', 'What the control currents flow into.'),
    q('2N5172', 'Q38', 15, 11, 'With Q39 a pair that shares the current of R134. Each 18 mV at its base halves what Q39 gets, once that is little.'), q('2N5172', 'Q39', 23, 11, 'Its current pulls the summing point down, and the output climbs away from it: the fall, as the shaper hears it.', mx),
    r('R134', 17, 16, 2700, 'v', 'The pair’s current, while the timer is off.'), r('R133', 21, 16, 2700, 'v', 'While the timer is on, it lifts both emitters, and neither conducts.'),
    { id: 'VR10', t: 'R', x: 25, y: 1, v: 1e6, turn: 'h', taper: 'A', at: 0.5, knob: 'ATTACK', says: 'ATTACK: what it lets through while the timer is on pulls the output down, at an even speed.' }, d('D25', 30, 1, 'h', 'Lets the attack’s current through one way.'), r('R135', 35, 1, 2200, 'h', 'The least that ATTACK can be.'),
    q('2N5172', 'Q41', 42, 5, 'With Q42 and Q43 an amplifier. It holds its left input, the summing point, near 0 V.'), q('2N5172', 'Q42', 49, 5, 'See Q41.', mx), r('R136', 45, 10, 47e3, 'v', 'The pair’s current.'), r('R137', 48, -1, 15e3, 'v', 'Load of Q42.'), q('2N4288', 'Q43', 57, 2, 'The amplifier’s output.'), c('C47', 53, 5, 1e-9, 'v', 'Keeps the amplifier from ringing.', { note: 'The clean sheet at the manual’s end has it in the same place.' }),
    c('C46', 42, 15, 1e-6, 'h', 'The heart of the envelope: a steady current into it makes the output move at a steady speed.'), zener('Q40', 42, 20, 'Ends the climb: it lets current past C46 once the output is some 7 V up. The other way it conducts from 0.7 V on, which ends the way down.'),
    r('R142', 62, 11, 2200, 'v', 'Load of Q43.'), r('R138', 67, 8, 470, 'h', 'With R139, it moves the trapezoid down to around 0 V.'), r('R139', 71, 11, 1800, 'v', 'See R138.'), q('2N5172', 'Q44', 75, 8, 'Follower.'), r('R140', 76, 2, 470, 'v', 'Protects Q44.'), r('R141', 76, 14, 2700, 'v', 'Load of Q44.'), pot('VR12', 88, 14, 5e3, 'A', 'TRAPEZOID LEVEL', 'Level of the trapezoid as a control voltage.'),
    r('R306', 4, 32, 1000, 'h', 'From the trapezoid to the timer.'), { id: 'VR7', t: 'R', x: 12, y: 29, v: 1e6, turn: 'h', taper: 'A', at: 0.5, knob: 'OFF', says: 'OFF: how long the envelope rests. At the end of the dial it rests until ATTACK is pressed.' }, d('D50', 18, 29, 'h', 'Lets OFF only raise the voltage at C48.', { ...DK10, note: GE }),
    { id: 'VR9', t: 'R', x: 12, y: 35, v: 1e6, turn: 'h', taper: 'A', at: 0.5, knob: 'ON', ...under, says: 'ON: how long the envelope stays up.' }, d('D51', 18, 35, 'h', 'Lets ON only lower the voltage at C48.', { ...DK10, ...back, ...under, note: GE }),
    c('C48', 25, 29, 2.5e-6, 'v', 'Counts the time, for both.'), { id: 'S5', t: 'W', x: 31, y: 25, sw: 'ATTACK BUTTON', when: ['pressed'], by: 'FINGER', says: 'The ATTACK button. It lifts the voltage at C48 to almost 12 V at once.' }, r('R146', 31, 29, 1000, 'v', 'Limits the button’s current.'), r('R143', 39, 35, 1e6, 'v', 'Pulls C48 slowly towards 0 V.', { note: 'The sheet says to change it for a Q45 that closes at less than 3.5 V.' }),
    { id: 'Q45', t: 'J', x: 43, y: 32, idss: 1e-2, vp: -3.75, kind: '2N5163', says: 'Follower that draws no current from C48.', note: 'The sheet asks for one that closes at 3.5 to 4 V; ours closes at 3.75 V. Its current isn’t given; we took 10 mA.' }, r('R144', 44, 38, 8200, 'v', 'Load of Q45.'), r('R145', 48, 35, 8200, 'h', 'From C48’s follower to the switch.'),
    r('R147', 53, 31, 33e3, 'v', 'From the switch’s output back to its input: once on, it stays on until C48 has fallen some volts further.'), r('R148', 53, 39, 18e3, 'v', 'Sets where the switch turns.', { note: 'The print has 12 kΩ, and the manual lets the tester choose it between 10 and 18, so that both times end. With our Q45 that takes 18.' }),
    q('2N5172', 'Q46', 58, 35, 'With Q47 the switch.', fast), r('R149', 59, 41, 8200, 'v', 'Draws Q46’s emitter down as far as D26 allows.'), d('D26', 64, 41, 'v', 'Holds the emitter at −0.6 V.', back), q('2N4288', 'Q47', 64, 31, 'Turns the gate on, at nearly +12 V, and lights the lamp.', fast),
    d('D27', 69, 38, 'v', 'Holds the gate at −0.2 V when it is off.', { ...DK10, ...back, note: GE }), r('R150', 74, 38, 8200, 'v', 'Pulls the gate down.'), { ...lamp, x: 80 },
  ],
  wires: ['4,4 5,4', '9,4 10,4 10,11', '10,11 10,19', '4,11 5,11', '9,11 13,11', '4,17 5,17', '9,17 10,17', '16,9 16,7 19,7', '16,13 22,13', '17,13 17,14', '21,13 21,14', '21,18 21,19', '22,9 22,5 40,5', '22,1 23,1', '27,1 28,1', '32,1 33,1', '37,1 38,1 38,5', '38,5 38,20 40,20', '38,15 40,15', '43,7 48,7', '45,7 45,8', '48,1 48,3', '48,2 55,2', '53,2 53,3', '53,7 53,8 65,8', '58,4 58,8', '58,8 58,15 44,15', '43,18 48,18 48,15', '58,15 58,17', '62,8 62,9', '69,8 73,8', '71,8 71,9', '76,4 76,6', '76,10 76,12', '76,11 88,11 88,12', '82,11 82,9', '90,14 91,14',
    '1,32 2,32', '6,32 8,32', '10,29 8,29 8,35 10,35', '14,29 16,29', '14,35 16,35', '20,29 21,29 21,35 20,35', '21,32 41,32', '25,31 25,32', '31,31 31,32', '36,32 36,34', '39,32 39,33', '44,34 44,36', '44,35 46,35', '50,35 56,35', '53,33 53,35', '53,35 53,37', '53,29 53,28', '59,33 59,31 62,31', '59,37 59,39', '59,38 64,38 64,39', '65,33 65,35 83,35', '69,35 69,36', '74,35 74,36', '80,35 80,36'],
  supplies: [P(2, 2), M(2, 6), P(2, 9), M(2, 13), gnd(10, 23), gnd(19, 7), gnd(25, 11), M(17, 18), P(43, 3), M(45, 12), P(48, -3), gnd(51, 5), P(58, 0), M(62, 13), M(71, 13), P(76, 0), M(76, 16), gnd(88, 16), P(25, 27), P(31, 23), gnd(39, 37), P(44, 30), M(44, 40), M(53, 41), M(59, 43), gnd(64, 43), P(65, 29), gnd(69, 40), M(74, 40), M(80, 40)],
  tags: [tag('COL L', 4, 17, 'l', 'column L'), tag('GATE', 21, 19, 'd', 'timer'), tag('GATE', 22, 1, 'l', 'timer'), tag('GATE', 53, 28, 'u', 'timer'), tag('GATE', 83, 35, 'r', 'timer'), tag('OUT T', 58, 17, 'd', 'to the shaper'), tag('TRAP', 82, 9, 'u', 'to the timer'), tag('TRAP', 1, 32, 'l', 'trapezoid'), tag('ROW 11', 91, 14, 'r', 'row 11'), tag('TRIGGER', 36, 34, 'd', 'keyboard')],
});

/* ---- the envelope shaper: a loudness that follows the trapezoid ---- */
export const shaper = sheet({
  parts: [
    r('R152', 7, 10, 10e3, 'h', 'With R151, it makes the sound forty-five times smaller before it gets to Q49.', under), c('C52', 7, 6, 330e-12, 'h', 'Lets the highest notes pass a little better.'), r('R151', 11, 13, 220, 'v', 'See R152. Column D of the pinboard ends here.'),
    q('BC169C', 'Q49', 16, 10, 'With Q50 an amplifier. What its emitter sees to 0 V sets how much it amplifies.'), r('R153', 17, 3, 15e3, 'v', 'Load of Q49.'), c('C49', 21, 3, 1e-9, 'v', 'Keeps the two transistors from ringing.'), q('2N4288', 'Q50', 26, 7, 'The amplifier’s output.'),
    { ...r('PR7', 9, 19, 2.5e6, 'h', 'Trimmer: sends a little of the sound to the emitter, where it cancels what gets through while the envelope is off.', under), trim: true, at: 0.6 }, r('R154', 17, 23, 120e3, 'v', 'Q49’s steady current.'), r('R155', 23, 14, 47e3, 'h', 'From the output back to Q49’s emitter. The gain is this over what Q48 leaves to 0 V.'),
    c('C50', 23, 19, 16e-6, 'h', 'Keeps steady voltages away from Q48.', under), { id: 'Q48', t: 'J', x: 29, y: 21, ...mx, pch: true, idss: 3e-3, vp: -2.75, kind: '2N5461', says: 'A field-effect transistor as a resistor to 0 V, here of the P kind: it closes as its gate goes up. Open, the sound is loud. Closed, it is gone.', note: 'The sheet asks for one that closes at 2.5 to 3 V; ours closes at 2.75 V. Its current isn’t given; we took 3 mA.' },
    { ...trim('PR13', 37, 21, 100e3, 0.45, 'how much of the trapezoid gets to Q48: the threshold.'), ...mx }, d('D28', 33, 24, 'v', 'Keeps the gate from going below −0.2 V.', { ...DK10, ...back, note: GE }),
    r('R156', 32, 15, 2700, 'v', 'Load of Q50.'), r('R157', 38, 12, 220, 'h', 'Protects Q50.'), c('C51', 43, 12, 16e-6, 'h', 'Keeps the steady voltage back.'), pot('VR11', 47, 15, 5e3, 'A', 'SIGNAL LEVEL', 'Level of the shaped sound.'),
  ],
  wires: ['1,10 5,10', '3,10 3,6 5,6', '9,6 11,6 11,10', '11,10 11,11', '9,10 14,10', '17,5 17,8', '17,7 24,7', '21,5 21,7', '27,9 27,14 25,14', '27,12 36,12', '32,12 32,13', '3,10 3,19 7,19', '11,19 21,19', '17,12 17,19', '17,19 17,21', '17,14 21,14', '25,19 28,19', '31,21 35,21', '33,21 33,22', '37,19 37,17', '40,12 41,12', '45,12 47,12 47,13', '49,15 50,15'],
  supplies: [gnd(11, 15), P(17, 1), P(21, 1), P(27, 5), M(17, 25), gnd(28, 23), gnd(33, 26), gnd(37, 23), M(32, 17), gnd(47, 17)],
  tags: [tag('COL D', 1, 10, 'l', 'column D'), tag('OUT T', 37, 17, 'u', 'trapezoid'), tag('ROW 12', 50, 15, 'r', 'row 12')],
});

/* ---- an output channel ---- */
export const channel = sheet({
  parts: [
    r('R33', 3, -9, 10e3, 'v', 'What the pins’ currents meet in.'), q('2N5172', 'Q12', 7, -12, 'Follower.'), r('R34', 8, -18, 470, 'v', 'Protects Q12.'), r('R35', 8, -5, 2700, 'v', 'Load of Q12.'), c('C16', 12, -9, 16e-6, 'h', 'Keeps the steady voltage back.'),
    r('R37', 19, -13, 2700, 'h', 'The low way: C18 keeps the high notes out.'), c('C18', 23, -9, 47e-9, 'v', 'See R37.'), r('R38', 34, -13, 2700, 'h', 'See R37.'), r('R36', 19, -5, 2700, 'h', 'The high way: C17 keeps the low notes out.', under), c('C17', 34, -5, 47e-9, 'h', 'See R36.', under),
    pot('VR29', 30, -9, 10e3, 'B', 'TONE', 'The output’s FILTER: shorts one of the two ways to 0 V, or neither. In the middle neither is shorted. Clockwise it is the low way.'),
    r('R39', 42, -19, 220e3, 'h', 'Sends a little of the sound along with the control voltage, which makes Q14 a straighter resistor.'), r('R42', 44, 3, 470e3, 'h', 'The way of the sound to Q14, which lets it through or doesn’t.', { note: 'Issue 2 writes 470 Ω; the newer sheet has 470 kΩ.' }),
    r('R46', 46, 13, 15e3, 'h', 'The second way of the sound, with R45 and Q15.'), r('R45', 50, 16, 3000, 'v', 'See R46.'),
    r('R302', 54, -23, 10e3, 'h', 'From column O of the pinboard.'), r('R303', 54, -19, 56e3, 'h', 'From the level knob.'), pot('VR33', 64, -19, 5e3, 'A', 'OUTPUT LEVEL', 'The output’s level: a control voltage, not the sound itself.', mx), c('C103', 59, -16, 10e-6, 'v', 'Keeps the knob’s crackle out.'),
    q('2N4288', 'Q13', 49, -12, 'Adds the control currents. Its emitter stays at 0 V, whatever they are.'), d('D8', 42, -9, 'v', 'Holds Q13’s base 0.6 V below 0 V, which puts its emitter at 0 V.', back), r('R41', 46, -9, 10e3, 'v', 'Current for D8.'), r('R40', 50, -5, 47e3, 'v', 'The sum of the currents makes a voltage here.'),
    trim('PR4', 56, -5, 2.5e6, 0.36, 'how much of it gets to the gate of Q14, and so where the channel closes.', { note: 'We set it so that LEVEL at 5 gives what the manual’s test asks for.' }),
    { id: 'Q14', t: 'J', x: 50, y: 7, ...mx, idss: 3e-3, vp: -3, kind: '2N5163', says: 'A field-effect transistor as a resistor to 0 V.', note: 'The manual sorts them by the voltage at which they close; ours closes at 3 V. Its current isn’t given; we took 3 mA.' }, c('C19', 56, 3, 16e-6, 'h', 'Keeps the steady voltage away from Q14.'),
    q('2N4288', 'Q15', 59, 13, 'What is missing at its emitter through Q14 comes out larger here: the more Q14 conducts, the louder.'), r('R48', 67, 6, 100e3, 'h', 'From the output back to Q15’s emitter.'), r('R47', 61, 18, 100e3, 'v', 'With R48, it sets the voltage at which the output rests.', { note: 'The newer sheet writes both 100 and 150 kΩ at it. With 150 the + input has to be at −7.2 V instead of −7.8, and the sound stays as loud.' }), c('C20', 57, 18, 1e-9, 'v', 'Keeps the amplifier from ringing.'),
    { id: 'A3', t: 'A', x: 68, y: 16, limits: [10, -7.5], says: 'The output amplifier, for the loudspeaker too: a type 741.', note: 'On the print its + input is joined to −9 V, the chip’s own supply, where a 741 no longer works as it should. We put it at −7.8 V, which with R47 at 100 kΩ gives the 1.8 V that the manual measures at the loudspeaker. The two power transistors behind it are left out: they only carry the loudspeaker’s current.' }, c('C81', 68, 11, 10e-12, 'h', 'Keeps the amplifier from ringing.'),
    c('C22', 77, 16, 100e-6, 'h', 'Keeps the steady voltage back.'), r('R44', 84, 12, 1000, 'h', 'To the left output.'), r('R43', 84, 20, 1000, 'h', 'To the right output.', under), pot('VR32', 90, 16, 1000, 'B', 'PAN', 'PAN: shorts one side or the other to 0 V.'), r('R54', 95, 12, 1000, 'h', 'Joins this channel to the other one at the left output.'), r('R52', 95, 20, 1000, 'h', 'Joins this channel to the other one at the right output.', under),
  ],
  wires: ['1,-12 5,-12', '3,-12 3,-11', '8,-16 8,-14', '8,-10 8,-7', '8,-9 10,-9', '14,-9 16,-9', '16,-13 16,-5', '16,-13 17,-13', '16,-5 17,-5', '21,-13 32,-13', '23,-13 23,-11', '30,-13 30,-11', '30,-7 30,-5', '32,-9 33,-9', '21,-5 32,-5', '36,-13 38,-13', '38,-13 38,-5 36,-5', '38,-13 38,-19 40,-19', '38,-5 38,13 40,13', '40,13 44,13', '40,13 40,3 42,3', '48,13 57,13', '50,13 50,14',
    '44,-19 50,-19', '50,-19 52,-19', '50,-14 50,-23 52,-23', '56,-23 57,-23', '56,-19 62,-19', '59,-19 59,-18', '47,-12 42,-12 42,-11', '46,-12 46,-11', '50,-10 50,-7', '50,-8 56,-8 56,-7', '58,-5 59,-5 59,0 52,0 52,7', '46,3 54,3', '49,3 49,5', '58,3 60,3 60,11', '60,6 65,6', '69,6 73,6 73,16', '60,15 65,15', '61,15 61,16', '60,15 57,15 57,16', '64,15 64,11 66,11', '70,11 73,11', '71,16 75,16', '65,17 65,21',
    '79,16 81,16', '81,12 81,20', '81,12 82,12', '81,20 82,20', '86,12 93,12', '86,20 93,20', '90,12 90,14', '90,18 90,20', '92,16 93,16', '97,12 98,12', '97,20 98,20'],
  supplies: [gnd(3, -7), P(8, -20), M(8, -3), gnd(23, -7), gnd(33, -9), gnd(50, 18), P(64, -21), gnd(64, -17), gnd(59, -14), gnd(42, -7), M(46, -7), M(50, -3), gnd(56, -3), gnd(49, 9), M(61, 20), M(57, 20), up('-7.8', 65, 21), gnd(93, 16)],
  tags: [tag('COL A', 1, -12, 'l', 'column A'), tag('COL O', 57, -23, 'r', 'column O'), tag('LEFT OUT', 98, 12, 'r', 'left output'), tag('RIGHT OUT', 98, 20, 'r', 'right output')],
});

/* ---- the reverberation ---- */
export const reverb = sheet({
  parts: [
    c('C6', 4, 10, 2.5e-6, 'h', 'Keeps steady voltages back.', { note: 'The newer sheet has no value; issue 2 has 2.5 µF.' }), r('R16', 9, 10, 15e3, 'h', 'Turns the sound into a current.'), q('2N4288', 'Q8', 14, 12, 'Holds the meeting point of R16 and R18 still and passes their current on.'), r('R311', 15, 6, 470e3, 'v', 'Q8’s steady current.'), r('R17', 15, 19, 100e3, 'v', 'Load of Q8.'), c('C7', 19, 19, 1e-9, 'v', 'Keeps the amplifier from singing.'),
    r('R18', 20, 10, 100e3, 'h', 'Reports the voltage at R19, that is the coil’s current. So the current follows the sound, whatever the coil does at that note.'),
    { id: 'IC1', t: 'A', x: 26, y: 16, limits: [7.5, -8.5], says: 'The drive amplifier: a one-watt chip, MFC6070.', note: 'Its second input and its own feedback are inside the chip. We drew an ordinary amplifier whose second input is at −7.8 V. The print’s ZD3, R312, R313 and C81 at its supply pins are left out.' }, c('C8', 30, 20, 10e-9, 'v', 'Keeps the chip from singing.'),
    r('R13', 34, 13, 47, 'v', 'Lies across the coil.'), { ...r('coil 1', 40, 13, 8, 'v', 'The drive coil. It shakes one end of the springs.', { note: 'The manual doesn’t say what the coil has. We took 8 Ω and no inductance.' }) }, r('R19', 45, 13, 47, 'v', 'The coil’s current flows through it.'), c('C9', 45, 20, 80e-6, 'v', 'With C10, the way back of the coil’s current.'), c('C10', 49, 20, 80e-6, 'v', 'See C9.'),
    c('C11', 55, 13, 2.5e-6, 'v', 'The way of the dry sound.'), r('R20', 60, 26, 22e3, 'h', 'See C11.'), r('R21', 59, 10, 5600, 'h', 'A little of the dry sound also goes to the foot of the pick-up coil, where it adds to the springs.'), r('R22', 63, 13, 68, 'v', 'See R21.'),
    r('coil 2', 67, 10, 1000, 'h', 'The pick-up coil at the springs’ other end.', { ...under, note: 'The manual doesn’t say what the coil has. We took 1 kΩ and no inductance.' }),
    { id: 'Q9', t: 'J', x: 73, y: 10, idss: 3e-3, vp: -3, kind: '2N5163', says: 'With Q11 the pick-up’s amplifier. Its gain depends on what its source sees to 0 V, that is on Q10.' }, r('R23', 74, 3, 6800, 'v', 'Load of Q9.'), c('C13', 78, 3, 10e-9, 'v', 'Keeps the amplifier from ringing.'), q('2N4288', 'Q11', 82, 7, 'See Q9.'), r('R24', 74, 30, 68e3, 'v', 'Q9’s steady current.'),
    r('R25', 79, 22, 10e3, 'h', 'From the output back to Q9’s source.'), c('C12', 78, 14, 16e-6, 'h', 'Keeps steady voltages away from Q10.'), { id: 'Q10', t: 'J', x: 83, y: 16, ...mx, idss: 5.5e-3, vp: -3, kind: '2N5163', says: 'The mixer: a resistor to 0 V. Where it conducts, the springs are amplified and the dry sound is lost to 0 V. Where it doesn’t, the dry sound comes through and the springs aren’t amplified.', note: 'The manual has it changed where MIX is wrong. Ours closes at 3 V and lets 5.5 mA through, with which the dry sound is gone with MIX full up.' },
    r('R26', 88, 25, 2700, 'v', 'Load of Q11.'), c('C15', 92, 10, 16e-6, 'h', 'Keeps the steady voltage back.'), r('R32', 97, 10, 220, 'h', 'Protects Q11.'), pot('VR4', 101, 13, 5e3, 'A', 'REVERB LEVEL', 'Level of the reverberation.'),
    pot('VR5', 4, 34, 10e3, 'B', 'REVERB MIX', 'MIX: from dry to all springs.', { down: true, note: 'By the print’s arrow a clockwise turn would make it drier, against the manual’s own table. We turned the knob round.' }), r('R27', 9, 34, 68e3, 'h', 'From MIX.', { note: 'Issue 2 has 82 kΩ.' }), r('R31', 9, 40, 10e3, 'h', 'From column M of the pinboard.', under), r('R30', 14, 29, 150e3, 'v', 'Sets the middle.'),
    r('R14', 14, 44, 10e3, 'v', 'With PR3, it sets the middle.'), { ...r('PR3', 14, 49, 100e3, 'v', 'Trimmer: sets the middle of MIX.'), trim: true, at: 0.5 }, q('2N4288', 'Q7', 24, 34, 'Adds the control currents and turns them round, for the gate of Q10.'), r('R28', 19, 37, 27e3, 'h', 'The adder’s gain.'), c('C14', 19, 41, 10e-9, 'h', 'Smooths a little.'), r('R29', 25, 44, 10e3, 'v', 'Load of Q7.'),
  ],
  wires: ['1,10 2,10', '6,10 7,10', '11,10 15,10', '15,10 18,10', '15,8 15,10', '15,14 15,17', '15,15 23,15', '19,15 19,17', '22,10 55,10', '34,10 34,11', '40,10 40,11', '45,10 45,11', '29,16 40,16', '40,15 40,16', '34,15 34,16', '30,16 30,18', '45,15 45,18', '45,16 49,16 49,18', '23,17 23,21',
    '55,10 57,10', '55,10 55,11', '55,15 55,26 58,26', '61,10 65,10', '63,10 63,11', '69,10 71,10', '74,5 74,8', '74,7 80,7', '78,5 78,7', '74,12 74,28', '62,26 74,26', '74,14 76,14', '80,14 82,14', '74,22 77,22', '81,22 88,22', '83,9 83,10 88,10', '88,10 88,23', '88,10 90,10', '94,10 95,10', '99,10 101,10 101,11', '103,13 104,13',
    '6,34 7,34', '11,34 14,34', '14,34 22,34', '14,31 14,42', '3,40 7,40', '11,40 14,40', '14,37 17,37', '14,41 17,41', '21,37 25,37', '21,41 25,41', '14,46 14,47', '25,32 25,30 28,30', '25,36 25,42', '25,39 86,39 86,16 85,16'],
  supplies: [P(15, 4), gnd(12, 12), M(15, 21), M(19, 21), up('-7.8', 23, 21), M(30, 22), M(45, 22), P(49, 22), gnd(63, 15), P(74, 1), P(78, 1), P(83, 5), M(74, 32), gnd(82, 18), M(88, 27), gnd(101, 15), P(4, 32), M(4, 36), P(14, 27), M(14, 51), gnd(28, 30), M(25, 46)],
  tags: [tag('COL G', 1, 10, 'l', 'column G'), tag('COL M', 3, 40, 'l', 'column M'), tag('ROW 14', 104, 13, 'r', 'row 14')],
  boxes: [{ x0: 36.5, y0: 6.6, x1: 70, y1: 8.2, text: 'the springs lie between the two coils' }],
});
