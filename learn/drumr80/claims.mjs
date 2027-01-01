// Every number that the article calculates, by name. `node learn/drumr80/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import { play, heights, hiss, pitches, swing, hertz, tenth } from './bench.js';
import { glide } from './figures.js';
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';

const H = 1 / 96000, ms = 1e3;
/** As the service notes' table has it: LEVEL at its top, all else in the middle, ACCENT at its top. */
const TABLE = Object.fromEntries(Object.values(c).flatMap(s => s.parts).filter(p => p.knob).map(p => [p.knob, /LEVEL|^ACCENT/.test(p.knob) ? 1 : 0.5]));
const hit = (name, seconds, probes, { hard = false, closed = false, at = {}, ...o } = {}) => { const r = play(name, [{ t: 1e-3, hard, closed }], seconds, probes, { at: { ...TABLE, ...at }, ...o }); if (r.missed) throw Error(`${name} unsettled`); return r.traces; };
/** Level plain and accented, and the milliseconds to a tenth. */
const both = (name, seconds, out, o = {}, wide = 0.01) => { const a = hit(name, seconds, [out], o)[0], b = hit(name, seconds, [out], { ...o, hard: true })[0]; return { plain: swing(a), accent: swing(b), decay: ms * tenth(a, H, wide), accentDecay: ms * tenth(b, H, wide) }; };

const all = {
  trigger() { const [plain, plain2] = heights(false, { at: { ACCENT: 0 } }).volts, [least] = heights(true, { at: { ACCENT: 0 } }).volts, [most, most2] = heights(true, { at: { ACCENT: 1 } }).volts, db = 20 * Math.log10(most / plain); return { plain, least, most, plain2, most2, db }; },
  bass() {
    const [y, t, q] = hit('bass', 1.2, ['BD OUT', 'IC12a.3', 'Q43.2']), g = glide(t, H), near = x => g[Math.round((x + 1e-3) / H)], [, u] = hit('bass', 1.2, ['BD OUT', 'IC12a.3'], { hard: true }), k = glide(u, H);
    const first = t.slice(96, 96 * 6), up = first.indexOf(Math.max(...first)), down = t.slice(96 + up, 96 * 12), low = down.indexOf(Math.min(...down));
    return { ...both('bass', 0.9, 'BD OUT', {}, 0.03), held: q.findLastIndex(v => v > 0.55) * H * ms - 1, start: near(0.004), drop: near(0.009), early: near(0.02), late: near(0.3), hardEarly: k[Math.round(0.081 / H)], softEarly: near(0.08), firstDown: low * H * ms };
  },
  bassDecay() { const d = x => ms * tenth(hit('bass', x ? 1.8 : 0.4, ['BD OUT'], { at: { 'BASS DECAY': x } })[0], H, 0.03); return { least: d(0), most: d(1) }; },
  r170() { const d = tenth(hit('bass', 1.8, ['BD OUT'], { at: { 'BASS DECAY': 1 }, values: { R170: 470e3 } })[0], H, 0.03); return { most: ms * d }; },   // the longest ring with the printed value
  sigh() {   // semitones that the pitch sinks at the longest decay, plain and accented; without R161; and with Q43 kept off
    const f = (hard, o = {}) => { const [t] = hit('bass', 0.9, ['IC12a.3'], { at: { 'BASS DECAY': 1 }, hard, ...o }); return 12 * Math.log2(hertz(t, H, 0.05, 0.1) / hertz(t, H, 0.6, 0.85)); }, cut = { values: { R161: 1e9 } }, off = { move: { 'Q43.1': 'gnd' } };
    return { plain: f(false), hard: f(true), plainCut: f(false, cut), hardCut: f(true, cut), hardOff: f(true, off) };
  },
  snare() {
    const of = values => { const [a, b] = hit('snare', 0.1, ['IC14a.3', 'IC14b.3'], { values }); return [hertz(a, H, 0.005, 0.03), hertz(b, H, 0.004, 0.02)]; }, [low, high] = of({}), [oldLow, oldHigh] = of({ C58: 0.027e-6, C61: 0.0068e-6, R191: 8200 }); return { low, high, oldLow, oldHigh, ...both('snare', 0.3, 'SD OUT') };
  },
  tom() {
    const f = (LOW, T, hard) => { const [t] = hit('tom', 0.25, ['IC15b.3'], { at: { TUNING: T }, set: { LOW }, hard }); return t; }, late = t => hertz(t, H, 0.05, 0.2), a = glide(f('tom', 0.5, true), H);
    return { low: late(f('tom', 0, false)), mid: late(f('tom', 0.5, false)), high: late(f('tom', 1, false)), hardStart: a[Math.round(0.011 / H)], congaLow: late(f('conga', 0, false)), congaMid: late(f('conga', 0.5, false)), congaHigh: late(f('conga', 1, false)), ...both('tom', 0.5, 'LT OUT', { set: { LOW: 'tom' } }, 0.02) };
  },
  conga: () => both('tom', 0.5, 'LT OUT', { set: { LOW: 'conga' } }, 0.02),
  rim() { const [a, b] = hit('rim', 0.03, ['IC21a.3', 'IC20a.3'], { set: { RIM: 'rim' } }); return { low: hertz(a, H, 0.003, 0.012), high: hertz(b, H, 0.003, 0.01), ...both('rim', 0.05, 'RS OUT', { set: { RIM: 'rim' } }, 0.004) }; },
  claves() { const [b] = hit('rim', 0.05, ['IC20a.3'], { set: { RIM: 'claves' } }); return { hz: hertz(b, H, 0.004, 0.02), ...both('rim', 0.1, 'RS OUT', { set: { RIM: 'claves' } }, 0.004) }; },
  r313() {   // the claves with the printed value; how the ringing itself grows or fades, dB a millisecond, from what swings between 6 and 8 ms and between 16 and 18
    const claves = (R313, hard) => hit('rim', 0.1, ['RS OUT', 'IC20a.3'], { set: { RIM: 'claves' }, values: { R313 }, hard }), part = (y, a) => swing(y.slice(Math.round((a + 1) / ms / H), Math.round((a + 3) / ms / H))), [y, t] = claves(390e3, false);
    const fade = t => 2 * Math.log10(part(t, 6) / part(t, 16)); return { plain: swing(y), accent: swing(claves(390e3, true)[0]), grows: -fade(t), fades: fade(claves(500e3, false)[1]) };
  },
  r324() { const o = {}; for (const [k, v] of [['k100', 100e3], ['k150', 150e3], ['k330', 330e3]]) { const x = both('rim', 0.05, 'RS OUT', { set: { RIM: 'rim' }, values: { R324: v } }, 0.004); o[k] = x.plain; o[`${k}Accent`] = x.accent; } return o; },
  clap() {
    const saw = C140 => { const [s, w] = hit('clap', 0.08, ['SAW', 'IC23b.3'], { values: { C140 } }), at = []; for (let i = 100; i < s.length; i++) if (s[i] < -14 && s[i - 1] >= -14) at.push(i * H * ms - 1); return { at, window: w.filter(v => v < -10).length * H * ms }; };
    const a = saw(0.027e-6), b = saw(0.0027e-6), [y] = hit('clap', 0.3, ['CP OUT']), part = (p, q) => swing(y.slice(Math.round((p + 1) / ms / H), Math.round((q + 1) / ms / H)));
    return { ...both('clap', 0.4, 'CP OUT'), window: a.window, count: a.at.length, second: a.at[1], third: a.at[2], last: a.at[3], printedWindow: b.window, printedCount: b.at.length, between: part(9, 12) };
  },
  maracas() { const [y, e] = hit('maracas', 0.1, ['MA OUT', 'C134.1']), top = [...Array(60).keys()].map(k => swing(y.slice(96 * (k + 1), 96 * (k + 2)))), k = top.indexOf(Math.max(...top)); return { ...both('maracas', 0.1, 'MA OUT'), swell: k, end: e.findIndex((v, i) => i > 960 && e[i - 1] < 9 && v >= 9) * H * ms - 1 }; },
  noise() { const rms = y => Math.sqrt(y.reduce((a, v) => a + v * v, 0) / y.length) * ms, [w, p] = hiss(0.3).traces; return { white: rms(w), pink: rms(p), corner: 1 / (2 * Math.PI * 1e6 * 22e-12) / 1e3 }; },
  metal() {
    const own = new Set(Object.values(c.metal.parts).filter(p => /^v(C[1-6]|R4[0-5]|TM[12]|IC1[a-f])$/.test(p.id)).map(p => p.id)), o = Object.fromEntries(pitches().map((p, i) => [`o${i + 1}`, p.hz]));
    const level = (f, k) => swing(run(netlist([c.metal], Object.fromEntries([1, 2, 3, 4, 5, 6].map(i => [`OSC ${i}`, i > 1 ? 0 : t => 0.5 * Math.sin(2 * Math.PI * f * t)]))).filter(p => !own.has(p.id)), { seconds: 0.01, h: 1 / 768000, probes: [k] }).traces[0].slice(3800));
    const peak = (k, a, b) => { let best = 0, at = 0; for (let f = a; f < b; f *= 1.01) { const v = level(f, k); if (v > best) { best = v; at = f; } } return at; }; return { ...o, high: peak('HIGH', 6000, 8200), low: peak('LOW', 3000, 4000) };
  },
  bell: () => { const y = hit('bell', 0.6, ['CB OUT'])[0]; return { ...both('bell', 0.6, 'CB OUT'), half: ms * tenth(y, H, 0.01, 0.5), third: ms * tenth(y, H, 0.01, 1 / 3) }; },
  cymbal: () => ({ ...both('cymbal', 1.4, 'CY OUT') }),
  cymbalDecay() { const d = x => ms * tenth(hit('cymbal', x ? 2 : 0.8, ['CY OUT'], { at: { 'CYMBAL DECAY': x } })[0], H); return { least: d(0), most: d(1) }; },
  open: () => both('hats', 0.8, 'OH OUT'),
  openDecay() { const d = x => ms * tenth(hit('hats', x ? 1.1 : 0.4, ['OH OUT'], { at: { 'OPEN DECAY': x } })[0], H); return { least: d(0), most: d(1) }; },
  closed: () => both('hats', 0.2, 'CH OUT', { closed: true }),
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, queue = Object.keys(all), next = async () => { for (let k; (k = queue.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); };
    await Promise.all(Array.from({ length: 6 }, next));
    const text = JSON.stringify(Object.fromEntries([['made_from', stamp('drumr80')], ...Object.keys(all).map(k => [k, got[k]])]), (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/drumr80/claims.mjs'); process.exit(1); } } else { writeFileSync(out, text); console.log(text); }
  }
}
