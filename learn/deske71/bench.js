// The circuits on the bench: which sheets and sources each experiment of the page needs. The page, its checks and its numbers all use these.
import { netlist } from '../engine/sheet.js';
import { Solver, run, net, VT } from '../engine/solver.js';
import * as c from './circuits.js';

export const step = (fn, spice, edges = false) => Object.assign(fn, { spice, edges });
/** A function of time from its corners [seconds, volts], and the same for ngspice. */
export const corners = list => { let k = 0; return step(t => { if (t < list[k][0]) k = 0; while (k < list.length - 2 && t >= list[k + 1][0]) k++; const [a, u] = list[k], [b, v] = list[k + 1]; return t <= a ? u : t >= b ? v : u + (v - u) * (t - a) / (b - a); }, `PWL(${list.map(([t, v]) => `${+t.toPrecision(9)} ${+v.toPrecision(6)}`).join('\n+ ')})`, true); };
export const sine = (hz, v, dc = 0) => step(t => dc + (t <= 0 ? 0 : v * Math.sin(2 * Math.PI * hz * t)), `SIN(${dc} ${v} ${hz})`);
/** A trace used as the next sheet's input: `y` with `dt` seconds between its values. */
export const played = (y, dt) => step(t => { const x = t / dt - 1, i = Math.floor(x), f = x - i; return x <= 0 ? y[0] : i >= y.length - 1 ? y[y.length - 1] : y[i] + f * (y[i + 1] - y[i]); }, null);

export const ends = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return [a, b]; };
export const swing = y => { const [a, b] = ends(y); return b - a; };
export const mean = y => y.reduce((a, v) => a + v, 0) / y.length;
export function hertz(y, h) {
  const [lo, hi] = ends(y), mid = (lo + hi) / 2, up = []; for (let i = 1; i < y.length; i++) if (y[i] > mid && y[i - 1] <= mid) up.push(i - (y[i] - mid) / (y[i] - y[i - 1]));
  return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
}
/** The strength of one frequency in a trace's end, over whole cycles, and its phase. */
export function tone(y, hz, h, cycles = Math.floor(y.length * h * hz)) {
  const n = Math.round(cycles / hz / h), k = y.length - n, m = mean(y.slice(k)); let a = 0, b = 0;
  for (let i = 0; i < n; i++) { const w = 2 * Math.PI * hz * (k + i + 1) * h; a += (y[k + i] - m) * Math.cos(w); b += (y[k + i] - m) * Math.sin(w); }
  return Object.assign([2 * b / n, 2 * a / n], { size: 2 * Math.hypot(a, b) / n });
}

/** A zener diode, or a transistor that serves as one: a junction one way, and from `volts` on also the other way. The solver takes no steeper one: `volts` over `nn` times 26 mV has to stay below 40. */
const back = (id, [from, to], volts, nn) => ({ id, t: 'D', is: 1e-3 / Math.exp(volts / (nn * VT)), nn, n: [to, from] });
const zeners = parts => parts.flatMap(p => p.breaks ? [{ id: `${p.id}~f`, t: 'D', is: 1e-14, nn: 1, n: [p.n[1], p.n[2]] }, back(`${p.id}~z`, [p.n[1], p.n[2]], p.breaks, 8.5)] : p.zener ? [p, back(`${p.id}~z`, p.n, p.zener, 6.5)] : [p]);
export const build = (sheets, sources, o = {}) => zeners(netlist(sheets.map(k => typeof k === 'string' ? c[k] : k), { '-12': -12, ...sources }, o));
/** Voltages that come through a pin of 10 kΩ: { column: volts }. Such a column has no source of its own: `free` takes it out. */
const free = (sources, pins = {}) => Object.fromEntries(Object.entries(sources).filter(([k]) => !(k in pins)));
const pinned = (pins = {}) => Object.entries(pins).flatMap(([col, v]) => [{ id: `pin ${col}`, t: 'R', n: [`pin ${col}`, col], v: 10e3 }, { id: `V${col}`, t: 'V', n: [`pin ${col}`], v }]);
function through(sheets, sources, seconds, probes, { h = 1 / 96000, every = 1, charge = {}, most = 100, pins, ...o } = {}) {
  const parts = build(sheets, free(sources, pins), { ...o, extra: pinned(pins) }); return { parts, ...run(parts, { seconds, h, every, probes, charge, most }) };
}

/* ---- circuits that snap over: long steps, and short ones while it happens ---- */
/** Like the solver's `run`, for a circuit that snaps over: whenever one of `watch` moves more than `jump` volts in a step, or a step finds no answer, that step is taken back and the next ones are `split` times shorter until `calm` seconds later. Of the probe `tops` the highest value within each step is kept: a pulse can be shorter than a step. */
export function snap(parts, { seconds, h, probes, every = 1, watch, jump = 0.08, split = 50, calm = 4e-6, charge = {}, most = 1e-2, tops = -1 }) {
  const s = new Solver(parts, h); s.settle(0, most);
  for (const k of s.caps) if (charge[k.p.id] !== undefined) k.v1 = k.v2 = charge[k.p.id];
  s.advance(0, h); s.missed = 0;
  const find = p => s.id(net(parts, p)), ids = probes.map(find), ws = [watch].flat().map(find), at = i => i >= 0 ? s.x[i] : s.src[-1 - i];
  const n = Math.floor(seconds / h / every), out = probes.map(() => new Float32Array(n)), hold = Math.ceil(calm / h); let short = 0;
  const change = to => { s.h = to; s.order2 = false; s.rebuild(to, true); };
  for (let i = 0; i < n * every; i++) {
    const t = (i + 1) * h; let top = -Infinity;
    if (!short) {
      const x = s.x.slice(), v = s.caps.map(k => [k.v1, k.v2]), b = s.bends.map(e => [e.v, e.be, e.bc]), was = ws.map(at), missed = s.missed; s.advance(t, h);
      if (ws.some((w, j) => Math.abs(at(w) - was[j]) > jump) || s.missed > missed) { s.missed = missed; s.x.set(x); s.caps.forEach((k, j) => { [k.v1, k.v2] = v[j]; }); s.bends.forEach((e, j) => { [e.v, e.be, e.bc] = b[j]; }); short = hold; }
    }
    if (short) {
      const d = h / split; let moved = 0; change(d);
      for (let j = 1; j <= split; j++) { const was = ws.map(at); s.advance(t - h + j * d, d); moved = Math.max(moved, ...ws.map((w, m) => Math.abs(at(w) - was[m]))); if (tops >= 0) top = Math.max(top, at(ids[tops])); }
      short = moved * split > jump * 4 ? hold : short - 1; change(h);
    }
    if (s.missed > 500) break;
    if ((i + 1) % every === 0) { const k = (i + 1) / every - 1; for (let j = 0; j < ids.length; j++) out[j][k] = j === tops ? Math.max(top, at(ids[j])) : at(ids[j]); }
  }
  return { traces: out, missed: s.missed, solver: s };
}

/* ---- the oscillator and the amplifier before it ---- */
/** What differs on the boards of oscillators 10 to 12. */
export const SLOW = { C65: 1e-6, R217: 22e3, R216: 470e3, R281: 15e3 };
/** PR19 as the calibration sheet wants it: 320 Hz at 5 on the dial, and 1.6 Hz for the slow ones. Worked out by claims.mjs. */
export const TUNED = { fast: 0.8512, slow: 0.7749 };
export const stepFor = hz => Math.min(1e-3, 1 / hz / 2000);
/** `pins`: which of the column's three pins are in. `sync`: what comes to the SYNC column, through a pin. */
export function oscillator(seconds, probes, { slow = false, at = {}, trims = {}, values = {}, sources = {}, h = 2e-6, every = 1, pins = {}, sync, tops, ...o } = {}) {
  const other = sync === undefined ? {} : { SYNC: sync }, parts = build(['buffer', 'ramp'], free({ KEYS: 0, SLOW: 0, ENV: 0, SYNC: 0, ...sources }, other), { ...o, extra: pinned(other), set: { a: 'out', b: 'out', c: 'out', ...pins }, at: { FREQUENCY: 0.5, ...at }, trims: { PR19: TUNED[slow ? 'slow' : 'fast'], ...trims }, values: { ...(slow ? SLOW : {}), ...values } });
  return { parts, ...snap(parts, { seconds, h, every, probes, tops, charge: { C65: -3 }, watch: ['Q81.2', 'Q82.1'], split: Math.min(2500, Math.max(20, Math.round(h / 2e-8))) }) };
}

/** The amplifier behind an oscillator's column, without the oscillator. */
export const column = (sources, seconds, probes, { at, set, ...o } = {}) => through(['buffer'], { KEYS: 0, SLOW: 0, ENV: 0, ...sources }, seconds, probes, { ...o, set: { a: 'in', b: 'in', c: 'in', ...set }, at: { FREQUENCY: 0.5, ...at } });

/* ---- the filters ---- */
export const highpass = (sources, seconds, probes, { at, set, ...o } = {}) => through(['current', 'highpass'], { SOUND: 0, ...sources }, seconds, probes, { h: 1 / 192000, ...o, set: { link: 'high', ...set }, at: { 'FILTER FREQUENCY': 0.5, RESPONSE: 0, ...at } });
/** The bank's eight bands. The print gives these values; the drawing has the two of 500 and 1,000 Hz: [both capacitors of the first half, its two resistors, both resistors of the second, its two capacitors]. */
export const BANDS = { 63: [47e-9, 18e3, 180e3, 56e3, 150e-9, 15e-9], 125: [47e-9, 9100, 91e3, 27e3, 150e-9, 15e-9], 250: [47e-9, 4300, 43e3, 13e3, 150e-9, 15e-9], 500: [47e-9, 2200, 22e3, 6800, 150e-9, 15e-9], 1000: [15e-9, 3300, 33e3, 10e3, 47e-9, 4.7e-9], 2000: [15e-9, 1600, 16e3, 5600, 47e-9, 4.7e-9], 4000: [4.7e-9, 2700, 27e3, 8200, 15e-9, 1.5e-9], 8000: [4.7e-9, 1300, 13e3, 4300, 15e-9, 1.5e-9] };
/** The parts of one of the two drawn bands, as values of another: `n` is 4 for the turned ones, 3 for the others. */
const asBand = (n, hz) => { const [ch, r1, r2, r3, c1, c2] = BANDS[hz]; return { [`fC${n}1`]: ch, [`fC${n}2`]: ch, [`fR${n}1`]: r1, [`fR${n}2`]: r2, [`fR${n}3`]: r3, [`fR${n}4`]: r3, [`fC${n}3`]: c1, [`fC${n}4`]: c2 }; };
/** Two bands at a time, `turned` in the place of 1,000 Hz and `plain` in that of 500. */
export const bank = (sound, seconds, probes, { turned = 1000, plain = 500, values, ...o } = {}) => through(['bank'], { SOUND: sound }, seconds, probes, { h: 1 / 192000, ...o, values: { ...asBand(4, turned), ...asBand(3, plain), ...values }, at: { '1 kHz': 1, '500 Hz': 1, ...o.at } });

/* ---- slopes ---- */
export const slew = (voltage, seconds, probes, { at, sources, ...o } = {}) => through(['slew'], { IN: voltage, ...sources }, seconds, probes, { h: seconds / 20000, ...o, at: { 'SLEW RATE': 0.5, ...at } });
/** DELAY and ON: the same integrator as DECAY's and ATTACK's, with names of its own. */
function twin(o) {
  const rename = { 'TRAP I': 'TRAP II', 'PUSH I': 'PUSH II', T2: 'T1', 'COL DECAY': 'COL DELAY', 'COL ATTACK': 'COL ON' }, rails = new Set(['gnd', '+12', '-12', 'limit 10', 'limit -10']), { DELAY, ON } = o.at ?? {}, alias = new Map([...c.slopes.alias].map(([k, v]) => [v, k]));
  return build(['slopes'], {}, { ...o, at: { DECAY: DELAY, ATTACK: ON } }).filter(p => p.t !== 'V').map(p => ({ ...p, id: `II ${p.id}`, n: p.n.map(x => { const own = alias.get(x) ?? x, k = own.replace(/~$/, ''); return rails.has(x) ? x : rename[own] ?? `II ${k}${own === k ? '' : '~'}`; }) }));
}
/** What the two integrators' capacitors hold at rest: trapezoid I low, II high. */
const REST = 2.74;
/** The whole envelope: timers, attack and decay, delay and on. `mode`: free, multi, single, hold. `pins`: voltages in the columns of DELAY, ATTACK, ON and DECAY. */
export function envelope(seconds, probes, { mode = 'single', at = {}, sources = {}, h = seconds / 20000, pins, ...o } = {}) {
  const knobs = { DELAY: 0, ATTACK: 0.5, ON: 0.5, DECAY: 0.5, ...at }, parts = [...build(['slopes', 'timers'], { KEY: 0, FINGER: 0, ...sources }, { ...o, at: knobs, set: { MODE: mode, ...o.set } }), ...twin({ at: knobs }), ...pinned(pins)];
  // before the start, A9 is pushed to the side where the envelope rests
  parts.push({ id: 'push', t: 'R', n: ['PUSH', net(parts, 'eA9.2')], v: 1e8 }, { id: 'VPUSH', t: 'V', n: ['PUSH'], v: corners([[0, -1e5], [1e-6, 0]]) });
  return { parts, ...snap(parts, { seconds, h, probes, watch: ['T1', 'T2', 'eA8.3'], jump: 0.5, split: 100, calm: 4 * h, most: 100, charge: { eC3: REST, 'II eC3': -REST } }) };
}

/* ---- the rest ---- */
export const modulator = (sources, seconds, probes, { at, ...o } = {}) => through(['modulator'], { SOUND: 0, 'COL L': 0, ...sources }, seconds, probes, { ...o, at: { LEVEL: 0.5, ...at } });
export const follower = (sound, seconds, probes, { at, ...o } = {}) => through(['follower'], { SOUND: sound }, seconds, probes, { h: 1 / 48000, ...o, at: { 'FOLLOWER RANGE': 1, ...at } });
export function clock(seconds, probes, { at, sources, h = 2e-5, ...o } = {}) {
  const parts = build(['clock'], { CHANCE: 0, ...sources }, { ...o, at: { 'MEAN TIME': 0.5, VARIANCE: 0, ...at } });
  return { parts, ...snap(parts, { seconds, h, probes, watch: 'wQ13.3', jump: 0.05, split: 100, calm: 2e-4, most: 1, charge: { wC4: 4 } }) };
}
export function wheel(seconds, probes, { at, sources, h = 1e-6, every = 1, start = 4, ...o } = {}) {
  const parts = build(['wheel'], { NOISE: 0, HOLD: 0, ...sources }, { ...o, at: { RANGE: 1, ...at } }); return { parts, ...snap(parts, { seconds, h, every, probes, watch: 'wC12.1', jump: 0.2, split: 50, calm: 3 * h, most: 1e-4, charge: { wC12: start } }) };
}
/** Noise for the wheel, in volts: a new value every 20 µs, the same each time. */
export const hiss = (v = 1, each = 2e-5, seed = 77) => step(t => { if (t <= 0) return 0; let x = Math.imul(Math.floor(t / each + 1e-6) + seed, 2654435761); x = Math.imul(x ^ x >>> 15, 2246822519); x = Math.imul(x ^ x >>> 13, 3266489917); return v * (2 * ((x ^ x >>> 16) >>> 0) / 4294967296 - 1); }, null);
