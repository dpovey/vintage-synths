// Every number that the article calculates, by name. `node learn/deske71/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import * as c from './circuits.js';
import { corners, sine, oscillator, hertz, ends, swing, mean, tone, column, highpass, bank, BANDS, slew, envelope, modulator, follower, clock, wheel, hiss, stepFor } from './bench.js';

const sure = r => { if (r.missed) throw Error(`unsettled ${r.missed}`); return r.traces; }, dB = x => 20 * Math.log10(x), H = 1 / 192000;
/** An oscillator's pitch on its own; `near` is roughly what to expect. */
const pitch = (near, o = {}) => { const h = stepFor(near), y = sure(oscillator(4.5 / near, ['RAMP'], { h, ...o }))[0]; return hertz(y.slice(Math.round(1.2 / near / h)), h); }, dial = x => ({ at: { FREQUENCY: x / 10 } });
const pulled = (hz, v) => hertz(sure(oscillator(0.25, ['RAMP'], { h: 5e-6, sync: v(hz) }))[0].slice(30000), 5e-6), SINE = hz => sine(hz, 1), inStep = (hz, v, k = 1) => Math.abs(pulled(hz, v) / hz * k - 1) < 1e-3;
/** Where something changes from no to yes between `no` and `yes`. */
const edge = (no, yes, test, steps) => { for (let i = 0; i < steps; i++) { const m = (no + yes) / 2; if (test(m)) yes = m; else no = m; } return yes; };
const tap = corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]);
/** The high-pass filter without anything going in but a tap at the start. */
const alone = (x, { response = 1, seconds = 0.4, h = H, pin, out = 'OUT' } = {}) => { const y = sure(highpass({ SOUND: tap }, seconds, [out], { h, at: { 'FILTER FREQUENCY': x / 10, RESPONSE: response }, ...(pin === undefined ? {} : { pins: { 'COL F': pin } }) }))[0]; return y.slice(y.length >> 1); };
const sings = (x, o) => hertz(alone(x, o), o?.h ?? H);
const gain = (x, hz, response = 0, link = 'high', v = 0.02) => dB(tone(sure(highpass({ SOUND: sine(hz, v) }, 0.1 + 12 / hz, ['OUT'], { h: H, at: { 'FILTER FREQUENCY': x / 10, RESPONSE: response }, set: { link } }))[0], hz, H, 6).size / v);
const loud = (level, v = 0, more) => dB(tone(sure(modulator({ SOUND: sine(1000, 0.25), 'COL L': v }, 0.3, ['OUT'], { at: { LEVEL: level }, ...more }))[0], 1000, 1 / 96000, 20).size / 0.25);
const key = corners([[0, 0], [1e-3, 0], [1.1e-3, 2]]);
/** One press in SINGLE CYCLE: how long each part of it takes, and its two ends. */
function press(seconds, at, more = {}) {
  const h = seconds / 20000, zero = { DELAY: 0, ATTACK: 0, ON: 0, DECAY: 0 }, [I] = sure(envelope(seconds, ['TRAP I'], { h, at: { ...zero, ...at }, sources: { KEY: corners([[0, 0], [0.01 * seconds, 0], [0.0101 * seconds, 2]]) }, ...more })), [lo, hi] = ends(I), cross = (y, v, up, from = 0) => y.findIndex((x, i) => i > from && (up ? x > v && y[i - 1] <= v : x < v && y[i - 1] >= v)), l = lo + 0.1 * (hi - lo), u = hi - 0.1 * (hi - lo);
  const a = cross(I, l, true), b = cross(I, u, true), d = cross(I, u, false, b), e = cross(I, l, false, d), wait = a * h - 0.01 * seconds; return { lo, hi, rise: 1.25 * (b - a) * h, stay: (d - b) * h, fall: 1.25 * (e - d) * h, wait };
}

const all = {
  count() { const s = Object.values(c).filter(s => s.parts); return { sheets: s.length, parts: s.reduce((n, x) => n + x.parts.length, 0) }; },
  column() { const go = v => sure(column({ KEYS: v }, 0.02, ['COLUMN', 'CV'], { h: 1e-4 })).map(y => y.at(-1)), a = go(0), b = go(1); return { moves: 1e3 * Math.abs(b[0] - a[0]), turns: b[1] - a[1], each: 1e3 * (b[1] - a[1]) / 2 * 82 / 1082 }; },
  ramp() {
    const o = {}; o.at5 = pitch(320, dial(5)); o.at0 = pitch(11.7, dial(0)); o.at10 = pitch(10000, dial(10)); o.at6 = pitch(620, dial(6)); o.at4 = pitch(165, dial(4)); const pin = v => pitch(320 * 2 ** (2 * v), { pins: { a: 'in' }, sources: { KEYS: v } }); o.perOctave = 1 / Math.log2(pin(0.5) / pin(-0.5)); [o.low, o.high] = ends(sure(oscillator(0.01, ['RAMP'], { h: 2e-6, tops: 0 }))[0].slice(2000));
    o.smaller = pitch(640, { ...dial(5), values: { C65: 5e-9 } }) / o.at5; return o;
  },
  slowly() { const o = {}, go = (x, near) => pitch(near, { slow: true, ...dial(x) }); o.at5 = go(5, 1.6); o.at0 = go(0, 0.054); o.at10 = go(10, 51); return o; },
  sync() {
    const o = {}, top = v => ends(sure(oscillator(0.01, ['RAMP'], { h: 2e-6, sync: v }))[0].slice(2000))[1]; o.top = 100 * (top(-1) / top(1) - 1) / 2; o.own = pitch(320, dial(5)); o.lower = pitch(320, { sync: -1 }); o.higher = pitch(320, { sync: 1 }); o.half = pulled(645, SINE); o.far = pulled(420, SINE); return o;
  },
  steplow() { return { from: edge(290, 318, f => inStep(f, SINE), 5) }; }, stephigh() { return { to: edge(350, 324, f => inStep(f, SINE), 5) }; },
  doublelow() { return { from: edge(590, 636, f => inStep(f, SINE, 2), 5) }; }, doublehigh() { return { to: edge(700, 648, f => inStep(f, SINE, 2), 5) }; },
  triplelow() { return { from: edge(880, 954, f => inStep(f, SINE, 3), 5) }; }, triplehigh() { return { to: edge(1040, 972, f => inStep(f, SINE, 3), 5) }; },
  halfsine() { return { pulls: [156, 158, 160, 162, 164, 166].filter(f => inStep(f, SINE, 1 / 2)).length }; },
  highpass() {
    const o = {}; o.at5 = sings(5); o.at6 = sings(6); o.at7 = sings(7); o.at3 = sings(3, { seconds: 1, h: 1 / 96000 }); o.at10 = sings(10, { seconds: 0.08, h: 1 / 1536000 }); o.octaves = Math.log2(o.at7 / o.at5); o.volts = swing(alone(5)); o.perOctave = 0.5 / Math.log2(sings(5, { pin: 0.5 }) / sings(5, { pin: 0 })); return o;
  },
  begins() { return { at: 10 * edge(0.3, 0.8, r => swing(alone(5, { response: r, seconds: 0.8 }).slice(-6000)) > 0.02, 8) }; },
  slopes() {
    const o = {}, f = sings(6); o.hz = f; const g = k => gain(6, f * k); o.pass = g(16); o.cutoff = o.pass - g(1); o.first = g(1) - g(1 / 2); o.second = g(1 / 2) - g(1 / 4); o.third = g(1 / 4) - g(1 / 8); o.peak = gain(6, f, 0.48) - gain(6, f * 16, 0.48); o.low = gain(6, f / 8, 0, 'low'); o.bandAt = gain(6, f, 0, 'band'); o.band1 = o.bandAt - gain(6, f / 4, 0, 'band'); return o;
  },
  current() { const i = (x, pin) => { const [a, b] = sure(highpass({}, 0.1, ['hR6.1', 'hR6.2'], { h: 1e-4, at: { 'FILTER FREQUENCY': x / 10 }, pins: { 'COL F': pin } })).map(y => y.at(-1)); return 1e6 * (a - b) / 27e3; }; return { at5: i(5, 0), up: i(5, 0.5), at0: i(0, 0), at10: i(10, 0) }; },
  bank() {
    const o = {}, all = Object.keys(BANDS).map(Number), turned = [63, 250, 1000, 4000], level = (band, hz) => dB(tone(sure(bank(sine(hz, 0.1), 0.05 + 12 / hz, ['OUT'], { ...(turned.includes(band) ? { turned: band } : { plain: band }), at: turned.includes(band) ? { '500 Hz': 0 } : { '1 kHz': 0 }, h: Math.min(H, 1 / hz / 60) }))[0], hz, Math.min(H, 1 / hz / 60), 8).size / 0.1);
    const exact = b => 1000 * 2 ** Math.round(Math.log2(b / 1000)), mid = all.map(b => level(b, exact(b))); o.least = Math.min(...mid); o.most = Math.max(...mid); o.below = -Math.max(...all.map((b, i) => level(b, exact(b) / 2) - mid[i])); o.belowMost = -Math.min(...all.map((b, i) => level(b, exact(b) / 2) - mid[i])); const up = all.map((b, i) => level(b, exact(b) * 2) - mid[i]); o.above = -Math.max(...up); o.aboveMost = -Math.min(...up); return o;
  },
  between() { // halfway between two bands: both heard, and what it would be if neither were turned over
    const hz = 707, go = at => tone(sure(bank(sine(hz, 0.1), 0.06, ['OUT'], { at }))[0], hz, H, 20), a = go({ '1 kHz': 0 }), b = go({ '500 Hz': 0 }), both = go({}).size; return { both: dB(both / 0.1), unturned: dB(Math.hypot(a[0] - b[0], a[1] - b[1]) / 0.1), one: dB(a.size / 0.1) };
  },
  slew() {
    const o = {}, rate = (x, near, pin) => { const seconds = 2.4 / near, h = seconds / 20000, y = sure(slew(corners([[0, -1], [0.05 * seconds, -1], [0.0501 * seconds, 1]]), seconds, ['OUT'], { h, at: { 'SLEW RATE': x }, pins: pin === undefined ? undefined : { 'COL S': pin } }))[0], a = y.findIndex(v => v > -0.5), b = y.findIndex(v => v > 0.5); return 1 / (b - a) / h; };
    o.at0 = rate(0, 0.2); o.at5 = rate(0.5, 77); o.at10 = rate(1, 5870); o.slowest = 1 / o.at0; o.fastest = 1e3 / o.at10; const a = rate(0.5, 77, 0), b = rate(0.5, 150, 0.5); o.perTwice = 0.5 / Math.log2(b / a); return o;
  },
  times() { const a = press(0.06, {}), o = { low: a.lo, high: a.hi, rise0: 1e3 * a.rise, fall0: 1e3 * a.fall, stay0: 1e3 * a.stay, wait0: 1e3 * a.wait }, b = press(0.5, { ATTACK: 0.5, DECAY: 0.5, ON: 0.5 }); o.rise5 = 1e3 * b.rise; o.fall5 = 1e3 * b.fall; o.stay5 = 1e3 * b.stay; return o; },
  longest() { const r = press(70, { ATTACK: 1, DELAY: 0.5, ON: 0.5, DECAY: 0.5 }); return { rise: r.rise }; }, longfall() { return { fall: press(70, { DECAY: 1, DELAY: 0.5, ON: 0.5, ATTACK: 0.5 }).fall }; }, longdelay() { return { wait: press(70, { DELAY: 1, ATTACK: 0.5, ON: 0.5, DECAY: 0.5 }).wait }; }, longstay() { return { stay: press(70, { ON: 1, DELAY: 0.5, ATTACK: 0.5, DECAY: 0.5 }).stay }; },
  pinned() { const t = v => press(0.6, { DECAY: 0.5 }, { pins: { 'COL DECAY': v } }).fall; return { perTwice: 0.5 / Math.log2(t(0) / t(0.5)) }; },
  starts() { const goes = v => ends(sure(envelope(0.06, ['TRAP I'], { h: 3e-6, at: { DELAY: 0, ATTACK: 0, ON: 0, DECAY: 0 }, sources: { KEY: corners([[0, 0], [1e-3, 0], [1.1e-3, v]]) } }))[0])[1] > 0; return { at: edge(0, 3, goes, 7) }; },
  printed() { const goes = v => ends(sure(envelope(0.06, ['TRAP I'], { h: 3e-6, at: { DELAY: 0, ATTACK: 0, ON: 0, DECAY: 0 }, values: { eR45: 68e3 }, sources: { KEY: corners([[0, 0], [1e-3, 0], [1.1e-3, v]]) } }))[0])[1] > 0; return { at: edge(5, 12, goes, 6) }; },
  free() { const h = 4e-6, y = sure(envelope(0.08, ['TRAP I', 'TRAP II'], { h, mode: 'free', at: { DELAY: 0, ATTACK: 0, ON: 0, DECAY: 0 } })).map(t => t.slice(5000)); return { most: hertz(y[0], h) }; },
  modulator() {
    const o = {}; for (const x of [0, 2.5, 5, 7.5, 10]) o[`at${x}`.replace('.', '')] = loud(x / 10); o.knobLow = (loud(0.5) - loud(0.1)) / 9.6; const by = go => [(go(-0.5) - go(-1)) / 0.5, (go(1) - go(0.5)) / 0.5]; [o.pinLow, o.pinHigh] = by(v => loud(0.5, 0, { pins: { 'COL L': v } })); [o.cardLow, o.cardHigh] = by(v => loud(0.5, v));
    const one = v => { const y = sure(modulator({ SOUND: sine(1000, v) }, 0.3, ['OUT'], {}))[0]; return 100 * tone(y, 2000, 1 / 96000, 40).size / tone(y, 1000, 1 / 96000, 20).size; }; o.bends = one(1); o.bendsLess = one(0.25); o.shut = loud(0, -2); return o;
  },
  follower() {
    const o = {}, at = v => { const y = sure(follower(sine(1000, v), 0.6, ['vA2.3', 'OUT']))[0]; return mean(y.slice(-4800)); }, v = [0.01, 0.1, 0.5, 1, 2].map(at); o.at01 = v[1]; o.at1 = v[3]; o.at2 = v[4]; o.each = (v[3] - v[1]) / Math.log2(10); o.loud = v[4] - v[3]; o.quiet = (v[1] - v[0]) / Math.log2(10); o.rest = at(0);
    const mid = mean(sure(follower(sine(1000, 1), 0.6, ['OUT'], { at: { 'FOLLOWER RANGE': 0.5 } }))[0].slice(-4800)), left = mean(sure(follower(sine(1000, 0.1), 0.6, ['OUT'], { at: { 'FOLLOWER RANGE': 0 } }))[0].slice(-4800)); o.middle = mid; o.turned = left / v[1];
    const burst = Object.assign(t => t < 0.3 ? 0.1 * Math.sin(2 * Math.PI * 1000 * t) : Math.sin(2 * Math.PI * 1000 * t), {}), y = sure(follower(burst, 0.5, ['vA2.3'], { h: 1 / 96000 }))[0], i = y.findIndex((x, k) => k > 0.3 * 96000 && x > v[1] + 0.63 * (v[3] - v[1])); o.follows = 1e3 * (i / 96000 - 0.3); return o;
  },
  clock() {
    const o = {}, every = (x, more) => { for (let s = 0.1; s < 1000; s *= 3) { const hz = hertz(sure(clock(s, ['wC4.1'], { h: s / 20000, at: { 'MEAN TIME': x / 10, ...more?.at }, sources: more?.sources }))[0], s / 20000); if (hz * s > 2) return 1 / hz; } }; o.at10 = 1e3 * every(10); o.at5 = 1e3 * every(5); o.at1 = every(1); o.at0 = every(0);
    const v = x => 1e3 * every(5, { at: { VARIANCE: 1 }, sources: { CHANCE: x } }); o.long = v(-2.5); o.short = v(2.5); o.span = o.long / o.short; const w = x => every(3, { at: { VARIANCE: 1 }, sources: { CHANCE: x } }); o.longlow = w(-2.5); o.shortlow = 1e3 * w(2.5); o.wide = 1e3 * o.longlow / o.shortlow; const [hold, keys, cap] = sure(clock(0.15, ['HOLD', 'KEY', 'wC4.1'], { h: 2e-6 })), from = hold.findIndex((x, i) => i > 5000 && x > 0), to = hold.findIndex((x, i) => i > from && x < 0); o.stroke = 1e3 * (to - from) * 2e-6; [o.keyLow, o.keyHigh] = ends(keys); [o.low, o.high] = ends(cap.slice(20000)); return o;
  },
  wheel() {
    const o = {}, [cap, out] = sure(wheel(0.03, ['wC12.1', 'OUT'], { sources: { NOISE: hiss(1), HOLD: 6.3 } })).map(y => y.slice(2000)); o.turns = hertz(cap, 1e-6); [o.low, o.high] = ends(out); const part = Array(4).fill(0); for (const v of out) part[Math.min(3, Math.floor(4 * (v - o.low) / (o.high - o.low)))] += 100 / out.length; o.least = Math.min(...part); o.most = Math.max(...part); o.round = 1e3 / o.turns;
    const still = sure(wheel(0.2, ['OUT'], { h: 5e-6, sources: { NOISE: hiss(1), HOLD: corners([[0, 6.3], [1.2e-3, 6.3], [1.202e-3, -12]]) } }))[0], a = still[Math.round(3e-3 / 5e-6)], b = still.at(-1); o.creeps = 1e3 * Math.abs(b - a) / 0.197; return o;
  },
  pair() { // two wheels on the same noise and the same strokes, their capacitors 2 % apart
    const N = 40, each = 5e-4, list = [[0, -12]]; for (let i = 0; i < N; i++) { const t = (i + 0.2) * each; list.push([t, -12], [t + 2e-6, 6.3], [t + 3.16e-4, 6.3], [t + 3.18e-4, -12]); }
    const go = (wC12, start) => { const y = sure(wheel(N * each, ['OUT'], { start, values: { wC12 }, sources: { NOISE: hiss(1), HOLD: corners(list) } }))[0]; return Array.from({ length: N }, (_, i) => y[Math.round((i + 1) * each / 1e-6) - 1]); }, a = go(100e-9, 4), b = go(102e-9, 2), [lo, hi] = ends([...a, ...b]), round = x => x - Math.floor(x), at = v => (v - lo) / (hi - lo);
    const moves = a.slice(1).map((v, i) => round(at(v) - at(a[i]))), gaps = a.map((v, i) => round(at(b[i]) - at(v))), drifts = gaps.slice(1).map((g, i) => Math.abs(round(g - gaps[i] + 0.5) - 0.5)), off = mean(moves); return { moves: off, spread: Math.sqrt(mean(moves.map(m => (m - off) ** 2))), drifts: mean(drifts) };
  },
  steps() { // the page's steps against steps four times as fine
    const o = {}, p = k => { const h = stepFor(320) / k, y = sure(oscillator(0.016, ['RAMP'], { h }))[0]; return hertz(y.slice(y.length >> 2), h); }; o.oscillator = 1200 * Math.log2(p(1) / p(4)); o.filter = 1200 * Math.log2(sings(6, { h: 1 / 96000 }) / sings(6, { h: H / 2 })); const m = h => tone(sure(modulator({ SOUND: sine(1000, 0.25) }, 0.2, ['OUT'], { h }))[0], 1000, h, 20).size; o.modulator = dB(m(1 / 96000) / m(1 / 384000)); return o;
  },
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, todo = Object.keys(all); await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 8) }, async () => { for (let k; (k = todo.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); }));
    const sorted = Object.fromEntries([['made_from', stamp('deske71')], ...Object.keys(all).map(k => [k, got[k]])]), text = JSON.stringify(sorted, (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/deske71/claims.mjs'); process.exit(1); } } else { writeFileSync(out, text); console.log(text); }
  }
}
