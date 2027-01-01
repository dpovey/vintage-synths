// What learn/checks/against_ngspice.mjs compares for this article: [what, value, unit, how large it may be].
import { build, oscillator, trapezoid, turns, filter, ring, shaper, channel, reverb, noise, sine, corners, step, hertz, ends, swing } from './bench.js';
/** A rising saw without corners that either simulator could miss, and the same for ngspice. */
const saw = (hz, v) => step(t => { const p = (t * hz) % 1, r = 2e-5 * hz; return p < 1 - r ? -v + 2 * v * p / (1 - r) : v - 2 * v * (p - 1 + r) / r; }, `PULSE(${-v} ${v} 0 ${1 / hz - 2e-5} 2e-5 1e-9 ${1 / hz})`);
export const jobs = ({ ngspice: simulator, at, apart }) => {
  /** ngspice can stop on its way and still say that all went well: its last time has to be the one asked for. */
  const ngspice = async (name, parts, o) => { const w = await simulator(name, parts, o), end = w.at(-1)?.[0] ?? 0; if (!(end > o.seconds * 0.9999)) throw Error(`${name}: ngspice stopped at ${end} s of ${o.seconds}`); return w; };
  /** The same circuit in both, from rest: what differs at each probe, in decibels below the sound. */
  const same = async (name, go, seconds, probes, words, { h = 1 / 384000, step = 2e-6, from = 0.02, limit = -40, over = false } = {}) => {
    const r = go(seconds, probes, h), w = await ngspice(name, r.parts, { seconds, h: step, probes });
    return probes.map((p, k) => [`${words}: what differs at ${p}, below the sound`, apart(over ? r.traces[k].map(v => -v) : r.traces[k], h, w, k + 1, from), 'dB', limit]);
  };
  const again = (w, seconds, h, k) => new Float32Array(Math.floor(seconds / h)).map((_, i) => at(w, (i + 1) * h, k));
  const turning = (n, knobs, near) => async () => {
    const seconds = 8 / near, h = Math.min(2e-6, 1 / near / 2000), probes = ['RAMP', ...(n === 1 ? ['VR13.1', 'VR14.1'] : ['VR16.1', 'VR17.1'])], r = oscillator(n, seconds, probes, { h, at: knobs });
    const w = await ngspice(`osc${n}`, r.parts, { seconds, h: Math.min(1e-6, 1 / near / 2000), probes }), cut = y => y.slice(Math.floor(y.length * 0.4)), a = r.traces.map(cut), b = probes.map((_, k) => cut(again(w, seconds, h, k + 1)));
    return [[`oscillator ${n}’s pitch`, 1200 * Math.log2(hertz(a[0], h) / hertz(b[0], h)), 'cents', 15], ...[1, 2].flatMap(k => [[`oscillator ${n}, ${probes[k]}: its lowest voltage`, 1e3 * (ends(a[k])[0] - ends(b[k])[0]), 'mV', 80], [`its highest`, 1e3 * (ends(a[k])[1] - ends(b[k])[1]), 'mV', 80]])];
  };
  return {
    filter: () => same('filter', (s, p, h) => filter({ 'COL H': saw(110, 0.5) }, s, p, { h, at: { 'FILTER FREQUENCY': 0.6, RESPONSE: 0.45 } }), 0.06, ['OUT'], 'the filter with a sawtooth at 110 Hz'),
    async sings() {
      const h = 1 / 384000, seconds = 0.15, r = filter({ 'COL H': corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]) }, seconds, ['OUT'], { h, at: { 'FILTER FREQUENCY': 0.7, RESPONSE: 1 } }), w = await ngspice('sings', r.parts, { seconds, h: 2e-6, probes: ['OUT'] }), cut = y => y.slice(y.length >> 1), a = cut(r.traces[0]), b = cut(again(w, seconds, h, 1));
      return [['the filter as it sings: its pitch', 1200 * Math.log2(hertz(a, h) / hertz(b, h)), 'cents', 5], ['its height', 100 * (swing(a) / swing(b) - 1), '%', 2]];
    },
    ring: () => same('ring', (s, p, h) => ring({ 'COL E': sine(440, 0.6), 'COL F': sine(110, 0.6) }, s, p, { h }), 0.06, ['ROW 13'], 'the ring modulator'),
    shaper: () => same('shaper', (s, p, h) => shaper({ 'COL D': sine(440, 0.6), 'OUT T': corners([[0, 6.7], [0.02, 6.7], [0.025, -0.6], [0.04, -0.6], [0.08, 6.7]]) }, s, p, { h }), 0.08, ['ROW 12'], 'the sound as the envelope opens and shuts', { over: true, limit: -38 }),
    channel: () => same('channel', (s, p, h) => channel({ 'COL A': saw(261, 0.75) }, s, p, { h }), 0.08, ['LEFT OUT'], 'an output channel', { from: 0.03 }),
    reverb: () => same('reverb', (s, p, h) => reverb({ 'COL G': sine(440, 0.4) }, s, p, { h, springs: step(sine(330, 3e-3), sine(330, 1001 * 3e-3).spice) }), 0.08, ['ROW 14'], 'the reverberation', { from: 0.03 }),
    noise: () => same('noise', (s, p, h) => noise(s, p, { source: sine(1000, 2e-4), h }), 0.06, ['ROW 7'], 'the noise’s amplifier'),
    one: turning(1, { 'FREQUENCY 1': 0.6 }, 261), two: turning(2, { 'FREQUENCY 1': 0.6 }, 260), three: turning(3, { 'FREQUENCY 1': 0.8 }, 63),
    async trapezoid() {
      const seconds = 0.25, h = seconds / 50000, r = trapezoid(seconds, ['GATE', 'TRAP'], { h, press: 0.005, at: { ATTACK: 0.1, ON: 0.1, DECAY: 0.1, OFF: 0 } }), w = await ngspice('trapezoid', r.parts, { seconds, h: 5e-6, probes: ['GATE', 'TRAP'] }), a = turns(r.traces[0], h).slice(1), b = turns(again(w, seconds, h, 1), h).slice(1), n = Math.min(a.length, b.length);
      if (n < 4) throw Error(`the trapezoid turned only ${a.length} and ${b.length} times`); const len = t => (t[n - 1][0] - t[n - 3][0]) * 1e3, [l, u] = ends(r.traces[1].slice(20000)), [x, y] = ends(again(w, seconds, h, 2).slice(20000));
      return [['the envelope: one round', 100 * (len(a) / len(b) - 1), '%', 2], ['its lowest voltage', 1e3 * (l - x), 'mV', 80], ['its highest', 1e3 * (u - y), 'mV', 80]];
    },
  };
};
