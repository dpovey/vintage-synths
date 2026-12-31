// What the lessons on volts calculate. The page, its numbers and the check against ngspice use the same.
import { netlist } from '../../engine/sheet.js';
import { Solver } from '../../engine/solver.js';
import { Voice, timed } from '../../engine/live.js';
import * as c from './circuits.js';

/** A drawing's volts at rest. */
export const rest = (sheet, sources, o) => { const s = new Solver(netlist([sheet], sources, o), 1e-3).settle(0, 10); return net => s.volts(net); };
export const NINE = { '+9': 9 };
export const TOP = 16 / 3;   // the TB-303's logic supply
/** The ladder's sources for six switches, the first counting least. */
export const bits = on => Object.fromEntries(on.map((v, i) => [`b${i + 1}`, v ? TOP : 0]));
export const TUNE = { base: 110, octaves: 1 };   // 0 V plays A2, and each volt is an octave
export const SLIDE = { base: 220, octaves: 1 / 5 };
export const TONE = { hz: 220, amp: 1, mid: 0 };
export const RIDING = { hz: 220, amp: 1, mid: 5 };
export const SAG = { base: 220 / 2 ** (9 / 1.1 / 5), octaves: 1 / 5 };   // the A below middle C while the supply rests
export const GULP = 0.04;

/** The voltage at `net` after the switch is thrown at once, a value each `h` seconds, from rest with the switch the other way. */
export function thrown(sheet, key, seconds, h, values = {}) {
  const s = new Solver(netlist([sheet], {}, { values, set: { key: key === 'up' ? 'down' : 'up' } }), h).settle(0, 1000), y = []; for (const p of s.parts) if (p.t === 'W') p.closed = p.when.includes(key);
  s.order2 = false; s.rebuild(h, true); for (let i = 0; i < Math.round(seconds / h); i++) { s.step(0); y.push(s.volts('c')); } return y;
}
/** The supply's lowest voltage while the drum draws for `GULP` seconds, and what it was before. */
export function dip(sheet) {
  const h = 1e-4, s = new Solver(netlist([sheet], NINE, { set: { gulp: false } }), h).settle(0, 1000), before = s.volts('s'); s.parts.find(p => p.t === 'W').closed = true; s.order2 = false; s.rebuild(h, true);
  let low = before; for (let i = 0; i < Math.round(GULP / h); i++) { s.step(0); low = Math.min(low, s.volts('s')); } return { before, low };
}
/** Follows an oscillator made of one inverter until it is in its rhythm: its frequency, and from the moment it rises `seconds(hz)` of the nets asked for. */
export function rhythm(parts, seconds, nets = ['c', 'o']) {
  const of = t => parts.filter(p => p.t === t).reduce((a, p) => a + (p.at === undefined ? p.v : p.v * p.at), 0), T = 0.4831 * (of('R') + 1e3) * of('C'), h = T / 400, s = new Solver(parts, h), rise = []; let i = 0;
  while (rise.length < 3 && i < 4000) { const p = timed(s, h); i++; if (p >= 0 && s.flips[0].high) rise.push(i - 1 + p); }
  const hz = 1 / ((rise[2] - rise[1]) * h), ys = nets.map(() => []), n = seconds ? Math.ceil(seconds(hz) / h) : 0; for (let k = 0; k <= n; k++) { nets.forEach((x, j) => ys[j].push(s.volts(x))); timed(s, h); } return { hz, h, ys };
}
export const beating = values => netlist([c.oscillator], {}, { values });
/** The oscillators in a drawing: around each inverter, the capacitor at its input and the resistors that lead from its output back there. */
export function oscillators(sheet) {
  const nets = new Map(sheet.parts.map((p, i) => [p, sheet.nets[i]])), other = (p, n) => nets.get(p)[0] === n ? nets.get(p)[1] : nets.get(p)[0];
  return sheet.parts.filter(p => p.t === 'I').map(inv => {
    const [i, o] = nets.get(inv), cap = sheet.parts.find(p => p.t === 'C' && nets.get(p).includes(i)), rs = sheet.parts.filter(p => p.t === 'R' && nets.get(p).includes(i)); let back = rs.find(p => other(p, i) === o), all = back ? [back] : [];
    if (!back) for (const a of rs) { const b = sheet.parts.find(p => p.t === 'R' && p !== a && nets.get(p).includes(other(a, i)) && nets.get(p).includes(o)); if (b) all = [a, b]; }
    return { inv, parts: [inv, cap, ...all], i, o };
  });
}
/** One of them as a netlist of its own. */
export const lone = (sheet, osc, values = {}) => osc.parts.map(p => ({ ...p, n: sheet.nets[sheet.parts.indexOf(p)], v: values[p.id] ?? p.v }));

/** What can be heard or seen live on the page: a figure's circuit as a job for a Voice, with sources and contacts as they stand. */
export const jobs = {
  volume: at => ({ parts: netlist([c.volume], { in: TONE }, {}).map(p => p.id === 'P1' ? { ...p, at } : p), out: 'out', full: 1, probes: ['out'] }),
  ladder: on => ({ parts: netlist([c.ladder], bits(on)), out: 'out', steer: TUNE, probes: ['out'], settle: true }),
  fill: (swapped, key, values) => ({ parts: netlist([swapped ? c.edge : c.fill], {}, { values, set: { key } }), out: 'c', steer: SLIDE, probes: ['c'], settle: true }),
  store: (has, gulp) => ({ parts: netlist([has ? c.stored : c.bare], NINE, { set: { gulp } }), out: 's', steer: SAG, probes: ['s'], settle: true }),
  oscillator: (values, fine) => ({ parts: beating(values), out: 'o', full: 5, probes: ['c', 'o'], fine }),
};
export const listen = (job, seconds, rate = 48000) => { const v = new Voice(job, rate), y = new Float32Array(Math.round(seconds * rate)); v.fill(y); return { y, voice: v }; };
