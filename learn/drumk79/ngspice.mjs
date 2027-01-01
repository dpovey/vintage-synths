// What learn/checks/against_ngspice.mjs compares for this article: [what, value, unit, how large it may be]. Every drum before its knob, struck once.
import { play, VOICES, trace, hertz, pitches, random, HISS, mixed, swing } from './bench.js'; import { netlist } from '../engine/sheet.js'; import { run } from '../engine/solver.js'; import * as c from './circuits.js';
// where transistors make a loop or a switch without a capacitor, ngspice's steps get ever smaller: it gets what their junctions have at the least, or a picofarad on every net.
// The hi-hats settle slowly as the steps get smaller, since the ring's edges are spikes of a microsecond there: they are compared at a step of 0.16 µs
const every = parts => [...new Set(parts.filter(p => p.t !== 'V').flatMap(p => p.n))].filter(n => n !== 'gnd').map((n, i) => ({ id: `CSMALL${i}`, t: 'C', n: [n, 'gnd'], v: 1e-12 }));
const small = (parts, ...pins) => pins[0] === 'every' ? [...parts, ...every(parts)] : [...parts, ...pins.map((x, i) => { const [, id, n] = x.match(/^(.+)\.(\d)$/); return { id: `CSMALL${i}`, t: 'C', n: [parts.find(p => p.id === id).n[n - 1], 'gnd'], v: 5e-12 }; })];
const rms = (y, a, b) => { const z = y.slice(a, b), m = z.reduce((p, v) => p + v, 0) / z.length; return Math.sqrt(z.reduce((p, v) => p + (v - m) ** 2, 0) / z.length); };
export const jobs = ({ ngspice, apart }) => {
  const drum = (what, name, seconds, { limit = -400, h = 1 / 384000, step = 1e-6, on, pins = [], set = { DRUM: 'tom' }, ...o } = {}) => async () => {
    const probes = [VOICES[name].out], r = play(name, [{ t: 1e-3, on }], seconds, probes, { h, set, ...o }), w = await ngspice(what.replace(/\W/g, ''), small(r.parts, ...pins), { seconds: seconds + r.lead, h: step, probes });
    const late = w.map(([t, ...v]) => [t - r.lead, ...v]); return [[what, apart(r.traces[0], h, late, 1, 0), 'dB', limit]];
  };
  // the steps that the page takes against four times as many, by how much there is in the first 20 ms and in the next 50
  const steps = (what, name, { on, set = { DRUM: 'tom' }, ...o } = {}) => () => { const [a, b] = [1, 4].map(k => { const y = play(name, [{ t: 1e-3, on }], 0.075, [VOICES[name].out], { set, fine: k * (VOICES[name].fine ?? 1), ...o }).traces[0]; return [rms(y, 96, 2016), rms(y, 2016, 6816)]; }); return a.map((v, i) => [`${what}, the page's steps, ${i ? 'later' : 'at first'}`, 100 * (v / b[i] - 1), '%', name === 'hats' ? 10 : 5]); };
  const all = [['bass drum', 'bass', {}, 0.12], ['snare drum', 'snare', { h: 1 / 768000, pins: ['every'] }, 0.04], ['low tom', 'tom', {}, 0.08], ['low conga', 'tom', { set: { DRUM: 'conga' }, h: 1 / 768000, pins: ['every'] }, 0.04], ['high tom', 'tom', { high: true }, 0.06], ['rim shot', 'rim', { on: 'rim', h: 1 / 1536000, step: 5e-7 }, 0.02], ['claves', 'rim', { on: 'claves', h: 1 / 1536000, step: 5e-7 }, 0.03],
    ['cow bell', 'bell', { h: 1 / 1536000, step: 5e-7, limit: -26 }, 0.012], ['closed hi-hat', 'hats', { on: 'closed', pins: ['every'], h: 1 / 6144000, step: 2e-7, limit: -20 }, 0.008], ['open hi-hat', 'hats', { on: 'open', pins: ['every'], h: 1 / 6144000, step: 2e-7, limit: -20 }, 0.008], ['cymbal', 'cymbal', { h: 1 / 1536000, step: 2e-7, limit: -14 }, 0.008]];
  return {
    ...Object.fromEntries(all.map(([what, name, { h, step, limit, ...o }]) => [`steps ${what}`, steps(what, name, o)])),
    ...Object.fromEntries(all.map(([what, name, o, seconds]) => [what, drum(what, name, seconds, o)])),
    async noise() { const h = 1 / 1536000, seconds = 0.03, probes = ['WN', 'PN'], y = random(3000).map(v => v * HISS), parts = netlist([c.noise], { '+rail': 13.1, '-rail': 1.9, HISS: trace(y, 1 / 96000) }), r = run(parts, { seconds, h, probes }), w = await ngspice('noise', parts, { seconds, h: 1e-6, probes }); return probes.map((p, k) => [`noise, ${p}`, apart(r.traces[k], h, w, k + 1, 0.001), 'dB', -40]); },
    // the oscillators, solved from their parts, against the pitches that the drums reckon with
    async ring() { const h = 2e-7, nets = ['C115', 'C116', 'C117', 'C118', 'C119r', 'C120', 'C121', 'C122'].map(k => `${k}.1`), r = run(netlist([c.ring], { '-15': 0 }), { seconds: 0.03, h, probes: nets }); return pitches().map((p, i) => [`oscillator ${i + 1}, its pitch`, 100 * (hertz(r.traces[i], h, 0.005) / p.hz - 1), '%', 0.5]); },
    async mixer() { const y = play('tom', [{ t: 1e-3 }], 0.25, ['TOM'], { set: { DRUM: 'tom' } }).traces[0], probes = ['HIGH'], r = mixed({ TOM: y }, 96000, 0.25, probes, { stop: 0.05 }), w = await ngspice('mixer', r.parts, { seconds: 0.25, h: 5e-6, probes }); return [['mixer, stopped', apart(r.traces[0], 1 / 96000, w, 1, 0), 'dB', -30], ['mixer, what is left after a stop', 100 * swing(r.traces[0].slice(20000)) / swing(r.traces[0]), '%', 1]]; },
  };
};
