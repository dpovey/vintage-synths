// The circuits on the bench: which sheets and sources each experiment of the page needs. The page, its checks and its numbers all use these.
import { netlist } from '../engine/sheet.js';
import { Solver, run, net, VT } from '../engine/solver.js';
import * as c from './circuits.js';

export const step = (fn, spice, edges = false, flip = null) => Object.assign(fn, { spice, edges, flip });
/** A function of time from its corners [seconds, volts], and the same for ngspice. `flip` is the same upside down. */
export const corners = list => { let k = 0; return step(t => { if (t < list[k][0]) k = 0; while (k < list.length - 2 && t >= list[k + 1][0]) k++; const [a, u] = list[k], [b, v] = list[k + 1]; return t <= a ? u : t >= b ? v : u + (v - u) * (t - a) / (b - a); }, `PWL(${list.map(([t, v]) => `${+t.toPrecision(9)} ${+v.toPrecision(6)}`).join('\n+ ')})`, true, () => corners(list.map(([t, v]) => [t, -v]))); };
export const sine = (hz, v, dc = 0) => step(t => dc + (t <= 0 ? 0 : v * Math.sin(2 * Math.PI * hz * t)), `SIN(${dc} ${v} ${hz})`, false, () => sine(hz, -v, -dc));
/** A trace used as the next sheet's input: `y` with `dt` seconds between its values. */
export const played = (y, dt) => step(t => { const x = t / dt - 1, i = Math.floor(x), f = x - i; return x <= 0 ? y[0] : i >= y.length - 1 ? y[y.length - 1] : y[i] + f * (y[i + 1] - y[i]); }, null, false, () => played(y.map(v => -v), dt));

/** What the two transistors that are used the wrong way round do: a junction one way, and from `volts` on also the other way. */
const SOFT = 8.5;
// Q40 has to do so down to a microampere, and much more sharply than such a diode can: but as its base is always near 0 V, a second transistor does it, whose base is held that much above 0 V.
const zeners = parts => parts.flatMap(p => p.breaks ? [{ id: `${p.id}~f`, t: 'D', is: 1e-14, nn: 1, n: [p.n[1], p.n[2]] }, ...(p.id === 'Q40' ? [{ id: `${p.id}~z`, t: 'Q', pnp: true, beta: 1000, n: [p.n[1], 'BROKEN', p.n[2]] }, { id: 'VBROKEN', t: 'V', n: ['BROKEN'], v: p.breaks - 0.655 }] : [{ id: `${p.id}~z`, t: 'D', is: 1e-3 / Math.exp(p.breaks / (SOFT * VT)), nn: SOFT, n: [p.n[2], p.n[1]] }])] : [p]);
/** The same circuit with every voltage's sign turned: the solver knows no P-channel transistor, and a P-channel circuit is an N-channel one turned over. */
const mirrored = parts => parts.map(p => p.t === 'V' ? { ...p, v: typeof p.v === 'function' ? p.v.flip() : -p.v } : p.t === 'Q' ? { ...p, pnp: !p.pnp } : p.t === 'D' ? { ...p, n: [p.n[1], p.n[0]] } : p);
/** The netlist of some sheets. `without`: parts left out; `breaks`: another breakdown voltage; `over`: turned over, for the sheet with the P-channel transistor. */
export function build(sheets, sources, { without = [], breaks = null, over = false, ...o } = {}) {
  const parts = netlist(sheets.map(k => typeof k === 'string' ? c[k] : k), { '-9': -9, '-7.8': -7.8, ...sources }, o).filter(p => !without.includes(p.id)).map(p => p.breaks && breaks ? { ...p, breaks } : p);
  return over ? mirrored(zeners(parts)) : zeners(parts);
}

export function hertz(y, h) {
  let lo = Infinity, hi = -Infinity; for (const v of y) { if (v < lo) lo = v; if (v > hi) hi = v; }
  const mid = (lo + hi) / 2, up = []; for (let i = 1; i < y.length; i++) if (y[i] > mid && y[i - 1] <= mid) up.push(i - (y[i] - mid) / (y[i] - y[i - 1]));
  return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
}
export const ends = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return [a, b]; };
export const swing = y => { const [a, b] = ends(y); return b - a; };
/** The same for a sawtooth, without what rings in the first twentieth of each round. `from`: the time at which `y` begins. */
export const swingOfSaw = (y, h, hz, from) => swing(y.filter((_, i) => (from + (i + 1) * h) * hz % 1 > 0.05));
export const mean = y => y.reduce((a, v) => a + v, 0) / y.length;

/* ---- oscillators: long steps up the ramp, short ones while it falls ---- */
/** Like the solver's `run`, for a circuit that snaps over: whenever `watch` moves more than `jump` volts in a step, or a step finds no answer, that step is taken back and the next ones are `split` times shorter until `calm` seconds later. Of the probe `tops` the highest value within each step is kept: a pulse can be shorter than a step. */
export function snap(parts, { seconds, h, probes, every = 1, watch, jump = 0.08, split = 50, calm = 4e-6, charge = {}, most = 1e-2, tops = -1 }) {
  const s = new Solver(parts, h); s.settle(0, most);
  for (const k of s.caps) if (charge[k.p.id] !== undefined) k.v1 = k.v2 = charge[k.p.id];
  s.advance(0, h); s.missed = 0;
  const find = p => s.id(net(parts, p)), ids = probes.map(find), w = find(watch), at = i => i >= 0 ? s.x[i] : s.src[-1 - i];
  const n = Math.floor(seconds / h / every), out = probes.map(() => new Float32Array(n)), hold = Math.ceil(calm / h); let short = 0;
  const change = to => { s.h = to; s.order2 = false; s.rebuild(to, true); };
  for (let i = 0; i < n * every; i++) {
    const t = (i + 1) * h; let top = -Infinity;
    if (!short) {
      const x = s.x.slice(), v = s.caps.map(k => [k.v1, k.v2]), b = s.bends.map(e => [e.v, e.be, e.bc]), was = at(w), missed = s.missed; s.advance(t, h);
      if (Math.abs(at(w) - was) > jump || s.missed > missed) { s.missed = missed; s.x.set(x); s.caps.forEach((k, j) => { [k.v1, k.v2] = v[j]; }); s.bends.forEach((e, j) => { [e.v, e.be, e.bc] = b[j]; }); short = hold; }
    }
    if (short) {
      const d = h / split; let most = 0; change(d);
      for (let j = 1; j <= split; j++) { const was = at(w); s.advance(t - h + j * d, d); most = Math.max(most, Math.abs(at(w) - was)); if (tops >= 0) top = Math.max(top, at(ids[tops])); }
      short = most * split > jump * 4 ? hold : short - 1; change(h);
    }
    if (s.missed > 500) break;
    if ((i + 1) % every === 0) { const k = (i + 1) / every - 1; for (let j = 0; j < ids.length; j++) out[j][k] = j === tops ? Math.max(top, at(ids[j])) : at(ids[j]); }
  }
  return { traces: out, missed: s.missed, solver: s };
}

/** What is different on the sheets of oscillators 2 and 3: the first one's numbers, with their values. Their first halves are drawn once, as oscillator 1's. */
const plain = ['D30', 'R185', 'R187', 'R188', 'Q66', 'R189', 'R190', 'VR13', 'R292'];
export const CORE = {
  1: { values: {}, without: [] },
  2: { values: { R184: 4700, R193: 12e3, PR17: 1 }, without: plain },
  3: { values: { C59: 1e-6, R184: 4700, R193: 12e3, PR17: 1, R305: 1, R179: 10e3, R180: 39e3, R290: 27e3, R178: 100e3, R225: 12e3, R227: 15e3 }, without: [...plain, 'R301'] },
};
/** Trimmers as the manual's tests set them: 261 Hz at 6 for oscillators 1 and 2, 63 Hz at 8 for oscillator 3. Worked out by claims.mjs's own search. */
export const TUNED = { 1: 0.447, 2: 0.427, 3: 0.689 };
/** Steps for a frequency: two thousand a cycle, but none longer than gives the fall its due. */
export const stepFor = hz => Math.min(5e-5, 1 / hz / 2000);
/** One of the three, from half-way up its ramp. `at` has the knobs of the drawing: FREQUENCY 1, SHAPE 1 or SHAPE 2, and the levels. */
export function oscillator(n, seconds, probes, { at = {}, trims = {}, values = {}, sources = {}, without = [], h = 2e-6, every = 1, all = true, tops, ...o } = {}) {
  const k = CORE[n], parts = build(all ? n === 1 ? ['one', 'sine'] : ['one', 'two'] : ['one'], { 'COL I': 0, ...sources }, { ...o, at: { 'FREQUENCY 1': 0.6, 'SHAPE 1': 0.5, 'SHAPE 2': 0.5, ...at }, trims: { PR15: TUNED[n], ...trims }, values: { ...k.values, ...values }, without: [...k.without, ...without] });
  // With SHAPE near its end the amplifier runs out of current, C66 then helps its input along, and only the transistors' own capacitance limits how fast it jumps.
  if (all && n > 1) parts.push({ id: 'Q83~c', t: 'C', n: [net(parts, 'Q83.2'), 'gnd'], v: 10e-12 });
  return { parts, ...snap(parts, { seconds, h, every, probes, tops, charge: { C59: -3 }, watch: 'Q67.2', split: Math.min(2500, Math.max(20, Math.round(h / 2e-8))) }) };
}

/* ---- the envelope ---- */
/** The timer and the trapezoid. `press`: when the ATTACK button goes down, for 50 ms. C48 begins at `c48` volts below +12 V. */
export function trapezoid(seconds, probes, { at = {}, sources = {}, press = null, c48 = 10, h = seconds / 20000, ...o } = {}) {
  const FINGER = press === null ? 0 : corners([[0, 0], [press, 0], [press + 1e-4, 12], [press + 0.05, 12], [press + 0.0501, 0]]);
  const parts = build(['trapezoid'], { 'COL L': 0, FINGER, ...sources }, { ...o, at: { ATTACK: 0.3, ON: 0.3, DECAY: 0.5, OFF: 0.3, ...at } });
  return { parts, ...snap(parts, { seconds, h, probes, watch: 'GATE', jump: 0.5, split: 200, calm: 2 * h, most: 100, charge: { C48: c48 } }) };
}
/** When the gate turns on and off: [seconds, on] each. */
export const turns = (y, h) => { const o = []; for (let i = 1; i < y.length; i++) if (y[i] > 6 !== y[i - 1] > 6) o.push([i * h, y[i] > 6]); return o; };

/* ---- the rest, each from its own sheets ---- */
/** `over` sheets come back with their voltages the right way up. */
function through(sheets, sources, seconds, probes, { h = 1 / 96000, every = 1, charge = {}, most = 100, extra = [], ...o } = {}) {
  const own = build(sheets, sources, o), parts = [...own, ...extra.map(p => ({ ...p, n: p.n.map(x => x.includes('.') ? net(own, x) : x) }))], r = run(parts, { seconds, h, every, probes, charge, most }); if (o.over) r.traces.forEach(y => y.forEach((v, i) => { y[i] = -v; })); return { parts, ...r };
}
export const filter = (sources, seconds, probes, { at, ...o } = {}) => through(['ladder', 'amplifier'], { 'COL N': 0, 'COL H': 0, ...sources }, seconds, probes, { h: 1 / 192000, ...o, at: { 'FILTER FREQUENCY': 0.5, RESPONSE: 0, 'FILTER LEVEL': 1, ...at } });
export const ring = (sources, seconds, probes, o = {}) => through(['ring'], { 'COL E': 0, 'COL F': 0, ...sources }, seconds, probes, { ...o, at: { 'RING LEVEL': 1, ...o.at } });
/** Closed, Q48 leaks a little, and that decides how C50 is charged before the sound begins. Nobody gives the leak; any will do. */
export const shaper = (sources, seconds, probes, o = {}) => through(['shaper'], { 'COL D': 0, 'OUT T': 0, ...sources }, seconds, probes, { ...o, at: { 'SIGNAL LEVEL': 1, ...o.at }, over: true, most: 1e5, extra: [{ id: 'leak', t: 'R', n: ['Q48.1', 'gnd'], v: 1e8 }, ...(o.extra ?? [])] });
export const channel = (sources, seconds, probes, o = {}) => through(['channel'], { 'COL A': 0, 'COL O': 0, ...sources }, seconds, probes, { ...o, at: { 'OUTPUT LEVEL': 0.5, TONE: 0.5, PAN: 0.5, ...o.at } });
/** `springs`: what the springs add at the pick-up coil, in volts; a large source through a megohm does it. */
export const reverb = (sources, seconds, probes, { springs = 0, ...o } = {}) => { const big = typeof springs === 'function' ? step(t => 1001 * springs(t), springs.spice) : 1001 * springs; return through(['reverb'], { 'COL G': 0, 'COL M': 0, ...sources }, seconds, probes, { ...o, at: { 'REVERB MIX': 0.5, 'REVERB LEVEL': 1, ...o.at }, extra: [{ id: 'springs', t: 'R', n: ['SPRINGS', 'Q9.2'], v: 1e6 }, { id: 'VSPRINGS', t: 'V', n: ['SPRINGS'], v: big }] }); };
/** What the junction in breakdown hisses, in volts: a new value every 5 µs, the same each time. Its strength is set for the manual's 3 V from peak to peak on row 7. */
export const HISS = 1.83e-2;
export const hiss = (each = 5e-6, v = HISS) => step(t => { if (t <= 0) return 0; let x = Math.imul(Math.floor(t / each + 1e-6) + 77, 2654435761); x = Math.imul(x ^ x >>> 15, 2246822519); x = Math.imul(x ^ x >>> 13, 3266489917); return v * (2 * ((x ^ x >>> 16) >>> 0) / 4294967296 - 1); }, null);
export const noise = (seconds, probes, { source = hiss(), ...o } = {}) => through(['noise'], { HISS: source }, seconds, probes, { h: 5e-6, ...o, move: { 'Q106.2': 'HISS' }, at: { 'NOISE COLOUR': 0.5, 'NOISE LEVEL': 1, ...o.at } });
