// The circuits on the bench: how a drum is struck, and what the noise and the oscillators bring. The page, its checks and its numbers all use these.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';

/** A function of time from its corners [seconds, volts], and the same for ngspice. */
export const corners = list => { let k = 0; const f = t => { if (t < list[k][0]) k = 0; while (k < list.length - 2 && t >= list[k + 1][0]) k++; const [a, u] = list[k], [b, v] = list[k + 1]; return t <= a ? u : t >= b ? v : u + (v - u) * (t - a) / (b - a); }; return Object.assign(f, { edges: true, spice: `PWL(${list.map(([t, v]) => `${+t.toPrecision(9)} ${+v.toPrecision(6)}`).join('\n+ ')})` }); };
/** A recorded trace as a source; it rests at `rest` before. */
export const trace = (y, h, rest = 0) => Object.assign(t => { const x = t / h - 1, i = Math.floor(x); return x <= 0 || i + 1 >= y.length ? rest : y[i] + (y[i + 1] - y[i]) * (x - i); }, { get spice() { return `PWL(0 ${rest}\n+ ${Array.from(y, (v, i) => `${((i + 1) * h).toPrecision(9)} ${v.toPrecision(6)}`).join('\n+ ')})`; } });
/** Pulses of `v` volts at the times given, `wide` seconds long; those that overlap are one. */
export const pulses = (times, v, wide) => { const on = []; for (const t of [...times].sort((a, b) => a - b)) if (on.length && t < on.at(-1)[1] + 1e-5) on.at(-1)[1] = t + wide; else on.push([t, t + wide]); return corners([[0, 0], ...on.flatMap(([a, b]) => [[a, 0], [a + 1e-6, v], [b, v], [b + 1e-6, 0]]), [1e6, 0]]); };

const memo = new Map(), once = (key, make) => { if (!memo.has(key)) { if (memo.size > 24) memo.delete(memo.keys().next().value); memo.set(key, make()); } return memo.get(key); };
const mine = (o, sheet) => { const ids = new Set(c[sheet].parts.map(p => p.id)); return Object.entries(o.values ?? {}).filter(([k]) => ids.has(k)).sort(); };
const value = (o, sheet, id) => o.values?.[id] ?? c[sheet].parts.find(p => p.id === id).v;

/** What every circuit hangs on: ground and +15 V, so an op-amp's output goes from 1.3 to 13.7 V, and a comparator pulls down to ground. */
const SUPPLY = { '-15': 0, '+rail': 13.1, '-rail': 1.9, '+11.6': 11.63 };
/** How long a line stays low, seconds: about half a step at the tempo of the pattern. */
export const LOW = 0.06;
/** A trigger line: 22 kΩ to +5 V, and an output of the ROM that pulls it down through some 300 Ω at the times given. */
const line = (net, times) => ({ parts: [{ id: `${net}up`, t: 'R', n: [net, '+5'], v: 22e3 }, { id: `${net}rom`, t: 'S', n: [net, `${net}a`, `${net}on`] }, { id: `${net}low`, t: 'R', n: [`${net}a`, 'gnd'], v: 200 }], sources: { [`${net}on`]: pulses(times, 12, LOW) } });

/* ---- noise: random, but the same each time ---- */
const RATE = 96000;
/** Volts at the noise transistor, for 0.6 V of white noise with the trimmer in its middle. */
export const HISS = 6.2e-3;
export function random(n, seed = 0x80808) { let s = seed >>> 0; const next = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 2 ** 32; }; return Float32Array.from({ length: n }, () => (next() + next() + next() + next() + next() + next() - 3) * Math.SQRT2); }
/** White and low noise at 96,000 values a second; o.start picks another stretch of it. */
export const hiss = (seconds, o = {}) => once(`hiss ${seconds.toFixed(3)} ${JSON.stringify([mine(o, 'noise'), o.trims, o.start])}`, () => {
  const y = random(Math.ceil(seconds * RATE) + 4, 0x80808 + Math.round((o.start ?? 0) * 1000) * 7919).map(v => v * HISS), parts = netlist([c.noise], { ...SUPPLY, HISS: trace(y, 1 / RATE) }, { values: o.values, trims: o.trims });
  return run(parts, { seconds: seconds + 2 / RATE, h: 1 / RATE / 4, every: 4, probes: ['WN', 'PN'] });
});

/* ---- the eight oscillators ---- */
const PHASE = [0.83, 0.12, 0.31, 0.67, 0.05, 0.45, 0.58, 0.22];
/** For each oscillator: hertz, the share of the time that it is high, and how late the gates see it rise. */
export const pitches = (o = {}) => c.ring.eight.map(([C, , R, , VR, vv, , [Rp], out]) => {
  const v = id => value(o, 'ring', id), t = v(R) + vv * (o.trims?.[VR] ?? c.ring.parts.find(p => p.id === VR).at), [up, down] = c.ring.times(v(C), t, v(Rp), out ? v(out[0]) : 0), late = out ? v(Rp) * v(out[0]) * Math.LN2 : 0;
  return { hz: 1 / (up + down), duty: up / (up + down), late };
});
const place = (p, i, t, o) => t * p[i].hz + PHASE[i] + p[i].hz * (o.start ?? 0), seen = ({ hz, duty, late }, q) => { const x = q - Math.floor(q); return x >= late * hz && x < duty; };
/** The times at which the gates see one of the first `most` oscillators turn over, between `from` and `to`. */
const turns = (p, most, from, to, o) => { const cuts = []; for (let i = 0; i < most; i++) { const { hz, duty, late } = p[i], a = place(p, i, from, o); for (let w = Math.floor(a); w <= place(p, i, to, o); w++) for (const e of [late * hz, duty]) { const t = from + (w + e - a) / hz; if (t > from && t < to) cuts.push(t); } } return cuts.sort((x, y) => x - y); };
/** The ring's first output: behind the follower, a volt or two at every moment, with its edges where they are. */
export const ring1 = (seconds, o = {}) => once(`ring1 ${seconds.toFixed(4)} ${JSON.stringify([mine(o, 'ring'), o.trims, o.start])}`, () => {
  const p = pitches(o), weigh = ['R238', 'R239', 'R240'].map(r => 1 / value(o, 'ring', r)), all = weigh[0] + weigh[1] + weigh[2], T = Float64Array.from([0, ...turns(p, 6, 0, seconds, o), seconds + 1]), n = T.length - 1;
  const V = Float32Array.from({ length: n }, (_, k) => { const m = (T[k] + T[k + 1]) / 2; let sum = 0; for (let i = 0; i < 3; i++) if (seen(p[2 * i], place(p, 2 * i, m, o)) !== seen(p[2 * i + 1], place(p, 2 * i + 1, m, o))) sum += weigh[i]; return Math.max(0, 5 * sum / all - 0.62); });
  let k = 0; const f = t => { if (t <= 0) return 1.9; while (k > 0 && t < T[k]) k--; while (k < n - 1 && t >= T[k + 1]) k++; return V[k]; };
  return Object.assign(f, { edges: true, get spice() { return corners([[0, 1.9], ...[...V].flatMap((v, k) => [[T[k] + 1e-8, v], [Math.max(T[k] + 2e-8, T[k + 1]), v]])]).spice; } });
});
/** The three parts of the ring's second output, as means over steps of `h`: what the gate makes of the seventh and the eighth, and each by itself. The seventh rises slowly. */
export const ring2 = (seconds, h, o = {}) => once(`ring2 ${seconds.toFixed(4)} ${h} ${JSON.stringify([mine(o, 'ring'), o.trims, o.start])}`, () => {
  const p = pitches(o), n = Math.ceil(seconds / h) + 4, [pair, seven, eight] = [0, 0, 0].map(() => new Float32Array(n)), tau = value(o, 'ring', 'R230') * value(o, 'ring', 'C203'), still = { hz: 1e-9, duty: 0, late: 0 };
  const cuts = [0, ...turns(p.map((x, i) => i > 5 ? x : still), 8, 0, n * h, o), n * h];
  let k = 0; for (let j = 1; j < cuts.length; j++) for (let a = cuts[j - 1]; a < cuts[j];) {
    while ((k + 1) * h <= a + 1e-12) k++; const b = Math.min(cuts[j], (k + 1) * h), w = (b - a) / h, m = (a + b) / 2, x = place(p, 6, m, o), y = x - Math.floor(x), hi = seen(p[7], place(p, 7, m, o)); if (k >= n || b <= a) break;
    if (seen(p[6], x) !== hi) pair[k] += 5 * w; if (hi) eight[k] += 5 * w; if (y < p[6].duty) seven[k] += 5 * w * (1 - Math.exp(-y / p[6].hz / tau)); a = b;
  }
  return { pair, seven, eight };
});

/* ---- a voice, struck ---- */
const beside = (a, b) => a * b / (a + b), load = v => beside(10e3, v);
/** The high tom's values in the low one's circuit; one more resistor lies beside its diodes. */
const HIGH = { values: { C56: 0.056e-6, C57: 0.056e-6, R98: 2.2e6, R99: 1e6, R103: 1e6, R121: 680e3 }, trims: { VR7: 0.48 }, extra: [{ id: 'R117', t: 'R', n: ['C55.2', 'IC4a.3'], v: 2.2e6 }] };
const SHARED = new Set(['C97', 'IC9b', 'IC9b~hi', 'IC9b~lo', 'R165', 'R166', 'R167', 'C98', 'R168']);
/** What each voice needs: its drawing, its output, the lines that strike it, what else hangs there, what feeds it, and the seconds that run before the first blow. */
export const VOICES = {
  bass: { out: 'BASS', load: 56e3, extra: [{ id: 'OTHER', t: 'R', n: ['R31.2', 'gnd'], v: 69e3 }] },
  snare: { out: 'SNARE', load: 33e3, noise: ['WN'], fine: 2, lead: 0.02 },
  tom: { out: 'TOM', load: 39e3, noise: ['PN'], lead: 0.02, fine: 2, extra: [{ id: 'OTHER', t: 'R', n: ['R127.2', 'gnd'], v: 14.7e3 }] },
  rim: { out: 'RIM', load: 22e3, lines: { rim: 'LINE', claves: 'LINE 2' }, fine: 4 },
  bell: { out: 'RIM', load: 22e3, ring: 2, fine: 4, lead: 0.02 },
  cymbal: { out: 'CYMBAL', load: 2.2e3, ring: 1, fine: 4, lead: 0.02 },
  hats: { out: 'HAT', load: 22e3, ring: 1, fine: 4, lead: 0.03, lines: { closed: 'LINE', open: 'LINE 2' } },
};
/** Strikes a voice at `hits` [{t, on}], `on` being the line where it has two; the traces begin at 0, after what the voice needs to warm up. o: values, at, trims, set, high (the high tom),
 * and start, the time at which noise and oscillators are joined. The traces have 96,000 values a second; between two, `fine` steps are calculated. With h given, that is the step and there is a value for each. */
export function play(name, hits, seconds, probes, { h: own, fine = VOICES[name].fine ?? 1, extra = [], sources = {}, high, ...o } = {}) {
  const v = VOICES[name], every = own ? 1 : fine, h = own ?? 1 / RATE / fine, lead = v.lead ?? 1e-3, all = lead + seconds, feed = { ...SUPPLY }, more = [...(v.extra ?? []), { id: 'KNOB', t: 'R', n: [v.out, 'gnd'], v: load(v.load) }]; let missed = 0;
  if (v.noise) { const { traces: n, missed: m } = hiss(all, o); missed += m; for (const k of v.noise) feed[k] = trace(n[k === 'WN' ? 0 : 1], 1 / RATE, 7.5); }
  if (v.ring) {
    if (v.ring === 1) feed['RING 1'] = ring1(all, o);
    else for (const [i, [k, R]] of [['pair', 'R242'], ['seven', 'R243'], ['eight', 'R244']].entries()) { feed[`TONE ${i}`] = trace(ring2(all, h, o)[k], h, 2.5); more.push({ id: `${R}~`, t: 'R', n: [`TONE ${i}`, 'RING 2'], v: value(o, 'ring', R) }); }
  }
  if (name === 'hats') feed.RESET = corners([[0, 0], [1e-3, 0], [1.1e-3, 15], [1e6, 15]]);
  for (const [on, net] of Object.entries(v.lines ?? { on: 'LINE' })) { const l = line(net, hits.filter(x => !v.lines || (x.on ?? Object.keys(v.lines)[0]) === on).map(x => x.t + lead)); more.push(...l.parts); Object.assign(feed, l.sources); }
  if (high) { o.values = { ...o.values, ...HIGH.values }; o.trims = { ...o.trims, ...HIGH.trims }; more.push(...HIGH.extra); }
  const sheets = name === 'bell' ? [c.bell, c.rim] : [c[name]], own2 = new Set(c.bell.parts.map(p => p.id)), ids = new Set(more.map(p => p.id));
  let parts = netlist(sheets, { ...feed, ...sources }, { ...o, extra: [...more, ...extra] }); if (name === 'bell') parts = parts.filter(p => p.t === 'V' || SHARED.has(p.id) || own2.has(p.id.split('~')[0]) || ids.has(p.id));
  const r = run(parts, { seconds: all, h, every, probes }), skip = Math.round(lead / h / every);
  return { parts, lead, missed: r.missed + missed, traces: r.traces.map(y => y.slice(skip)) };
}

/* ---- the mixer ---- */
/** What a channel that is silent has above its knob. */
const QUIET = { BASS: 1e3, SNARE: 1e3, TOM: 1e3, RIM: 1e3, CYMBAL: 15e3, HAT: 5.7e3 };
/** The mixer with volts at some knobs' tops {BASS: samples, ...} of `rate` a second. stop: the seconds at which the machine is stopped. */
export function mixed(tops, rate, seconds, probes, { stop, ...o } = {}) {
  const feed = Object.fromEntries(Object.entries(tops).map(([k, y]) => [k, trace(y, 1 / rate, y[0])])), extra = Object.entries(QUIET).filter(([k]) => !tops[k]).flatMap(([k, v]) => k === 'HAT' ? [{ id: 'QHATc', t: 'C', n: [k, 'QHAT'], v: 0.015e-6 }, { id: 'QHAT', t: 'R', n: ['QHAT', 'gnd'], v }] : [{ id: `Q${k}`, t: 'R', n: [k, 'gnd'], v }]);
  const ids = new Set(c.mixer.parts.map(p => p.id)), parts = netlist([c.mixer], { ...SUPPLY, RESET: stop === undefined ? 15 : corners([[0, 15], [stop, 15], [stop + 1e-5, 0], [1e6, 0]]), ...feed }, { values: Object.fromEntries(Object.entries(o.values ?? {}).filter(([k]) => ids.has(k))), at: o.at, extra });
  return { parts, ...run(parts, { seconds, h: 1 / rate, probes }) };
}

/* ---- reading a trace ---- */
export const ends = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return [a, b]; };
export const swing = y => { const [a, b] = ends(y); return b - a; };
/** Hertz between `from` and `to` seconds, by where the trace rises through its middle. */
export function hertz(y, h, from = 0, to = y.length * h) {
  const z = y.slice(Math.round(from / h), Math.round(to / h)), mean = z.reduce((a, v) => a + v, 0) / z.length, up = []; for (let i = 1; i < z.length; i++) if (z[i] > mean && z[i - 1] <= mean) up.push(i - (z[i] - mean) / (z[i] - z[i - 1]));
  return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
}
/** Seconds until the swing within `wide` seconds stays below `share` of its largest. */
export function tenth(y, h, wide = 0.02, share = 0.1) { const n = Math.round(wide / h), s = []; for (let i = 0; i + n <= y.length; i += Math.max(1, n >> 2)) s.push([i, swing(y.subarray ? y.subarray(i, i + n) : y.slice(i, i + n))]); const top = Math.max(...s.map(x => x[1])); const last = s.findLast(x => x[1] > share * top); return last ? (last[0] + n / 2) * h : 0; }
