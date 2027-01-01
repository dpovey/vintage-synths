// What learn/checks/against_ngspice.mjs compares for this article: [what, value, unit, how large it may be]. Every drum at its socket, struck once with an accent.
import { play, VOICES, swing, triggered, hiss, squares, trace, hertz, pitches, random, HISS } from './bench.js'; import { netlist } from '../engine/sheet.js'; import { run } from '../engine/solver.js'; import * as c from './circuits.js';
const at = Object.fromEntries(Object.values(c).flatMap(s => s.parts).filter(p => p.knob).map(p => [p.knob, /LEVEL|^ACCENT/.test(p.knob) ? 0.9 : 0.5]));
// where transistors make a loop or a switch without a capacitor, ngspice's steps get ever smaller: it gets what their junctions have at the least
const small = (parts, ...pins) => [...parts, ...pins.map((x, i) => { const [, id, n] = x.match(/^(.+)\.(\d)$/); return { id: `CSMALL${i}`, t: 'C', n: [parts.find(p => p.id === id).n[n - 1], 'gnd'], v: 10e-12 }; })];
export const jobs = ({ ngspice, apart }) => {
  const drum = (what, name, seconds, { probes, pins = [], limit = -400, h = 1 / 384000, step = 1e-6, hits = [{ t: 1e-3, hard: true }], ...o } = {}) => async () => {
    const sources = {}; if (name === 'bell') { const all = seconds + 0.06, s = squares(h, o); for (const k of ['OSC 1', 'OSC 2']) sources[k] = trace(Float32Array.from({ length: Math.ceil(all / h) }, (_, i) => s[k]((i + 1) * h)), h); }
    const r = play(name, hits, seconds, probes, { h, at, sources, ...o }), all = seconds + r.lead, w = await ngspice(what.replace(/\W/g, ''), small(r.parts, ...pins), { seconds: all, h: step, probes });
    const late = w.map(([t, ...v]) => [t - r.lead, ...v]); return probes.map((p, k) => [`${what}, ${p}`, apart(r.traces[k], h, late, k + 1, 0), 'dB', limit]);
  };
  // the steps that the page takes against four times as many, by how far the socket swings
  const steps = (what, name, out, o = {}) => () => { const [a, b] = [1, 4].map(k => swing(play(name, [{ t: 1e-3, hard: true, ...o.hit }], 0.1, [out], { at, set: { LOW: 'tom', RIM: 'rim' }, fine: k * (VOICES[name].fine ?? 1), ...o }).traces[0])); return [`${what}, the page's steps`, 100 * (a / b - 1), '%', 3.5]; };
  return {
    ...Object.fromEntries([['bass drum', 'bass', 'BD OUT'], ['snare drum', 'snare', 'SD OUT'], ['low tom', 'tom', 'LT OUT'], ['rim shot', 'rim', 'RS OUT'], ['claves', 'rim', 'RS OUT', { set: { RIM: 'claves' } }], ['hand clap', 'clap', 'CP OUT'], ['maracas', 'maracas', 'MA OUT'], ['cow bell', 'bell', 'CB OUT'], ['cymbal', 'cymbal', 'CY OUT'], ['open hi-hat', 'hats', 'OH OUT'], ['closed hi-hat', 'hats', 'CH OUT', { hit: { closed: true } }]].map(x => [`steps ${x[0]}`, steps(...x)])),
    async trigger() { const h = 1e-6, probes = ['TRIG', 'TRIG 2'], r = triggered(true, 3e-3, probes, { h, at }), w = await ngspice('trigger', small(r.parts, 'Q32.2', 'Q34.2'), { seconds: 3e-3, h: 1e-7, probes }); return probes.map((p, k) => [`trigger, ${p}`, apart(r.traces[k], h, w, k + 1, 0), 'dB', -30]); },
    bass: drum('bass drum', 'bass', 0.12, { probes: ['BD OUT'] }), snare: drum('snare drum', 'snare', 0.06, { probes: ['SD OUT'], h: 1 / 768000 }),
    tom: drum('low tom', 'tom', 0.08, { probes: ['LT OUT'], set: { LOW: 'tom' } }), conga: drum('low conga', 'tom', 0.08, { probes: ['LT OUT'], set: { LOW: 'conga' } }),
    rim: drum('rim shot', 'rim', 0.02, { probes: ['RS OUT'], h: 1 / 1536000, step: 5e-7, set: { RIM: 'rim' } }), claves: drum('claves', 'rim', 0.03, { probes: ['RS OUT'], h: 1 / 1536000, step: 5e-7, set: { RIM: 'claves' } }),
    clap: drum('hand clap', 'clap', 0.06, { probes: ['CP OUT'], h: 1 / 768000, limit: -34 }), maracas: drum('maracas', 'maracas', 0.04, { probes: ['MA OUT'], h: 1 / 1536000, step: 5e-7 }),
    bell: drum('cow bell', 'bell', 0.05, { probes: ['CB OUT'] }), cymbal: drum('cymbal', 'cymbal', 0.012, { probes: ['CY OUT'], h: 1 / 1152000 }),
    open: drum('open hi-hat', 'hats', 0.03, { probes: ['OH OUT'], h: 1 / 768000 }), closed: drum('closed hi-hat', 'hats', 0.012, { probes: ['CH OUT'], h: 1 / 1152000, hits: [{ t: 1e-3, hard: true, closed: true }] }),
    async noise() { const h = 1 / 1536000, seconds = 0.03, probes = ['WN', 'PN'], y = random(3000).map(v => v * HISS), parts = netlist([c.noise], { HISS: trace(y, 1 / 96000) }), r = run(parts, { seconds, h, probes }), w = await ngspice('noise', parts, { seconds, h: 1e-6, probes }); return probes.map((p, k) => [`noise, ${p}`, apart(r.traces[k], h, w, k + 1, 0.001), 'dB', -40]); },
  };
};
