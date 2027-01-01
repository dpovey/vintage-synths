// What the lessons on volts calculate. The page, its numbers and the check against ngspice use the same.
import { netlist } from '../../engine/sheet.js';
import { Solver } from '../../engine/solver.js';
import { Voice, timed, swing } from '../../engine/live.js';
import * as c from './circuits.js';
import { chain } from './chain.js';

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

/* ---- lesson 7 ---- */
export const WIRED = { compare: c.compare, pull: c.pull, marks: c.marks, copy: c.copy, amplify: c.amplify };
export const PURE = 440;
export const LIMIT = 13.5;   // about as far as the output goes
const through = (values, at) => ({ values, at: { mark: at } });
/** An op-amp's drawing as a netlist, for a tone of `amp` volts, the resistors' `values` and the knob. */
export const wired = (kind, amp, values = {}, at = .3) => netlist([WIRED[kind]], { in: { hz: PURE, amp, mid: 0 } }, through(values, at));
/** What goes in and comes out, once it has settled: two and a bit rounds of the tone, from where it rises, a value each `h` seconds, and a whole number of rounds for its harmonics. `from`: volts that its capacitors start with, where settling would take the first moment for the rest. `rounds`: how many go by first. */
export function traces(parts, nets, hz, seconds, fine = 8, from, rounds = 3) {
  const n = Math.round(48000 * fine / hz), h = 1 / hz / n, s = new Solver(parts.map(p => ({ ...p, v: p.t === 'V' ? swing(p.v) : p.v })), h); let t = 0; const ys = nets.map(() => []); if (from === undefined) s.settle(0, 1); else for (const k of s.caps) k.v1 = k.v2 = from;
  for (let i = 0; i < rounds * n; i++) s.step(t += h); for (let i = 0; i <= Math.max(n, Math.ceil(seconds / h)); i++) { nets.forEach((x, j) => ys[j].push(s.volts(x))); s.step(t += h); } return { h, n, ys, missed: s.missed };
}
/** The strength of harmonic k of the first `n` values. */
export const harmonic = (y, n, k) => { let a = 0, b = 0; for (let i = 0; i < n; i++) { const q = 2 * Math.PI * k * i / n; a += y[i] * Math.cos(q); b += y[i] * Math.sin(q); } return 2 * Math.hypot(a, b) / n; };
/** The three tones that the mixer gets: which net, its name, hertz, volts. */
export const CHORD = [['a', 'A', 440, 4], ['b', 'C♯', 440 * 2 ** (4 / 12), 1], ['c', 'E', 440 * 2 ** (7 / 12), 0.25]];
/** How many volts of each come out: the circuit's own gain for each, times what goes in. */
export const mixed = values => CHORD.map(([net, , , amp]) => Math.abs(rest(c.mixer, Object.fromEntries(CHORD.map(([n]) => [n, +(n === net)])), { values })('out') - rest(c.mixer, { a: 0, b: 0, c: 0 }, { values })('out')) * amp);

/** The same three, picked out of what really comes out: they differ from `mixed` once the op-amp has reached its supply. */
export const measured = values => { const { h, ys: [y] } = traces(jobs.mixer(values).parts, ['out'], PURE, .05, 1), n = y.length - 1; return CHORD.map(([, , hz]) => { let a = 0, b = 0, all = 0; for (let i = 0; i <= n; i++) { const w = 1 - Math.cos(2 * Math.PI * i / n), q = 2 * Math.PI * hz * h * i; a += w * y[i] * Math.cos(q); b += w * y[i] * Math.sin(q); all += w; } return 2 * Math.hypot(a, b) / all; }); };

/* ---- lesson 8 ---- */
export const LOW = 110;
/** One round of a wave made of harmonics, `of(k)` the strength of each, those above `most` hertz left out. */
export const round = (hz, of, most = 16000, n = 1024) => { const y = new Array(n).fill(0); for (let k = 1; k * hz <= most; k++) for (let i = 0; i < n; i++) y[i] += of(k) * Math.sin(2 * Math.PI * k * i / n); return y.map(v => +v.toFixed(5)); };
export const sawing = k => 2 / Math.PI / k;   // a saw of 1 V each way
const SAW = { hz: LOW, wave: round(LOW, sawing) };
export const cutoff = (R, C = 10e-9) => 1 / (2 * Math.PI * R * C);
/** A filter's netlist, of `n` stages. */
export const stages = (n, high, copied, R, source = SAW) => netlist([chain(n, high, copied)], { in: source }, { values: Object.fromEntries(Array.from({ length: n }, (_, k) => [`R${k + 1}`, R])) });
/** What a circuit of resistors, capacitors and followers makes of a pure tone: [real, imaginary] at `out` for 1 V at `in`. */
export function passes(parts, hz, out = 'out') {
  const nets = [...new Set(parts.flatMap(p => p.t === 'B' ? [...p.n, `${p.id}~`] : p.n))].filter(x => x !== 'gnd' && x !== 'in'), at = new Map(nets.map((x, i) => [x, i])), N = nets.length, w = 2 * Math.PI * hz, m = nets.map(() => Array.from({ length: N + 1 }, () => [0, 0]));
  const add = (r, col, re, im) => { if (r === undefined) return; if (col === 'in') { m[r][N][0] -= re; m[r][N][1] -= im; } else if (col !== 'gnd') { const q = m[r][at.get(col)]; q[0] += re; q[1] += im; } }, join = (a, b, re, im) => { for (const [x, y] of [[a, b], [b, a]]) { add(at.get(x), x, re, im); add(at.get(x), y, -re, -im); } };
  for (const p of parts) { if (p.t === 'R') join(p.n[0], p.n[1], 1 / p.v, 0); if (p.t === 'C') join(p.n[0], p.n[1], 0, w * p.v); if (p.t === 'B') { const q = `${p.id}~`; join(q, p.n[1], .01, 0); const r = at.get(q); m[r] = m[r].map(() => [0, 0]); add(r, q, 1, 0); add(r, p.n[0], -1, 0); } }
  const mul = ([a, b], [x, y]) => [a * x - b * y, a * y + b * x], div = ([a, b], [x, y]) => { const d = x * x + y * y; return [(a * x + b * y) / d, (b * x - a * y) / d]; };
  for (let i = 0; i < N; i++) { let top = i; for (let j = i + 1; j < N; j++) if (Math.hypot(...m[j][i]) > Math.hypot(...m[top][i])) top = j; [m[i], m[top]] = [m[top], m[i]]; for (let j = 0; j < N; j++) if (j !== i && (m[j][i][0] || m[j][i][1])) { const f = div(m[j][i], m[i][i]); for (let k = i; k <= N; k++) { const q = mul(f, m[i][k]); m[j][k] = [m[j][k][0] - q[0], m[j][k][1] - q[1]]; } } }
  const o = at.get(out); return div(m[o][N], m[o][o]);
}
export const dB = x => 20 * Math.log10(Math.max(1e-6, Math.abs(x)));
/** How strong the saw's second harmonic comes out beside its first, in decibels. */
export const second = parts => dB(Math.hypot(...passes(parts, 2 * LOW)) / 2 / Math.hypot(...passes(parts, LOW)));
/** Pulses of 5 V that last `LAST` seconds each, so many a second. */
export const LAST = 0.005;
export const pulses = hz => ({ hz, wave: Array.from({ length: 1000 }, (_, i) => i < LAST * hz * 1000 ? 5 : 0) });

/** What can be heard or seen live on the page: a figure's circuit as a job for a Voice, with sources and contacts as they stand. */
export const jobs = {
  volume: at => ({ parts: netlist([c.volume], { in: TONE }, {}).map(p => p.id === 'P1' ? { ...p, at } : p), out: 'out', full: 1, probes: ['out'] }),
  ladder: on => ({ parts: netlist([c.ladder], bits(on)), out: 'out', steer: TUNE, probes: ['out'], settle: true }),
  fill: (swapped, key, values) => ({ parts: netlist([swapped ? c.edge : c.fill], {}, { values, set: { key } }), out: 'c', steer: SLIDE, probes: ['c'], settle: true }),
  store: (has, gulp) => ({ parts: netlist([has ? c.stored : c.bare], NINE, { set: { gulp } }), out: 's', steer: SAG, probes: ['s'], settle: true }),
  oscillator: (values, fine) => ({ parts: beating(values), out: 'o', full: 5, probes: ['c', 'o'], fine }),
  opamp: (kind, amp, values, at) => ({ parts: wired(kind, amp, values, at), out: 'out', full: LIMIT, probes: [], fine: kind === 'marks' ? 8 : 4, mean: true, settle: true }),
  mixer: values => ({ parts: netlist([c.mixer], Object.fromEntries(CHORD.map(([n, , hz, amp]) => [n, { hz, amp, mid: 0 }])), { values }), out: 'out', full: LIMIT, probes: [], fine: 4, mean: true, settle: true }),
  filter: (n, high, copied, R) => ({ parts: stages(n, high, copied, R), out: 'out', full: 1, probes: [], fine: 4, mean: true, settle: true }),
  average: (hz, R) => ({ parts: netlist([c.average], { in: pulses(hz) }, { values: { R1: R } }), out: 'out', steer: SLIDE, probes: ['in', 'out'] }),
};
export const listen = (job, seconds, rate = 48000) => { const v = new Voice(job, rate), y = new Float32Array(Math.round(seconds * rate)); v.fill(y); return { y, voice: v }; };
