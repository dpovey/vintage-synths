// Every number that the article calculates, by name. `node learn/monok78/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { step, corners, sine, keyboard, volts, oscillator, hertz, ends, swing, through } from './bench.js';

const cents = (a, b) => 1200 * Math.log2(a / b), mean = y => y.reduce((a, v) => a + v, 0) / y.length, sure = r => { if (r.missed) throw Error(`unsettled ${r.missed}`); return r.traces; };
/** The strength of one frequency in a trace, over whole cycles. */
const tone = (y, hz, h) => { const n = Math.round(Math.floor(y.length * h * hz) / hz / h), k = y.length - n, m = mean(y.slice(k)); let a = 0, b = 0; for (let i = 0; i < n; i++) { const w = 2 * Math.PI * hz * i * h; a += (y[k + i] - m) * Math.cos(w); b += (y[k + i] - m) * Math.sin(w); } return 2 * Math.hypot(a, b) / n; };
const part = (s, id) => s.parts.find(p => p.id === id).v;
const H = 1 / 192000, SHEETS = { early: ['high', 'low'], late: ['lateHigh', 'lateLow'] }, OUT = { 'HIGH-PASS': 'HP OUT', 'LOW-PASS': 'LP OUT' };
const tap = corners([[0, 0], [1e-3, 0], [1.1e-3, 0.5], [2e-3, 0.5], [2.1e-3, 0]]);
/** What a filter does by itself after a tap: the last of its sound. */
const alone = (kind, f, cutoff, peak, { seconds = 0.4, h = H, ...o } = {}) => { const other = f === 'HIGH-PASS' ? 'LOW-PASS' : 'HIGH-PASS', y = sure(through(SHEETS[kind], { MIXED: tap }, seconds, [OUT[f]], { h, at: { [`${f} CUTOFF`]: cutoff, [`${f} PEAK`]: peak, [`${other} CUTOFF`]: f === 'HIGH-PASS' ? 1 : 0 }, ...o }))[0]; return y.slice(y.length >> 1); };
/** Decibels through a filter for a sine of `v` volts at the mixer. */
const gain = (kind, f, cutoff, hz, v = 0.05, { peak = 0, h = H } = {}) => { const seconds = 0.08 + 12 / hz, y = sure(through(SHEETS[kind], { MIXED: sine(hz, v) }, seconds, [OUT[f]], { h, at: { [`${f} CUTOFF`]: cutoff, [`${f} PEAK`]: peak, ...(f === 'LOW-PASS' ? { 'HIGH-PASS CUTOFF': 0 } : { 'LOW-PASS CUTOFF': 1 }) } }))[0]; return 20 * Math.log10(tone(y.slice(-Math.round(8 / hz / h)), hz, h) / v); };
const osc = (key, seconds, probes, o = {}) => { const h = 2e-7, t = sure(oscillator(volts(key), seconds, probes, { h, ...o })); return { h, t: t.map(y => y.slice(y.length >> 2)) }; };

const all = {
  keys() {
    const v = keyboard(), off = v.map((x, k) => cents(x, v[36] * 2 ** ((k - 36) / 12))), same = keyboard({ all: 427 }).map((x, k, y) => cents(x, y[36] * 2 ** ((k - 36) / 12)));
    return { low: v[0], second: v[12], third: v[24], top: v[36], off: Math.max(...off.map(Math.abs)), same: Math.max(...same.map(Math.abs)) };
  },
  pitch() {
    const o = {}, hz = (key, more, s = 0.03) => { const { h, t } = osc(key, s, ['C1.2'], more); return hertz(t[0], h); }, c4 = hz(60);
    o.low = hz(48, {}, 0.05); o.middle = c4; o.high = hz(72); o.top = hz(84, {}, 0.02); o.sharp = cents(o.top, c4) - 2400; o.flat = cents(o.low, c4) + 1200;
    o.tuneUp = cents(hz(60, { at: { 'MASTER TUNE': 1 } }), c4); o.tuneDown = cents(hz(60, { at: { 'MASTER TUNE': 0 } }), c4); o.trimUp = cents(hz(60, { trims: { VR1: 1 } }), c4) / 100; o.trimDown = cents(hz(60, { trims: { VR1: 0 } }), c4) / 100;
    o.modulation = cents(hz(60, { at: { 'EG1/EXT': 1 }, sources: { EG1: 1 } }), c4) / 100; o.lowest = hz(48, { set: { SCALE: '32′' } }, 0.15); return o;
  },
  waves() {
    const { h, t } = osc(60, 0.02, ['C2.2', 'C1.2', 'R75.1']), o = {}; [o.low, o.high] = ends(t[0]); o.swing = o.high - o.low; o.saw = swing(t[1]); o.sawOut = swing(t[2]); o.gain = o.saw / o.swing;
    const reset = t[0].findIndex((v, i) => i > 10 && t[0][i - 1] < o.low + 0.1 && v > o.low + 0.3); o.reset = 1e6 * h * (t[0].slice(reset - 60, reset + 400).findIndex(v => v > o.high - 0.05) - 60);
    for (const w of ['pulse', 'triangle']) { const y = osc(60, 0.02, ['R75.1'], { set: { 'WAVE 1': w } }).t[0]; o[w] = swing(y); }
    o.share = o.pulse / o.sawOut; o.threshold = 15 * part(c.ring, 'R69') / (part(c.ring, 'R69') + part(c.ring, 'R70')); o.narrow = 100 * Math.max(0, (o.saw / 2 - o.threshold) / o.saw);
    // how high the saw would have to be for what was recorded: a narrow pulse of 7.25 % at 131 Hz, and pulses 0.69 to 0.77 of the saw's height
    o.byWidth = o.threshold / (0.5 - 0.0725); o.byHeightLeast = 3 * o.pulse / 0.77; o.byHeightMost = 3 * o.pulse / 0.69; return o;
  },
  triangle() { const hz = 130.8, { h, t } = osc(48, 0.06, ['R75.1'], { set: { 'WAVE 1': 'triangle' } }), f = hertz(t[0], h), one = tone(t[0], f, h); return Object.fromEntries([2, 3, 4, 5].map(k => [`h${k}`, 20 * Math.log10(tone(t[0], k * f, h) / one)])); },
  whistle() {
    const o = {}; for (const kind of ['early', 'late']) for (const [n, f] of [['High', 'HIGH-PASS'], ['Low', 'LOW-PASS']]) { const y = alone(kind, f, 0.5, 1); o[`${kind}${n}`] = hertz(y, H); o[`${kind}${n}Volts`] = swing(y); } return o;
  },
  begins() {
    // where on PEAK each filter begins to whistle: the lowest tenth of a mark at which a tap doesn't die away
    const o = {}; for (const kind of ['early', 'late']) for (const [n, f] of [['High', 'HIGH-PASS'], ['Low', 'LOW-PASS']]) { let a = 0, b = 1; for (let i = 0; i < 7; i++) { const m = (a + b) / 2; if (swing(alone(kind, f, 0.5, m, { seconds: 0.6 }).slice(-4000)) > 0.02) b = m; else a = m; } o[`${kind}${n}`] = 10 * b; } return o;
  },
  range() {
    const o = {}, at = (kind, k, h, s, o) => hertz(alone(kind, 'LOW-PASS', k, 1, { h, seconds: s, ...o }), h);
    for (const kind of ['early', 'late']) { o[`${kind}Low`] = at(kind, 0, 1 / 48000, 2); o[`${kind}High`] = at(kind, 1, 1 / 1536000, 0.03); }
    o.lateTwin = at('late', 1, 1 / 1536000, 0.03, { values: { kR36: part(c.lateHigh, 'kR17') } });   // with R36 as large as its twin
    // a volt from envelope 2, with its knob full up, near the middle of the range
    for (const kind of ['early', 'late']) { const f = v => hertz(sure(through(SHEETS[kind], { MIXED: tap, EG2: v }, 0.3, ['LP OUT'], { h: 1 / 384000, at: { 'LOW-PASS CUTOFF': 0.4, 'LOW-PASS PEAK': 1, 'LOW-PASS EG2': 1 } }))[0].slice(57600), 1 / 384000); o[`${kind}Volt`] = Math.log2(f(1) / f(0)); } return o;
  },
  slopes() {
    // decibels an octave, well away from the cutoff, for a small sine
    const o = {}; for (const kind of ['early', 'late']) { o[`${kind}Low`] = gain(kind, 'LOW-PASS', 0.4, 4000) - gain(kind, 'LOW-PASS', 0.4, 8000); o[`${kind}High`] = gain(kind, 'HIGH-PASS', 0.7, 100) - gain(kind, 'HIGH-PASS', 0.7, 50); o[`${kind}Through`] = gain(kind, 'HIGH-PASS', 0, 2000); o[`${kind}ThroughLow`] = gain(kind, 'LOW-PASS', 1, 500) - gain(kind, 'HIGH-PASS', 0, 500); } return o;
  },
  growl() {
    // PEAK full up and a sine at 110 Hz: how much of the whistle is left, as the sound gets as loud as one oscillator and as two
    const o = {}, near = y => { let top = 0; for (let hz = 500; hz < 1600; hz += 2.5) top = Math.max(top, tone(y, hz, H)); return top; };   // the strongest line near the cutoff: the whistle, or the overtones that it has fallen in with
    for (const kind of ['early', 'late']) {
      const go = v => sure(through(SHEETS[kind], { MIXED: v ? sine(110, v) : tap }, 0.6, ['LP OUT'], { at: { 'LOW-PASS CUTOFF': 0.58, 'LOW-PASS PEAK': 1 } }))[0].slice(38400), none = near(go(0));
      for (const [n, v] of [['Half', 0.5], ['One', 1], ['Two', 2]]) { const y = go(v); o[`${kind}${n}`] = 20 * Math.log10(near(y) / none); o[`${kind}${n}Volts`] = swing(y); }
    } return o;
  },
  amplifier() {
    const g = (eg, v = 0.05) => { const y = sure(run(netlist([c.amplifier], { 'LP OUT': sine(440, v), 'EG2 VCA': eg, GAIN: 0 }, { at: { VOLUME: 1 } }), { seconds: 0.03, h: 5e-6, probes: ['OUT'] }))[0]; return 20 * Math.log10(tone(y.slice(-Math.round(8 / 440 / 5e-6)), 440, 5e-6) / v); }, full = g(5), o = { full };
    for (const v of [0, 1, 2, 3, 4]) o[`at${v}`] = g(v) - full; const y = sure(run(netlist([c.amplifier], { 'LP OUT': sine(440, 1), 'EG2 VCA': 5, GAIN: 0 }, { at: { VOLUME: 1 } }), { seconds: 0.03, h: 5e-6, probes: ['OUT'] }))[0].slice(3000); [o.loudLow, o.loudHigh] = ends(y); return o;
  },
  generator() {
    const go = (x, shape) => { const s = 3.6 / (20.4 * (1e4 * x + 58) / 10058), h = s / 120000, t = sure(run(netlist([c.generator], {}, { at: { FREQUENCY: x, 'WAVE FORM': shape } }), { seconds: s, h, probes: ['MG', 'MG RECT'], charge: { C22: 0.5 } })); return { hz: hertz(t[0].slice(30000), h), y: t[0].slice(30000), r: t[1].slice(30000) }; };
    const a = go(0, 0.5), b = go(1, 0.5), l = go(0.5, 0), r = go(0.5, 1), sl = go(0, 0), sr = go(0, 1), up = g => { let n = 0; for (let i = 1; i < g.y.length; i++) if (g.y[i] > g.y[i - 1]) n++; return 100 * n / g.y.length; };
    return { slow: a.hz, fast: b.hz, swing: swing(b.y), rect: ends(b.r)[1], one: up(l), other: up(r), differ: 100 * Math.abs(l.hz / r.hz - 1), slowDiffer: 100 * (Math.max(sl.hz, sr.hz) / Math.min(sl.hz, sr.hz) - 1) };
  },
  hold() {
    const h = 1e-5, r = run(netlist([c.hold], { 'SH IN': 2, CLOCK: corners([[0, 0], [0.1, 0], [0.10001, 5], [0.2, 5], [0.20001, 0], [9, 0]]) }), { seconds: 0.3, h, probes: ['SH OUT'], charge: { sC1: -2 } }), y = sure(r)[0], rise = y.slice(10000);
    const open = sure(run(netlist([c.hold], { 'SH IN': 1 }), { seconds: 0.01, h, probes: ['CLOCK', 'SH OUT'] })); return { tau: 1e6 * h * rise.findIndex(v => v > 2 - 4 / Math.E), rest: open[0].at(-1), follows: open[1].at(-1), turn: 15 * part(c.hold, 'sR9') / (part(c.hold, 'sR6') + part(c.hold, 'sR9')) };
  },
  follower() {
    const go = (level, v, hz = 440) => sure(run(netlist([c.follower], { 'EXT IN': sine(hz, v) }, { at: { 'SIGNAL LEVEL': level, THRESHOLD: 1 } }), { seconds: 0.3, h: 5e-6, probes: ['eIC7b.3', 'ENV', 'AMP OUT'] })).map(y => y.slice(40000)), o = {}, amp = (l, v) => swing(go(l, v)[0]) / 2 / v;
    o.most = amp(1, 1e-3); o.middle = amp(0.5, 0.05); o.least = amp(0, 1); const loud = go(1, 0.1); o.clip = ends(loud[0])[1]; o.env = mean(loud[1]); o.out = ends(loud[2])[1];
    const least = x => 15 * (820 + 1e4 * (1 - x)) / 11500; o.easy = least(1); o.hard = least(0);
    const x = sure(run(netlist([c.follower], { 'EXT IN': step(t => t < 0.1 ? 0.01 * Math.sin(2 * Math.PI * 440 * t) : 0) }, { at: { 'SIGNAL LEVEL': 0.9, THRESHOLD: 1 } }), { seconds: 0.25, h: 1e-5, probes: ['ENV'] }))[0], top = ends(x)[1]; o.fall = 1e3 * (1e-5 * x.findIndex((v, i) => i > 10000 && v < top / Math.E) - 0.1); return o;
  },
  tracker() {
    const go = (hz, low, seconds = 0.12) => { const h = 5e-7, t = sure(run(netlist([c.tracker], { TRACK: step(t => t <= 0 ? 0 : 3 * Math.sin(2 * Math.PI * hz * t)) }, { at: { 'LOW CUT': low, 'CV ADJUST': 1 } }), { seconds, h, probes: ['F-V', 'eR37.2'] })), e = t[0].slice(-Math.round(4 / hz / h)), p = t[1].slice(-Math.round(4 / hz / h)), m = mean(e); return { v: m, off: cents(m, volts(69 + 12 * Math.log2(hz / 440))), waver: cents(m + swing(e) / 2, m - swing(e) / 2) / 2, width: 1e6 * h * p.filter(v => v > 7).length / 8, done: 1e3 * h * (t[0].findLastIndex(v => v < m * 2 ** (-0.5 / 12)) + 1) }; };
    const [e2, a3, a5, slow] = [go(82.4, 0), go(220, 0), go(880, 0), go(220, 1, 0.2)]; return { width: a3.width, volts: a3.v, e2: e2.off, a3: a3.off, a5: a5.off, waverE2: e2.waver, waverA3: a3.waver, waverA5: a5.waver, waverFast: slow.waver, done: a3.done };
  },
  early() { // how the early filters' own resistors cut the sound and make it louder again
    const v = id => [c.low, c.high].flatMap(s => s.parts).find(p => p.id === id).v; return { gain: 1 + v('R117') / v('R116'), cutLow: 1 + v('R108') / v('R109'), cutHigh: 1 + v('R100') / v('R104'), cutVolume: 1 + c.amplifier.parts.find(p => p.id === 'R123').v / c.amplifier.parts.find(p => p.id === 'R121').v };
  },
  missing() { // R62 as we have it, and as a plain wire
    const go = v => swing(sure(run(netlist([c.ring], { 'SAW 2': sine(330, 3), 'PULSE 1': 0, EXT: 0 }, { at: { 'VCO 2 LEVEL': 1 }, set: { 'WAVE 2': 'saw' }, values: { R62: v } }), { seconds: 0.01, h: 2e-6, probes: ['MIXED'] }))[0]); return { louder: go(1) / go(1e5) };
  },
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, todo = Object.keys(all); await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 8) }, async () => { for (let k; (k = todo.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); }));
    const sorted = Object.fromEntries([['made_from', stamp('monok78')], ...Object.keys(all).map(k => [k, got[k]])]), text = JSON.stringify(sorted, (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/monok78/claims.mjs'); process.exit(1); } } else { writeFileSync(out, text); console.log(text); }
  }
}
