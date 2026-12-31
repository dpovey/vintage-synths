// Every number that the article calculates, by name. `node learn/bassr81/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync, existsSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import { oscillator, hertz, voice, pulse, step } from './bench.js';
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';

const ends = y => y.reduce((a, v) => [Math.min(a[0], v), Math.max(a[1], v)], [Infinity, -Infinity]);
const max = y => ends(y)[1], min = y => ends(y)[0];
const cents = (a, b) => 1200 * Math.log2(a / b);
const osc = (cv, seconds, o = {}, probes = ['C33.1']) => { const r = oscillator(cv, seconds, probes, { h: 1e-6, ...o }); if (r.missed) throw Error('unsettled'); return r.traces.map(t => t.slice(Math.floor(t.length * 0.1))); };
const keys = list => step(t => list.some(([a, b]) => t >= a && t < b) ? 5 : 0);
const H = 2e-5;
/** Control circuit alone; the ladder's current is what the foot of a ladder at 4.7 V gives. */
const control = (list, accents, at, seconds, probes) => {
  const parts = netlist([c.control, c.amplifier], { KEY: keys(list), ACCENT: step(t => accents.some(([a, b]) => t >= a && t < b) ? 12 : 0), TAIL: 4.7, OUT: 0, RES: 0 }, { at, extra: [] });
  const r = run(parts, { seconds, h: H, probes }); if (r.missed) throw Error(`unsettled ${r.missed}`); return { ...r, parts };
};
const knobs = { 'CUT OFF FREQ': 0.5, 'ENV MOD': 0.5, DECAY: 0.5, ACCENT: 1, RESONANCE: 0.5 };
const fall = (y, share) => { const top = max(y), i = y.indexOf(top); for (let k = i; k < y.length; k++) if (y[k] < share * top) return (k - i) * H; return NaN; };
/** Ladder current from Q10 and Q11's voltage. */
const amps = (vb, ve) => 1e-14 * Math.exp((vb - ve) / 0.02585);

const all = {
  pitch() {
    const o = {}; for (const [k, cv, s] of [['low', 1, 0.08], ['a', 2.75, 0.03], ['c3', 3, 0.03], ['c5', 5, 0.012]]) o[k] = hertz(osc(cv, s)[0], 1e-6);
    o.offLow = cents(o.c3, o.low) - 2400; o.offHigh = cents(o.c5, o.c3) - 2400; return o;
  },
  waves() {
    const [s, q, c33] = osc(2.75, 0.04, {}, ['SAW', 'SQUARE', 'C33.1']), o = {};
    [o.sawLow, o.sawHigh] = ends(s); [o.squareLow, o.squareHigh] = ends(q);
    const wide = (cv, sec) => { const [y] = osc(cv, sec, {}, ['SQUARE']), t = y.slice(y.length / 3), m = (5.333 + Float32Array.from(t).sort()[Math.floor(0.8 * t.length)]) / 2;   // half way up its top, not its spike
      return t.filter(v => v > m).length / t.length; };
    o.widthLow = 100 * wide(2, 0.3); o.widthHigh = 100 * wide(4, 0.1); return o;
  },
  tuning() {
    // TUNING's upper end is unmarked in the print: on either supply, where TM4 must sit for 110 Hz, and how far TUNING then reaches
    const o = {}; for (const [k, to] of [['ref', '+5.3'], ['twelve', '+12']]) {
      const f = (x, tm, sec = 0.05) => hertz(osc(2.75, sec, { at: { TUNING: x }, trims: { TM4: tm }, move: { 'VR2.1': to } })[0], 1e-6);
      let a = 0, b = 1; for (let i = 0; i < 9; i++) { const m = (a + b) / 2; if (f(0.5, m) < 110) a = m; else b = m; }
      const tm = (a + b) / 2, mid = f(0.5, tm); o[`${k}Trim`] = 100 * tm; o[`${k}Down`] = cents(f(0, tm, 0.12), mid); o[`${k}Up`] = cents(f(1, tm), mid);
    } return o;
  },
  slide() {
    const bits = n => Object.fromEntries([0, 1, 2, 3, 4, 5].map(b => [`bit${b}`, n]));
    const code = (a, b) => Object.fromEntries([0, 1, 2, 3, 4, 5].map(k => [`bit${k}`, step(t => ((t < 0.05 ? a : b) >> k & 1) * 16 / 3)]));
    const go = (a, b, slide) => run(netlist([c.pitch], { ...code(a, b), SLIDE: slide ? pulse(5, 0.0499, 1) : 0 }), { seconds: 0.25, h: 1e-5, probes: ['CV'] }).traces[0];
    const y = go(11, 23, true), z = go(11, 12, true), n = go(11, 23, false), at = (y, share, a, b) => (y.findIndex((v, i) => i > 5000 && v > a + share * (b - a)) - 5000) * 1e-5 * 1e3;
    return { lowC: y[4000], octave: y.at(-1), semitone: 1e3 * (z.at(-1) - z[4000]), tau: at(y, 1 - 1 / Math.E, y[4000], y.at(-1)), most: at(y, 0.95, y[4000], y.at(-1)), mostSmall: at(z, 0.95, z[4000], z.at(-1)), plain: at(n, 0.95, n[4000], n.at(-1)) };
  },
  r110() {
    const o = {}; for (const [k, r] of [['right', 22e3], ['printed', 2.2e3]]) {
      const v = voice({}, 0.09, ['Q19.3'], { values: { R110: r, R111: r }, at: { RESONANCE: 1, 'CUT OFF FREQ': 0.5, 'ENV MOD': 0, DECAY: 0, ACCENT: 0 } });
      const y = v.traces[0].slice(-2936), peaks = []; for (let i = 3; i < y.length - 3; i++) if (y[i] > y[i - 1] && y[i] >= y[i + 1] && y[i] > y[i - 3] && y[i] > y[i + 3]) peaks.push(i);
      [o[`${k}Low`], o[`${k}High`]] = ends(y); o[`${k}Rings`] = peaks.length; if (k === 'right') o.period = (peaks.at(-1) - peaks[0]) / (peaks.length - 1) / 192;
      if (v.missed) throw Error('unsettled');
    } return o;
  },
  decay() {
    const o = {}; for (const [k, d, s] of [['min', 0, 0.7], ['max', 1, 4]]) o[k] = fall(control([[0.02, s]], [], { ...knobs, DECAY: d }, s, ['ENV']).traces[0], 0.1);
    const r = control([[0.02, 0.08]], [], knobs, 0.2, ['GATE', 'ENV']), g = r.traces[0], e = r.traces[1];
    o.peak = max(e); o.rest = e[500]; o.open = (g.findIndex(v => v > 6) * H - 0.02) * 1e3; o.shut = ((g.findLastIndex(v => v > 6) + 1) * H - 0.08) * 1e3; o.trigger = (e.findIndex(v => v > 6) * H - 0.02) * 1e3; return o;
  },
  accents() {
    // sixteenths at 130 beats a minute, all accented; the share of the filter's control that comes from the accent sweep
    const s = 60 / 130 / 4, list = [0, 1, 2, 3, 4, 5].map(i => [0.05 + i * s, 0.05 + i * s + s * 3.5 / 6]), o = {};
    for (const [k, res] of [['dry', 0], ['wet', 1]]) {
      const r = control(list, [[0.049, 1]], { ...knobs, RESONANCE: res }, 0.05 + 6 * s, ['Q11.2', 'Q9.3', 'VR4b.2']), i = r.traces[0].map((v, n) => amps(v, r.traces[1][n]));
      const top = list.map(([a]) => { const part = Array.from(i.slice(Math.round(a / H), Math.round((a + s) / H))), m = max(part); return [m, part.indexOf(m) * H * 1e3]; });
      o[`${k}Third`] = cents(top[2][0], top[0][0]) / 100; o[`${k}Second`] = cents(top[1][0], top[0][0]) / 100; o[`${k}Last`] = cents(top[5][0], top[0][0]) / 100; o[`${k}When`] = top[0][1];
    }
    const plain = control([[0.05, 0.12]], [], { ...knobs, RESONANCE: 0 }, 0.15, ['Q11.2', 'Q9.3']), acc = control([[0.05, 0.12]], [[0.049, 1]], { ...knobs, RESONANCE: 0 }, 0.15, ['Q11.2', 'Q9.3']);
    const m = r => max(r.traces[0].map((v, n) => amps(v, r.traces[1][n]))); o.up = cents(m(acc), m(plain)) / 100; return o;
  },
  volume() {
    // the control pin's current, from its voltage: a diode of two junctions
    const pin = v => 1e-14 * (Math.exp(v / 0.0517) - 1) * 1e6, o = {};
    for (const [k, a] of [['plain', []], ['accent', [[0.049, 1]]]]) { const r = control([[0.05, 0.5]], a, knobs, 0.5, ['IC15.3']); o[k] = max(r.traces[0].slice(2500).map(pin)); if (k === 'plain') { const y = Array.from(r.traces[0], pin); o.after = y.at(-1) / o.plain * 100; } }
    // what is left of the current 20 ms after the gate has closed: an accent goes round the gate
    for (const [k, a] of [['plainTail', []], ['accentTail', [[0.049, 1]]]]) { const r = control([[0.05, 0.09]], a, { ...knobs, ACCENT: 1 }, 0.13, ['IC15.3', 'GATE']), shut = r.traces[1].findLastIndex(v => v > 6), y = Array.from(r.traces[0], pin); o[k] = 100 * y[shut + 1000] / max(y); }
    o.louder = 20 * Math.log10(o.accent / o.plain); return o;
  },
  cutoff() {
    const o = {}, at = { ...knobs, 'ENV MOD': 0 }, rest = k => { const r = control([], [], { ...at, ...k }, 0.01, ['Q11.2', 'Q9.3', 'VR5.2', 'R71.1']); return amps(r.traces[0].at(-1), r.traces[1].at(-1)) * 1e6; };
    o.low = rest({ 'CUT OFF FREQ': 0 }); o.mid = rest({ 'CUT OFF FREQ': 0.5 }); o.high = rest({ 'CUT OFF FREQ': 1 }); o.reference = control([], [], at, 0.01, ['Q9.3']).traces[0].at(-1);
    o.modRest = cents(rest({ 'ENV MOD': 1 }), o.mid) / 100;
    const peak = m => { const r = control([[0.02, 0.1]], [], { ...at, 'ENV MOD': m }, 0.1, ['Q11.2', 'Q9.3']); return max(r.traces[0].map((v, n) => amps(v, r.traces[1][n]))) * 1e6; };
    o.envLeast = cents(peak(0), o.mid) / 100; o.envMost = cents(peak(1), rest({ 'ENV MOD': 1 })) / 100; return o;
  },
  coupling() {
    // C25 and C27 as they are and a hundred times as large, so that they pass everything: the lowest harmonic, and a swing's share of the one before at the lowest cutoff
    const at = { RESONANCE: 1, 'CUT OFF FREQ': 0, 'ENV MOD': 0, DECAY: 0, ACCENT: 0 }, h = 1 / 96000, o = {};
    const bass = big => { const hz = 64, lead = big ? 1.5 : 0.1, n = Math.round(1 / hz / h) * 2, y = voice({ WAVE: step(t => 10.8 - 5.1 * ((t * hz) % 1)) }, lead + n * h + 1e-4, ['OUT'], { h, values: big ? { C25: 1e-5, C27: 1e-5 } : {}, at: { ...at, RESONANCE: 0, 'CUT OFF FREQ': 0.5 } }).traces[0], k = Math.round(lead / h);
      let a = 0, b = 0; for (let i = 0; i < n; i++) { const w = 2 * Math.PI * hz * i * h; a += y[k + i] * Math.cos(w); b += y[k + i] * Math.sin(w); } return 20 * Math.log10(Math.hypot(a, b) / n); };
    o.bass = bass(false) - bass(true); return o;
  },
  bass() {
    // the lowest harmonic of a saw at 65 Hz at the output: what RESONANCE takes from it, with R122 and without
    const level = (res, r122) => { const h = 1 / 192000, hz = 64, lead = 0.12, n = Math.round(2 / hz / h), y = voice({ KEY: keys([[0.01, 1]]) , WAVE: step(t => 10.8 - 5.1 * ((t * hz) % 1)) }, lead + n * h + 1e-4, ['LINE'], { h, values: { R122: r122 }, at: { ...knobs, RESONANCE: res, 'ENV MOD': 0 } }).traces[0], k = Math.round(lead / h);
      let a = 0, b = 0; for (let i = 0; i < n; i++) { const w = 2 * Math.PI * hz * i * h; a += y[k + i] * Math.cos(w); b += y[k + i] * Math.sin(w); } return 20 * Math.log10(Math.hypot(a, b) / n); };
    return { with: level(1, 100e3) - level(0, 100e3), without: level(1, 1e9) - level(0, 1e9) };
  },
  slope() {
    // how much a sine loses for each octave, just above the cutoff of about 500 Hz and well above it
    const level = hz => { const h = 1 / 384000, lead = 0.06, n = Math.round(Math.ceil(0.02 * hz) / hz / h), y = voice({ WAVE: step(t => 8 + 2 * Math.sin(2 * Math.PI * hz * t)) }, lead + n * h + 1e-4, ['OUT'], { h, at: { ...knobs, RESONANCE: 0, 'ENV MOD': 0 } }).traces[0], k = Math.round(lead / h);
      let a = 0, b = 0, m = 0; for (let i = 0; i < n; i++) m += y[k + i] / n; for (let i = 0; i < n; i++) { const w = 2 * Math.PI * hz * i * h; a += (y[k + i] - m) * Math.cos(w); b += (y[k + i] - m) * Math.sin(w); } return 20 * Math.log10(Math.hypot(a, b) / n); };
    const l = [500, 1000, 4000, 8000].map(level); return { near: l[0] - l[1], far: l[2] - l[3] };
  },
  ringing() {
    // struck once, at full resonance: how much of a cycle is left in the next
    const left = (r110, tm) => {
      const v = voice({ WAVE: step(t => t < 0.02 ? 5.7 : 10.8) }, 0.075, ['OUT'], { h: 1 / 384000, values: { R110: r110 }, trims: {}, at: { RESONANCE: 1, 'CUT OFF FREQ': tm, 'ENV MOD': 0, DECAY: 0, ACCENT: 0 } });
      const y = v.traces[0], tops = []; for (let i = 8200; i < y.length - 2; i++) if (y[i] > y[i - 1] && y[i] >= y[i + 1] && y[i] - min(y.slice(i, i + 900)) > 1e-5) tops.push(i);
      const big = tops.map(i => y[i] - min(y.slice(i, Math.min(y.length, i + 700)))), n = Math.min(8, big.length - 1); return [100 * (big[n] / big[1]) ** (1 / (n - 1)), 384000 / ((tops[n] - tops[1]) / (n - 1))];
    };
    const [a, hz] = left(22e3, 0.5), [b, hz2] = left(22e3, 1), [d] = left(24e3, 1); return { mid: a, midHz: hz, top: b, topHz: hz2, more: d };
  },
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, todo = Object.keys(all); await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 8) }, async () => { for (let k; (k = todo.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); }));
    const sorted = Object.fromEntries([['made_from', stamp('bassr81')], ...Object.keys(all).map(k => [k, got[k]])]), text = JSON.stringify(sorted, (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/bassr81/claims.mjs'); process.exit(1); } } else writeFileSync(out, text);
    if (!process.env.CHECK) console.log(text);
  }
}
