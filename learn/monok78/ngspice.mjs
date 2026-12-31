// What learn/checks/against_ngspice.mjs compares for this article: [what, value, unit, how large it may be].
import { oscillator, through, volts, hertz, sine, corners, step, swing } from './bench.js'; import { netlist } from '../engine/sheet.js'; import { run } from '../engine/solver.js'; import * as c from './circuits.js';
/** A falling saw, and the same for ngspice. */
const saw = (hz, v) => step(t => { const p = (t * hz) % 1, r = 2e-5 * hz; return p < r ? -v + 2 * v * p / r : v - 2 * v * (p - r) / (1 - r); }, `PULSE(${-v} ${v} 0 2e-5 ${1 / hz - 2e-5 - 1e-9} 1e-9 ${1 / hz})`);
export const jobs = ({ ngspice, at, apart }) => {
  const whole = async (name, which, words, probes, o = {}) => {
    const h = 1 / 384000, seconds = 0.05, r = through(which, { MIXED: saw(110, 1), EG2: 5, ...o.sources }, seconds, probes, { h, at: { 'LOW-PASS CUTOFF': 0.55, 'LOW-PASS PEAK': 0.6, ...o.at } });
    const w = await ngspice(name, r.parts, { seconds, h: 2e-6, probes }); return probes.map((p, k) => [`${words}: what differs at ${p}, below the sound`, apart(r.traces[k], h, w, k + 1, 0.02), 'dB', -40]);
  };
  return {
    early: () => whole('early', ['high', 'low'], 'the early filters with a saw at 110 Hz', ['HP OUT', 'LP OUT']),
    late: () => whole('late', ['lateHigh', 'lateLow'], 'the later filters', ['HP OUT', 'LP OUT']),
    async amplifier() {
      const h = 1 / 384000, seconds = 0.05, probes = ['OUT', 'Q19.2'], parts = netlist([c.amplifier], { 'LP OUT': saw(220, 0.25), 'EG2 VCA': corners([[0, 0], [0.005, 0], [0.01, 5], [0.03, 5], [0.05, 1]]), GAIN: 0 }, { at: { VOLUME: 1 } });
      const r = run(parts, { seconds, h, probes }), w = await ngspice('amplifier', parts, { seconds, h: 1e-6, probes }); return ['the amplifier as an envelope opens and shuts it', apart(r.traces[0], h, w, 1, 0.001), 'dB', -40];
    },
    async oscillator() {
      const h = 1e-7, seconds = 0.012, r = oscillator(volts(72), seconds, ['C1.2', 'C2.2'], { h }), parts = [...r.parts, { id: 'start', t: 'S', n: ['+15', 'C2.2', 'START'] }, { id: 'VSTART', t: 'V', n: ['START'], v: corners([[0, 12], [2e-5, 12], [2.1e-5, 0], [1, 0]]) }];
      const w = await ngspice('oscillator', parts, { seconds, h: 1e-7, probes: ['C1.2', 'C2.2'] }), y = new Float32Array(Math.floor(seconds / h)).map((_, i) => at(w, (i + 1) * h, 2)), from = 40000;
      return [['the oscillator’s pitch', 1200 * Math.log2(hertz(r.traces[1].slice(from), h) / hertz(y.slice(from), h)), 'cents', 10], ['the saw’s height', 1e3 * (swing(r.traces[1].slice(from)) - swing(y.slice(from))), 'mV', 60]];
    },
    async generator() {
      const h = 1e-5, seconds = 0.5, o = { at: { FREQUENCY: 1, 'WAVE FORM': 0.5 } }, parts = [...netlist([c.generator], {}, o), { id: 'kick', t: 'R', n: ['Q17.1', 'KICK'], v: 1e8 }, { id: 'VKICK', t: 'V', n: ['KICK'], v: 5 }];
      const r = run(parts, { seconds, h, probes: ['MG'], charge: { C22: 0.5 } }), w = await ngspice('generator', parts, { seconds, h: 1e-5, probes: ['MG'], uic: true }), y = new Float32Array(Math.floor(seconds / h)).map((_, i) => at(w, (i + 1) * h, 1));
      return [['the modulation generator’s speed', 100 * (hertz(r.traces[0].slice(10000), h) / hertz(y.slice(10000), h) - 1), '%', 2], ['its height', 1e3 * (swing(r.traces[0].slice(10000)) - swing(y.slice(10000))), 'mV', 100]];
    },
    async follower() {
      const h = 2e-6, seconds = 0.08, probes = ['AMP OUT', 'ENV'], parts = netlist([c.follower], { 'EXT IN': sine(440, 0.05) }, { at: { 'SIGNAL LEVEL': 0.9, THRESHOLD: 0.8 } }), r = run(parts, { seconds, h, probes }), w = await ngspice('follower', parts, { seconds, h: 2e-6, probes });
      return ['the external sound’s amplifier and its envelope, the worse of the two', Math.max(...probes.map((_, k) => apart(r.traces[k], h, w, k + 1, 0.001))), 'dB', -40];
    },
    async hold() {
      const h = 1e-6, seconds = 0.02, parts = netlist([c.hold], { 'SH IN': sine(200, 2), CLOCK: corners([[0, 0], [0.004, 0], [0.00401, 5], [0.009, 5], [0.00901, 0], [1, 0]]) }), r = run(parts, { seconds, h, probes: ['SH OUT'] }), w = await ngspice('hold', parts, { seconds, h: 1e-6, probes: ['SH OUT'] });
      return ['sample and hold', apart(r.traces[0], h, w, 1, 0.005), 'dB', -40];   // from the first clock on: before it C1 holds whatever it was given
    },
    async tracker() {
      const h = 5e-7, seconds = 0.06, parts = netlist([c.tracker], { TRACK: sine(440, 3) }, { at: { 'LOW CUT': 0.8, 'CV ADJUST': 1 } }), r = run(parts, { seconds, h, probes: ['F-V'] }), w = await ngspice('tracker', parts, { seconds, h: 1e-6, probes: ['F-V'] }), m = y => y.reduce((a, v) => a + v, 0) / y.length, y = new Float32Array(Math.floor(seconds / h)).map((_, i) => at(w, (i + 1) * h, 1)), from = y.length - Math.round(8 / 440 / h);
      return ['the pitch converter’s voltage', 1200 * Math.log2(m(r.traces[0].slice(from)) / m(y.slice(from))), 'cents', 10];
    },
  };
};
