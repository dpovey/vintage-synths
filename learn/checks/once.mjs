// Stands in for engine/solver.js in learn/checks/figures.mjs. Many of its states are the same circuit once more: another wire is touched, or a knob has moved that this drum
// hasn't got. From keep(true) to keep(false) a circuit is solved once and recorded, and the same circuit gets its traces from there. The same means each part, each setting
// and each value that a source gives at each time it was asked. If a source differs it throws UNLIKE, and the figure has to be worked out again without this.
export * from '../engine/solver.js';
import { run as solve, net } from '../engine/solver.js';

export const UNLIKE = Error('not the circuit that was recorded');
let kept = null, asked = new Set();
/** `nets`: those that will be asked for next. They are recorded with the circuits that come now, and let go when none will be. */
export const keep = (on, nets = []) => {
  kept = on ? kept ?? new Map() : null;
  if (kept && asked.size && !nets.length) for (const { traces, own } of kept.values()) for (const n of traces.keys()) if (!own.has(n)) traces.delete(n);
  asked = new Set(nets);
};
const plain = (k, v) => typeof v === 'function' ? `f ${!!v.edges}` : typeof v === 'number' && !Number.isFinite(v) || v === undefined ? `${v}` : v;

const number = new Float64Array(1), halves = new Uint32Array(number.buffer);
const mix = (sum, v) => { number[0] = v; return Math.imul(Math.imul(sum ^ halves[0], 0x01000193) ^ halves[1], 0x01000193) ^ sum >>> 15; };
/** Listens to a source: at which of the solver's `times` it wasn't asked, and a sum over all that it said, to the last bit. */
function listen(f, times) {
  const heard = { at: -1, last: 0, sum: 0, skipped: [], odd: false };
  heard.f = Object.assign(t => {
    const v = f(t); let n = times.length - 1; if (n < 0 || !Object.is(times[n], t)) times[++n] = t;
    if (heard.at === n) { if (!Object.is(heard.last, v)) heard.odd = true; return v; }   // asked again, it has to say the same
    while (++heard.at < n) heard.skipped.push(heard.at);
    heard.last = v; heard.sum = mix(heard.sum, v); return v;
  }, { edges: f.edges });
  return heard;
}
/** Whether this source says all that again. */
function says(f, { at, sum, skipped, odd }, times) {
  let now = 0, next = 0; for (let i = 0; i <= at; i++) if (skipped[next] === i) next++; else now = mix(now, f(times[i]));
  return !odd && now === sum;
}
export function run(parts, { probes, ...o }) {
  if (!kept) return solve(parts, { probes, ...o });
  const key = JSON.stringify([parts, o], plain), nets = probes.map(p => net(parts, p)), sources = parts.map(p => typeof p.v === 'function' ? p.v : null);
  let was = kept.get(key);
  if (was && nets.every(n => was.traces.has(n))) {
    if (!sources.every((f, i) => !f || says(f, was.heard[i], was.times))) throw UNLIKE;
  } else {
    const times = [], heard = sources.map(f => f && listen(f, times)), named = [...new Set([...nets, ...parts.flatMap(p => p.n.filter(n => asked.has(n)))])];
    const { traces, missed } = solve(parts.map((p, i) => heard[i] ? { ...p, v: heard[i].f } : p), { ...o, probes: named });
    was = { times, heard, missed, own: new Set(nets), traces: new Map(named.map((n, i) => [n, traces[i]])) };
    if (named.every(n => net(parts, n) === n)) kept.set(key, was);
  }
  return { traces: nets.map(n => was.traces.get(n).slice()), missed: was.missed };
}
