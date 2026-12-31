// The circuits on the bench: how a drum is struck, and what the noise and the oscillators bring. The page, its checks and its numbers all use these.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';

/** A function of time from its corners [seconds, volts], and the same for ngspice. */
export const corners = list => { let k = 0; const f = t => { if (t < list[k][0]) k = 0; while (k < list.length - 2 && t >= list[k + 1][0]) k++; const [a, u] = list[k], [b, v] = list[k + 1]; return t <= a ? u : t >= b ? v : u + (v - u) * (t - a) / (b - a); }; return Object.assign(f, { edges: true, spice: `PWL(${list.map(([t, v]) => `${+t.toPrecision(9)} ${+v.toPrecision(6)}`).join('\n+ ')})` }); };
/** A recorded trace as a source; it rests at `rest` before. */
export const trace = (y, h, rest = 0) => Object.assign(t => { const x = t / h - 1, i = Math.floor(x); return x <= 0 || i + 1 >= y.length ? rest : y[i] + (y[i + 1] - y[i]) * (x - i); }, { get spice() { return `PWL(0 ${rest}\n+ ${Array.from(y, (v, i) => `${((i + 1) * h).toPrecision(9)} ${v.toPrecision(6)}`).join('\n+ ')})`; } });
/** Pulses of `v` volts at the times given, `wide` seconds long. */
export const pulses = (times, v, wide, low = 0) => corners([[0, low], ...times.flatMap((t, i) => { const u = Array.isArray(v) ? v[i] : v; return [[t, low], [t + 2e-6, u], [t + wide, u], [t + wide + 2e-6, low]]; }), [1e6, low]]);

const memo = new Map(), once = (key, make) => { if (!memo.has(key)) { if (memo.size > 24) memo.delete(memo.keys().next().value); memo.set(key, make()); } return memo.get(key); };
const mine = (o, sheet) => { const ids = new Set(c[sheet].parts.map(p => p.id)); return Object.entries(o.values ?? {}).filter(([k]) => ids.has(k)).sort(); };

/** How long the common trigger is. */
export const PULSE = 1e-3;
/** The first drawing with a step of its own: gives what is asked for. */
export function triggered(accent, seconds, probes, { h = 2e-6, start = 0.5e-3, ...o } = {}) {
  const low = corners([[0, 5], [start, 5], [start + 1e-6, 0], [start + PULSE, 0], [start + PULSE + 1e-6, 5], [1e6, 5]]);
  const parts = netlist([c.trigger], { CLOCK: low, AC: accent ? 5 : 0, 'BD DATA': pulses([start / 2], 5, 2e-3) }, { ...o, extra: [{ id: 'LOAD', t: 'R', n: ['T', 'gnd'], v: 10e3 }] });
  return { parts, h, ...run(parts, { seconds, h, probes }) };
}
/** The heights of the two pulses: on the main board and, behind IC2, on the voicing board. */
export const heights = (accent, o = {}) => once(`heights ${accent} ${JSON.stringify([mine(o, 'trigger'), accent ? o.at?.ACCENT : 0])}`, () => { const r = triggered(accent, 1.3e-3, ['TRIG', 'TRIG 2'], { values: o.values, at: o.at }); return { volts: r.traces.map(y => y[Math.floor(y.length * 0.9)]), missed: r.missed }; });

/** One voice's gate, from the common pulse to the net the drum hangs on. */
const gate = (name, to, trig, r3) => [
  { id: `${name}R1`, t: 'R', n: [`${name}DATA`, `${name}B`], v: 22e3 }, { id: `${name}R2`, t: 'R', n: [`${name}B`, 'gnd'], v: 10e3 }, { id: `${name}Q1`, t: 'Q', n: [`${name}C`, `${name}B`, 'gnd'] },
  { id: `${name}R3`, t: 'R', n: [`${name}C`, `${name}P`], v: r3 }, { id: `${name}R4`, t: 'R', n: [`${name}P`, trig], v: 4.7e3 }, { id: `${name}Q2`, t: 'Q', pnp: true, n: [to, `${name}P`, trig] },
];
/** Hits [{t, hard}] at the net `to`. */
function struck(hits, to, name, metal, o) {
  const h = hits.map(x => heights(!!x.hard, o)), v = h.map(x => x.volts[metal ? 1 : 0]);
  return { missed: Math.max(0, ...h.map(x => x.missed)), parts: gate(name, to, `${name}TRIG`, metal ? 22e3 : 10e3), sources: { [`${name}TRIG`]: pulses(hits.map(x => x.t), v, PULSE), [`${name}DATA`]: pulses(hits.map(x => Math.max(1e-6, x.t - 2e-4)), 5, PULSE + 4e-4) } };
}

/* ---- noise: random, but the same each time ---- */
const RATE = 96000;
/** Volts at the noise transistor, loud enough that TP4 has 130 mV with the trimmer in its middle. */
export const HISS = 3.54e-3;
export function random(n, seed = 0x80808) { let s = seed >>> 0; const next = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; }; return Float32Array.from({ length: n }, () => (next() + next() + next() + next() + next() + next() - 3) * Math.SQRT2); }
/** WN and PN at 96,000 values a second; o.start picks another stretch of the noise. */
export const hiss = (seconds, o = {}) => once(`hiss ${seconds.toFixed(3)} ${JSON.stringify([mine(o, 'noise'), o.trims, o.start])}`, () => {
  const y = random(Math.ceil(seconds * RATE) + 4, 0x80808 + Math.round((o.start ?? 0) * 1000) * 7919).map(v => v * HISS), parts = netlist([c.noise], { HISS: trace(y, 1 / RATE) }, { values: o.values, trims: o.trims });
  return run(parts, { seconds: seconds + 2 / RATE, h: 1 / RATE / 4, every: 4, probes: ['WN', 'PN'] });
});

/* ---- the six oscillators and their bands ---- */
const PHASE = [0, 0.31, 0.67, 0.12, 0.83, 0.45], RC = [['vC6', 'vR44', 'vTM1'], ['vC5', 'vR45', 'vTM2'], ['vC4', 'vR43'], ['vC3', 'vR42'], ['vC2', 'vR41'], ['vC1', 'vR40']];
/** Hertz and the share of the time that each is high, from its capacitor and resistor. */
export const pitches = (o = {}) => {
  const of = id => c.metal.parts.find(p => p.id === id), v = id => o.values?.[id] ?? of(id).v;
  return RC.map(([C, R, TM]) => { const { high, up, down } = of('vIC1a'), rise = Math.log((high - down) / (high - up)), fall = Math.log(up / down), r = v(R) + (TM ? 220e3 * (o.trims?.[TM] ?? of(TM).at) : 0); return { hz: 1 / (r * v(C) * (rise + fall)), duty: rise / (rise + fall) }; });
};
/** A square of 0 to 5 V, each value the mean over the step before it, so its edges are in place between steps. */
const square = ({ hz, duty }, phase, h) => { const sum = p => Math.floor(p) * duty + Math.min(p - Math.floor(p), duty); return t => t <= 0 ? 5 * duty : 5 * (sum(t * hz + phase) - sum((t - h) * hz + phase)) / (h * hz); };
export const squares = (h, o) => Object.fromEntries(pitches(o).map((p, i) => [`OSC ${i + 1}`, square(p, PHASE[i] + p.hz * (o?.start ?? 0), h)]));
/** The high and the low band. The oscillators' own parts are left out: their pitch is known. */
export const bands = (seconds, h, o = {}) => once(`bands ${seconds.toFixed(3)} ${h} ${JSON.stringify([mine(o, 'metal'), o.trims, o.start])}`, () => {
  const own = new Set(RC.flat()), parts = netlist([c.metal], squares(h, o), { values: o.values }).filter(p => p.t !== 'I' && !own.has(p.id));
  return run(parts, { seconds: seconds + 2 * h, h, probes: ['HIGH', 'LOW'] });
});

/* ---- a voice, struck ---- */
/** What each voice needs: its output, what feeds it, and the seconds that must have run before the first blow. The clap is struck once `before`: until it has been, C138 is empty and a plain clap has no tail. */
export const VOICES = {
  bass: { out: 'BD OUT' }, snare: { out: 'SD OUT', fine: 2, noise: ['WN'], lead: 0.02 }, tom: { out: 'LT OUT', noise: ['PN'], lead: 0.02 }, rim: { out: 'RS OUT', fine: 8 }, clap: { out: 'CP OUT', fine: 2, noise: ['WN'], lead: 0.3, before: true }, maracas: { out: 'MA OUT', fine: 4, noise: ['WN'], lead: 0.05 },
  bell: { out: 'CB OUT', metal: true, squares: true, lead: 0.05 }, cymbal: { out: 'CY OUT', metal: true, bands: ['HIGH', 'LOW'], fine: 4, lead: 0.08 }, hats: { out: 'OH OUT', metal: true, bands: ['HIGH'], fine: 4, lead: 0.08 },
};
/** Strikes a voice at `hits` [{t, hard, closed}]; the traces begin at 0, after what the voice needs to warm up. o: values, at, trims, set, and start, the time at which noise and oscillators are joined.
 * The traces have 96,000 values a second; between two, `fine` steps are calculated. With h given, that is the step and there is a value for each. */
export function play(name, hits, seconds, probes, { h: own, fine = VOICES[name].fine ?? 1, extra = [], sources = {}, ...o } = {}) {
  const v = VOICES[name], every = own ? 1 : fine, h = own ?? 1 / 96000 / fine, lead = v.lead ?? 1e-3, all = lead + seconds, late = [...(v.before ? [{ t: 2e-3, hard: hits[0].hard }] : []), ...hits.map(x => ({ ...x, t: x.t + lead }))], feed = {}; let missed = 0;
  if (v.noise) { const { traces: n, missed: m } = hiss(all, o); missed += m; for (const k of v.noise) feed[k] = trace(n[k === 'WN' ? 0 : 1], 1 / RATE); }
  if (v.squares) { const s = squares(h, o); feed['OSC 1'] = s['OSC 1']; feed['OSC 2'] = s['OSC 2']; }
  if (v.bands) { const { traces: b, missed: m } = bands(all, h, o); missed += m; for (const k of v.bands) feed[k] = trace(b[k === 'HIGH' ? 0 : 1], h); }
  const on = name === 'hats' ? [struck(late.filter(x => !x.closed), 'OPEN', 'GO', true, o), struck(late.filter(x => x.closed), 'CLOSED', 'GC', true, o)] : [struck(late, 'T', 'G', v.metal, o)];
  const parts = netlist([c[name]], { ...feed, ...Object.assign({}, ...on.map(x => x.sources)), ...sources }, { ...o, extra: [...on.flatMap(x => x.parts), ...extra] });
  const r = run(parts, { seconds: all, h, every, probes }), skip = Math.round(lead / h / every);
  return { parts, lead, missed: r.missed + missed + on.reduce((a, x) => a + x.missed, 0), traces: r.traces.map(y => y.slice(skip)) };
}

/* ---- reading a trace ---- */
export const ends = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return [a, b]; };
export const swing = y => { const [a, b] = ends(y); return b - a; };
/** Hertz between `from` and `to` seconds, by where the trace rises through its middle. */
export function hertz(y, h, from = 0, to = y.length * h) {
  const z = y.slice(Math.round(from / h), Math.round(to / h)), mean = z.reduce((a, v) => a + v, 0) / z.length, up = []; for (let i = 1; i < z.length; i++) if (z[i] > mean && z[i - 1] <= mean) up.push(i - (z[i] - mean) / (z[i] - z[i - 1]));
  return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
}
/** Seconds until the swing within `wide` seconds stays below a tenth of its largest, as the service notes measure decay. */
export function tenth(y, h, wide = 0.02, share = 0.1) { const n = Math.round(wide / h), s = []; for (let i = 0; i + n <= y.length; i += Math.max(1, n >> 2)) s.push([i, swing(y.subarray ? y.subarray(i, i + n) : y.slice(i, i + n))]); const top = Math.max(...s.map(x => x[1])); const last = s.findLast(x => x[1] > share * top); return last ? (last[0] + n / 2) * h : 0; }
