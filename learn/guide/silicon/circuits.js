// The drawings of the lessons on transistors. As in the articles, each is its own netlist.
import { sheet } from '../../engine/sheet.js';
const r = (id, x, y, v, turn, more) => ({ id, t: 'R', x, y, v, turn, ...more }), c = (id, x, y, v, turn, more) => ({ id, t: 'C', x, y, v, turn, ...more }), q = (id, x, y, more) => ({ id, t: 'Q', x, y, ...more }), at = (net, x, y) => ({ net, x, y }), tag = (tag, x, y, side, text = tag) => ({ tag, x, y, side, text });
const lamp = (x, y) => r('L1', x, y, 100, 'v', { name: 'lamp' });

/* ---- lesson 10 ---- */
export const npn = sheet({ parts: [r('R1', 7, 10, 10e3, 'h'), q('Q1', 13, 10), lamp(14, 5)], wires: ['3,10 5,10', '9,10 11,10', '14,7 14,8'], supplies: [at('+9', 14, 3), at('gnd', 14, 12)], tags: [tag('push', 3, 10, 'l', 'control')] });
export const pnp = sheet({ parts: [r('R1', 7, 5, 10e3, 'h'), q('Q1', 13, 5, { pnp: true }), lamp(14, 10)], wires: ['3,5 5,5', '9,5 11,5', '14,7 14,8'], supplies: [at('+9', 14, 3), at('gnd', 14, 12)], tags: [tag('push', 3, 5, 'l', 'control')] });
/** Two switches for a tone: one in its way, one that leads it to ground. */
export const inway = sheet({ parts: [{ id: 'S1', name: '4066', t: 'S', x: 10, y: 5 }, r('R1', 16, 8, 100e3)], wires: ['4,5 8,5', '12,5 20,5', '16,5 16,6', '10,7 10,11'], supplies: [at('gnd', 16, 10)], tags: [tag('in', 4, 5, 'l', 'tone'), tag('gate', 10, 11, 'd'), tag('out', 20, 5, 'r')] });
export const toground = sheet({ parts: [r('R1', 8, 5, 10e3, 'h'), r('R2', 9, 9, 10e3, 'h'), q('Q1', 15, 9)], wires: ['4,5 6,5', '10,5 20,5', '16,5 16,7', '11,9 13,9', '4,9 7,9'], supplies: [at('gnd', 16, 11)], tags: [tag('in', 4, 5, 'l', 'tone'), tag('gate', 4, 9, 'l'), tag('out', 20, 5, 'r')] });
/** A push that may stay. `to`: where the way back leads, 'none', 'Q1' or 'Q2'. */
const finger = (id, x, y) => ({ id, t: 'W', x, y, sw: id, when: [true] });
const held = to => sheet({
  parts: [{ ...finger('W1', 4, 9), label: 'touch' }, r('R1', 4, 13, 47e3), q('Q1', 11, 16), r('R2', 15, 9, 10e3, 'h'), q('Q2', 21, 9, { pnp: true }), lamp(22, 16), { ...finger('W2', 7, 19), label: 'off' }, ...to === 'none' ? [] : [r('R3', to === 'Q1' ? 15 : 18, to === 'Q1' ? 22 : 12, 10e3, to === 'Q1' ? 'h' : 'v')]],
  wires: ['4,15 4,16 9,16', '7,16 7,17', '12,14 12,9 13,9', '17,9 19,9', '22,11 22,14', ...to === 'Q1' ? ['22,13 25,13 25,22 17,22', '13,22 2,22 2,16 4,16'] : to === 'Q2' ? ['18,9 18,10', '18,14 22,14'] : []],
  supplies: [at('+9', 4, 7), at('gnd', 12, 18), at('+9', 22, 7), at('gnd', 22, 18), at('gnd', 7, 21)], tags: [],
});
export const loose = held('none');
export const around = held('Q1');
export const wrong = held('Q2');

/* ---- lesson 11 ---- */
export const stage = sheet({
  parts: [c('C1', 6, 9, 1e-6, 'h'), r('R1', 10, 5, 100e3), r('R2', 10, 13, 10e3), q('Q1', 15, 9), r('R3', 16, 5, 4700), r('R4', 16, 13, 470)],
  wires: ['3,9 4,9', '8,9 10,9', '10,9 13,9', '10,7 10,11', '16,7 20,7', '16,11 20,11'], supplies: [at('+9', 10, 3), at('gnd', 10, 15), at('+9', 16, 3), at('gnd', 16, 15)], tags: [tag('in', 3, 9, 'l', 'tone'), tag('c', 20, 7, 'r', 'collector'), tag('e', 20, 11, 'r', 'emitter')],
});
const knob = { id: 'P1', t: 'P', x: 8, y: 7, v: 10e3, at: 0.5, label: 'knob' };
export const wire = sheet({ parts: [knob, r('R1', 17, 11, 1e3, 'v', { label: 'load' })], wires: ['8,2 8,5', '8,9 8,13', '10,7 17,7 17,9'], supplies: [at('+9', 8, 2), at('gnd', 8, 13), at('gnd', 17, 13)], tags: [tag('k', 13, 7, 'u', 'knob')] });
export const follower = sheet({ parts: [knob, q('Q1', 16, 7), r('R1', 17, 11, 1e3, 'v', { label: 'load' })], wires: ['8,2 8,5', '8,9 8,13', '10,7 14,7', '17,2 17,5'], supplies: [at('+9', 8, 2), at('gnd', 8, 13), at('+9', 17, 2), at('gnd', 17, 13)], tags: [tag('k', 12, 7, 'u', 'knob')] });
const load = r('R1', 17, 4, 1e3, 'v', { label: 'load' });
export const plain = sheet({ parts: [load, r('R2', 17, 10, 9100)], wires: ['17,6 17,8', '17,7 20,7'], supplies: [at('+9', 17, 2), at('gnd', 17, 12)], tags: [tag('c', 20, 7, 'r', 'below')] });
export const steady = sheet({ parts: [load, q('Q1', 16, 9), r('R2', 17, 13, 1e3), r('R3', 10, 5, 47e3), r('R4', 10, 13, 10e3)], wires: ['17,6 17,7', '10,7 10,11', '10,9 14,9', '17,7 20,7'], supplies: [at('+9', 17, 2), at('gnd', 17, 15), at('+9', 10, 3), at('gnd', 10, 15)], tags: [tag('c', 20, 7, 'r', 'below')] });
