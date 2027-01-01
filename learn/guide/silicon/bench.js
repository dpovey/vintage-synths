// What the lessons on transistors calculate. The page, its numbers and the check against ngspice use the same.
import { netlist } from '../../engine/sheet.js';
import { Solver } from '../../engine/solver.js';
import { rest, NINE, traces, harmonic, round, sawing } from '../volts/bench.js';
import * as c from './circuits.js';
import * as tb from '../../bassr81/circuits.js';

/* ---- lesson 10 ---- */
export const LAMPS = { npn: c.npn, pnp: c.pnp };
/** The lamp's circuit at rest: currents in amperes, and the volts left across the transistor. `base`: into it, or out of a PNP's. */
export function lit(kind, push) {
  const net = rest(LAMPS[kind], { ...NINE, push }), up = kind === 'pnp', parts = netlist([LAMPS[kind]], {}), pin = (id, k) => net(parts.find(p => p.id === id).n[k - 1]), b = pin('Q1', 2), col = pin('Q1', 1);
  return { base: Math.max(0, (up ? b - push : push - b) / 1e4), lamp: Math.max(0, (up ? col : 9 - col) / 100), left: up ? 9 - col : col, at: net };
}
export const FULL = 0.0877;   // amperes through the lamp when the transistor is on
/** A tone of 0.3 V each way, and a gate of 12 V that is high for the first half of its time. */
export const QUIET = { hz: 220, amp: .3, mid: 0 };
export const gating = hz => ({ hz, wave: Array.from({ length: 2000 }, (_, i) => i < 1000 ? 12 : 0) });
export const GATES = { inway: c.inway, toground: c.toground };
export const gated = (kind, hz) => netlist([GATES[kind]], { in: QUIET, gate: gating(hz) });

export const HELD = { none: c.loose, Q1: c.around, Q2: c.wrong };
/** The two transistors with a hand on them: `touch` and `drop` close a contact. Each call goes on from where it was, as a circuit does. */
export function latch(to) {
  const parts = held(to), h = 5e-6, s = new Solver(parts, h), lamp = parts.find(p => p.id === 'L1').n[0], hand = on => { for (const p of parts) if (p.t === 'W') p.closed = !!on[p.id]; s.order2 = false; s.rebuild(h, true); for (let i = 0; i < 1500; i++) s.advance(0); return Math.max(0, s.volts(lamp) / 100); };
  return { lamp: hand({}), hand, s };
}
/** Their bases hold a little charge, as real ones do: that decides which way they go. */
export const held = to => { const parts = netlist([HELD[to]], NINE, { set: { W1: false, W2: false } }); for (const q of ['Q1', 'Q2']) { const p = parts.find(p => p.id === q); parts.push({ id: `${q}~c`, t: 'C', n: [p.n[1], p.n[2]], v: 1e-9 }); } return parts; };

/** The TB-303's pitch circuit with the slide line high or low: what its four switches do, measured. */
export const SLIDER = ['Q29', 'IC12b', 'Q30', 'IC12a'];
export const follow = (high, note = 12) => {
  const parts = netlist([tb.pitch], sliding(note, high)), s = new Solver(parts, 1e-3).settle(0, 10), v = (id, k) => s.volts(parts.find(p => p.id === id).n[k - 1]);
  return SLIDER.map(id => id[0] === 'Q' ? v(id, 1) - v(id, 3) < .3 : v(id, 3) > 6);
};
const b303 = n => Object.fromEntries([0, 1, 2, 3, 4, 5].map(i => [`bit${i}`, n >> i & 1 ? 16 / 3 : 0]));
export const sliding = (note, high) => ({ ...b303(note), SLIDE: high ? 5 : 0 });
export const SUNG = { base: 55, octaves: 1 };

/* ---- lesson 11 ---- */
export const WANTED = { size: 3.3, bent: .03 };   // the challenge
export const A = 220;
const SAW = round(A, sawing);
/** One transistor with a tone of `amp` volts each way. `wave`: 'pure' or 'saw'. */
export const toned = (amp, wave) => wave === 'saw' ? { hz: A, wave: SAW.map(x => +(x * amp).toFixed(5)) } : { hz: A, amp, mid: 0 };
export const stage = (R1, amp, wave = 'pure') => netlist([c.stage], { ...NINE, in: toned(amp, wave) }, { values: { R1 } });
/** Overdriven, the tone fills C1 a little and moves the rest, which takes C1 some rounds: so they are let go by first.
 * Where collector and emitter rest and what comes out there: its size, and how bent, the other harmonics beside the first. */
export function worked(place, R1, amp, wave = 'pure') {
  const still = rest(c.stage, { ...NINE, in: 0 }, { values: { R1 } })(place), t = traces(stage(R1, amp, wave), ['in', 'c', 'e'], A, .0125, 4, undefined, 16), y = t.ys[place === 'c' ? 1 : 2], h = Array.from({ length: 30 }, (_, k) => harmonic(y, t.n, k + 1)), one = y.slice(0, t.n), hi = Math.max(...one), lo = Math.min(...one), share = is => one.filter((_, i) => is(i)).length / t.n;   // of each round
  return { t, still, hi, lo, h, size: (hi - lo) / 2, goes: (Math.max(...t.ys[0]) - Math.min(...t.ys[0])) / 2, bent: Math.hypot(...h.slice(1)) / Math.max(h[0], 1e-9), off: share(i => t.ys[1][i] > 8.9), full: share(i => t.ys[1][i] - t.ys[2][i] < .25) };
}
export const COPIERS = { wire: c.wire, transistor: c.follower };
export const copied = (kind, at, R1) => { const net = rest({ ...COPIERS[kind], parts: COPIERS[kind].parts.map(p => p.id === 'P1' ? { ...p, at } : p) }, NINE, { values: { R1 } }), parts = netlist([COPIERS[kind]], {}); return { knob: net('k'), load: net(parts.find(p => p.id === 'R1').n[0]), at: net }; };
export const BELOW = { resistor: c.plain, transistor: c.steady };
export const through = (kind, R1) => { const at = rest(BELOW[kind], NINE, { values: { R1 } }); return { amps: (9 - at('c')) / R1, below: at('c'), at }; };

export const jobs = {
  gate: (kind, hz) => ({ parts: gated(kind, hz), out: 'out', full: .3, probes: [], fine: 2, settle: true }),
  slide: (note, high) => ({ parts: netlist([tb.pitch], sliding(note, high)), out: 'CV', steer: SUNG, probes: ['CV'], settle: true }),
  stage: (place, R1, amp, wave) => ({ parts: stage(R1, amp, wave), out: place, full: 4.5, probes: [], fine: 3, mean: true, settle: true }),
};
