// What the lessons on diodes and transistors calculate. The page, its numbers and the check against ngspice use the same.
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

/* ---- lesson 9 ---- */
export const GERMANIUM = { is: 1e-6, nn: 1.5 };   // as in the TR-808's tom
/** Diodes made of something else. */
export const made = (S, of) => of === 'silicon' ? S : { ...S, parts: S.parts.map(p => p.t === 'D' ? { ...p, ...GERMANIUM } : p) };
export const FOLDS = [[c.fold2, c.fold3turned], [c.fold2turned, c.foldOver]];   // by whether D2 is turned round, then D3
export const WIRES = { inline: c.inline, clip: c.clip };
/** A pure tone of `amp` volts each way through diodes of silicon or germanium. */
export const bitten = (way, kind, amp) => netlist([made(WIRES[way], kind)], { in: { hz: A, amp, mid: 0 } });
/** What comes out: its curve, its harmonics, its highest and lowest. */
export function bite(way, kind, amp) { const t = traces(bitten(way, kind, amp), ['in', 'out'], A, .0125, 4), y = t.ys[1]; return { t, h: Array.from({ length: 30 }, (_, k) => harmonic(y, t.n, k + 1)), hi: Math.max(...y), lo: Math.min(...y) }; }
/** Two drum hits a second, the second half as loud: a tone of 50 Hz that dies away twice. */
export const HITS = { hz: 1, wave: Array.from({ length: 4000 }, (_, i) => { const t = i / 4000, u = t % .5; return +((t < .5 ? 5 : 2.5) * Math.exp(-u / .07) * Math.min(1, u / .004) * Math.sin(2 * Math.PI * 50 * u)).toFixed(4); }) };
export const kept = R1 => netlist([c.keep], { in: HITS }, { values: { R1 } });
export const level = R1 => traces(kept(R1), ['in', 'out'], 1, 1, 1 / 8, undefined, 2);
/** The MS-20's saw, `amp` volts each way, through its two diodes. `one`, `two`: a diode turned round. */
/** A saw whose highest harmonics fade out, so that it doesn't ring at its jumps. */
const smooth = hz => round(hz, k => { const x = Math.PI * k * hz / 16500; return sawing(k) * Math.sin(x) / x; });
export const FALLING = amp => ({ hz: A, wave: smooth(A).map(x => +(x * amp).toFixed(5)) });
export const folded = (one, two, kind, amp) => netlist([made(FOLDS[+one][+two], kind)], { in: FALLING(amp) });
export function folding(one, two, kind, amp) {
  const t = traces(folded(one, two, kind, amp), ['in', 'out'], A, .0125, 4), y = t.ys[1].slice(0, t.n), h = Array.from({ length: 9 }, (_, k) => harmonic(y, t.n, k + 1)), hi = Math.max(...y), lo = Math.min(...y), tip = Math.abs(hi) < Math.abs(lo) ? hi : lo;
  // a triangle has next to no even harmonics; its tip is flat where the output stays within a hundredth of its height from there
  return { t, h, hi, lo, triangle: h[1] < .2 * h[0] && h[2] < .2 * h[0] && hi - lo > .1 * amp, flat: y.filter(v => Math.abs(v - tip) < .01 * (hi - lo)).length / t.n };
}

/* ---- lesson 12 ---- */
export const SAWS = { resistor: c.bent, transistor: c.straight, load: c.hung, follower: c.read };
/** The capacitor pulled down and thrown back, once it is in its rhythm: its frequency, one round from the top on, and how long the way back takes. */
export function saw(kind, R2, { h = 1e-6, rounds = 2, parts = netlist([SAWS[kind]], NINE, { values: { R2 } }) } = {}) {
  const s = new Solver(parts, h).settle(0, 1e-2); for (const k of s.caps) if (k.p.id === 'C1') k.v1 = k.v2 = .8; s.order2 = false; s.rebuild(h, true); s.advance(0); const top = [], y = []; let was = s.volts('c'), rising = false;
  for (let i = 1; i < 2e5 && top.length < rounds; i++) { s.advance(i * h); const v = s.volts('c'); y.push(v); if (v > was + .02) rising = true; else if (rising && v < was) { rising = false; top.push(y.length - 2); } was = v; }
  if (top.length < rounds) return { hz: 0, y: y.slice(-4000), h }; const one = y.slice(top.at(-2), top.at(-1)), low = one.indexOf(Math.min(...one)); return { hz: 1 / one.length / h, y: one, h, back: (one.length - low) * h, hi: one[0], lo: one[low], s };
}
/** One round as a source that can be heard: its harmonics up to 16 kHz, no louder than it is. */
export const heard = ({ y: all, hz }, n = 1024) => { const N = Math.min(2000, all.length), y = Array.from({ length: N }, (_, i) => { const x = i * all.length / N, k = Math.floor(x); return all[k] + ((all[k + 1] ?? all[0]) - all[k]) * (x - k); }), m = Math.min(300, Math.floor(16000 / hz)), a = []; for (let k = 1; k <= m; k++) { let p = 0, q = 0; const w = 2 * Math.PI * k / N, cw = Math.cos(w), sw = Math.sin(w); let x = 1, z = 0; for (let i = 0; i < N; i++) { p += y[i] * x; q += y[i] * z; const t = x * cw - z * sw; z = x * sw + z * cw; x = t; } a.push([2 * p / N, 2 * q / N]); } return { hz, wave: Array.from({ length: n }, (_, i) => { let v = 0; for (let k = 0; k < m; k++) { const w = 2 * Math.PI * (k + 1) * i / n; v += a[k][0] * Math.cos(w) + a[k][1] * Math.sin(w); } return +v.toFixed(4); }) }; };
export const PULSED = 110;
const RAMP = { hz: PULSED, wave: smooth(PULSED).map(x => +(2.5 + 2.5 * x).toFixed(4)) };   // the saw between about 0 and 5 V
export const pulsed = at => netlist([c.pulse], { in: RAMP }, { at: { mark: at } });
export function width(at) { const t = traces(pulsed(at), ['in', 'out'], PULSED, .025, 6), y = t.ys[1].slice(0, t.n); return { t, h: Array.from({ length: 40 }, (_, k) => harmonic(y, t.n, k + 1)), high: t.ys[0].slice(0, t.n).filter(v => v < 5 * at).length / t.n }; }
export const CLIMB = { base: 220, octaves: 1 / 5 };
export const pushed = (push, R1) => netlist([c.integrator], { '-5': -5 }, { values: { R1 }, set: { push } });

/* ---- lesson 13 ---- */
const HOT = 299.95, K = 273.15, GAP = 1.11, IS = 1e-14, BETA = 210;   // ngspice's own rule for how a junction warms, and its usual numbers
export const thermal = C => .02585 * (C + K) / HOT;
const leak = C => { const x = (C + K) / HOT; return IS * x ** 3 * Math.exp((x - 1) * GAP / thermal(C)); };
export const REST = 4e-6;   // amperes at 0 V
export const HOLD = -.02585 * Math.log(REST / IS);   // the voltage that keeps the lone transistor there
const MIDDLE = 55 * 2 ** 2.5;   // hertz at 0 V
export const CONVERT = { lone: c.lone, pair: c.pair, cured: c.cured };
export const warming = (kind, C) => kind === 'cured' ? 100 * (C + K) / HOT : 100;   // R2, which may warm along
/** Amperes through Q1 for volts from the keys, at some temperature. */
export function converted(kind, keys, C) { const vt = thermal(C), R1 = 5481, R2 = warming(kind, C); let i = REST; for (let n = 0; n < 30; n++) { const b = (keys / R1 - i / BETA) / (1 / R1 + 1 / R2); i = kind === 'lone' ? leak(C) * Math.exp((b - HOLD) / vt) : REST * Math.exp(b / vt); } return i; }
export const ROOM = 26.8;
/** How far beside its key each of the 61 notes of five octaves is, in cents. */
export const beside = (kind, C) => Array.from({ length: 61 }, (_, k) => { const keys = (k - 30) / 12; return 1200 * (Math.log2(converted(kind, keys, C) / REST) - keys); });
export const plays = (kind, k, C) => MIDDLE * converted(kind, (k - 30) / 12, C) / REST;
/** Keys that send volts, and what makes a pitch of them. Keys 0 to 24 are two octaves; the first sends 1 V. */
export const KEYS = { equal: k => 1 + k / 12, doubling: k => 2 ** (k / 12) };
export const TURNED = { straight: v => A * v, doubling: v => A * 2 ** (v - 1) };

/** The TB-303's converter with its two trimmers: what each of five A's plays, from the currents that flow in its drawing. */
const part303 = new Set(['TM5', 'R106', 'R100', 'Q26a', 'Q26b', 'R103', 'R102', 'TM4', 'IC11a', 'C34', 'R104', 'R118', 'VR2']);
const own = { ...tb.oscillator, parts: tb.oscillator.parts.filter(p => part303.has(p.id)), nets: tb.oscillator.nets.filter((_, i) => part303.has(tb.oscillator.parts[i].id)) };
const C33 = tb.oscillator.nets[tb.oscillator.parts.findIndex(p => p.id === 'C33')][0];
export const TRIMS = { TM5: .735, TM4: .476 };
export const amps303 = (cv, trims) => { const parts = netlist([own], { CV: cv, [C33]: 8 }, { trims }), at = s => s.volts(parts.find(p => p.id === 'Q26b').n[2]), s = new Solver(parts, 1e-3).settle(0, 10), b = s.volts(parts.find(p => p.id === 'Q26b').n[1]), x = b - at(s); return IS * Math.exp(x / .02585) * (1 - (b - 8) / 100); };
const PER_AMP = 18.18e6;   // hertz for an ampere, from the whole oscillator: see learn/checks/guide.mjs
const TUNED = [1, 2, 3, 4, 5], C1_HZ = 440 * 2 ** (-45 / 12);   // what the five C's get, and the lowest one's pitch
export const sung303 = trims => TUNED.map(cv => PER_AMP * amps303(cv, trims));
export const off303 = trims => sung303(trims).map((hz, i) => 1200 * Math.log2(hz / (C1_HZ * 2 ** i)));
export const CLOSE = 10;   // cents, for the challenge

Object.assign(jobs, {
  bite: (way, kind, amp) => ({ parts: bitten(way, kind, amp), out: 'out', full: way === 'clip' ? .8 : 5, probes: [], fine: 3, mean: true, settle: true }),
  keep: R1 => ({ parts: kept(R1), out: 'out', steer: { base: 110, octaves: .5 }, probes: [] }),
  fold: (one, two, kind, amp) => ({ parts: folded(one, two, kind, amp), out: 'out', full: 4, probes: [], fine: 4, mean: true, settle: true }),
  tone: wave => ({ parts: [{ id: 'Vin', t: 'V', n: ['in'], v: wave }, { id: 'R1', t: 'R', n: ['in', 'out'], v: 1e3 }, { id: 'R2', t: 'R', n: ['out', 'gnd'], v: 1e6 }], out: 'out', full: 2.6, probes: [], fine: 1 }),
  pulse: at => ({ parts: pulsed(at), out: 'out', full: 14, probes: [], fine: 8, mean: true, settle: true }),
  push: (push, R1) => ({ parts: pushed(push, R1), out: 'out', steer: CLIMB, probes: ['out'] }),
});
/** A plain saw as the lesson's oscillator gives it, for playing notes. */
export const SAWN = round(A, sawing, 9000, 512).map(x => +(2.1 * x).toFixed(4));
