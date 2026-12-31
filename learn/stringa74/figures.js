// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), set (switches) and the choices.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { step, hertz, square, group, played, harmonic, bassed, voiced, triggered, swept, clocked, clocking, between, gated, bucket, spikes, YEARS } from './bench.js';

const thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0);
const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const db = x => 20 * Math.log10(Math.max(x, 1e-9)), swing = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return b - a; };
const last = (y, seconds, h, n) => thin(y.slice(-Math.round(seconds / h)), n);
const TEN = [8, 4].map(f => ({ id: `load ${f}`, t: 'R', n: [`OUT ${f}`, 'gnd'], v: 1e4 }));   // what each gate works into
/** The spikes' capacitors belong to the tone, not to the drawing: the reader's change is a factor. */
const toned = (s, key) => ({ ...s.values, ...Object.fromEntries([['dC8', key, 180e-9], ['dC4', key + 12, 100e-9]].map(([id, m, drawn]) => [id, spikes(m) * (s.values[id] ?? drawn) / drawn])) });
const speeds = (y, h) => { const up = []; let high = false; y.forEach((v, i) => { if (v > 5 && !high) { high = true; up.push(i); } if (v < -5) high = false; }); return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0; };
const ONLY = { both: {}, slow: { cC59: 1e-13, cC23: 1e-13 }, fast: { cR45: 1e12 } };

const CHORDS = { C: [48, 55, 64, 72], Dm: [50, 57, 65, 74], Em: [52, 59, 64, 71], F: [53, 60, 65, 69], G: [43, 55, 62, 71], Am: [45, 57, 64, 72], '–': [] };
export const NAMES = Object.keys(CHORDS);

/** probe: a net's or pin's name that the reader touched, or none. Gives { lines, reads, trouble }. */
export const figures = {
  key(s, probe) {
    const end = s.look === 'end', hz = hertz(s.key), h = end ? 1 / 64000 : 1 / hz / 1500, seconds = end ? 3.4 : 8 / hz, more = probe ? [probe] : [], V = YEARS[s.year];
    const r = played(s.key, [], { seconds, h, every: end ? 4 : 1, probes: ['gC279.1', 'gR99.1', 'OUT 8', 'OUT 4', ...more], finger: end ? t => t > 0.3 ? 0 : 12 : 12, year: s.year, at: s.at, values: toned(s, s.key), extra: TEN }), t = r.traces, k = end ? 4 * h : h;
    const micro = y => y.map(v => -v * 100), shown = end ? y => y : y => last(y, 3 / hz, h, 1), dense = end ? { dense: true } : {};
    let reads = `${hz.toFixed(0)} Hz, and ${(2 * hz).toFixed(0)} from the 4′ gate.`;
    if (end) { const size = 0.02 / k | 0, top = swing(t[2].slice(size, 2 * size)); let i = size; const from = Math.round(0.3 / k); for (i = from; i + size < t[2].length && swing(t[2].slice(i, i + size)) > top / 10; i += size); reads = i + size < t[2].length ? `Let go at 300 ms. ${((i - from) * k).toFixed(2)} s later the 8′ tone is down to a tenth.` : 'Let go at 300 ms. It outlasts this picture.'; }
    return { lines: [line('On C279', 'V', shown(t[0]), k), line('The 8′ tone, as spikes', 'V', shown(t[1]), k, dense), line('Current through the 8′ gate', 'µA', micro(shown(t[2])), k, { main: true, ...dense }), ...(end ? [] : [line('Current through the 4′ gate', 'µA', micro(shown(t[3])), k)]), ...(probe ? [line('', 'V', shown(t[4]), k, dense)] : [])], reads, trouble: r.missed };
  },
  tabs(s, probe) {
    const hz = hertz(s.key), h = 1 / 192000, g = group(s.key), r = played(s.key, ['tabs'], { seconds: 0.08 + 4 / hz, h, probes: [`8-${g}`, `4-${g}`, 'STRINGS', ...(probe ? [probe] : [])], values: toned(s, s.key), set: s.set }), t = r.traces, cut = y => last(y, 3 / hz, h, 1);
    const y = cut(t[2]), silent = swing(y) < 1e-4;
    return { lines: [line('Into the viola’s filter', 'V', cut(t[0]), h), line('Into the violin’s', 'V', cut(t[1]), h), line('Out, to the amplifier', 'mV', y.map(v => 1e3 * v), h, { main: true }), ...(probe ? [line('', 'V', cut(t[3]), h)] : [])], reads: silent ? 'Both tabs are off.' : `The key is in group ${6 - g} of 5, counted from the lowest.`, trouble: r.missed };
  },
  brass(s, probe) {
    const hz = hertz(s.key), h = 1 / 192000, r = played(s.key, ['tabs', 'brass'], { seconds: 0.1 + 4 / hz, h, probes: ['8 LOW', '8 HIGH', 'fTR5.1', 'BRASS', ...(probe ? [probe] : [])], values: toned(s, s.key), set: { VIOLA: 'off', VIOLIN: 'off', BRASS: s.set.BRASS }, extra: [{ id: 'preamp', t: 'R', n: ['BRASS', 'gnd'], v: 7e3 }] }), t = r.traces, cut = y => last(y, 3 / hz, h, 1);
    const y = t[3].slice(-Math.round(3 / hz / h)); let top = 1, best = -1; for (let k = 2; k * hz < 6000; k++) { const v = harmonic(y, h, hz, k) * k; if (v > best) { best = v; top = k; } }
    return { lines: [line('From the keys', 'V', cut(s.key < 55 ? t[0] : t[1]), h), line('On TR5’s collector', 'V', cut(t[2]), h), line('Out, to the amplifier', 'mV', cut(t[3]).map(v => 1e3 * v), h, { main: true }), ...(probe ? [line('', 'V', cut(t[4]), h)] : [])], reads: `The harmonic nearest to the resonance is number ${top}, at ${(top * hz).toFixed(0)} Hz.`, trouble: r.missed };
  },
  trigger(s, probe) {
    const h = 5e-5, both = s.order === 'together', f1 = t => t > 0.2 && t < 1.7 ? 12 : 0, f2 = t => t > (both ? 1.1 : 2) && t < 2.9 ? 12 : 0, n = 8, r = triggered([f1, f2], { seconds: 3.2, h, probes: ['tC1a.1', 'tC1b.1', 'CUT', 'FADE', ...(probe ? [probe] : [])].map(p => ({ 'tC1a.1': 'tCa.1', 'tC1b.1': 'tCb.1' }[p] ?? p)), at: s.at, values: s.values }), t = r.traces;
    return { lines: [line('On the first key’s C279', 'V', thin(t[0], n), n * h), line('On the second key’s', 'V', thin(t[1], n), n * h), line('Suppression of old notes', 'V', thin(t[2], 2), 2 * h), line('The crescendo’s voltage', 'V', thin(t[3], n), n * h, { main: true }), ...(probe ? [line('', 'V', thin(t[4], 2), 2 * h)] : [])], reads: both ? 'The second key goes down while the first is held: the old notes are cut, but the crescendo runs on.' : 'The second key goes down after the first is up: the crescendo begins again.', trouble: r.missed };
  },
  amplifier(s, probe) {
    const h = 1 / 192000, gains = [130, 2000].map(hz => { const v = 2e-3, r = run(netlist([c.amplifier], { ...YEARS[1979], FADE: s.fade, BRASS: 0, STRINGS: step(t => v * Math.sin(2 * Math.PI * hz * t)) }, { values: s.values }), { seconds: 0.06, h: 1 / hz / 100, probes: ['aIC60.3'] }); return db(harmonic(r.traces[0].slice(-400), 1 / hz / 100, hz) / v); });
    const hz = hertz(s.key), r = played(s.key, ['tabs', 'amplifier'], { seconds: 0.1 + 4 / hz, h, probes: ['STRINGS', 'aIC60.3', 'DRY', ...(probe ? [probe] : [])], values: toned(s, s.key), set: s.set, sources: { FADE: s.fade } }), t = r.traces, cut = y => last(y, 3 / hz, h, 1);
    return { lines: [line('In, from the tabs', 'mV', cut(t[0]).map(v => 1e3 * v), h), line('Out of IC60', 'V', cut(t[1]), h), line('Out, to the ensemble', 'V', cut(t[2]), h, { main: true }), ...(probe ? [line('', 'V', cut(t[3]), h)] : [])], reads: `The amplifier’s gain is ${gains[0].toFixed(0)} dB at 130 Hz and ${gains[1].toFixed(0)} dB at 2 kHz.`, trouble: r.missed };
  },
  lowest(s, probe) {
    const h = 1 / 32000, on = { both: [12, 0, 12], low: [12, 0, 0], high: [0, 0, 12], none: [0, 0, 0] }[s.down], r = bassed(on, { seconds: 0.05, h, with_: ['lowest'], probes: ['TONE 1', 'TONE 3', 'LOW TONE', 'BASS OFF', ...(probe ? [probe] : [])], values: s.values }), t = r.traces;
    return { lines: [line('Tone of the low C', 'V', t[0], h), line('Tone of the G', 'V', t[1], h), line('To the clipper', 'V', t[2], h, { main: true }), line('A key? Near 0 V is yes', 'V', t[3], h), ...(probe ? [line('', 'V', t[4], h)] : [])], reads: { both: 'Both are down, and only the C comes through.', low: 'The C.', high: 'The G.', none: 'No key is down.' }[s.down], trouble: r.missed };
  },
  bass(s, probe) {
    const end = s.look === 'end', k = Math.min(55, s.key), hz = hertz(k), h = 1 / (end ? 48000 : 96000), up = 1, r = voiced(k, end ? step(t => t < up ? -1.6 : -24.2) : -1.6, { seconds: end ? 2.4 : 0.35 + 6 / hz, h, probes: ['S', 'bD16.2', 'bTR5.1', 'STRINGS', ...(probe ? [probe] : [])], at: s.at, set: s.set, values: s.values }), t = r.traces;
    const from = Math.round(0.5 / h), cut = y => end ? thin(y.slice(from), 2) : last(y, 4 / hz, h, 1), n = end ? 2 * h : h, dense = end ? { dense: true } : {};
    return { lines: [line('The envelope: 0 V is loudest', 'V', cut(t[0]), n), line('8′, after its gate', 'V', cut(t[1]), n, dense), line('16′, from the divider', 'V', cut(t[2]), n, dense), line('Out, to the amplifier', 'mV', cut(t[3]).map(v => 1e3 * v), n, { main: true, ...dense }), ...(probe ? [line('', 'V', cut(t[4]), n, dense)] : [])], reads: end ? 'Let go at 500 ms.' : `The key’s ${hz.toFixed(0)} Hz, and ${(hz / 2).toFixed(1)} Hz an octave below.`, trouble: r.missed };
  },
  sweeps(s, probe) {
    const h = 5e-4, r = swept({ seconds: 3, h, probes: ['SWEEP 1', 'SWEEP 2', 'SWEEP 3', 'cIC47.3', 'cIC98.3', ...(probe ? [probe] : [])], values: { ...s.values, ...ONLY[s.moves] } }), t = r.traces;
    return { lines: [line('To the first line', 'V', t[0], h, { main: true }), line('To the second', 'V', t[1], h, { main: true }), line('To the third', 'V', t[2], h, { main: true }), ...(probe ? [line('', 'V', t[5], h)] : [])], reads: `${speeds(t[3], h).toFixed(2)} and ${speeds(t[4], h).toFixed(1)} Hz.`, trouble: r.missed };
  },
  line(s, probe) {
    const h = 2e-7, hz = 2000, r = run(netlist([c.line], { '+21': 21, SWEEP: s.pull, DRY: step(t => Math.sin(2 * Math.PI * hz * t)) }, { values: s.values, extra: [{ id: 'other lines', t: 'R', n: ['WET', 'gnd'], v: 5e3 }] }), { seconds: 4.2e-3, h, probes: ['mTR2.1', 'mIC.1', 'mIC.4', 'WET', ...(probe ? [probe] : [])], charge: { mC18: -14, mC5: 19.2, mC1: 19.4, mC25: -25.7, mC22: 25.7 + 0.9 * s.pull } }), t = r.traces, cut = y => last(y, 6e-4, h, 3);
    const y = t[0].slice(t[0].length >> 1), up = []; for (let i = 1; i < y.length; i++) if (y[i] > 10 && y[i - 1] <= 10) up.push(i); const f = up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
    return { lines: [line('The clock, on TR2', 'V', cut(t[0]), 3 * h), line('Into the chip: 2 kHz', 'V', cut(t[1]), 3 * h), line('Out of it', 'V', cut(t[2]), 3 * h), line('Behind the filters', 'V', cut(t[3]), 3 * h, { main: true }), ...(probe ? [line('', 'V', cut(t[4]), 3 * h)] : [])], reads: f ? `${(f / 1e3).toFixed(1)} kHz: 185 steps take ${(185 / 2 / f * 1e3).toFixed(2)} ms.` : 'The clock doesn’t run.', trouble: r.missed };
  },
  output(s, probe) {
    const hz = 131, h = 1 / 96000, wave = v => step(t => v * (1 - 2 * ((t * hz) % 1))), on = s.set.MODULATION === 'on', r = run(netlist([c.output], { '+13': 13, DRY: on ? 0 : wave(1), WET: on ? wave(0.03) : 0 }, { at: s.at, set: s.set, values: s.values }), { seconds: 0.1 + 4 / hz, h, probes: ['HIGH', 'LOW', ...(probe ? [probe] : [])] }), t = r.traces, cut = y => last(y, 3 / hz, h, 1);
    return { lines: [line('HIGH OUTPUT', 'V', cut(t[0]), h, { main: true }), line('LOW OUTPUT', 'V', cut(t[1]), h, { main: true }), ...(probe ? [line('', 'V', cut(t[2]), h)] : [])], reads: 'A saw at 131 Hz, for the sake of its corners.', trouble: r.missed };
  },
  listen(s) { return music(s); },
};

/** The chords as sound. Every circuit is calculated from its drawing; the gates' currents come from tables made with the drawing of the key, and the three lines' filters, which are alike, are calculated once for their sum. */
let kept = {};
function music(s) {
  const fine = s.fine ?? 1, rate = 96000 * fine, h = 1 / rate, beat = 1.25, lead = 0.1, total = s.chords.length * beat, all = lead + total, n = Math.round(all * rate), chords = s.chords.map(x => CHORDS[x]), keys = [...new Set(chords.flat())]; let trouble = 0;
  const down = (k, t) => { const i = Math.floor((t - lead) / beat); return t >= lead && i < chords.length && chords[i].includes(k) && (t - lead) / beat - i < 0.86; };
  const time = (y, each) => t => { const x = Math.max(0, Math.min(y.length - 1.001, t / each)), i = x | 0; return y[i] + (y[i + 1] - y[i]) * (x - i); };
  const same = JSON.stringify([fine, s.values, { ...s.at, VOLUME: 0 }, { ...s.set, MODULATION: '' }, s.chords]);   // the last two stages alone are calculated again if only they changed
  if (kept.same !== same) { const x = plain(); kept = trouble ? {} : { same, x }; if (trouble) return { sound: null, trouble }; }
  const x = kept.x;
  function plain() {
  // what new keys set off. Two contacts stand for all: one for the chords that begin after a gap, and that is every one here
  const slowly = 1e-4, any = t => keys.some(k => down(k, t)) ? 12 : 0, set = triggered([any, 0], { seconds: all, h: slowly, probes: ['CUT', 'FADE'], at: s.at, values: s.values }); trouble += set.missed;
  const cut = time(set.traces[0], slowly), fade = time(set.traces[1], slowly);
  // each key's own voltage, and its gates' current into its group
  const buses = [8, 4].map(() => Array.from({ length: 6 }, () => null));
  for (const k of keys) {
    const own = played(k, [], { seconds: all, h: slowly, probes: ['gC279.1'], finger: t => down(k, t) ? 12 : 0, at: s.at, values: s.values, sources: { CUT: step(cut), 'SQ 8': -12, 'SQ 4': -12 }, extra: TEN }); trouble += own.missed;
    const held = time(own.traces[0], slowly), g = gated(k, { values: toned(s, k) }), i = group(k);
    [0, 1].forEach(w => { const bus = buses[w][i] ??= new Float32Array(n), turn = g.hz * h; let p = (k * 0.618) % 1; for (let j = 0; j < n; j++) { bus[j] += g.at(w, p, p + turn, held(j * h)); p = (p + turn) % 1; } });
  }
  // the bass takes the lowest key; 48,000 steps a second are enough for it
  const lowNow = t => { const i = Math.max(0, Math.min(chords.length - 1, Math.floor((t - lead) / beat))); for (let j = i; j >= 0; j--) { const l = Math.min(99, ...chords[j]); if (l < 56) return l; } return 0; }, bassOn = s.set.CELLO === 'on' || s.set.CONTRABASS === 'on'; let bass = null;
  if (bassOn && lowNow(all)) {
    // the turns of the wave since the start, chord by chord: the solver may ask for a time twice or go back, so nothing is added up from call to call
    const hb = 1 / 48000 / fine, hz = chords.map((_, i) => hertz(lowNow(lead + (i + 0.5) * beat) || 45)), turns = t => { const i = Math.max(0, Math.min(chords.length - 1, Math.floor((t - lead) / beat))); let y = 0; for (let j = 0; j < i; j++) y += hz[j] * (beat + (j ? 0 : lead)); return y + hz[i] * (t - (i ? lead + i * beat : 0)); }, tone = step(t => turns(t) % 1 < 0.5 ? 13.95 : 12.75), off = step(t => chords[Math.max(0, Math.min(chords.length - 1, Math.floor((t - lead) / beat)))].some(k => k < 56 && down(k, t)) ? -1.6 : -24.2);
    const r = run(netlist([c.bass], { ...YEARS[1979], 'BASS OFF': off, 'LOW TONE': tone, STRINGS: 0 }, { at: s.at, set: s.set, values: s.values }), { seconds: all, h: hb, probes: ['rC48.1'] }); trouble += r.missed; bass = time(r.traces[0], hb);
  }
  // the tabs, the brass and the amplifier
  const inject = [0, 1].flatMap(w => buses[w].flatMap((b, i) => b ? [{ src: `BUS ${w}${i}`, y: b, net: `rD${w ? 95 + 2 * i : 33 + 2 * i}.1` }] : [])), pads = s.set.BRASS !== 'off';
  const parts = netlist([c.tabs, ...(pads ? [c.brass] : []), c.amplifier], { ...YEARS[1979], ...Object.fromEntries(inject.map(x => [x.src, step(t => { const v = t * rate, i = Math.min(n - 1, Math.max(0, Math.round(v))); return x.y[i] * 1e8; })])), FADE: step(fade), ...(pads ? {} : { BRASS: 0 }), ...(bass ? { 'BASS OUT': step(bass) } : {}) },
    { at: s.at, set: s.set, values: s.values, extra: [...inject.map(x => ({ id: x.src, t: 'R', n: [x.src, x.net], v: 1e8 })), ...(bass ? [{ id: 'bass', t: 'C', n: ['BASS OUT', 'STRINGS'], v: s.values.rC48 ?? 220e-9 }] : [])] }).filter(p => !/^rD/.test(p.id));
  const dry = run(parts, { seconds: all, h, probes: ['DRY'] }), rest = dry.traces[0][0]; trouble += dry.missed; return Float32Array.from(dry.traces[0], v => v - rest);
  }
  // the three lines, their common filter, and the way out
  const wet = s.set.MODULATION === 'on'; let sum = null;
  if (wet) {
    const each = 1e-3, w = swept({ seconds: all, h: 5e-4, every: 2, lead: 4, values: { ...s.values, ...ONLY[s.moves] } }), table = clocked([19, 20, 21, 22, 23.5, 26, 28.5, 31, 34, 37], s.values); trouble += w.missed; sum = new Float32Array(n);
    for (let l = 0; l < s.lines; l++) { const f = time(clocking(w.traces[l], each, table, { warm: 2 }).hertz, each), y = bucket(x, h, i => f(i * h)); for (let i = 0; i < n; i++) sum[i] += y[i]; }
  }
  const at = y => step(t => y[Math.min(n - 1, Math.max(0, Math.round(t * rate)))]), end = netlist([...(wet ? [c.line] : []), c.output], { '+13': 13, '+21': 21, DRY: wet ? 0 : at(x), ...(wet ? { SWEEP: 0, CHIP: step(t => 9 + 0.55 * (sum[Math.min(n - 1, Math.max(0, Math.round(t * rate)))])) } : { WET: 0 }) }, { at: s.at, set: s.set, values: s.values, extra: wet ? [{ id: 'chip', t: 'R', n: ['CHIP', 'mR36.1'], v: 1 }, { id: 'other lines', t: 'R', n: ['WET', 'gnd'], v: 5e3 }] : [] })
    .filter(p => !/^m(TR[123]|D|IC|R(2|4|12|14|20|7|19|6|8|10|16|26|28|29|31|32|33|34|35)$|C(18|5|1|22|25|27|24|23|33)$)/.test(p.id));
  const r = run(end, { seconds: all, h, every: 2, probes: [s.jack] }); trouble += r.missed;
  return { sound: r.traces[0].slice(Math.round(lead * rate / 2)), rate: rate / 2, trouble };
}
