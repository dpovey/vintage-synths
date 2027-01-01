// The EMS Synthi 100's circuits, redrawn from EMS's own sheets (drawings 32/01 to 32/17, 1971 to 1973), with the part numbers printed there.
// Every sheet counts its parts from 1, so a letter for the sheet stands before the number inside this file; `name` is what the print says.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
import { sheet } from '../engine/sheet.js';

const part = t => (id, x, y, v, turn, says, more) => ({ id, t, x, y, v, turn, says, ...more });
const r = part('R'), c = part('C');
const d = (id, x, y, turn, says, more) => ({ id, t: 'D', x, y, turn, says, ...more });
const BETA = { '2N5172': 250, BC169C: 400, '2N4288': 250, ME9002: 60, '2N2916': 200, CA3046: 100, '2N2588': 200 };
const q = (kind, id, x, y, says, more) => ({ id, t: 'Q', x, y, beta: BETA[kind], kind, says, ...(kind === '2N4288' || kind === '2N2588' ? { pnp: true } : {}), ...more });
const pot = (id, x, y, v, taper, knob, says, more) => ({ id, t: 'P', x, y, v, taper, knob, at: 0.5, says, ...more });
const trim = (id, x, y, v, at, says, more) => ({ id, t: 'P', x, y, v, taper: 'B', trim: true, at, says: `Trimmer: ${says}`, ...more });
/** A trimmer used as one resistor. */
const set = (id, x, y, v, at, turn, says, more) => ({ id, t: 'R', x, y, v, turn, trim: true, at, says: `Trimmer: ${says}`, ...more });
const a = (id, x, y, says, more) => ({ id, t: 'A', x, y, limits: [10, -10], says, ...more });
const up = (net, x, y) => ({ net, x, y }), P = (x, y) => up('+12', x, y), M = (x, y) => up('-12', x, y), gnd = (x, y) => up('gnd', x, y);
const tag = (name, x, y, side = 'r', text) => ({ tag: name, x, y, side, ...(text ? { text } : {}) });
const mx = { mx: true }, under = { under: true }, back = { back: true }, fast = { cj: 8e-12 };
const DK = { is: 4e-7, nn: 1.5 }, GE = 'Its curve isn’t on the sheet. We took a typical germanium diode’s.';
/** Sheets number their parts from 1: `n('b')` gives a helper that sets the printed name. */
const named = l => l.map(p => ({ ...p, name: p.name ?? p.id.replace(/^[a-z]+/, '') }));

/* ---- the amplifier behind a column of the voltage board: 32/17 ---- */
const hole = (n, y, row) => [r(`pin ${n}`, 8, y, 10e3, 'h', `A pin in the row of ${row}. Its resistor sits inside the pin.`, { ...under, name: 'pin', label: '' }), { id: `hole ${n}`, t: 'W', x: 12, y, turn: 'h', sw: n, when: ['in'], name: ' ', says: `The hole where the row of ${row} crosses the column. The pin joins the two.` }];
export const buffer = sheet({
  parts: [
    ...hole('a', 4, 'a keyboard'), ...hole('b', 10, 'a slow oscillator'), ...hole('c', 16, 'an envelope'),
    pot('RV309', 4, 29, 10e3, 'B', 'FREQUENCY', 'FREQUENCY, a dial. It gives a voltage and goes the same way as the pins.', { note: 'The wiring sheet gives no value. 10 kΩ is our choice.' }),
    r('bR1', 9, 29, 33e3, 'h', 'From the dial.', { name: 'R1' }), set('bPR7', 14, 29, 10e3, 0.75, 'h', 'how far a turn of the dial goes.', { name: 'PR7' }), set('btrim', 19, 29, 10e3, 0.75, 'h', 'see PR7. Only oscillators 1 to 9 have it.', { name: 'trimpot', note: 'It isn’t drawn on the sheet, but a note below it asks for a 10 kΩ trimpot in series there.' }),
    a('bA1', 32, 23, 'Holds the column at 0 V. Whatever current the pins bring, it draws off through R7 and PR1, and its output shows their sum, upside down.', { name: 'A1' }),
    r('bR7', 31, 16, 4300, 'h', 'What the pins’ currents go through. Larger: every pin counts for more.', { name: 'R7' }), set('bPR1', 36, 16, 1000, 0.5, 'h', 'how many volts make an octave.', { name: 'PR1' }),
    c('bC1', 33, 11, 10e-9, 'h', 'Takes away what is faster than some 3 kHz. So a loud sound can’t be used to move a pitch faster than that.', { name: 'C1' }),
  ],
  wires: ['4,4 6,4', '4,10 6,10', '4,16 6,16', '14,4 18,4', '14,10 18,10', '14,16 18,16', '18,4 18,22', '18,22 25,22', '25,22 29,22', '6,29 7,29', '11,29 12,29', '16,29 17,29', '21,29 25,29 25,11', '25,11 31,11', '25,16 29,16', '33,16 34,16', '38,16 40,16', '35,11 40,11 40,23', '35,23 44,23', '29,24 28,24 28,25'],
  supplies: [P(4, 27), M(4, 31), gnd(28, 25)],
  tags: [tag('KEYS', 4, 4, 'l', 'keyboard'), tag('SLOW', 4, 10, 'l', 'slow oscillator'), tag('ENV', 4, 16, 'l', 'envelope'), tag('CV', 44, 23, 'r', 'to the oscillator'), tag('COLUMN', 18, 4, 'u', 'column')],
});

/* ---- oscillators 7 to 9: the ramp and what pulls it into step: 32/06 sheet 1 ---- */
export const ramp = sheet({
  parts: [
    r('R281', 14, 3, 27e3, 'v', 'A steady current that puts the pitches in place.', { note: 'Oscillators 10 to 12 have 15 kΩ here.' }), r('R210', 10, 9, 82, 'v', 'What the currents of the frequency flow into. 18 mV more across it is an octave up.'),
    trim('PR19', 6, 20, 100e3, 0.3, 'sets the pitch.'), r('R211', 11, 20, 22e3, 'h', 'From the trimmer.'), r('R212', 11, 27, 1000, 'h', 'From the column’s amplifier, which goes down as the pins’ voltages go up.'),
    c('C63', 17, 13, 1e-9, 'h', 'Keeps the loop of Q74 and Q76 from ringing.'),
    q('2N2916', 'Q74', 20, 18, 'Half of a matched pair in one case. Q76 holds its current steady, so its emitter follows its base at a fixed distance.'), r('R214', 21, 7, 68e3, 'v', 'Sets the steady current of Q74.'),
    q('2N4288', 'Q76', 24, 11, 'Pushes as much current into R215 as it takes to leave Q74 its steady share.'),
    { ...q('2N5172', 'Q78', 27, 7, 'A transistor used the wrong way round, as a zener diode: it holds Q76’s emitter some volts below the supply.'), flip: true, breaks: 6.8, open: [1], note: 'At which voltage it breaks through isn’t on the sheet. We took 6.8 V.' },
    q('2N2916', 'Q75', 34, 18, 'The other half. When Q74’s base goes down by 18 mV, its current doubles: an octave.', mx), r('R215', 33, 23, 1200, 'v', 'Draws the current of both, and of Q76.'),
    q('ME9002', 'Q77', 32, 6, 'Conducts when the switch on the right turns over, and empties C65.', fast), c('C65', 38, 11, 10e-9, 'h', 'Q75’s current fills it, and the ramp climbs. Smaller: higher.', { note: 'Oscillators 10 to 12 have 1 µF.' }),
    q('BC169C', 'Q79', 41, 15, 'With Q80 an amplifier that holds the left end of C65 still, so that the right end does all the moving.'), r('R216', 42, 4, 120e3, 'v', 'Load of Q79.'), c('C64', 38, 4, 33e-12, 'v', 'Keeps the two transistors from ringing.'),
    q('BC169C', 'Q80', 44, 8, 'Repeats the ramp with some strength behind it.'), r('R217', 49, 17, 4700, 'v', 'Load of Q80.'),
    r('R218', 52, 5, 10e3, 'h', 'From the ramp to the switch.', under), r('R220', 56, 1, 22e3, 'v', 'From the switch’s own output back to its input. It holds the switch over until C65 is empty.'), r('R221', 56, 9, 18e3, 'v', 'It decides how high the ramp goes: Q81 conducts once the ramp has pulled the middle of these resistors up to 0 V.'),
    q('ME9002', 'Q81', 60, 5, 'With Q82, a switch that snaps over, since each switches the other on harder.', fast), r('R223', 61, 10, 5600, 'v', 'Draws Q81’s emitter down as far as D43 allows.'), d('D43', 66, 10, 'v', 'Holds the emitter at −0.6 V.', back),
    r('R222', 61, -4, 2700, 'v', 'Keeps Q82 off while Q81 is off.'), q('2N4288', 'Q82', 70, -2, 'See Q81. Its collector goes from about 0 to nearly +12 V while C65 is emptied.', { ...fast, store: 2e-11 }),
    d('D42', 66, 1, 'h', 'Lets Q82 conduct only so far that it can stop again quickly.', { ...DK, ...back, ...under, note: GE }), r('R224', 71, 10, 8200, 'v', 'Pulls the switch’s output down again.'), d('D44', 77, 10, 'v', 'Holds it at −0.2 V.', { ...DK, ...back, note: GE }), r('R219', 52, -9, 2200, 'h', 'From the switch to the base of Q77.'),
    r('R154', 58, 24, 2200, 'h', 'Brings the sync voltage to the switch.'), r('R166', 66, 30, 22e3, 'h', 'From the SYNC column of the signal board. What comes through adds to the ramp at the switch’s input, so the ramp turns a little lower or higher.'),
    r('R245', 66, 24, 220e3, 'h', 'From the trimmer.'), trim('PR21', 72, 24, 100e3, 0.5, 'the height of the ramp.', mx),
  ],
  wires: ['14,5 14,27', '14,6 10,6 10,7', '14,13 15,13', '19,13 21,13', '14,18 18,18', '13,20 14,20', '8,20 9,20', '13,27 14,27', '8,27 9,27', '21,9 21,16', '21,11 22,11', '25,7 25,9', '25,13 25,20', '21,20 33,20', '33,20 33,21', '36,18 37,18',
    '33,16 33,8', '33,11 36,11', '40,11 45,11', '45,11 49,11', '33,15 39,15', '42,6 42,13', '38,6 42,6', '45,10 45,11', '33,4 33,-1 49,-1 49,15', '30,6 30,-9 50,-9', '49,5 50,5', '54,5 56,5', '56,5 58,5', '56,3 56,7', '61,-2 61,3', '61,-2 68,-2', '61,1 64,1', '68,1 71,1', '71,0 71,8', '71,8 77,8', '61,7 61,8', '61,8 66,8', '71,3 79,3 79,-9 54,-9', '56,-9 56,-1',
    '54,5 54,24 56,24', '60,24 64,24', '68,24 70,24', '62,24 62,30 64,30', '68,30 70,30'],
  supplies: [P(14, 1), gnd(10, 11), P(6, 18), M(6, 22), P(21, 5), P(28, 5), gnd(37, 18), M(33, 25), P(42, 2), P(38, 2), gnd(42, 17), P(45, 6), M(49, 19), M(56, 11), M(61, 12), gnd(66, 12), P(61, -6), P(71, -4), M(71, 12), gnd(77, 12), P(72, 22), M(72, 26)],
  tags: [tag('CV', 8, 27, 'l', 'from the column'), tag('RAMP', 49, 1, 'r', 'ramp'), tag('SYNC', 70, 30, 'r', 'SYNC')],
});

/* ---- high-pass filters 5 to 8: what sets the frequency, and the filter: 32/01 ---- */
export const current = sheet({
  parts: named([
    pot('hRV105', 2, 15, 10e3, 'B', 'FILTER FREQUENCY', 'FREQUENCY. It gives a voltage from −12 to +12 V.', { note: 'The wiring sheet gives no value. 10 kΩ is our choice.' }), r('hR1', 7, 15, 47e3, 'h', 'From the knob.'), r('hR2', 10, 20, 150e3, 'v', 'A steady current that moves the whole range down.'),
    a('hA1', 16, 9, 'Adds the currents of the knob and the pins, as the amplifier behind an oscillator’s column does.'), r('hR3', 13, 3, 15e3, 'h', 'Turns the current into volts.'), set('hPR1', 18, 3, 10e3, 0.22, 'h', 'how many volts make an octave.'), c('hC4', 15, -1, 10e-9, 'h', 'Takes away what is too fast.'),
    r('hR4', 26, 9, 4700, 'h', 'With R5, it makes some volts into some millivolts.'), r('hR5', 30, 12, 100, 'v', 'See R4.'),
    q('2N2588', 'hT1', 34, 9, 'Half of a matched pair. Its current goes to both halves of the filter, and doubles for every 18 mV by which its base goes down.'), q('2N2588', 'hT2', 41, 9, 'The other half, whose current is held steady.', mx),
    a('hA2', 46, 2, 'Moves both emitters until T2 takes just the current that R9 and R10 draw off.', mx), r('hR8', 40, 2, 1000, 'h', 'Lets A2 push without upsetting the pair.'), c('hC5', 48, 7, 330e-12, 'h', 'Keeps A2 from ringing.'),
    r('hR9', 53, 16, 330e3, 'v', 'With R10, T2’s steady current.'), r('hR10', 53, 23, 330e3, 'v', 'See R9.'), c('hC1', 58, 22, 2.2e-6, 'v', 'Keeps hum from the supply out of the pitch.'),
    r('hR6', 33, 19, 27e3, 'v', 'With R7, it shares the current out evenly between the filter’s halves.'), r('hR7', 37, 19, 27e3, 'v', 'See R6.'),
  ]),
  wires: ['4,7 10,7', '10,-1 10,18', '10,8 13,8', '4,15 5,15', '9,15 10,15', '10,3 11,3', '15,3 16,3', '10,-1 13,-1', '17,-1 22,-1 22,9', '20,3 22,3', '19,9 24,9', '28,9 32,9', '30,9 30,10', '35,7 46,7', '37,7 37,2 38,2', '42,2 43,2', '35,11 35,16', '33,17 33,16 37,16 37,17', '49,1 53,1 53,14', '50,7 53,7', '40,11 40,13 53,13', '53,18 53,21', '53,20 58,20', '43,9 44,9', '49,3 50,3', '13,10 13,11'],
  supplies: [P(2, 13), M(2, 17), M(10, 22), gnd(13, 11), gnd(30, 14), gnd(44, 9), gnd(50, 3), M(53, 25), gnd(58, 24)],
  tags: [tag('COL F', 4, 7, 'l', 'voltage board'), tag('I5', 33, 21, 'd', 'to A5'), tag('I6', 37, 21, 'd', 'to A6')],
});
const FET = { idss: 4e-3, vp: -2.75, junction: true }, VPN = 'The sheet asks for ones that shut at 2.5 to 3 V. We took 2.75, and a typical current.';
export const highpass = sheet({
  parts: named([
    r('hR24', 4, 11, 10e3, 'v', 'The input’s load. With a pin’s 10 kΩ it halves the sound.'), r('hR11', 8, 8, 100e3, 'h', 'From the signal board.'),
    a('hA3', 20, 9, 'Takes what goes in, subtracts the low notes that come back through R14, and adds or subtracts some of the middle. What is left are the high notes.'),
    r('hR15', 20, 3, 27e3, 'h', 'Sets how much A3 amplifies.'), r('hR14', 20, -1, 27e3, 'h', 'Brings back the low notes.'), r('hR16', 19, 15, 1000, 'v', 'With R17, a hundredth of the middle notes comes back here and helps the filter to sing.'), r('hR17', 14, 17, 100e3, 'v', 'See R16.'),
    { id: 'hT3', t: 'J', pch: true, x: 10, y: 13, idss: 2e-3, vp: -1.2, junction: true, says: 'A field-effect transistor as a variable resistor. While it conducts, the middle notes come back through R29 and damp the filter. RESPONSE shuts it.', note: 'How many volts shut it isn’t on the sheet. For a 2N5461 it can be 1 to 7.5; we took 1.2.' },
    r('hR29', 11, 18, 15e3, 'v', 'See T3.'),
    pot('hRV113', -4, 18, 10e3, 'B', 'RESPONSE', 'RESPONSE. Up, its voltage shuts T3.', { note: 'The wiring sheet gives no value. 10 kΩ is our choice.' }), r('hR27', 1, 18, 1e6, 'h', 'From the knob.'), r('hR28', 1, 23, 1e6, 'h', 'Moves the knob’s range up.'), set('hPR2', 7, 26, 2.2e6, 0.06, 'v', 'where on the knob the filter begins to sing.', { note: 'We set it so that the filter begins in the middle of the knob.' }),
    r('hR18', 29, 9, 27e3, 'h', 'With R19, it makes the sound small enough for A5.'), r('hR19', 33, 12, 220, 'v', 'See R18.'),
    { id: 'hA5', t: 'G', x: 39, y: 10, ee: -12, says: 'An amplifier that gives a current instead of a voltage: a 3080. How much is set by the current into its top.' }, c('hC2', 44, 13, 330e-12, 'v', 'A5’s current fills it. The more current, the higher the notes it still follows.'),
    { id: 'hT4', t: 'J', x: 48, y: 10, ...FET, says: 'Passes the voltage of C2 on without drawing current from it.', note: VPN }, r('hR20', 49, 15, 10e3, 'v', 'Load of T4.'),
    r('hR21', 57, 9, 27e3, 'h', 'See R18: the second half is the same again.'), r('hR22', 61, 12, 220, 'v', 'See R21.'), { id: 'hA6', t: 'G', x: 67, y: 10, ee: -12, says: 'See A5.' }, c('hC3', 72, 13, 330e-12, 'v', 'See C2.'),
    { id: 'hT5', t: 'J', x: 76, y: 10, ...FET, says: 'See T4. Only the low notes are left here.', note: VPN }, r('hR23', 77, 15, 10e3, 'v', 'Load of T5.'),
    { id: 'high link', t: 'W', x: 25, y: 28, sw: 'link', when: ['high'], name: 'high-pass', says: 'A wire on the board, soldered in when it was made. EMS fitted this one.' }, { id: 'band link', t: 'W', x: 52, y: 28, sw: 'link', when: ['band'], name: 'band-pass', says: 'With a wire here instead, the filter would let only a middle band through.' }, { id: 'low link', t: 'W', x: 81, y: 28, sw: 'link', when: ['low'], name: 'low-pass', says: 'With a wire here instead, it would be a low-pass filter.' },
    a('hA4', 18, 32, 'Makes the sound four times as large.', { ...mx, up: true }), r('hR25', 18, 38, 10e3, 'h', 'With R26, how much A4 amplifies.'), r('hR26', 22, 41, 3300, 'v', 'See R25.'),
  ]),
  wires: ['2,8 6,8', '4,8 4,9', '10,8 17,8', '11,8 11,11', '15,8 15,-1 18,-1', '15,3 18,3', '22,3 24,3 24,9', '23,9 27,9', '17,10 17,12 19,12 19,13', '17,12 14,12 14,15', '14,19 14,22', '11,15 11,16', '11,20 11,22', '11,22 52,22', '-2,18 -1,18', '3,18 7,18', '8,13 7,13 7,24', '3,23 7,23', '25,9 25,26', '31,9 36,9', '33,9 33,10', '36,11 36,12', '39,8 39,6', '42,10 46,10', '44,10 44,11', '49,12 49,13', '49,12 52,12', '52,26 52,9 55,9', '59,9 64,9', '61,9 61,10', '64,11 64,12', '67,8 67,6', '70,10 74,10', '72,10 72,11', '77,12 77,13', '77,12 81,12', '22,-1 81,-1 81,26', '25,30 81,30', '25,30 25,31 21,31', '15,32 11,32', '13,32 13,38 16,38', '20,38 22,38 22,39', '22,38 22,33 21,33'],
  supplies: [gnd(4, 13), gnd(19, 17), P(-4, 16), M(-4, 20), P(-1, 23), gnd(7, 28), gnd(33, 14), gnd(36, 12), gnd(44, 15), P(49, 8), M(49, 17), gnd(61, 14), gnd(64, 12), gnd(72, 15), P(77, 8), M(77, 17), gnd(22, 43)],
  tags: [tag('SOUND', 2, 8, 'l', 'signal board'), tag('I5', 39, 6, 'u', 'from R6'), tag('I6', 67, 6, 'u', 'from R7'), tag('OUT', 11, 32, 'l', 'to its level')],
});

/* ---- the octave filter bank: two of its eight bands: 32/05 ---- */
const band = (y, n, [A, B], hz, [ch, r1, r2, r3, c1, c2], extra) => ({
  parts: [
    c(`C${n}1`, 15, y, ch, 'h', 'With the next one and two resistors, it stops notes below the band.'), c(`C${n}2`, 20, y, ch, 'h', `See C${n}1.`), r(`R${n}2`, 23, y + 3, r2, 'v', `See C${n}1.`), r(`R${n}1`, 20, y + 9, r1, 'h', `From A${A}’s output back. It makes the corner sharp, where two such filters in a row would be blunt.`),
    { ...a(`A${A}`, 29, y + 1, 'Repeats what is at its input.'), up: true },
    r(`R${n}3`, 39, y + 1, r3, 'h', 'With the next one and two capacitors, it stops notes above the band.'), r(`R${n}4`, 44, y + 1, r3, 'h', `See R${n}3.`), c(`C${n}4`, 47, y + 4, c2, 'v', `See R${n}3.`), c(`C${n}3`, 45, y + 10, c1, 'h', `From A${B}’s output back. It sharpens the upper corner.`),
    { ...a(`A${B}`, 52, y + 2, 'Repeats what is at its input.'), up: true },
    pot(`RV20${n + 1}`, 61, y + 4, 5e3, 'A', hz === 1000 ? '1 kHz' : `${hz} Hz`, `How much of the band around ${hz} Hz is heard.`), r(`R${hz === 500 ? 8 : 9}`, 66, y + 4, 10e3, 'h', 'From the knob to the mixing amplifier.', { note: extra }),
  ],
  wires: [`11,${y} 13,${y}`, `17,${y} 18,${y}`, `22,${y} 26,${y}`, `23,${y} 23,${y + 1}`, `17,${y} 17,${y + 9} 18,${y + 9}`, `22,${y + 9} 34,${y + 9} 34,${y + 1}`, `32,${y + 1} 37,${y + 1}`, `26,${y + 2} 26,${y + 9}`, `41,${y + 1} 42,${y + 1}`, `46,${y + 1} 49,${y + 1}`, `47,${y + 1} 47,${y + 2}`, `41,${y + 1} 41,${y + 10} 43,${y + 10}`, `47,${y + 10} 57,${y + 10} 57,${y + 2}`, `49,${y + 3} 49,${y + 10}`, `55,${y + 2} 61,${y + 2}`, `63,${y + 4} 64,${y + 4}`],
  supplies: [gnd(23, y + 5), gnd(47, y + 6), gnd(61, y + 6)],
});
const low = band(6, 4, [5, 13], 1000, [15e-9, 3300, 33e3, 10e3, 47e-9, 4.7e-9]), high = band(24, 3, [4, 12], 500, [47e-9, 2200, 22e3, 6800, 150e-9, 15e-9]);
export const bank = sheet({
  parts: named([
    r('fR76', 2, 9, 10e3, 'v', 'The input’s load.'), { ...a('fA17', 6, 7, 'Feeds all eight bands.'), up: true }, ...[...low.parts, ...high.parts].map(p => ({ ...p, id: `f${p.id}` })),
    a('fA19', 76, 11, 'Turns every other band upside down: 63, 250, 1,000 and 4,000 Hz.', { note: 'The print also joins this column of resistors to 0 V, at A18. That would silence these four bands, so we left the joint out. It looks like a remainder of an older issue.' }), r('fR79', 76, 5, 10e3, 'h', 'With the bands’ resistors, it sets that A19 amplifies by one.'), r('fR78', 84, 11, 10e3, 'h', 'From the four turned bands to the other four.'),
    a('fA18', 94, 29, 'Adds all eight.'), r('fR77', 94, 23, 10e3, 'h', 'See R79.'), c('fC75', 103, 29, 16e-6, 'h', 'Lets only sound out, and no steady voltage.'),
  ]),
  wires: [...low.wires, ...high.wires, '0,6 3,6', '2,6 2,7', '9,7 11,7', '11,6 11,24', '3,8 3,12 11,12', '68,10 73,10', '71,10 71,5 74,5', '78,5 81,5 81,11', '79,11 82,11', '86,11 88,11 88,28', '68,28 91,28', '88,23 92,23', '96,23 99,23 99,29', '97,29 101,29', '105,29 107,29', '73,12 73,13', '91,30 91,31'],
  supplies: [...low.supplies, ...high.supplies, gnd(2, 11), gnd(73, 13), gnd(91, 31)],
  tags: [tag('SOUND', 0, 6, 'l', 'signal board'), tag('OUT', 107, 29, 'r', 'signal board')],
});

/* ---- the integrator with four transistors: once as a slew limiter (32/12), once in the envelope (32/02) ---- */
const engine = (k, [q1, q2, q3, q4, q5], [a1, a2], cap, rc, pr, re) => ({
  parts: [
    q('2N4288', k + q1, 20, 12, `While the output rises too high, this one and ${q2} share the current. What it takes goes to 0 V and is lost.`), q('2N4288', k + q2, 28, 12, `The other of the pair. Its current goes into ${cap}, and the output falls.`, mx),
    q('2N5172', k + q3, 20, 22, `While the output has to rise, this one and ${q4} share the current. What it takes is lost.`), q('2N5172', k + q4, 28, 22, `The other of the pair. It draws its current out of ${cap}, and the output rises.`, mx),
    a(k + a1, 48, 18, `With ${cap}, an integrator: a steady current makes its output move at a steady speed.`, { up: true }), c(k + cap, 49, 12, 0.22e-6, 'h', 'Smaller: everything goes faster.'),
    { ...q('2N4288', k + q5, 38, 7, `Its base current makes up for what ${a1} draws, so that the output doesn’t creep.`), ...mx }, r(k + rc, 37, -1, 82e3, 'v', `Sets the current of ${q5}.`), trim(k + pr, 41, -3, 10e3, 0, 'stops the creeping.', { ...mx, note: 'The op-amps of our calculation draw no current, so there is nothing to make up for, and it is turned all the way down.' }),
    r(k + re, 34, 28, 4700, 'h', `Turns the volts of ${a2} into the current that the pairs share.`), a(k + a2, 42, 28, 'Compares the output with where it should go. Even a small difference drives it all the way to one side.', mx),
  ],
  wires: ['21,10 27,10', '21,24 27,24', '24,10 24,24', '24,24 24,28 32,28', '21,14 21,20', '21,17 20,17', '27,14 27,20', '27,19 45,19', '45,17 44,17', '42,19 42,7', '42,12 47,12', '40,7 42,7', '37,5 37,1', '37,-3 39,-3', '51,12 54,12 54,18', '51,18 58,18', '54,18 54,29', '36,28 39,28'],
  supplies: [gnd(20, 17), gnd(44, 17), gnd(37, 9), P(41, -5), gnd(41, -1)],
});
const S = engine('s', ['Q1', 'Q2', 'Q3', 'Q4', 'Q5'], ['A1', 'A2'], 'C1', 'R6', 'PR2', 'R7');
export const slew = sheet({
  parts: named([...S.parts,
    pot('sRV420', 4, 12, 10e3, 'B', 'SLEW RATE', 'SLEW RATE. Up: faster.', { note: 'The wiring sheet gives no value. 10 kΩ is our choice.' }), r('sR2', 10, 12, 33e3, 'h', 'From the knob.'), r('sR1', 14, 15, 390, 'v', 'What the currents of the knob and the pins flow into. Some millivolts here decide how the pairs share.'),
    trim('sPR1', 25, 3, 1000, 0.5, 'gives Q2 and Q3 the same few millivolts, so that up is as fast as down.', { turn: 'h' }), r('sR4', 25, -3, 18e3, 'v', 'The current for these.'), r('sR5', 32, 15, 390, 'v', 'See PR1.'), r('sR3', 16, 26, 390, 'v', 'See PR1.'),
    r('sR8', 58, 27, 10e3, 'h', 'From the voltage that comes in.'), r('sR9', 42, 34, 2.2e6, 'h', 'Lets A2 stop racing just before the goal, or the output would tremble there.'), r('sR10', 51, 29, 10e3, 'h', 'From the output.'), r('sR11', 48, 33, 2.2e6, 'v', 'Balances R9.'),
  ]),
  wires: [...S.wires, '6,12 8,12', '12,12 14,12', '14,12 18,12', '14,13 14,8', '17,12 17,35 31,35 31,22 30,22', '23,3 16,3 16,24', '16,22 18,22', '27,3 32,3 32,13', '30,12 32,12', '25,1 25,-1', '45,27 56,27', '60,27 62,27', '54,29 53,29', '49,29 45,29', '48,29 48,31', '38,28 38,34 40,34', '44,34 46,34 46,27'],
  supplies: [...S.supplies, P(4, 10), M(4, 14), gnd(14, 17), P(25, -5), gnd(32, 17), gnd(16, 28), gnd(48, 35)],
  tags: [tag('COL S', 14, 8, 'l', 'voltage board'), tag('IN', 62, 27, 'r', 'voltage in'), tag('OUT', 58, 18, 'r', 'voltage out')],
});
const E = engine('e', ['Q6', 'Q7', 'Q8', 'Q9', 'Q10'], ['A4', 'A5'], 'C3', 'R27', 'PR6', 'R28'), NO = { note: 'The wiring sheet gives no value. 10 kΩ is our choice.' };
export const slopes = sheet({
  parts: named([...E.parts,
    pot('eRV128', 4, 12, 10e3, 'B', 'DECAY', 'DECAY. Its voltage falls as the knob goes up, and a lower voltage is slower.', { ...NO, down: true }), r('eR19', 10, 12, 33e3, 'h', 'From the knob.'), r('eR20', 14, 15, 390, 'v', 'The currents of the knob and the pins flow into it.'),
    r('eR24', 7, 22, 33e3, 'h', 'With PR4, a steady current.'), set('ePR4', 12, 22, 10e3, 0.15, 'h', 'the longest attack.', { note: 'We set it so that the longest is EMS’s 20 s.' }), r('eR23', 16, 25, 390, 'v', 'See R24.'),
    pot('eRV126', 4, 35, 10e3, 'B', 'ATTACK', 'ATTACK. See DECAY.', { ...NO, down: true }), r('eR22', 10, 35, 33e3, 'h', 'From the knob.'), r('eR21', 14, 38, 390, 'v', 'See R20.'),
    r('eR25', 32, 1, 33e3, 'v', 'With PR5, a steady current.'), set('ePR5', 32, 7, 10e3, 0.15, 'v', 'the longest decay.', { note: 'We set it so that the longest is EMS’s 20 s.' }), r('eR26', 32, 15, 390, 'v', 'See R25.'),
    r('eR30', 58, 27, 10e3, 'h', 'Tells the output where to go: up or down, as the timers say.'), r('eR31', 49, 33, 6800, 'v', 'With R30, it sets how high the top is and how low the bottom.'), r('eR29', 42, 34, 2.2e6, 'h', 'See R9 of the slew limiter above.'),
  ]),
  wires: [...E.wires, '6,12 8,12', '12,12 14,12', '14,12 18,12', '14,13 14,8', '5,22 4,22', '9,22 10,22', '14,22 18,22', '16,22 16,23', '6,35 8,35', '12,35 31,35 31,22 30,22', '14,35 14,36', '21,35 21,39', '32,3 32,5', '32,9 32,13', '30,12 32,12', '45,27 56,27', '60,27 62,27', '54,29 45,29', '49,27 49,31', '38,28 38,37', '38,34 40,34', '44,34 46,34 46,27'],
  supplies: [...E.supplies, P(4, 10), M(4, 14), gnd(14, 17), P(4, 22), gnd(16, 27), P(4, 33), M(4, 37), gnd(14, 40), P(32, -1), gnd(32, 17), gnd(49, 35)],
  tags: [tag('COL DECAY', 14, 8, 'u', 'voltage board'), tag('COL ATTACK', 21, 39, 'd', 'voltage board'), tag('T2', 62, 27, 'r', 'from the timers'), tag('TRAP I', 58, 18, 'r', 'trapezoid I'), tag('PUSH I', 38, 37, 'd', 'to the timers')],
});

/* ---- what makes the two integrators take turns: 32/02 ---- */
const Z = { zener: 6.2, note: 'Its curve isn’t on the sheet. We took a typical 6.2 V zener diode’s.' }, clamp = 'With the one in line with it, it stops the voltage at some 6.9 V either way.';
const on = (id, x, y, turn, when, says) => ({ id, t: 'W', x, y, turn, sw: 'MODE', when, name: ' ', says });
export const timers = sheet({
  parts: named([
    r('eR15', 6, 3, 10e3, 'h', 'From trapezoid II.'), r('eR11', 6, 8, 22e3, 'h', 'From A2, which pushes the first integrator. While A2 pushes, this holds A3 back. So A3 turns over only when the slope has arrived.'), a('eA3', 16, 6, 'Turns over when the first slope has arrived, and sends the second on its way.'),
    r('eR16', 13, 15, 3900, 'v', 'With R17, it makes A3 stay where it is until it is pushed a good way.'), r('eR17', 18, 12, 22e3, 'h', 'See R16.'), r('eR18', 23, 6, 2200, 'h', 'From A3 to the two zener diodes.'), d('eD1', 32, 9, 'v', clamp, { ...Z, ...back }), d('eD2', 32, 13, 'v', clamp, Z),
    r('eR33', 6, 23, 10e3, 'h', 'From trapezoid I.'), r('eR32', 6, 28, 22e3, 'h', 'See R11.'), a('eA6', 16, 26, 'Turns over when the second slope has arrived.'), r('eR34', 13, 35, 3900, 'v', 'See R16.'), r('eR35', 18, 32, 47e3, 'h', 'See R16.'),
    r('eR55', 27, 22, 47e3, 'h', 'In MULTI CYCLE and FREE RUN, the end of every slope reaches A9, and the envelope goes round.'), on('m1', 34, 22, 'h', ['free', 'multi'], 'Closed in FREE RUN and MULTI CYCLE.'),
    r('eR36', 25, 26, 4700, 'h', 'In SINGLE CYCLE, only the end of the attack reaches A9.'), r('eR37', 28, 30, 1500, 'v', 'See R36.'), d('eD3', 32, 26, 'h', 'Lets only the end of the attack through, not that of the decay.', back), on('m2', 38, 26, 'h', ['single'], 'Closed in SINGLE CYCLE.'),
    r('eR53', 42, 31, 10e3, 'v', 'Keeps A9’s input at 0 V when nothing comes.'), a('eA9', 50, 25, 'Starts the first slope, up or down.'), r('eR50', 57, 25, 2200, 'h', 'From A9 to the two zener diodes.'), d('eD4', 65, 28, 'v', clamp, { ...Z, ...back }), d('eD5', 65, 32, 'v', clamp, Z), r('eR51', 53, 31, 22e3, 'h', 'See R16.'), r('eR52', 49, 36, 3900, 'v', 'See R16.'),
    r('eR42', 6, 51, 10e3, 'v', 'Keeps the key’s input at 0 V when nothing is pinned to it.'), c('eC6', 6, 56, 0.22e-6, 'v', 'For the sound that can start the envelope too. That circuit isn’t drawn.'), r('eR41', 2, 54, 47e3, 'h', 'See C6.'), r('eR40', -2, 57, 10e3, 'v', 'See C6.'),
    a('eA8', 16, 49, 'Its output drops when the key’s voltage comes or the button is pressed.'), r('eR43', 11, 41, 10e3, 'v', 'With R45, it sets the voltage that counts as a key.'), r('eR45', 11, 59, 680, 'v', 'See R43.', { note: 'The print says 68 kΩ. Then it would take 10 V at the key’s input to start anything, more than any source of the machine gives. With 680 Ω it takes 1 V.' }), r('eR46', 17, 43, 27e3, 'h', 'See R16.'),
    r('eR44', 15, 56, 6800, 'h', 'From the button.'), { id: 'button', t: 'W', x: 20, y: 59, sw: 'button', when: ['down'], by: 'FINGER', name: 'button', says: 'The button beside the knobs. It works in place of a key.' },
    c('eC5', 27, 44, 0.1e-6, 'h', 'In SINGLE CYCLE, only the moment of the press gets through.'), r('eR48', 32, 44, 3300, 'h', 'See C5.'), r('eR49', 36, 47, 1500, 'v', 'See C5.'), d('eD6', 40, 44, 'h', 'Lets the press through, not the release.', back), on('m3', 44, 44, 'v', ['single'], 'Closed in SINGLE CYCLE.'),
    r('eR47', 27, 52, 6800, 'h', 'In HOLD-ON, the key’s voltage holds A9 for as long as it is down.'), on('m4', 38, 52, 'h', ['hold'], 'Closed in HOLD-ON.'), d('eD9', 34, 57, 'h', 'In MULTI CYCLE, it stops the envelope until a key is down.'), on('m5', 40, 57, 'h', ['multi'], 'Closed in MULTI CYCLE.'),
  ]),
  wires: ['2,3 4,3', '2,8 4,8', '8,3 10,3 10,8 8,8', '10,5 13,5', '13,7 13,13', '13,12 16,12', '19,6 21,6', '25,6 35,6', '20,12 28,12 28,6', '32,6 32,7',
    '2,23 4,23', '2,28 4,28', '8,23 10,23 10,28 8,28', '10,25 13,25', '13,27 13,33', '13,32 16,32', '19,26 23,26', '20,32 21,32 21,26', '22,26 22,22 25,22', '29,22 32,22', '27,26 30,26', '28,26 28,28', '34,26 36,26', '36,22 42,22 42,29', '40,26 42,26', '42,24 47,24', '53,25 55,25', '59,25 68,25', '65,25 65,26', '47,26 47,57', '47,31 51,31', '55,31 61,31 61,25', '47,34 49,34',
    '2,48 13,48', '6,48 6,49', '6,53 6,54', '4,54 6,54', '0,54 -2,54 -2,55', '13,50 11,50', '11,43 11,57', '11,45 13,45 13,43 15,43', '19,43 22,43 22,49', '19,49 23,49', '11,56 13,56', '17,56 20,56 20,57', '23,49 23,44 25,44', '29,44 30,44', '34,44 38,44', '36,44 36,45', '42,44 42,42 44,42', '44,46 47,46', '23,49 23,52 25,52', '29,52 36,52', '40,52 47,52', '31,52 31,57 32,57', '36,57 38,57', '42,57 47,57'],
  supplies: [gnd(13, 17), gnd(32, 15), gnd(13, 37), gnd(28, 32), gnd(42, 33), gnd(65, 34), gnd(49, 38), gnd(6, 58), gnd(-2, 59), P(11, 39), gnd(11, 61), M(20, 61), gnd(36, 49)],
  tags: [tag('TRAP II', 2, 3, 'l', 'trapezoid II'), tag('PUSH II', 2, 8, 'l', 'A2'), tag('T2', 35, 6, 'r', 'to the slopes above'), tag('TRAP I', 2, 23, 'l', 'trapezoid I'), tag('PUSH I', 2, 28, 'l', 'A5'), tag('T1', 68, 25, 'r', 'to DELAY and ON'), tag('KEY', 2, 48, 'l', 'key voltage')],
});

/* ---- the amplifier that every level is: 32/15 ---- */
export const modulator = sheet({
  parts: named([
    trim('mPR1', 6, 12, 10e3, 0.4, 'how much of the sound goes in.'), r('mR5', 16, 10, 47e3, 'h', 'With PR2, the way that turns the sound upside down.'), set('mPR2', 21, 10, 100e3, 0.5, 'h', 'set so that nothing is left when Q1 is shut.'), r('mR13', 16, 14, 10e3, 'h', 'With R14, the way that doesn’t turn it.'), r('mR14', 20, 17, 470, 'v', 'See R13.'),
    r('mR10', 33, 2, 6800, 'v', 'Load of the left transistor.'), r('mR11', 39, 2, 6800, 'v', 'Load of the right one.'),
    q('CA3046', 'mA1a', 32, 10, 'With its twin, the input of an amplifier. One of five transistors on a chip.', { name: 'A1' }), q('CA3046', 'mA1b', 40, 10, 'See the other.', { ...mx, name: 'A1' }), r('mR12', 36, 16, 2200, 'v', 'The pair’s current.'),
    q('2N4288', 'mQ2', 28, 5, 'Keeps the left transistor’s current steady, whatever the supply does.', mx), c('mC3', 22, 4, 330e-12, 'v', 'Keeps that loop from ringing.'), q('2N4288', 'mQ3', 46, 4, 'The amplifier’s output.'), c('mC2', 52, 1, 330e-12, 'v', 'Keeps the amplifier from ringing.'),
    r('mR16', 51, 7, 100, 'h', 'Protects Q3.'), r('mR17', 56, 10, 2200, 'v', 'Load of Q3.'), r('mR9', 41, 25, 4700, 'h', 'Back from the output. With what Q1 lets through to 0 V, it sets how much is amplified.'),
    q('2N4288', 'mQ1', 27, 28, 'The heart. Its emitter resists less the more current flows, and that brings the two ways out of balance. Twice the current is twice the sound, 6 dB.'),
    r('mR3', 12, 31, 30e3, 'v', 'With R4 and R18, a little of the sound on Q1’s current, which straightens what Q1 bends.'), r('mR4', 12, 38, 470, 'v', 'See R3.'), r('mR18', 40, 47, 120e3, 'h', 'See R3.'),
    q('CA3046', 'mA1c', 17, 35, 'Takes the rest of R6’s current.', { name: 'A1' }), q('CA3046', 'mA1d', 24, 35, 'Gives Q1 its base current. Every 18 mV more at its base double it.', { ...mx, name: 'A1' }), r('mR6', 20, 41, 3900, 'v', 'The most current that Q1’s base can get.'),
    r('mR7', 30, 38, 470, 'v', 'The currents of the knob and the pins flow into it.'), c('mC1', 34, 38, 10e-6, 'v', 'Takes the scratching off the knobs, and the edge off fast voltages.'), set('mPR4', 38, 38, 220e3, 0.27, 'v', 'how loud the middle of the knob is.', { note: 'The sheet gives no value. We took 220 kΩ, set so that the sound comes out as loud as it goes in at 5 on the knob.' }),
    r('mR1', 46, 35, 56e3, 'h', 'From the level knob: 2.5 dB for a volt, says EMS.'), r('mR2', 46, 41, 10e3, 'h', 'From the voltage board: 14 dB for a volt.'), pot('mRV306', 54, 35, 10e3, 'B', 'LEVEL', 'A LEVEL knob. No sound goes through it, only a voltage.', { ...mx, ...NO }),
    r('mR15', 47, 20, 1e6, 'h', 'From the trimmer.'), trim('mPR3', 53, 20, 100e3, 0.5, 'the output’s rest at 0 V.', mx),
  ]),
  wires: ['2,10 6,10', '8,12 12,12', '12,10 12,29', '12,10 14,10', '18,10 19,10', '23,10 30,10', '12,14 14,14', '18,14 22,14 22,20 45,20', '20,14 20,15', '43,20 43,10 42,10', '33,4 33,8', '39,4 39,8', '30,5 33,5', '27,7 25,7 25,13 33,13 33,12', '22,6 25,6 25,7', '22,2 22,0 31,0 31,5', '33,12 39,12', '36,12 36,14', '39,5 43,5 43,4 44,4', '43,4 43,-1 52,-1', '47,6 47,7 49,7', '52,3 48,3 48,7', '53,7 62,7', '56,7 56,8', '60,7 60,47 42,47', '60,25 43,25', '39,25 28,25', '28,10 28,26', '12,33 12,36', '12,35 15,35', '12,35 8,35 8,47 38,47', '18,33 19,33', '23,33 23,28 25,28', '18,37 23,37', '20,37 20,39', '26,35 44,35', '30,35 30,36', '34,35 34,36', '38,35 38,36', '43,35 43,41 44,41', '48,41 50,41', '48,35 52,35', '49,20 51,20'],
  supplies: [gnd(6, 14), gnd(20, 19), P(33, 0), P(39, 0), P(27, 3), P(47, 2), M(36, 18), M(56, 12), gnd(28, 30), gnd(12, 40), gnd(19, 33), M(20, 43), gnd(30, 40), gnd(34, 40), M(38, 40), P(54, 33), M(54, 37), P(53, 18), M(53, 22)],
  tags: [tag('SOUND', 2, 10, 'l', 'sound in'), tag('COL L', 50, 41, 'r', 'voltage board'), tag('OUT', 62, 7, 'r', 'signal board')],
});

/* ---- random voltages: 32/08 ---- */
const UJT = { eta: 0.77, rbb: 7000, gain: 30, bulk: 9.4, sat: 30 }, UN = 'A unijunction transistor: it starts to conduct once its emitter has climbed about three quarters of the way from one end of its bar to the other, and stops when the current dies down.', UNOTE = 'Units differ. By the makers’ data sheet it conducts from 70 to 85 % of the way; we took 77.';
export const clock = sheet({
  parts: named([
    pot('wRV359', 2, 12, 10e3, 'B', 'MEAN TIME', 'MEAN, the time between two choices. Up: shorter.', {}), r('wR20', 8, 12, 27e3, 'h', 'From the knob.'), pot('wRV360', 2, 23, 10e3, 'B', 'VARIANCE', 'VARIANCE: how much a random voltage has to say in the time.'), r('wR17', 8, 23, 10e3, 'h', 'From the variance knob.'),
    trim('wPR2', 6, 3, 100e3, 0.5, 'the middle of the range.'), r('wR18', 11, 3, 10e3, 'h', 'From the trimmer.'), r('wR19', 15, 16, 330, 'v', 'What the currents flow into. Some millivolts here decide how Q11 and Q12 share.'),
    q('2N4288', 'wQ11', 20, 12, 'Takes what Q12 doesn’t. The higher its base, the less it takes.'), q('2N4288', 'wQ12', 27, 12, 'Its current fills C4.', mx), r('wR22', 24, 5, 22e3, 'v', 'The current that the two share.'), r('wR21', 21, 18, 12e3, 'v', 'Keeps Q11 cool.'),
    c('wC4', 26, 20, 1e-6, 'v', 'The steady current of Q12 fills it, until Q13 empties it at a stroke.'), { id: 'wQ13', t: 'U', x: 32, y: 17, ...UJT, says: UN, note: UNOTE }, set('wPR3', 33, 22, 100, 0.6, 'v', 'how long the stroke lasts.'),
    r('wR23', 38, 20, 1200, 'h', 'From the stroke to Q14.'), q('2N5172', 'wQ14', 44, 20, 'Conducts during the stroke.'), r('wR24', 45, 13, 22e3, 'v', 'Load of Q14.'), q('2N5172', 'wQ15', 50, 17, 'Conducts all the time but during the stroke, and holds the wheels still.'), r('wR25', 51, 8, 18e3, 'v', 'Load of Q15.'),
    r('wR26', 56, 12, 10e3, 'h', 'To the key output.'), r('wR27', 60, 8, 22e3, 'v', 'With R28, it puts the key’s voltage in place.'), r('wR28', 60, 16, 4700, 'v', 'See R27.'), q('2N5172', 'wQ16', 65, 12, 'Follower for the key voltage.'), r('wR29', 66, 7, 470, 'v', 'Protects Q16.'), r('wR30', 66, 17, 2700, 'v', 'Load of Q16.'),
  ]),
  wires: ['4,12 6,12', '10,12 13,12', '13,12 18,12', '4,23 6,23', '10,23 13,23 13,3', '8,3 9,3', '15,12 15,14', '21,10 21,8 26,8 26,10', '24,7 24,8', '21,14 21,16', '26,14 26,18', '26,17 30,17', '29,12 31,12', '33,15 33,13', '33,19 33,20', '33,20 36,20', '40,20 42,20', '45,15 45,18', '45,17 48,17', '51,10 51,15', '51,12 54,12', '58,12 60,12', '60,12 63,12', '60,10 60,14', '66,9 66,10', '66,14 66,15', '66,14 69,14', '51,14 54,14 54,20 57,20'],
  supplies: [P(2, 10), M(2, 14), gnd(2, 25), P(6, 1), M(6, 5), gnd(15, 18), P(24, 3), M(21, 20), M(26, 22), gnd(31, 12), gnd(33, 13), M(33, 24), P(45, 11), M(45, 22), P(51, 6), M(51, 19), P(60, 6), gnd(60, 18), P(66, 5), M(66, 19)],
  tags: [tag('CHANCE', 2, 21, 'u', 'a random voltage'), tag('HOLD', 57, 20, 'r', 'to the wheels'), tag('KEY', 69, 14, 'r', 'key')],
});
export const wheel = sheet({
  parts: named([
    c('wC2', 4, 10, 10e-6, 'h', 'From the noise.'), r('wR5', 8, 14, 4700, 'v', 'Keeps the input around 0 V.'), q('2N5172', 'wQ4', 12, 10, 'With Q5 a switch: above 0 V it is over to one side, below to the other.'), q('2N5172', 'wQ5', 19, 10, 'See Q4.', mx), r('wR6', 16, 16, 8200, 'v', 'The current of both.'), r('wR7', 18, 3, 1500, 'v', 'Tells Q6 which of the two conducts.'),
    r('wR8', 22, 14, 4700, 'v', 'See R9.'), r('wR9', 26, 10, 220e3, 'h', 'With R8, it helps the switch over once it moves.'), q('2N4288', 'wQ6', 29, 4, 'Gives +12 V while the noise is above 0 V.', fast), d('wD1', 35, 14, 'v', 'Stops it at −0.6 V the other way.', back), r('wR11', 30, 15, 8200, 'v', 'Pulls it down.'),
    r('wR56', 41, 8, 3300, 'h', 'Pushes the wheel, a little at every burst of the noise.'), r('wR55', 47, 3, 2200, 'v', 'With D7, it draws the push away when Q15 conducts.'), d('wD7', 47, -2, 'v', 'See R55.', back), d('wD9', 46, 15, 'v', 'Stops that at −0.6 V.', back),
    q('2N4288', 'wQ30', 50, 12, 'Lets the push through to C12, and nothing back.', {}), c('wC12', 51, 23, 100e-9, 'v', 'Its voltage is the place of the wheel. It climbs, and Q29 lets it fall back: round and round.'), { id: 'wQ29', t: 'U', x: 56, y: 19, ...UJT, says: UN, note: UNOTE },
    { id: 'wQ28', t: 'J', x: 64, y: 16, idss: 3e-3, vp: -1.8, junction: true, says: 'Reads the voltage without drawing current, so that it can rest there for seconds.', note: 'The sheet says only 2N5457. We took typical values.' }, r('wR54', 65, 22, 4700, 'v', 'Load of Q28.'), trim('wPR5', 71, 14, 100e3, 0.3825, 'puts the middle at 0 V.'),
    q('2N5172', 'wQ27', 77, 14, 'Follower. It also lifts the top of Q28 along with its bottom.'), r('wR53', 78, 7, 470, 'v', 'Protects Q27.'), r('wR52', 78, 20, 4700, 'v', 'Load of Q27.'), pot('wRV361', 84, 18, 10e3, 'B', 'RANGE', 'VOLTAGE 1, how far it goes to either side.', NO),
  ]),
  wires: ['0,10 2,10', '6,10 10,10', '8,10 8,12', '13,12 18,12', '16,12 16,14', '13,8 13,6', '18,5 18,8', '18,5 20,5 20,4 27,4', '21,10 24,10', '22,10 22,12', '28,10 30,10', '30,6 30,13', '30,8 39,8', '35,8 35,12', '43,8 51,8 51,10', '47,5 47,8', '47,0 47,1', '46,8 46,13', '47,-4 47,-5 52,-5', '48,12 47,12 47,14 48,14', '51,14 51,21', '51,19 54,19', '57,17 57,16', '57,21 57,23', '51,15 60,15 60,16 62,16', '65,18 65,20', '65,19 71,19 71,16', '73,14 75,14', '65,14 65,11 74,11 74,16 84,16', '78,9 78,12', '78,16 78,18', '86,18 88,18'],
  supplies: [gnd(8, 16), P(13, 6), M(16, 18), P(18, 1), gnd(22, 16), P(30, 2), gnd(35, 16), M(30, 17), gnd(46, 17), gnd(48, 14), M(51, 25), gnd(57, 16), M(57, 23), M(65, 24), P(71, 12), P(78, 5), M(78, 22), gnd(84, 20)],
  tags: [tag('NOISE', 0, 10, 'l', 'noise'), tag('HOLD', 52, -5, 'r', 'from Q15'), tag('OUT', 88, 18, 'r', 'to its amplifier')],
});

/* ---- an envelope follower: 32/10, with the knob that can turn it over: 32/16 ---- */
export const follower = sheet({
  parts: named([
    c('vC1', 4, 10, 1e-6, 'h', 'Lets only sound in.'), r('vR1', 9, 10, 10e3, 'h', 'Turns the sound into a current.'), a('vA1', 20, 11, 'Drives that current through one pair of diodes or the other.'), r('vR2', 15, 21, 4700, 'h', 'With R3 and C2, it keeps the output’s middle at 0 V.'), r('vR3', 24, 21, 4700, 'h', 'See R2.'), c('vC2', 19, 25, 32e-6, 'v', 'See R2.'),
    d('vD1', 19, 2, 'h', 'For the upper halves of the sound. A diode’s voltage goes up by equal steps as the current goes up by equal ratios: a logarithm.'), d('vD2', 27, 6, 'v', 'Passes them on to A1.'), d('vD4', 19, 16, 'h', 'For the lower halves. See D1.', { ...back }), d('vD3', 27, 14, 'v', 'See D2.', {}),
    r('vR5', 31, 5, 1000, 'v', 'Load of the upper wire.'), r('vR4', 31, 19, 1000, 'v', 'Load of the lower wire.'), r('vR6', 36, 2, 3900, 'h', 'With C3, it smooths away the sound itself.'), r('vR7', 36, 16, 3900, 'h', 'See R6.'), c('vC3', 40, 9, 1e-6, 'v', 'See R6.'), r('vR8', 44, 2, 3900, 'h', 'To the second amplifier.'), r('vR9', 44, 16, 3900, 'h', 'See R8.'),
    a('vA2', 56, 11, 'Amplifies the difference between the two wires, and smooths it again.'), r('vR11', 56, 2, 220e3, 'h', 'With R6 and R8, how much A2 amplifies.'), c('vC4', 56, -2, 22e-9, 'h', 'Smooths.'), r('vR12', 51, 20, 220e3, 'v', 'See R11.'), c('vC5', 56, 20, 22e-9, 'v', 'See C4.'), r('vR10', 44, -5, 100e3, 'h', 'From the trimmer.'), trim('vPR1', 37, -5, 10e3, 0.484, 'the output’s place.', { note: 'We set it so that a sine of 1 V gives 0 V.' }),
    pot('vRV407', 66, 17, 10e3, 'B', 'FOLLOWER RANGE', 'RANGE. In the middle nothing comes out. To the right the voltage goes up with the sound, to the left down.', NO), r('zR1', 69, 11, 4700, 'h', 'Brings the voltage to the turning side.'), a('zA1', 79, 12, 'Takes twice what the knob gives and subtracts the whole.'), r('zR7', 78, 6, 4700, 'h', 'With R1, it makes the turned side count once.'),
  ]),
  wires: ['0,10 2,10', '6,10 7,10', '11,10 17,10', '13,10 13,2 17,2', '21,2 34,2', '27,2 27,4', '27,8 27,11', '27,11 27,12', '23,11 29,11 29,21 26,21', '13,10 13,21', '13,16 17,16', '21,16 34,16', '17,21 22,21', '19,21 19,23', '17,12 17,13', '31,2 31,3', '31,16 31,17', '38,2 42,2', '40,2 40,7', '38,16 42,16', '40,16 40,11', '46,2 49,2', '49,2 54,2', '49,-5 49,10', '49,10 53,10', '46,16 51,16', '53,12 51,12 51,18', '51,18 56,18', '58,2 61,2 61,11', '49,-2 54,-2', '58,-2 61,-2 61,2', '59,11 67,11', '66,11 66,15', '46,-5 49,-5', '39,-5 42,-5', '71,11 76,11', '73,11 73,6 76,6', '80,6 84,6 84,12', '82,12 87,12', '68,17 74,17 74,13 76,13'],
  supplies: [gnd(17, 13), gnd(19, 27), gnd(31, 7), gnd(31, 21), gnd(51, 22), gnd(56, 22), P(37, -7), gnd(37, -3), gnd(66, 19)],
  tags: [tag('SOUND', 0, 10, 'l', 'signal board'), tag('OUT', 87, 12, 'r', 'voltage board')],
});
