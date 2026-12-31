// The circuits on the bench: which sheets and sources each experiment of the page needs. The page, its checks and its numbers all use these.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';

export const step = (fn, spice, edges = false) => Object.assign(fn, { spice, edges });
/** A function of time from its corners [seconds, volts], and the same for ngspice. */
export const corners = list => { let k = 0; return step(t => { if (t < list[k][0]) k = 0; while (k < list.length - 2 && t >= list[k + 1][0]) k++; const [a, u] = list[k], [b, v] = list[k + 1]; return t <= a ? u : t >= b ? v : u + (v - u) * (t - a) / (b - a); }, `PWL(${list.map(([t, v]) => `${+t.toPrecision(9)} ${+v.toPrecision(6)}`).join('\n+ ')})`, true); };
export const sine = (hz, v) => step(t => t <= 0 ? 0 : v * Math.sin(2 * Math.PI * hz * t), `SIN(0 ${v} ${hz})`);

/* ---- the keyboard's chain of resistors, as the print shows it ---- */
/** Volts behind R34 and R35 for each of the 37 keys. `all`: every resistor between two keys the same; `each`: a resistor to ground at every key. */
export function keyboard({ trim = 0.5, all = null, each = false } = {}) {
  return Array.from({ length: 37 }, (_, key) => {
    const n = k => `k${k}`, parts = [{ id: 'V', t: 'V', n: [n(key)], v: 15 }, { id: 'R0', t: 'R', n: [n(0), 'gnd'], v: 6800 }];
    for (let k = 0; k < 36; k++) parts.push({ id: `S${k}`, t: 'R', n: [n(k), n(k + 1)], v: all ?? (k % 2 ? 427 : 403) });
    for (let k = 1; k < 37; k += each ? 1 : 2) parts.push({ id: `G${k}`, t: 'R', n: [n(k), 'gnd'], v: 61900 });
    parts.push({ id: 'S36', t: 'R', n: [n(36), 'out'], v: 403 }, { id: 'R33', t: 'R', n: ['out', 'gnd'], v: 68e3 + 100e3 * trim }, { id: 'R34', t: 'R', n: ['out', 'cv'], v: 2940 }, { id: 'R35', t: 'R', n: ['cv', 'gnd'], v: 4270 });
    return run(parts, { seconds: 2e-3, h: 1e-3, probes: ['cv'], settle: false }).traces[0].at(-1);
  });
}
/** What the keys should send: MIDI 48 to 84, the top one 8.386 V, each octave half of the one above. */
export const volts = midi => 8.386 * 2 ** ((midi - 84) / 12);

/* ---- the oscillator ---- */
/** Runs both sheets of it. C1 would take half a second to find its rest, so a first run of a few cycles finds it. */
export function oscillator(keys, seconds, probes, { h = 2.5e-7, every = 1, at = {}, set = {}, sources = {}, warm = null, ...o } = {}) {
  const parts = netlist([c.pitch, c.oscillator], { KEYS: keys, EG1: 0, TOTAL: 0, WHITE: 0, MIX: 0, ...sources }, { ...o, at: { 'MASTER TUNE': 0.5, 'EG1/EXT': 0, 'MG/T.EXT': 0, PW: 0, 'VCO 1 LEVEL': 1, ...at }, set: { SCALE: '8′', 'WAVE 1': 'saw', ...set } });
  let rest = 7; const full = { C2: 1.5 };   // C2 just filled: left to itself, the settled circuit can rest with the reset half on
  for (let i = 0; i < 2; i++) { const y = run(parts, { seconds: warm ?? Math.min(seconds, 0.03), h: 1e-6, every: 2, probes: ['C1.1'], most: 1e-2, charge: { ...full, C1: rest } }).traces[0], [lo, hi] = ends(y.slice(y.length >> 1)); rest = (lo + hi) / 2; }
  return { parts, rest, ...run(parts, { seconds, h, every, probes, most: 1e-2, charge: { ...full, C1: rest } }) };
}
export function hertz(y, h) {
  let lo = Infinity, hi = -Infinity; for (const v of y) { if (v < lo) lo = v; if (v > hi) hi = v; }
  const mid = (lo + hi) / 2, up = []; for (let i = 1; i < y.length; i++) if (y[i] > mid && y[i - 1] <= mid) up.push(i - (y[i] - mid) / (y[i] - y[i - 1]));
  return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
}
export const ends = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return [a, b]; };
export const swing = y => { const [a, b] = ends(y); return b - a; };

/* ---- the filters and the amplifier ---- */
export const KNOBS = Object.fromEntries(['HIGH-PASS', 'LOW-PASS'].flatMap(f => [[`${f} CUTOFF`, f === 'HIGH-PASS' ? 0 : 1], [`${f} PEAK`, 0], [`${f} EG2`, 0], [`${f} MG`, 0]]).concat([['VOLUME', 1]]));
/** The filters and the amplifier in any combination. The early filters share a supply behind R110, so they are only right together. `which`: a list of sheets' names. */
export function through(which, sources, seconds, probes, { h = 1 / 192000, every = 1, at = {}, from = 0, ...o } = {}) {
  const parts = netlist(which.map(k => c[k]), { EG2: 0, 'EG2 VCA': 0, TOTAL: 0, GAIN: 0, ...sources }, { ...o, at: { ...KNOBS, ...at } });
  return { parts, ...run(parts, { seconds, h, every, probes, from }) };
}
