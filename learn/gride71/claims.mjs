// Every number that the article calculates, by name. `node learn/gride71/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import * as c from './circuits.js';
import { step, sine, oscillator, hertz, ends, swing, swingOfSaw, mean, trapezoid, turns, filter, ring, shaper, channel, reverb, noise, corners, stepFor, build, HISS } from './bench.js';
import { figures } from './figures.js'; import { START } from './start.js';
import { run } from '../engine/solver.js';

const sure = r => { if (r.missed) throw Error(`unsettled ${r.missed}`); return r.traces; }, dB = x => 20 * Math.log10(x), H = 1 / 192000;
/** The strength of one frequency in a trace's end, over whole cycles. */
const tone = (y, hz, h, cycles = Math.floor(y.length * h * hz)) => { const n = Math.round(cycles / hz / h), k = y.length - n, m = mean(y.slice(k)); let a = 0, b = 0; for (let i = 0; i < n; i++) { const w = 2 * Math.PI * hz * i * h; a += (y[k + i] - m) * Math.cos(w); b += (y[k + i] - m) * Math.sin(w); } return 2 * Math.hypot(a, b) / n; };
/** An oscillator's own sound: whole cycles of it, and its pitch. `near` is roughly what to expect. */
const osc = (n, near, probes, o = {}) => { const h = stepFor(near), from = Math.round(1.2 / near / h), t = sure(oscillator(n, 5 / near, ['RAMP', ...probes], { all: probes.length > 0, ...o, h })).map(y => y.slice(from)); return { h, hz: hertz(t[0], h), ramp: t[0], t: t.slice(1) }; };
const pitch = (n, near, o) => osc(n, near, [], o).hz, dial = x => ({ at: { 'FREQUENCY 1': x / 10 } });
const tap = corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]);
const alone = (x, { seconds = 0.4, h = H, response = 1, ...o } = {}) => { const y = sure(filter({ 'COL H': tap, ...o.sources }, seconds, ['OUT'], { h, ...o, at: { 'FILTER FREQUENCY': x / 10, RESPONSE: response, ...o.at } }))[0]; return y.slice(y.length >> 1); };
/** Decibels through the filter for a small sine. */
const gain = (x, hz, response = 0, v = 0.01) => { const seconds = 0.15 + 10 / hz; return dB(tone(sure(filter({ 'COL H': sine(hz, v) }, seconds, ['OUT'], { at: { 'FILTER FREQUENCY': x / 10, RESPONSE: response } }))[0], hz, H, 6) / v); };
/** Decibels between the strongest lines of two sounds: the worst over the lines within 40 dB of the first's strongest. */
const differ = (a, ha, b, hb, hz, lines = 12) => { const A = [], B = []; for (let k = 1; k <= lines; k++) { A.push(tone(a, k * hz, ha, 4 * k)); B.push(tone(b, k * hz, hb, 4 * k)); } const top = Math.max(...A); return Math.max(...A.map((v, i) => v > top / 100 ? Math.abs(dB(v / B[i])) : 0)); };

const all = {
  count() { const s = Object.values(c).filter(s => s.parts); return { sheets: s.length, parts: s.reduce((n, x) => n + x.parts.length, 0) }; },
  board() {
    const E = set => run(build(['board'], { SINE: 1, TRI: 0 }, { set: { a: 'out', b: 'out', c: 'out', d: 'out', ...set } }), { seconds: 2e-3, h: 1e-3, probes: ['E'], settle: false }).traces[0].at(-1);
    const one = E({ a: 'in' }), two = E({ a: 'in', b: 'in' }), mixed = E({ a: 'in', c: 'in' }); return { one, two, mixed, loses: -dB(two / one), losesMixed: -dB(mixed / one) };
  },
  one() {
    const o = {}, a = osc(1, 261, ['VR13.1'], dial(6)); o.at6 = a.hz; [o.rampLow, o.rampHigh] = ends(a.ramp); [o.sawLow, o.sawHigh] = ends(a.t[0]);
    o.at8 = pitch(1, 2100, dial(8)); o.octaves = Math.log2(o.at8 / o.at6); o.at0 = pitch(1, 1.6, dial(0)); o.at10 = pitch(1, 16000, dial(10));
    const down = pitch(1, 600, { ...dial(6), sources: { 'COL I': -0.3 }, values: { R179: 14700 } }), rest = pitch(1, 261, { ...dial(6), values: { R179: 14700 } }); o.perOctave = 0.3 / Math.log2(down / rest);   // with the pin's 2.7 k
    o.smaller = pitch(1, 522, { ...dial(6), values: { C59: 7.5e-9 } }) / o.at6; return o;
  },
  sine() {
    const o = {}, a = osc(1, 261, ['VR14.1', 'Q69.1'], dial(6)), one = tone(a.t[0], a.hz, a.h, 3); [o.low, o.high] = ends(a.t[0]); for (const k of [2, 3]) o[`h${k}`] = -dB(tone(a.t[0], k * a.hz, a.h, 3 * k) / one);
    o.folded = swing(a.t[1]); const s = osc(1, 261, ['VR14.1'], { at: { 'FREQUENCY 1': 0.6, 'SHAPE 1': 0.25 } }).t[0]; o.second = -dB(tone(s, 2 * a.hz, a.h, 6) / tone(s, a.hz, a.h, 3));
    const e = osc(1, 261, ['VR14.1'], { at: { 'FREQUENCY 1': 0.6, 'SHAPE 1': 0 } }).t[0]; o.left = swing(e); o.swing = o.high - o.low; return o;
  },
  two() {
    const o = {}, up = (q, [a, b] = ends(q)) => b - a < 1 ? (mean(q) > 0 ? 100 : 0) : 100 * q.reduce((n, v) => n + (v > (a + b) / 2), 0) / q.length, whole = (x, n) => x.slice(-Math.round(3 / n.hz / n.h));
    const at = (n, near, x, more = {}) => { const a = osc(n, near, ['VR16.1', 'VR17.1'], { ...more, at: { 'FREQUENCY 1': n === 3 ? 0.8 : 0.6, 'SHAPE 2': x } }); return { hz: a.hz, triangle: a.t[0], square: whole(a.t[1], a) }; };
    const m = at(2, 261, 0.5); o.at6 = m.hz; [o.triLow, o.triHigh] = ends(m.triangle); [o.sqLow, o.sqHigh] = ends(m.square); o.up5 = up(m.square); o.up25 = up(at(2, 261, 0.25).square); o.up75 = up(at(2, 261, 0.75).square); o.asPrinted = up(at(2, 261, 0.5, { values: { R227: 27e3 } }).square); o.older = up(at(2, 261, 0.5, { values: { R225: 12e3, R227: 15e3 } }).square);
    const t = at(3, 63, 0.5); o.threeAt8 = t.hz; o.threeUp = up(t.square); o.threeAt10 = pitch(3, 520, dial(10)); o.threeSlow = 1 / hertz(sure(oscillator(3, 130, ['RAMP'], { all: false, h: 1e-3, ...dial(0) }))[0].slice(5000), 1e-3); o.twoAt10 = pitch(2, 18000, dial(10)); o.octaves = Math.log2(pitch(2, 2100, dial(8)) / o.at6); return o;
  },
  noise() {
    const o = {}, level = (x, hz) => { const h = Math.min(1e-5, 1 / hz / 100); return dB(tone(sure(noise(0.1 + 6 / hz, ['ROW 7'], { source: sine(hz, 1e-4), h, at: { 'NOISE COLOUR': x } }))[0], hz, h, 4) / 1e-4); };
    for (const [n, x] of [['Low', 1], ['Mid', 0.5], ['High', 0]]) { const m = level(x, 1000); o[`bass${n}`] = level(x, 100) - m; o[`treble${n}`] = level(x, 8000) - m; }
    const t = sure(noise(0.1, ['Q109.1', 'ROW 7'])).map(y => y.slice(8000)); o.rest = mean(t[0]); o.swing = swing(t[1]); o.hiss = 2e3 * HISS; const g = sure(noise(0.1, ['Q109.1'], { source: sine(1000, 1e-4) }))[0]; o.times = tone(g, 1000, 5e-6, 20) / 1e-4; return o;
  },
  sings() {
    const o = {}; const y = alone(5); o.at5 = hertz(y, H); o.volts = swing(y); o.at0 = hertz(alone(0, { seconds: 1.6, h: 1 / 48000 }), 1 / 48000); o.at10 = hertz(alone(10, { seconds: 0.06, h: 1 / 1536000 }), 1 / 1536000);
    const row = sure(filter({ 'COL H': tap }, 0.3, ['ROW 10'], { at: { RESPONSE: 1 } }))[0].slice(28800); o.row = swing(row);
    let a = 0.3, b = 0.8; for (let i = 0; i < 8; i++) { const m = (a + b) / 2; if (swing(alone(5, { response: m, seconds: 0.8 }).slice(-6000)) > 0.02) b = m; else a = m; } o.begins = 10 * b;
    const pin = { values: { R76: 12700 } }, f = v => hertz(alone(5, { ...pin, sources: { 'COL N': v } }), H); o.perOctave = 0.3 / Math.log2(f(-0.3) / f(0)); o.octaves = Math.log2(hertz(alone(7), H) / o.at5); return o;
  },
  slopes() {
    const o = {}; o.pass = gain(5, 40); const [a0, a1, a2, a3] = [261, 522, 1044, 2088].map(f => gain(5, f)); o.cutoff = o.pass - a0; o.first = a0 - a1; o.second = a1 - a2; o.third = a2 - a3; o.bassOpen = gain(6, 50, 0); o.bassHigh = gain(6, 50, 0.48); o.bassLoss = o.bassOpen - o.bassHigh;
    const y = sure(filter({ 'COL N': corners([[0, 0], [0.3, 0], [0.30001, -0.4], [1, -0.4]]) }, 0.42, ['Q20.2'], { h: 1 / 48000 }))[0], a = y[14300], b = y.at(-1), k = y.findIndex((v, i) => i > 14400 && Math.abs(v - a) > Math.abs(b - a) * (1 - 1 / Math.E)); o.follows = 1e3 * (k / 48000 - 0.3); return o;
  },
  rests() {
    // the voltages that EMS prints on the filter's sheet, against ours
    const print = { 'Q23.2': 8, 'Q23.3': 7.5, 'Q22.1': 4.75, 'Q25.1': 4.6, 'Q22.2': 1.5, 'Q25.2': 1.75, 'Q27.1': 8.5, 'Q27.3': 5.75, 'Q29.3': 9.25, 'Q31.1': 10.2, 'Q20.1': 11, 'Q20.3': -0.5 }, r = sure(filter({}, 0.5, Object.keys(print), { h: 1e-4 }));
    const off = Object.keys(print).map((k, i) => Math.abs(r[i].at(-1) - print[k])); return { how: off.length, worst: Math.max(...off), typical: off.sort((a, b) => a - b)[off.length >> 1] };
  },
  ring() {
    const o = {}, go = (A, B, probes = ['ROW 13'], more) => sure(ring({ 'COL E': A, 'COL F': B }, 0.15, probes, { h: H, ...more }))[0], y = go(sine(440, 0.6), sine(130, 0.6));   // whole cycles of 10 Hz fit them all
    const line = f => tone(y, f, H, f / 10); o.sum = line(570); o.difference = line(310); o.A = -dB(line(440) / o.sum); o.B = -dB(line(130) / o.sum); const two = (a, b) => { const y = go(sine(440, a), sine(130, b)); return tone(y, 570, H, 57); };
    o.halfA = dB(o.sum / two(0.3, 0.6)); o.halfB = dB(o.sum / two(0.6, 0.3)); o.half = dB(o.sum / two(0.3, 0.3)); const s = go(sine(440, 0.6), sine(440, 0.6)); o.octave = dB(tone(s, 880, H, 40) / tone(s, 440, H, 20));
    o.leakA = 1e3 * swing(go(sine(1000, 0.75), 0).slice(-9600)); o.leakB = 1e3 * swing(go(0, sine(1000, 0.75)).slice(-9600)); o.most = swing(go(sine(1000, 0.75), sine(70, 0.75)).slice(-19200)); return o;
  },
  times() {
    const o = {}, go = (seconds, at, more) => { const r = trapezoid(seconds, ['GATE', 'TRAP'], { c48: 5, at, ...more }); sure(r); return { t: turns(r.traces[0], seconds / 20000), y: r.traces[1], h: seconds / 20000 }; }, zero = { ATTACK: 0, ON: 0, DECAY: 0, OFF: 0 };
    const a = go(0.2, zero), ons = a.t.filter(x => x[1]); o.period = 1e3 * (ons.at(-1)[0] - ons.at(-3)[0]) / 2; o.most = 1e3 / o.period; [o.low, o.high] = ends(a.y);
    const on = (at, seconds, more) => { const { t } = go(seconds, { ...zero, ...at }, more), k = t.findIndex(x => x[1]); return { on: t[k + 1][0] - t[k][0], off: t[k + 2] ? t[k + 2][0] - t[k + 1][0] : 0 }; };
    o.onShort = 1e3 * on({}, 0.2).on; o.offShort = 1e3 * on({}, 0.2).off; o.onLong = on({ ON: 1 }, 10).on; const p = go(8, { ...zero, ON: 1, OFF: 1 }, { press: 0.3, c48: 10 }), k = p.t.findIndex(x => x[1]); o.onPressed = p.t[k + 1][0] - p.t[k][0]; o.offLong = on({ OFF: 0.7 }, 10).off;
    const slope = (at, seconds) => { const g = go(seconds, { ...zero, ...at }, { press: 0.02, c48: 10 }), [lo, hi] = ends(g.y), from = g.t.findIndex(v => v[1]); return { g, lo, hi, from }; };
    const s = slope({ ATTACK: 1, ON: 1, OFF: 1 }, 6), i0 = Math.round(s.g.t[s.from][0] / s.g.h), done = s.g.y.findIndex((v, i) => i > i0 && v < s.lo + 0.05 * (s.hi - s.lo)); o.attack = s.g.h * (done - i0);
    const d = slope({ DECAY: 1, OFF: 1 }, 30), i1 = Math.round(d.g.t[d.from + 1][0] / d.g.h), up = d.g.y.findIndex((v, i) => i > i1 && v > d.lo + 0.95 * (d.hi - d.lo)); o.decay = d.g.h * (up - i1); return o;
  },
  pull() { // how much a voltage in column L changes the decay, with a pin
    const at = { ATTACK: 0, ON: 0, DECAY: 0.5, OFF: 1 }, fall = v => { const seconds = 2, h = seconds / 20000, r = trapezoid(seconds, ['TRAP', 'GATE'], { at, press: 0.02, c48: 10, values: { R132: 12700 }, sources: { 'COL L': v } }), y = sure(r)[0], [lo, hi] = ends(y), t = turns(r.traces[1], h), k = Math.round(t[t.findIndex(x => x[1]) + 1][0] / h); return h * (y.findIndex((v, i) => i > k && v > lo + 0.9 * (hi - lo)) - k); };
    return { middle: 1e3 * fall(0), perTwo: 0.3 / Math.log2(fall(0.15) / fall(-0.15)) };
  },
  shaper() {
    const o = {}, g = (T, v = 0.3) => tone(sure(shaper({ 'COL D': sine(1000, v), 'OUT T': T }, 0.1, ['Q48.2', 'VR11.1'], { h: H }))[1], 1000, H, 20) / v; const low = -0.66, high = 6.72;   // the trapezoid's two ends at Q43's collector, as `inside` finds them
    o.open = g(low); o.half = g((low + high) / 2); o.quarter = g(high - (high - low) / 4); o.leak = 1e3 * swing(sure(shaper({ 'COL D': sine(1000, 0.75), 'OUT T': high }, 0.1, ['VR11.1'], { h: H }))[0].slice(-4800)); o.shut = -dB(g(high) / o.open); o.halfdB = -dB(o.half / o.open); return o;
  },
  inside() { const r = trapezoid(0.4, ['OUT T'], { at: { ATTACK: 0.1, ON: 0.1, DECAY: 0, OFF: 0.1 } }), [low, high] = ends(sure(r)[0].slice(4000)); return { low, high }; },
  channel() {
    const o = {}, go = (L, v = 0.75, more = {}) => sure(channel({ 'COL A': sine(1000, v), ...more.sources }, 0.3, ['A3.3', 'LEFT OUT'], { h: 1 / 96000, values: more.values, at: { 'OUTPUT LEVEL': L } })).map(y => y.slice(-9600));
    const m = go(0.5); o.rest = mean(m[0]); const ramp = step(t => 0.75 * (2 * ((t * 261) % 1) - 1), null, true), test = values => swingOfSaw(sure(channel({ 'COL A': ramp }, 0.16, ['LEFT OUT'], { h: H, values }))[0].slice(Math.round(0.148 / H)), H, 261, 0.148); o.five = test(); o.five150 = test({ R47: 150e3 }); o.rest150 = mean(go(0.5, 0, { values: { R47: 150e3 }, sources: { '-7.8': -7.2 } })[0]); o.ten = swing(go(1, 0.2)[1]) / swing(go(0.5, 0.2)[1]); o.shut = 1e3 * swing(go(0)[1]); const volt = v => tone(go(0, 0.05, { sources: { 'COL O': v } })[1], 1000, 1 / 96000, 20) / 0.05; [o.volt1, o.volt2] = [1, 2].map(volt); o.upHigh = dB(o.volt2 / o.volt1); o.upLow = dB(volt(0.5) / volt(0.25));   // the voltage is the column's own
    const tone2 = (T, hz) => { const y = sure(channel({ 'COL A': sine(hz, 0.2) }, 0.3, ['LEFT OUT'], { h: 1 / 192000, at: { TONE: T } }))[0]; return dB(tone(y, hz, 1 / 192000, 8)); }; for (const [n, T] of [['Left', 0], ['Mid', 0.5], ['Right', 1]]) { const k = tone2(T, 1000); o[`bass${n}`] = tone2(T, 100) - k; o[`treble${n}`] = tone2(T, 8000) - k; }
    return o;
  },
  reverb() {
    const o = {}, dry = (x, m = 0) => tone(sure(reverb({ 'COL G': sine(1000, 0.1), 'COL M': m }, 0.3, ['VR4.1'], { h: 1 / 96000, at: { 'REVERB MIX': x } }))[0], 1000, 1 / 96000, 20) / 0.1, wet = (x, m = 0) => tone(sure(reverb({ 'COL M': m }, 0.3, ['VR4.1'], { h: 1 / 96000, springs: sine(1000, 1e-3), at: { 'REVERB MIX': x } }))[0], 1000, 1 / 96000, 20) / 1e-3;
    o.dry0 = dry(0); o.dry5 = dry(0.5); o.dry10 = -dB(dry(1) / o.dry0); o.wet0 = wet(0); o.wet10 = wet(1); o.more = dB(o.wet10 / o.wet0); o.wetMinus = wet(0.5, -2); o.wetPlus = wet(0.5, 2); const h = 1 / 96000, t = sure(reverb({ 'COL G': sine(440, 0.5) }, 0.3, ['coil 1.1', 'coil 1.2'], { h })); o.coil = 1e3 * tone(t[0].map((v, i) => v - t[1][i]), 440, h, 20) / 8;
    const r = sure(reverb({}, 0.3, ['Q10.2'], { h, at: { 'REVERB MIX': 0 } }))[0].at(-1); o.gate0 = r; o.gate10 = sure(reverb({}, 0.3, ['Q10.2'], { h, at: { 'REVERB MIX': 1 } }))[0].at(-1); return o;
  },
  steps() { // the page's steps against steps four times as fine: the strongest lines
    const o = {}, a = (h, x, f) => sure(filter({ 'COL H': sine(220, 0.4) }, 0.2, ['OUT'], { h, at: { 'FILTER FREQUENCY': x, RESPONSE: f } }))[0]; o.filter = differ(a(H / 4, 0.6, 0.45), H / 4, a(1 / 96000, 0.6, 0.45), 1 / 96000, 220);
    const s = h => hertz(alone(6, { h, seconds: 0.3 }), h); o.pitch = 1200 * Math.log2(s(1 / 96000) / s(H / 4)); const r = h => sure(ring({ 'COL E': sine(440, 0.6), 'COL F': sine(110, 0.6) }, 0.15, ['ROW 13'], { h }))[0]; o.ring = differ(r(H / 4), H / 4, r(1 / 96000), 1 / 96000, 110);
    const g = h => sure(shaper({ 'COL D': sine(440, 0.6), 'OUT T': 2 }, 0.15, ['ROW 12'], { h }))[0]; o.shaper = differ(g(H / 4), H / 4, g(1 / 96000), 1 / 96000, 440, 6); const p = d => { const h = stepFor(261) / d, y = sure(oscillator(1, 0.02, ['RAMP'], { all: false, h, ...dial(6) }))[0]; return hertz(y.slice(y.length >> 2), h); }; o.oscillator = 1200 * Math.log2(p(1) / p(4)); return o;
  },
  page() { // what the figures show before anybody touches them
    const f = (k, more) => figures[k]({ ...START, ...more }); const s = f('ladder', { into: 'none', at: { ...START.at, RESPONSE: 1 } }); return { sings: hertz(s.lines[2].y, s.lines[2].h) };
  },
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, todo = Object.keys(all); await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 8) }, async () => { for (let k; (k = todo.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); }));
    const sorted = Object.fromEntries([['made_from', stamp('gride71')], ...Object.keys(all).map(k => [k, got[k]])]), text = JSON.stringify(sorted, (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/gride71/claims.mjs'); process.exit(1); } } else { writeFileSync(out, text); console.log(text); }
  }
}
