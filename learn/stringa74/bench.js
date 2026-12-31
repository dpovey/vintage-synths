// The circuits on the bench: which sheets and sources each experiment of the page needs. The page, its checks and its numbers all use these.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';

export const step = (fn, spice, edges = false) => Object.assign(fn, { spice, edges });
export const hertz = midi => 440 * 2 ** ((midi - 69) / 12);
/** A divider's output: ground for half the time, the chip's supply for the other. The change takes one step, so that it falls between two of them where it should. */
export const square = (hz, low = -12, h = 0) => step(t => { const x = (t * hz) % 1, w = h * hz; return low * (x < 0.5 ? Math.max(0, 1 - x / (w || 1e-9)) : Math.min(1, (x - 0.5) / (w || 1e-9))); });
/** The capacitor that makes a tone's spikes, for the tones from MIDI 36 to 96, as the diagram's table has them. */
const SPIKES = [[96, 5.6], [93, 6.8], [90, 8.2], [86, 10], [83, 12], [79, 15], [76, 18], [73, 22], [69, 27], [66, 33], [63, 39], [59, 47], [57, 56], [54, 68], [52, 82], [47, 100], [44, 120], [40, 150], [36, 180]];
export const spikes = midi => SPIKES.find(([from]) => midi >= from)[1] * 1e-9;
/** Which of the five groups a key belongs to, 5 being the lowest nine keys. */
export const group = key => 5 - Math.floor((key - 35) / 10);
/** What the two diagrams differ in, as far as a key is concerned. */
export const YEARS = { 1979: { '-12': -12, '-11.3': -11.3, '-18': -18, '-15': -15, '+13': 13, '+25': 25, '-25': -25, '-11.9': -11.9 }, 1976: { '-12': -9, '-11.3': -8.3, '-18': -15, '-15': -15, '+13': 13, '+25': 25, '-25': -25, '-11.9': -8.9 } };
/** What the tabs work into, where the amplifier isn't in the same netlist. */
export const LOAD = [{ id: 'load', t: 'R', n: ['STRINGS', 'gnd'], v: 5600 * 2200 / 7800 }];

/** One key through any of: 'tabs', 'brass', 'amplifier'. `finger`: a function of time, on above 6. */
export function played(midi, with_, { seconds, h = 1 / 192000, every = 1, probes, finger = 12, year = 1979, at = {}, set = {}, values = {}, sources = {}, extra = [], charge = {}, from = 0 }) {
  const V = YEARS[year], g = group(midi);
  const parts = netlist(['key', ...with_].map(k => c[k]), { ...V, 'SQ 8': square(hertz(midi), V['-12'], h), 'SQ 4': square(hertz(midi + 12), V['-12'], h), FINGER: finger, CUT: -24, ...(with_.includes('amplifier') ? { FADE: 15.6, ...(with_.includes('brass') ? {} : { BRASS: 0 }) } : {}), ...sources },
    { at: { 'SUSTAIN LENGTH': 0.5, ...at }, set: { VIOLA: 'on', VIOLIN: 'on', BRASS: 'off', ...set }, values: { dC8: spikes(midi), dC4: spikes(midi + 12), ...(year == 1976 ? { gR3K3: 1 } : {}), ...values },
      extra: [...(with_.includes('tabs') ? [{ id: 'to 8', t: 'R', n: ['OUT 8', `8-${g}`], v: 1 }, { id: 'to 4', t: 'R', n: ['OUT 4', `4-${g}`], v: 1 }] : []), ...(with_.includes('tabs') && !with_.includes('amplifier') ? LOAD : []), ...extra] });
  return { parts, ...run(parts, { seconds, h, every, probes, charge, from }) };
}
/** The size of harmonic `k` of `hz` in the last whole cycles of a trace. */
export function harmonic(y, h, hz, k = 1) {
  const cycles = Math.floor(y.length * h * hz), n = Math.round(cycles / hz / h), s = y.length - n; let a = 0, b = 0;
  for (let i = 0; i < n; i++) { const w = 2 * Math.PI * k * hz * i * h; a += y[s + i] * Math.cos(w); b += y[s + i] * Math.sin(w); }
  return 2 * Math.hypot(a, b) / n;
}
/** The bass: keys 36, 37 and 55 are the three that are drawn. `fingers`: a function of time or a number for each. */
export function bassed(fingers, { seconds, h = 1 / 192000, every = 1, probes, with_ = ['lowest', 'bass'], at = {}, set = {}, sources = {}, tones = [36, 37, 55], charge = {}, values = {}, extra = [] }) {
  const V = YEARS[1979], own = {}; [1, 2, 3].forEach((n, i) => { own[`TONE ${n}`] = square(hertz(tones[i]), -12, h); own[`FINGER ${n}`] = fingers[i]; });
  const parts = netlist(with_.map(k => c[k]), { ...V, ...own, '-5': -5, ...(with_.includes('amplifier') ? { FADE: 15.6, BRASS: 0 } : {}), ...sources }, { at: { 'VOLUME BASS': 1, ...at }, set: { CELLO: 'on', CONTRABASS: 'on', ...set }, values, extra: [...(with_.includes('amplifier') ? [] : LOAD), ...extra] });
  return { parts, ...run(parts, { seconds, h, every, probes, charge }) };
}

/* ---- the ensemble ---- */
/** The sweeps, from rest long gone. `h` may be coarse: nothing in there is faster than a few hundredths of a second but the squares' edges. */
export function swept({ seconds, h = 2e-4, lead = 6, probes = ['SWEEP 1', 'SWEEP 2', 'SWEEP 3'], values = {}, trims = {}, every = 1 }) {
  const parts = netlist([c.sweeps], {}, { values, trims, extra: [1, 2, 3].map(i => ({ id: `load ${i}`, t: 'R', n: [`SWEEP ${i}`, 'gnd'], v: 2.4e3 })) });   // R26 of each line, beside what R16 leads to
  const r = run(parts, { seconds: lead + seconds, h, every, probes, charge: { cC46: 1, cC100: 1 } }), cut = Math.round(lead / h / every);
  return { ...r, traces: r.traces.map(y => y.slice(cut)) };
}
/** The clock with the wire at its top held at some voltages: its frequency, and the current that its diodes push into the wire. */
const RUNNING = { mC18: -14, mC5: 19.2, mC1: 19.4 };
export function clocked(volts, values = {}) {
  return volts.map(v => {
    const h = 1e-7, parts = netlist([c.line], { '+21': 21, SWEEP: 0, DRY: 0, HOLD: v }, { values, extra: [{ id: 'held', t: 'R', n: ['HOLD', 'mR10.2'], v: 0.01 }] }).filter(p => !['mC25', 'mR16', 'mR10'].includes(p.id) && !/^mI|^m(R3[2-8]|C3[37]|C4|R4[589]|R5|TR[345]|P39|C2[34]|R29|R28)/.test(p.id));
    const r = run(parts, { seconds: 8e-4, h, probes: ['mTR2.1', 'mD13.1', 'mD15.1'], charge: { ...RUNNING, mC22: v } }), y = r.traces[0], up = [];
    for (let i = y.length >> 1; i < y.length; i++) if (y[i] > 10 && y[i - 1] <= 10) up.push(i);
    const a = up[0], b = up.at(-1); let q = 0; for (const [d, res] of [[1, 'mR4'], [2, 'mR14']]) { const j = r.traces[d]; for (let i = a; i < b; i++) { const over = j[i] - v; q += over > 0 ? 2.5e-9 * (Math.exp(over / (1.75 * 0.02585)) - 1) : 0; } }
    return { volts: v, hertz: (up.length - 1) / ((b - a) * h), amps: q / (b - a) };
  });
}
/** Reads between the lines of that table. */
export const between = (list, v, k) => { let i = 1; while (i < list.length - 1 && list[i].volts < v) i++; const a = list[i - 1], b = list[i]; return a[k] + (b[k] - a[k]) * (v - a.volts) / (b.volts - a.volts); };
/** From a sweep to the clock's frequency: the wire has R10, C25 with R16, and the clock's own current. */
export function clocking(sweep, h, table, { C25 = 220e-6, R16 = 680, R10 = 10e3, C22 = 220e-9, warm = 0 } = {}) {
  let wire = table[0].volts; for (let i = 0; i < 60; i++) wire += 0.3 * (21 + R10 * between(table, wire, 'amps') - wire);
  const rest = wire; let across = wire; const out = new Float32Array(sweep.length);
  for (let i = -Math.round(warm / h); i < sweep.length; i++) {
    const s = sweep[i < 0 ? sweep.length + i % sweep.length - (i % sweep.length ? 0 : sweep.length) : i], g = 1 / R16 + 1 / R10; let w = wire;
    for (let k = 0; k < 4; k++) w = (21 / R10 + (s + across) / R16 + between(table, w, 'amps')) / g;   // C22 follows within a millisecond
    across += h * ((w - s - across) / R16) / C25; wire = w; if (i >= 0) out[i] = between(table, w, 'hertz');
  }
  return { hertz: out, rest };
}
/** What new keys set off: `fingers` for two keys, with the amplifier if `with_` has it. */
export function triggered(fingers, { seconds, h = 2e-5, every = 1, probes, with_ = ['trigger'], at = {}, sources = {}, values = {}, set = {} }) {
  const parts = netlist(with_.map(k => c[k]), { ...YEARS[1979], 'FINGER 1': fingers[0], 'FINGER 2': fingers[1], ...sources }, { at: { CRESCENDO: 1, ...at }, values, set });
  return { parts, ...run(parts, { seconds, h, every, probes }) };
}
/** The bass, from the keys' clipped tone on. `off`: what the comparator says, a function of time or a number. */
export function voiced(midi, off, { seconds, h = 1 / 96000, every = 1, probes, at = {}, set = {}, values = {}, charge = {}, extra = LOAD }) {
  const tone = square(hertz(midi), -1.2, h), parts = netlist([c.bass], { ...YEARS[1979], 'BASS OFF': off, 'LOW TONE': step(t => 13.95 + tone(t)) }, { at: { 'VOLUME BASS': 1, ...at }, set: { CELLO: 'on', CONTRABASS: 'on', ...set }, values, extra });
  return { parts, ...run(parts, { seconds, h, every, probes, charge }) };
}

/* ---- a piece of music: the same circuits, in an order that spares work ---- */
/** The volts on C279 at which each gate's current is calculated, from a key that is down to one long let go. */
const HELD = [-18, -16.6, -15.4, -14.4, -13.6, -13, -12.6, -12.3, -12.05, -11.8, -11.4];
/** What comes out of a key's two gates, over one cycle, for each of those voltages, in amperes and added up from the cycle's start: so its mean over any stretch is a difference. */
export function gated(midi, { points = 512, values = {} } = {}) {
  const hz = hertz(midi), h = 1 / hz / points, n = points;
  const tables = HELD.map(v => {
    const r = played(midi, [], { seconds: 3 / hz, h, probes: ['OUT 8', 'OUT 4'], finger: 0, values, sources: { HOLD: v }, extra: [{ id: 'held', t: 'R', n: ['HOLD', 'gC279.1'], v: 0.01 }, ...[8, 4].map(f => ({ id: `load ${f}`, t: 'R', n: [`OUT ${f}`, 'gnd'], v: 1e4 }))] });
    return r.traces.map(y => { const o = new Float64Array(n + 1); for (let i = 0; i < n; i++) o[i + 1] = o[i] + y[y.length - n + i] / 1e4; return o; });
  });
  return { hz, at(which, from, to, held) {   // the mean between two places in the cycle, `from` below 1, at some volts on C279
    let i = 1; while (i < HELD.length - 1 && HELD[i] < held) i++; const mix = Math.min(1, Math.max(0, (held - HELD[i - 1]) / (HELD[i] - HELD[i - 1])));
    const read = (o, x) => { const w = Math.floor(x), p = (x - w) * n, k = p | 0; return w * o[n] + o[k] + (o[Math.min(n, k + 1)] - o[k]) * (p - k); }, a = tables[i - 1][which], b = tables[i][which];
    return (((read(a, to) - read(a, from)) * (1 - mix) + (read(b, to) - read(b, from)) * mix) / (to - from)) / n;
  } };
}
/** 185 steps later: what a delay line gives out while its clock changes, `clock` in hertz. As in the solver: a sample a cycle, held for half of it, and its rest for the other half. */
export function bucket(x, h, clock, stages = 185) {
  const half = [], when = [], y = new Float32Array(x.length); let phase = 0, k = 0;
  for (let i = 1; i < x.length; i++) { const was = phase; phase += 2 * h * clock(i); while (k + 1 <= phase) { k++; const f = (k - was) / (phase - was); when.push(i - 1 + f); half.push(k % 2 ? x[i - 1] + (x[i] - x[i - 1]) * f : 0); } }
  let j = 0; const out = i => { const s = i - stages; return s >= 0 && s % 2 === 0 ? half[s] : 0; };   // the first change is number 0, an odd one: a sample
  for (let i = 1; i < x.length; i++) { let at = i - 1, sum = 0; while (j < when.length && when[j] < i) { sum += (when[j] - at) * out(j - 1); at = when[j]; j++; } y[i] = 2 * (sum + (i - at) * out(j - 1)); }
  return y;
}
