// The drawings of the lessons on diodes and transistors. As in the articles, each is its own netlist.
import { sheet } from '../../engine/sheet.js';
const r = (id, x, y, v, turn, more) => ({ id, t: 'R', x, y, v, turn, ...more }), c = (id, x, y, v, turn, more) => ({ id, t: 'C', x, y, v, turn, ...more }), q = (id, x, y, more) => ({ id, t: 'Q', x, y, ...more }), at = (net, x, y) => ({ net, x, y }), tag = (tag, x, y, side, text = tag) => ({ tag, x, y, side, text });
const d = (id, x, y, turn, more) => ({ id, t: 'D', x, y, turn, ...more });

/* ---- lesson 9 ---- */
export const inline = sheet({ parts: [d('D1', 8, 5, 'h'), r('R1', 14, 9, 10e3)], wires: ['4,5 6,5', '10,5 18,5', '14,5 14,7'], supplies: [at('gnd', 14, 11)], tags: [tag('in', 4, 5, 'l', 'tone'), tag('out', 18, 5, 'r')] });
export const clip = sheet({ parts: [r('R1', 8, 5, 10e3, 'h'), d('D1', 12, 9, 'v'), d('D2', 16, 9, 'v', { back: true })], wires: ['4,5 6,5', '10,5 20,5', '12,5 12,7', '16,5 16,7'], supplies: [at('gnd', 12, 11), at('gnd', 16, 11)], tags: [tag('in', 4, 5, 'l', 'tone'), tag('out', 20, 5, 'r')] });
export const keep = sheet({ parts: [d('D1', 8, 5, 'h'), c('C1', 12, 9, 1e-6), r('R1', 17, 9, 100e3)], wires: ['4,5 6,5', '10,5 21,5', '12,5 12,7', '17,5 17,7'], supplies: [at('gnd', 12, 11), at('gnd', 17, 11)], tags: [tag('in', 4, 5, 'l', 'hits'), tag('out', 21, 5, 'r', 'level')] });
/** The MS-20's two diodes and what they fold the saw with: its own parts and values. `one`, `two`: a diode turned round. */
const fold = (one, two) => sheet({
  parts: [d('D2', 8, 5, 'h', { back: one }), r('R8', 13, 5, 100e3, 'h'), d('D3', 8, 9, 'h', { back: !two }), r('R5', 13, 11, 100e3), { id: 'IC2b', name: 'IC2', t: 'A', x: 20, y: 6, rails: true }, r('R9', 20, 1, 100e3, 'h')],
  wires: ['2,5 6,5', '4,5 4,9 6,9', '10,5 11,5', '15,5 17,5', '16,5 16,1 18,1', '22,1 25,1 25,6', '23,6 28,6', '10,9 13,9', '13,9 15,9 15,7 17,7'], supplies: [at('gnd', 13, 13)], tags: [tag('in', 2, 5, 'l', 'saw'), tag('out', 28, 6, 'r')],
});
export const fold2 = fold(false, false);
export const fold2turned = fold(true, false);
export const fold3turned = fold(false, true);
export const foldOver = fold(true, true);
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

/* ---- lesson 12 ---- */
/** A capacitor that a current pulls down, and two transistors that fill it again at once. `by`: what the current runs through. `on`: what hangs on it, nothing, a load, or a load behind a follower. */
const sawing = (by, on) => sheet({
  parts: [c('C1', 17, 4, 10e-9), ...by === 'transistor' ? [q('Q1', 16, 9), r('R2', 17, 13, 47e3), r('R3', 10, 5, 47e3), r('R4', 10, 13, 10e3)] : [r('R2', 17, 11, 330e3)],
    q('Q2', 23, 5, { mx: true, cj: 8e-12 }), q('Q3', 26, 1, { pnp: true, cj: 8e-12, store: 1e-10, leak: 3e8 }), r('R5', 31, 2, 470), r('R6', 31, 8, 470),
    ...on === 'load' ? [r('R7', 22, 13, 1e6, 'v', { label: 'load' })] : on === 'follower' ? [{ id: 'Q4', t: 'J', x: 23, y: 11, idss: 4e-3, vp: -2.4 }, r('R7', 24, 15, 10e3, 'v', { label: 'load' })] : []],
  wires: ['17,6 17,7', '17,7 22,7', ...by === 'transistor' ? ['10,7 10,11', '10,9 14,9'] : ['17,7 17,9'], '22,3 22,1 24,1', '27,3 27,5', '25,5 27,5', '27,5 31,5', '31,4 31,6', ...on === 'load' ? ['20,7 20,9 22,9 22,11'] : on === 'follower' ? ['20,7 20,11 21,11'] : []],
  supplies: [at('+9', 17, 2), at('gnd', 17, by === 'transistor' ? 15 : 13), ...by === 'transistor' ? [at('+9', 10, 3), at('gnd', 10, 15)] : [], at('+9', 27, -1), at('+9', 31, 0), at('gnd', 31, 10), ...on === 'load' ? [at('gnd', 22, 15)] : on === 'follower' ? [at('+9', 24, 9), at('gnd', 24, 17)] : []], tags: [tag('c', 19, 7, 'u', 'saw')],
});
export const bent = sawing('resistor');
export const straight = sawing('transistor');
export const hung = sawing('transistor', 'load');
export const read = sawing('transistor', 'follower');
export const pulse = sheet({ parts: [{ id: 'U1', name: 'op-amp', t: 'A', x: 14, y: 6, rails: true, gbw: 3e6 }, { id: 'P1', t: 'P', x: 6, y: 11, v: 10e3, at: 0.5, knob: 'mark', label: 'width' }], wires: ['4,5 11,5', '8,11 9,11 9,7 11,7', '17,6 23,6'], supplies: [at('+5', 6, 9), at('gnd', 6, 13)], tags: [tag('in', 4, 5, 'l', 'saw'), tag('out', 23, 6, 'r')] });
const way = (id, y, when) => ({ id, name: '', t: 'W', x: 4, y, sw: 'push', when: [when] });
export const integrator = sheet({
  parts: [way('W1', 4, 'up'), way('W2', 10, 'down'), r('R1', 9, 7, 1e6, 'h'), c('C1', 17, 3, 1e-6, 'h'), { id: 'U1', name: 'op-amp', t: 'A', x: 17, y: 8, rails: true, gbw: 3e6 }],
  wires: ['4,6 4,8', '4,7 7,7', '11,7 14,7', '12,7 12,3 15,3', '19,3 22,3 22,8', '20,8 25,8', '14,9 14,11'], supplies: [at('+5', 4, 2), at('-5', 4, 12), at('gnd', 14, 11)], tags: [tag('out', 25, 8, 'r')],
});

/* ---- lesson 13 ---- */
/** From the keys' volts to a current. `pair`: a second transistor holds the emitters, instead of a fixed voltage. `warms`: R2 rises with the temperature. */
const convert = (pair, warms) => sheet({
  parts: [r('R1', 6, 8, 5481, 'h'), r('R2', 9, 11, 100, 'v', warms ? { label: 'warms along' } : {}), q('Q1', 12, 8), ...pair ? [q('Q2', 18, 8, { mx: true }), r('R3', 17, 0, 2.25e6), { id: 'U1', name: 'op-amp', t: 'A', x: 24, y: 4, gbw: 3e6 }, r('R4', 22, 13, 10e3, 'h')] : []],
  wires: ['2,8 4,8', '8,8 10,8', '9,8 9,9', '13,6 13,4', ...pair ? ['13,10 13,11 17,11 17,10', '20,8 21,8 21,9', '17,6 17,2', '17,3 21,3', '27,4 29,4 29,13 24,13', '20,13 15,13 15,11'] : ['13,10 13,13']],
  supplies: [at('gnd', 9, 13), ...pair ? [at('gnd', 21, 9), at('gnd', 21, 5), at('+9', 17, -2)] : [at('-0.51', 13, 13)]], tags: [tag('keys', 2, 8, 'l'), tag('to', 13, 4, 'u', 'to C1')],
});
/** Hertz for each volt: a resistor does it, if the other end is held at 0 V. */
export const linear = sheet({ parts: [r('R1', 8, 8, 1e6, 'h')], wires: ['3,8 6,8', '10,8 13,8'], tags: [tag('keys', 3, 8, 'l'), tag('to', 13, 8, 'r', 'to C1')] });
export const lone = convert(false);
export const pair = convert(true);
export const cured = convert(true, true);
