// The drawings of the lessons on volts. As in the articles, each is its own netlist.
import { sheet } from '../../engine/sheet.js';
import { chain } from './chain.js';
const r = (id, x, y, v, turn, more) => ({ id, t: 'R', x, y, v, turn, ...more }), c = (id, x, y, v, turn, more) => ({ id, t: 'C', x, y, v, turn, ...more }), at = (net, x, y) => ({ net, x, y }), tag = (tag, x, y, side, text = tag) => ({ tag, x, y, side, text });

/* ---- lesson 4 ---- */
export const two = sheet({ parts: [r('R1', 10, 4, 10e3), r('R2', 10, 10, 10e3)], wires: ['10,6 10,8', '10,7 14,7'], supplies: [at('+9', 10, 2), at('gnd', 10, 12)], tags: [tag('middle', 14, 7, 'r')] });
const knob = { id: 'P1', t: 'P', x: 10, y: 7, v: 10e3, at: 0.5, label: 'knob' };
export const turned = sheet({ parts: [knob], wires: ['10,2 10,5', '10,9 10,12', '12,7 14,7'], supplies: [at('+9', 10, 2), at('gnd', 10, 12)], tags: [tag('middle', 14, 7, 'r')] });
export const loaded = sheet({ parts: [knob, r('R3', 15, 10, 10e3, 'v', { label: 'load' })], wires: ['10,2 10,5', '10,9 10,12', '12,7 15,7 15,8', '15,7 18,7'], supplies: [at('+9', 10, 2), at('gnd', 10, 12), at('gnd', 15, 12)], tags: [tag('middle', 18, 7, 'r')] });
export const volume = sheet({ parts: [knob], wires: ['6,3 10,3 10,5', '12,7 15,7'], supplies: [at('gnd', 10, 9)], tags: [tag('in', 6, 3, 'l', 'tone'), tag('out', 15, 7, 'r', 'out')] });
/** One circuit, three drawings. */
export const wired = sheet({ parts: [r('R1', 4, 5, 10e3), r('R2', 4, 11, 10e3), r('R3', 10, 11, 10e3)], wires: ['7,12 7,2 4,2 4,3', '4,7 4,9', '4,8 10,8 10,9', '4,13 4,15', '4,14 10,14 10,13'], supplies: [at('+9', 7, 12), at('gnd', 4, 15)] });
export const marked = sheet({ parts: [r('R1', 4, 5, 10e3), r('R2', 4, 11, 10e3), r('R3', 10, 11, 10e3)], wires: ['4,1 4,3', '4,7 4,9', '4,8 10,8 10,9', '4,13 4,15', '10,13 10,15'], supplies: [at('+9', 4, 1), at('gnd', 4, 15), at('gnd', 10, 15)] });
export const named = sheet({ parts: [r('R1', 4, 5, 10e3), r('R2', 4, 11, 10e3), r('R3', 12, 11, 10e3)], wires: ['4,1 4,3', '4,7 4,9', '4,8 6,8', '12,7 12,9', '4,13 4,15', '12,13 12,15'], supplies: [at('+9', 4, 1), at('gnd', 4, 15), at('gnd', 12, 15)], tags: [tag('M', 6, 8, 'r', 'middle'), tag('M', 12, 7, 'u', 'middle')] });
/** Six switches and equal resistors: b1 counts least, b6 most. */
const X = [6, 12, 18, 24, 30, 36];
export const ladder = sheet({
  parts: [r('R0', 1, 8, 200e3), ...X.map((x, i) => r(`R${i + 1}`, x, 8, 200e3)), ...X.slice(1).map((x, i) => r(`R${i + 7}`, x - 3, 4, 100e3, 'h'))],
  wires: ['1,6 1,4 6,4', ...X.map(x => `${x},4 ${x},6`), ...X.slice(1).flatMap(x => [`${x - 6},4 ${x - 5},4`, `${x - 1},4 ${x},4`]), '36,4 39,4'], supplies: [at('gnd', 1, 10)], tags: [...X.map((x, i) => tag(`b${i + 1}`, x, 10, 'd', `switch ${i + 1}`)), tag('out', 39, 4, 'r', 'pitch')],
});

/* ---- lesson 5 ---- */
const ways = [{ id: 'W1', name: '', t: 'W', x: 4, y: 4, sw: 'key', when: ['up'], label: 'up' }, { id: 'W2', name: '', t: 'W', x: 4, y: 10, sw: 'key', when: ['down'], label: 'down' }], round = ['4,6 4,8', '4,7 8,7', '12,7 14,7 14,9', '14,7 18,7'], ends = { supplies: [at('+5', 4, 2), at('gnd', 4, 12), at('gnd', 14, 13)], tags: [tag('c', 18, 7, 'r', 'curve')] };
export const fill = sheet({ parts: [...ways, r('R1', 10, 7, 100e3, 'h'), c('C1', 14, 11, 2.2e-6)], wires: round, ...ends });
export const edge = sheet({ parts: [...ways, c('C1', 10, 7, 2.2e-6, 'h'), r('R1', 14, 11, 100e3)], wires: round, ...ends });
export const between = sheet({ parts: [c('C1', 8, 4, 0.1e-6, 'h'), r('R1', 12, 8, 100e3)], wires: ['4,4 6,4', '10,4 15,4', '12,4 12,6'], supplies: [at('gnd', 12, 10)], tags: [tag('in', 4, 4, 'l', 'before'), tag('out', 15, 4, 'r', 'after')] });
export const direct = sheet({ parts: [r('R1', 12, 8, 100e3)], wires: ['4,4 15,4', '12,4 12,6'], supplies: [at('gnd', 12, 10)], tags: [tag('in', 4, 4, 'l', 'before'), tag('out', 15, 4, 'r', 'after')] });
const supply = store => sheet({
  parts: [r('R1', 7, 2, 100, 'h', { label: 'in the battery' }), r('R2', 12, 6, 1000, 'v', { label: 'oscillator' }), ...(store ? [c('C1', 17, 6, 4.7e-3)] : []), { id: 'W1', name: '', t: 'W', x: 22, y: 5, sw: 'gulp', when: [true] }, r('R3', 22, 9, 47, 'v', { label: 'drum' })],
  wires: ['3,2 5,2', '9,2 22,2 22,3', '12,2 12,4', ...(store ? ['17,2 17,4'] : [])], supplies: [at('+9', 3, 2), at('gnd', 12, 8), at('gnd', 22, 11), ...(store ? [at('gnd', 17, 8)] : [])], tags: [tag('s', 14, 2, 'u', 'supply')],
});
export const bare = supply(false);
export const stored = supply(true);

/* ---- lesson 6: the TR-808's inverters, as its article has them ---- */
export const oscillator = sheet({
  parts: [{ id: 'I1', t: 'I', x: 14, y: 4, high: 5, up: 2.7, down: 2.1, label: 'inverter' }, r('R1', 12, 0, 100e3, 'h'), c('C1', 8, 8, 10e-6)],
  wires: ['6,4 8,4', '8,4 12,4', '8,4 8,6', '8,4 8,0 10,0', '14,0 18,0 18,4', '16,4 20,4'], supplies: [at('gnd', 8, 10)], tags: [tag('c', 6, 4, 'l', 'curve'), tag('o', 20, 4, 'r', 'sound')],
});

/* ---- lesson 7: one triangle, wired in different ways. Its supplies are +15 and -15 V, and it stops a little short of them ---- */
const up = { up: true }, amp = (x, y, more) => ({ id: 'U1', name: 'op-amp', t: 'A', x, y, rails: true, gbw: 3e6, ...more }), out = tag('out', 23, 6, 'r'), tone = y => tag('in', 4, y, 'l', 'tone');
const mark = { id: 'P1', t: 'P', x: 6, y: 11, v: 10e3, at: 0.3, knob: 'mark' }, marking = ['8,11 9,11 9,7 11,7', '4,5 11,5'], held = { supplies: [at('+5', 6, 9), at('gnd', 6, 13)], tags: [tone(5), out] };
export const compare = sheet({ parts: [amp(14, 6, up), mark], wires: [...marking, '17,6 23,6'], ...held });
export const pull = sheet({ parts: [{ id: 'U1', name: 'comparator', t: 'K', x: 14, y: 6, up: true }, mark, r('R3', 20, 3, 10e3)], wires: [...marking, '17,6 23,6', '20,5 20,6'], supplies: [...held.supplies, at('+15', 20, 1)], tags: held.tags });
// In `marks` the op-amp is a slow one, some 0.04 ms from end to end: a faster one would turn over within a single step of the calculation, and that can't be followed.
const back = v => [r('R1', 14, 10, 100e3, 'h'), r('R2', 9, 13, v)], loop = ['11,7 9,7 9,10 12,10', '9,10 9,11', '16,10 19,10 19,6', '17,6 23,6', '4,5 11,5'], low = [at('gnd', 9, 15)];
export const marks = sheet({ parts: [amp(14, 6, { gbw: 120e3 }), ...back(10e3)], wires: loop, supplies: low, tags: [tone(5), out] });
export const copy = sheet({ parts: [amp(14, 6, up)], wires: ['11,7 9,7 9,10 19,10 19,6', '17,6 23,6', '4,5 11,5'], tags: [tone(5), out] });
export const amplify = sheet({ parts: [amp(14, 6, up), ...back(33e3)], wires: loop, supplies: low, tags: [tone(5), out] });
const load = (x, y) => r('R3', x, y, 10e3, 'v', { label: 'load' });
export const cured = sheet({ parts: [knob, amp(18, 8, up), load(25, 11)], wires: ['10,2 10,5', '10,9 10,13', '12,7 15,7', '15,9 13,9 13,12 22,12 22,8', '21,8 25,8 25,9', '25,8 28,8'], supplies: [at('+9', 10, 2), at('gnd', 10, 13), at('gnd', 25, 13)], tags: [tag('out', 28, 8, 'r', 'load')] });
export const mixer = sheet({
  parts: [r('R1', 7, 4, 100e3, 'h'), r('R2', 7, 8, 100e3, 'h'), r('R3', 7, 12, 100e3, 'h'), r('R4', 17, 4, 100e3, 'h'), amp(17, 9)],
  wires: ['3,4 5,4', '3,8 5,8', '3,12 5,12', '9,4 15,4', '11,4 11,8', '11,8 11,12', '9,8 14,8', '9,12 11,12', '19,4 22,4 22,9', '20,9 26,9', '14,10 14,12'], supplies: [at('gnd', 14, 12)], tags: [tag('a', 3, 4, 'l', 'A'), tag('b', 3, 8, 'l', 'C♯'), tag('c', 3, 12, 'l', 'E'), tag('out', 26, 9, 'r')],
});

/* ---- lesson 8 ---- */
export const one = chain(1, false, true), swapped = chain(1, true, true), four = chain(4, false, true), loading = chain(4, false, false), fourHigh = chain(4, true, true);
export const average = sheet({ parts: [r('R1', 9, 5, 100e3, 'h'), c('C1', 14, 9, 1e-6)], wires: ['4,5 7,5', '11,5 18,5', '14,5 14,7'], supplies: [at('gnd', 14, 11)], tags: [tag('in', 4, 5, 'l', 'pulses'), tag('out', 18, 5, 'r', 'level')] });
