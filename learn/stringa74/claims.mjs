// Every number that the article calculates, by name. `node learn/stringa74/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { step, hertz, played, harmonic, bassed, voiced, swept, clocked, clocking, between, triggered, YEARS } from './bench.js';

const sure = r => { if (r.missed) throw Error(`unsettled ${r.missed}`); return r.traces; }, db = x => 20 * Math.log10(x), ends = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return [a, b]; }, swing = y => { const [a, b] = ends(y); return b - a; };
const LOADS = [8, 4].map(f => ({ id: `load ${f}`, t: 'R', n: [`OUT ${f}`, 'gnd'], v: 1e4 }));
/** How loud a sine is behind a circuit, in decibels against what goes in. */
const gain = (sheets, src, out, hz, { v = 1e-3, sources = {}, seconds = 0, ...o } = {}) => { const h = 1 / hz / 200, y = sure(run(netlist(sheets, { ...sources, [src]: step(t => v * Math.sin(2 * Math.PI * hz * t)) }, o), { seconds: Math.max(0.05, 8 / hz, seconds), h, probes: [out] }))[0]; return db(harmonic(y.slice(-800), h, hz) / v); };
/** The rms of the last cycles without the steady part. */
const loud = (y, n) => { const z = y.slice(-n), m = z.reduce((a, v) => a + v, 0) / n; return Math.sqrt(z.reduce((a, v) => a + (v - m) ** 2, 0) / n); };
/** Seconds after `from` until a trace's loudness in windows of `size` samples stays below `share` of what it was. */
const gone = (y, h, from, size, share) => { const was = loud(y.slice(0, Math.round(from / h)), size); let i = Math.round(from / h); while (i + size < y.length && loud(y.slice(i, i + size), size) > was * share) i += size >> 2; return i + size < y.length ? i * h - from : NaN; };
/** Fits a sine at each frequency at once: [size, phase in degrees]. */
const fit = (y, h, hz) => { const n = y.length, m = y.reduce((a, v) => a + v, 0) / n; let z = 0; const w = Array.from(y, (_, i) => { const v = 0.5 - 0.5 * Math.cos(2 * Math.PI * i / n); z += v; return v; }); return hz.map(f => { let a = 0, b = 0; for (let i = 0; i < n; i++) { const x = 2 * Math.PI * f * i * h; a += w[i] * (y[i] - m) * Math.cos(x); b += w[i] * (y[i] - m) * Math.sin(x); } return [2 * Math.hypot(a, b) / z, Math.atan2(-b, a) * 180 / Math.PI]; }); };
const speed = (y, h) => { const up = []; let high = false; y.forEach((v, i) => { if (v > 5 && !high) { high = true; up.push(i); } if (v < -5) high = false; }); return (up.length - 1) / ((up.at(-1) - up[0]) * h); };
const turn = x => ((x % 360) + 540) % 360 - 180;
const strings = (key, year = 1979, set = {}) => { const h = 1 / 192000, hz = hertz(key); return harmonic(sure(played(key, ['tabs'], { seconds: 0.1 + 6 / hz, h, probes: ['STRINGS'], year, set: { VIOLIN: 'off', ...set } }))[0].slice(-Math.round(4 / hz / h)), h, hz); };

const all = {
  key() {
    const o = {}, hz = hertz(60), h = 1 / hz / 2000;
    for (const [year, n] of [[1979, 'new'], [1976, 'old']]) { const [v, spike, i] = sure(played(60, [], { seconds: 6 / hz, h, probes: ['gC279.1', 'gR99.1', 'OUT 8'], year, extra: LOADS })), y = i.slice(-2000).map(x => -x * 100), [lo, hi] = ends(y); o[`${n}Held`] = hi; o[`${n}Rest`] = v.at(-1); o[`${n}Spike`] = swing(spike.slice(-2000)); o[`${n}Shut`] = 100 * y.filter(x => x < hi * 0.1).length / 2000; o[`${n}Dip`] = 100 * y.filter(x => x < hi * 0.9).length / 2000; o[`${n}Least`] = lo; }
    o.share = 100 * o.newHeld / (o.newSpike / 0.1 / 1);   // of what the spike could take over through 100 k, in per cent: µA against V / 100 k
    const slow = sure(played(60, [], { seconds: 0.2, h: 1e-5, probes: ['gC279.1'], finger: t => t > 0.05 ? 12 : 0, extra: LOADS }))[0], a = slow[4900], b = slow.at(-1); o.attack = 1e2 * (slow.findIndex(v => v < a + 0.9 * (b - a)) * 1e-5 - 0.05) * 10; return o;
  },
  harmonics() {
    // the overtones that a square lacks: even ones, in the current through the gate
    const hz = hertz(48), h = 1 / hz / 2000, y = sure(played(48, [], { seconds: 6 / hz, h, probes: ['OUT 8'], extra: LOADS }))[0].slice(-4000), one = harmonic(y, h, hz); return Object.fromEntries([2, 3, 4, 5, 8].map(k => [`h${k}`, db(harmonic(y, h, hz, k) / one)]));
  },
  release() {
    const o = {}, hz = hertz(60), h = 1 / 48000, size = Math.round(4 / hz / h);
    for (const [n, x, s] of [['short', 0, 1], ['middle', 0.5, 1.5], ['long', 1, 6]]) { const y = sure(played(60, ['tabs'], { seconds: s, h, probes: ['STRINGS'], at: { 'SUSTAIN LENGTH': x }, set: { VIOLIN: 'off' }, finger: t => t < 0.3 ? 12 : 0 }))[0]; o[n] = gone(y, h, 0.3, size, 0.01); o[`${n}Half`] = gone(y, h, 0.3, size, 0.5); } return o;
  },
  levels() { const v = [36, 44, 45, 54, 55, 64, 65, 74, 75, 84].map(k => db(strings(k))), [a, b] = ends(v); return { spread: b - a, old: Math.max(...[48, 60, 72].map(k => Math.abs(db(strings(k, 1976) / strings(k))))) }; },
  brass() {
    const o = {}; for (const kind of ['trumpet', 'horn']) {
      let best = -1e9, at = 0; const g = hz => gain([c.brass], '8 HIGH', 'BRASS', hz, { v: 1e-4, sources: { ...YEARS[1979], '8 LOW': 0 }, set: { BRASS: kind }, extra: [{ id: 'preamp', t: 'R', n: ['BRASS', 'gnd'], v: 7e3 }] });
      for (let f = 600; f < 9000; f *= 2 ** (1 / 24)) { const v = g(f); if (v > best) { best = v; at = f; } } o[`${kind}At`] = at; o[`${kind}Lift`] = best - g(300);
    } return o;
  },
  amplifier() {
    const o = {}, g = (fade, hz) => gain([c.amplifier], 'STRINGS', 'aIC60.3', hz, { v: 2e-4, sources: { ...YEARS[1979], FADE: fade, BRASS: 0 }, seconds: 0.3 }); for (const [n, v] of [['shut', 0], ['open', 15.6]]) for (const [m, hz] of [['Low', 100], ['High', 2000]]) o[n + m] = g(v, hz);
    o.range = o.openHigh - o.shutHigh; o.bassCut = o.openHigh - o.openLow; o.half = (() => { let a = 50, b = 3000; for (let i = 0; i < 12; i++) { const m = Math.sqrt(a * b); if (g(15.6, m) < o.openHigh - 3) a = m; else b = m; } return a; })(); return o;
  },
  crescendo() {
    // a viola key, with CRESCENDO at its longest: when its first and its eighth harmonic are 6 dB below what they become
    const o = {}; for (const [n, x] of [['short', 0], ['long', 1]]) {
      const hc = 5e-5, f = sure(triggered([t => t > 0.05 ? 12 : 0, 0], { seconds: 3, h: hc, probes: ['FADE'], at: { CRESCENDO: x } }))[0], h = 1 / 64000, hz = hertz(48), y = sure(played(48, ['tabs', 'amplifier'], { seconds: 3, h, probes: ['DRY'], set: { VIOLIN: 'off' }, sources: { FADE: step(t => f[Math.min(f.length - 1, Math.round(t / hc))]) } }))[0], size = Math.round(3 / hz / h);
      for (const k of [1, 8]) { const end = harmonic(y.slice(-size), h, hz, k); let i = Math.round(0.055 / h); while (i + size < y.length && harmonic(y.slice(i, i + size), h, hz, k) < end / 2) i += size >> 2; o[`${n}${k}`] = 1e3 * ((i + size / 2) * h - 0.05); }
    } return o;
  },
  trigger() {
    const h = 2e-5, [cut, fade, one, two] = sure(triggered([t => t > 0.1 && t < 1.6 ? 12 : 0, t => t > 1 && t < 2.2 ? 12 : 0], { seconds: 3, h, probes: ['CUT', 'FADE', 'tR431.1', 'tR431.2'] })), i = t => Math.round(t / h), up = cut.slice(i(0.1), i(0.3)).filter(v => v > -12).length * h;
    return { suppress: 1e3 * up, second: 1e3 * cut.slice(i(1), i(1.2)).filter(v => v > -12).length * h, rest: cut[i(0.05)], top: ends(cut)[1], empty: 1e3 * (fade.slice(i(0.1)).findIndex(v => v < 0.5) * h), before: fade[i(0.99)], after: fade[i(1.05)] };
  },
  bass() {
    const h = 1 / 48000, up = step(t => t > 0.05 && t < 1.2 ? -1.6 : -24.2), S = sure(voiced(48, up, { seconds: 3.6, h, probes: ['S'] }))[0], i = t => Math.round(t / h), to = (from, share, end) => { const a = S[i(from) - 2], b = S[i(end)]; return (S.slice(i(from)).findIndex(v => Math.abs(v - a) > share * Math.abs(b - a)) * h); };
    const rest = sure(voiced(48, -24.2, { seconds: 2, h: 1e-4, probes: ['S'] }))[0].at(-1);
    return { rest, on: S[i(1.19)], attack: to(0.05, 0.632, 1.19), release: to(1.2, 0.632, 3.59) };
  },
  sweeps() {
    const h = 1e-3, table = clocked([19, 20, 21, 22, 23, 25, 27, 29, 31, 33, 35, 37]), t = sure(swept({ seconds: 14, h: 2e-4, every: 5, lead: 5, probes: ['SWEEP 1', 'SWEEP 2', 'SWEEP 3', 'cIC47.3', 'cIC98.3'] })), slow = speed(t[3], h), fast = speed(t[4], h), o = { slow, fast, swing: swing(t[0]) }, late = [];
    t.slice(0, 3).forEach((y, i) => {
      const k = clocking(y, h, table, { warm: 13.5 }), d = Array.from(k.hertz, f => 185e6 / 2 / f), [a, b] = fit(d, h, [slow, fast]), [lo, hi] = ends(d); late.push([a[1], b[1]]); const j = i + 1;
      Object.assign(o, { [`mean${j}`]: d.reduce((p, v) => p + v, 0) / d.length / 1e3, [`least${j}`]: lo / 1e3, [`most${j}`]: hi / 1e3, [`slow${j}`]: a[0], [`fast${j}`]: b[0], [`slowAt${j}`]: turn(a[1] - late[0][0]), [`fastAt${j}`]: turn(b[1] - late[0][1]) });
      if (!i) { o.rest = between(table, k.rest, 'hertz'); o.wire = k.rest; const c = ends(k.hertz); o.clockLow = c[0]; o.clockHigh = c[1]; o.half = c[0] / 2;
        o.slowCents = 1200 * Math.log2(1 + 2 * Math.PI * slow * a[0] * 1e-6); o.fastCents = 1200 * Math.log2(1 + 2 * Math.PI * fast * b[0] * 1e-6); }
    }); return o;
  },
  behind() {
    // the filters behind a line, the chip's pin driven
    const g = hz => { const h = 1 / hz / 200, p = netlist([c.line], { '+21': 21, SWEEP: 0, DRY: 0 }, { extra: [{ id: 'others', t: 'R', n: ['WET', 'gnd'], v: 5e3 }] }).filter(p => !/^m(TR[12]|D|R(2|4|12|14|20|7|19|6|8|10|16|26)$|C(18|5|1|22|25|27)$|IC)/.test(p.id)); p.push({ id: 'pin', t: 'V', n: ['mIC.4'], v: step(t => 9 + 0.2 * Math.sin(2 * Math.PI * hz * t)) }); return db(harmonic(sure(run(p, { seconds: Math.max(6e-3, 8 / hz), h, probes: ['WET'] }))[0].slice(-800), h, hz)); }, base = g(1000);
    return { at5: g(5000) - base, at10: g(10000) - base, at16: g(16000) - base };
  },
  ways() {
    const o = {}, g = (out, hz) => gain([c.output], 'WET', out, hz, { v: 0.02, sources: { '+13': 13, DRY: 0 }, at: { VOLUME: 1 }, set: { MODULATION: 'on' }, seconds: 0.12 }); const high = g('HIGH', 1000); for (const hz of [262, 1046, 3138, 12552]) o[`f${hz}`] = g('LOW', hz) - high; o.least = Math.min(...[2500, 3000, 3500, 4000, 4500, 5000].map(f => g('LOW', f))) - high; return o;
  },
  chip() { const s = c.line.parts.find(p => p.t === 'L').stages; return { stages: s, at45: s / 2 / 45 }; },
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, todo = Object.keys(all); await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 6) }, async () => { for (let k; (k = todo.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); }));
    const sorted = Object.fromEntries([['made_from', stamp('stringa74')], ...Object.keys(all).map(k => [k, got[k]])]), text = JSON.stringify(sorted, (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/stringa74/claims.mjs'); process.exit(1); } } else { writeFileSync(out, text); console.log(text); }
  }
}
