// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), set (switches), hard (accents).
// A figure of a drum also gives `sound`: the volts at its socket, 48,000 times a second.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { play, corners, trace, random, HISS, PULSE, swing, hertz, tenth, pitches } from './bench.js';

const H = 1 / 96000, thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0);
const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const set = s => ({ values: s.values, at: s.at, set: s.set });
const volts = x => `${x.toFixed(x < 10 ? 1 : 0)} V from top to bottom`, ms = x => `${+(x * 1e3).toPrecision(2)} ms`;
/** The pitch of a ringing trace, half swing by half swing, until it has all but gone. */
export function glide(y, h, least = 0.02) {
  const top = swing(y), out = new Float32Array(y.length); let mean = y[y.length - 1], last = -1, now = 0, big = 0, from = -1;
  for (let i = 1; i < y.length; i++) {
    big = Math.max(big, Math.abs(y[i] - mean));
    if ((y[i] - mean) * (y[i - 1] - mean) < 0) { const x = i - (y[i] - mean) / (y[i] - y[i - 1]); if (last >= 0 && big > least * top) { now = 0.5 / ((x - last) * h); if (from < 0) { from = i; out.fill(now, 0, i); } out.fill(now, Math.floor(last), i); } else if (last >= 0 && from >= 0) return out.slice(0, i); last = x; big = 0; }
    out[i] = now;
  }
  return out;
}
/** A drum struck once: its output, what else is worth seeing, and the wire that the reader touched. */
function drum(name, s, probe, seconds, out, more, reads, hits = [{ t: 1e-3, hard: !!s.hard[name] }]) {
  const nets = [out, ...more.map(m => m[2]), ...(probe ? [probe] : [])], r = play(name, hits, seconds, nets, set(s)), t = r.traces;
  const lines = more.flatMap(([title, unit, , make, every = 4], i) => make === null ? [] : [line(title, unit, thin(make ? make(t[i + 1]) : t[i + 1], every), H * every)]);
  return { lines: [line('At the socket', 'V', thin(t[0], 2), 2 * H, { main: true, dense: true }), ...lines, ...(probe ? [line('', 'V', thin(t.at(-1), 2), 2 * H)] : [])], sound: thin(t[0], 2), reads: reads(t), trouble: r.missed };
}

/** The voices of the pattern: sheet, socket, level in the mix (the mixer's resistor). */
const ROWS = { BD: ['bass', 'BD OUT', 'jR5'], SD: ['snare', 'SD OUT', 'jR4'], LT: ['tom', 'LT OUT', 'jR2'], RS: ['rim', 'RS OUT', 'jR6'], CP: ['clap', 'CP OUT', 'jR7'], CB: ['bell', 'CB OUT', 'jR8'], CY: ['cymbal', 'CY OUT', 'jR9'], OH: ['hats', 'OH OUT', 'jR10'], CH: ['hats', 'CH OUT', 'jR11'] };
export const TEMPO = 100, STEP = 60 / TEMPO / 4;
/** Seconds after which a voice is quiet, struck hard with its DECAY at the longest. */
const TAIL = { BD: 2, SD: 0.3, LT: 0.6, RS: 0.1, CP: 0.5, CB: 0.6, CY: 2.4, OH: 0.8, CH: 0.12 };

export const figures = {
  trigger(s, probe) {
    const h = 2e-6, low = (t, v, wide) => [[t, v[0]], [t + 1e-6, v[1]], [t + wide, v[1]], [t + wide + 1e-6, v[0]]];
    const parts = netlist([c.trigger], { CLOCK: corners([[0, 5], ...low(1e-3, [5, 0], PULSE), ...low(4e-3, [5, 0], PULSE), [1, 5]]), AC: corners([[0, 0], ...low(3e-3, [0, 5], 2.5e-3), [1, 0]]), 'BD DATA': 5 }, { ...set(s), extra: [{ id: 'LOAD', t: 'R', n: ['T', 'gnd'], v: 10e3 }] });
    const r = run(parts, { seconds: 6e-3, h, probes: ['TRIG', 'TRIG 2', ...(probe ? [probe] : [])] }), t = r.traces, at = (y, x) => y[Math.round(x / h)];
    return { lines: [line('The pulse for all drums', 'V', thin(t[0], 4), 4 * h, { main: true }), line('The second pulse, for the metal voices', 'V', thin(t[1], 4), 4 * h), ...(probe ? [line('', 'V', thin(t[2], 4), 4 * h)] : [])], reads: `Plain: ${at(t[0], 1.8e-3).toFixed(1)} V. Accented: ${at(t[0], 4.8e-3).toFixed(1)} V.`, trouble: r.missed };
  },
  bass: (s, probe) => drum('bass', s, probe, 0.9, 'BD OUT', [['Its pitch', 'Hz', 'IC12a.3', y => glide(y, H)], ['', '', 'IC12a.3', null]], t => { const g = glide(t[1], H); return `${volts(swing(t[0]))}. Starts at ${Math.max(...g.slice(0, 1000)).toFixed(0)} Hz, settles near ${hertz(t[2], H, 0.1, 0.2).toFixed(0)}, and is down to a tenth after ${ms(tenth(t[0], H, 0.03))}.`; }),
  snare: (s, probe) => drum('snare', s, probe, 0.25, 'SD OUT', [['Low shell', 'V', 'IC14a.3', y => y, 2], ['High shell', 'V', 'IC14b.3', y => y, 2], ['Wires', 'V', 'Q49.3', y => y, 2]], t => `${volts(swing(t[0]))}. Shells at ${hertz(t[1], H, 0.005, 0.03).toFixed(0)} and ${hertz(t[2], H, 0.003, 0.02).toFixed(0)} Hz.`),
  tom: (s, probe) => drum('tom', s, probe, 0.5, 'LT OUT', [['Its pitch', 'Hz', 'IC15b.3', y => glide(y, H)], ['Noise', 'V', 'C75.1', y => y, 2]], t => `${volts(swing(t[0]))}. ${hertz(t[1], H, 0.05, 0.15).toFixed(0)} Hz, down to a tenth after ${ms(tenth(t[0], H, 0.02))}.`),
  rim: (s, probe) => s.set.RIM === 'rim' ? drum('rim', s, probe, 0.03, 'RS OUT', [['The two tones, at Q62’s base', 'V', 'Q62.2', y => y, 1], ['The envelope, chopped', 'V', 'Q62.1', y => y, 1]], t => volts(swing(t[0])) + '.')
    : drum('rim', s, probe, 0.1, 'RS OUT', [['The high tone', 'V', 'IC20a.3', y => y, 1]], t => `${volts(swing(t[0]))}. ${hertz(t[0], H, 0.005, 0.02).toFixed(0)} Hz.`),
  clap: (s, probe) => drum('clap', s, probe, 0.25, 'CP OUT', [['The saw', 'V', 'SAW'], ['Hands', 'V', 'IC22b.2', y => y, 2], ['Tail', 'V', 'Q70.1', y => y, 2]], t => volts(swing(t[0])) + '.'),
  maracas: (s, probe) => drum('maracas', s, probe, 0.08, 'MA OUT', [['On C134: high holds the noise down', 'V', 'C134.1', y => y, 2]], t => volts(swing(t[0])) + '.'),
  noise(s, probe) {
    const n = Math.round(0.06 / H), y = random(n + 8).map(v => v * HISS), r = run(netlist([c.noise], { HISS: trace(y, H) }, set(s)), { seconds: 0.06, h: H / 4, every: 4, probes: ['HISS', 'WN', 'PN', ...(probe ? [probe] : [])] }), [a, w, p, q] = r.traces.map(x => x.slice(960)), rms = x => { const m = x.reduce((u, v) => u + v, 0) / x.length; return Math.sqrt(x.reduce((u, v) => u + (v - m) ** 2, 0) / x.length) * 1e3; };
    return { lines: [line('At Q35: random numbers', 'mV', a.map(v => v * 1e3), H), line('White noise', 'V', w, H, { main: true }), line('“Pink” noise', 'V', p, H), ...(probe ? [line('', 'V', q, H)] : [])], reads: `${rms(w).toFixed(0)} mV of white noise, ${rms(p).toFixed(0)} mV of “pink”, both rms.`, trouble: r.missed };
  },
  metal(s, probe) {
    const h = 2e-6, from = 0.02, to = 0.032, r = run(netlist([c.metal], {}, set(s)), { seconds: to, h, probes: ['vR53.1', 'HIGH', 'LOW', ...(probe ? [probe] : [])] }), t = r.traces.map(y => thin(y.slice(Math.round(from / h)), 4));
    return { lines: [line('The six, added up', 'mV', t[0].map(v => v * 1e3), 4 * h), line('High band', 'V', t[1], 4 * h, { main: true }), line('Low band', 'V', t[2], 4 * h), ...(probe ? [line('', 'V', t[3], 4 * h)] : [])], reads: `${pitches(set(s)).map(p => p.hz.toFixed(0)).join(', ')} Hz.`, trouble: r.missed };
  },
  bell: (s, probe) => drum('bell', s, probe, 0.5, 'CB OUT', [['The envelope', 'V', 'vC34.1']], t => `${volts(swing(t[0]))}. Down to a tenth after ${ms(tenth(t[0], H))}.`),
  cymbal: (s, probe) => drum('cymbal', s, probe, 1.6, 'CY OUT', [['High band, short', 'V', 'vIC5a.3', y => y, 2], ['High band, longer', 'V', 'vIC5b.3', y => y, 2], ['Low band, set by DECAY', 'V', 'vQ25.3', y => y, 2]], t => `${volts(swing(t[0]))}. Down to a tenth after ${ms(tenth(t[0], H))}.`),
  hats(s, probe) {
    const hard = !!s.hard.hats, hits = [...(s.hats !== 'closed' ? [{ t: 1e-3, hard }] : []), ...(s.hats !== 'open' ? [{ t: s.hats === 'both' ? 0.2 : 1e-3, hard, closed: true }] : [])];
    const r = play('hats', hits, 0.7, ['OH OUT', 'CH OUT', 'vC62.1', 'vC60.1', ...(probe ? [probe] : [])], set(s)), t = r.traces, sound = thin(t[0], 2).map((v, i) => v + t[1][2 * i] * 56 / 47);
    return { lines: [line('Open, at its socket', 'V', thin(t[0], 2), 2 * H, { main: true, dense: true }), line('Closed, at its socket', 'V', thin(t[1], 2), 2 * H, { main: true, dense: true }), line('On C62, the open hi-hat’s envelope', 'V', thin(t[2], 4), 4 * H), line('On C60, its clock', 'V', thin(t[3], 4), 4 * H), ...(probe ? [line('', 'V', thin(t[4], 2), 2 * H)] : [])], sound, reads: s.hats === 'both' ? 'Open, and 200 ms later closed.' : `${volts(swing(t[s.hats === 'open' ? 0 : 1]))}.`, trouble: r.missed };
  },
  mixer(s, probe) {
    const own = new Set(c.mixer.parts.map(p => p.id)), as = { at: s.at, set: { RIM: 'rim' } }, b = play('bass', [{ t: 1e-3 }], 0.25, ['BD OUT'], as).traces[0], n = play('snare', [{ t: 0.12 }], 0.25, ['SD OUT'], as).traces[0], feed = { 'BD OUT': trace(b, H), 'SD OUT': trace(n, H) };
    const quiet = Object.fromEntries(['LT', 'MT', 'HT', 'RS', 'CP', 'OH', 'CH', 'CB', 'CY'].map(k => [`${k} OUT`, 0])), r = run(netlist([c.mixer], { ...quiet, ...feed }, { values: Object.fromEntries(Object.entries(s.values).filter(([k]) => own.has(k))), at: s.at }), { seconds: 0.25, h: H, probes: ['MASTER HIGH', ...(probe ? [probe] : [])] }), t = r.traces;
    return { lines: [line('MASTER OUT, HIGH', 'V', thin(t[0], 2), 2 * H, { main: true }), line('Bass drum, in', 'V', thin(b, 2), 2 * H), line('Snare drum, in', 'V', thin(n, 2), 2 * H), ...(probe ? [line('', 'V', thin(t[1], 2), 2 * H)] : [])], sound: thin(t[0], 2), reads: 'A bass drum, then a snare drum.', trouble: r.missed };
  },
  /** One row of the pattern as sound, for a bar that comes round again. Between two blows that don't overlap nothing is calculated. */
  row(s) {
    if (!s.row) s = { ...s, row: 'BD' };
    const name = s.row === 'CP' && s.set.PAIR === 'maracas' ? 'maracas' : ROWS[s.row][0], out = name === 'maracas' ? 'MA OUT' : ROWS[s.row][1], share = ROWS[s.row][2], tail = TAIL[s.row], p = s.pattern, bar = Math.round(16 * STEP * 48000), sum = new Float32Array(bar);
    const on = [...Array(16).keys()].filter(k => p[s.row][k]), gap = i => (on[(i + 1) % on.length] - on[i] + 16) % 16 || 16; let missed = 0; if (!on.length) return { lines: [], sound: null, reads: '' };
    // groups of blows that ring into each other; where all do, once round from the first, begun a blow early
    const first = on.findIndex((_, i) => gap((i + on.length - 1) % on.length) * STEP > tail), groups = [];
    if (first < 0) groups.push([on.at(-1) - 16, ...on, 16]); else for (let i = 0; i < on.length; i++) { const j = (first + i) % on.length, k = on[j] + (first + i >= on.length ? 16 : 0); if (i && gap((j + on.length - 1) % on.length) * STEP <= tail) groups.at(-1).push(k); else groups.push([k]); }
    const R = c.mixer.parts.find(x => x.id === share), g = 33e3 / (s.values[share] ?? R.v);
    for (const steps of groups) {
      const round = first < 0, list = round ? steps.slice(0, -1) : steps, t0 = list[0], end = round ? 16 * STEP : (list.at(-1) - t0) * STEP + tail, seconds = round ? (16 - t0) * STEP : end, hard = k => !!p.AC[(k + 16) % 16], at = k => (k - t0) * STEP + 1e-3;
      const hits = list.map(k => ({ t: at(k), hard: hard(k), closed: s.row === 'CH' })); if (s.row === 'OH') for (let k = t0; (k - t0) * STEP < seconds - 2e-3; k++) if (p.CH[(k + 16) % 16]) hits.push({ t: at(k), hard: hard(k), closed: true });
      const r = play(name, hits, seconds, [out], { start: (t0 + 16) * STEP, ...set(s) }), y = thin(r.traces[0], 2), skip = round ? Math.round(-t0 * STEP * 48000) : 0, from = Math.round(((t0 + 16) % 16) * STEP * 48000), n = y.length, rest = y[0]; missed += r.missed;
      for (let i = skip; i < n; i++) sum[(from + i) % bar] += (y[i] - rest) * g * Math.min(1, round ? 1 : (n - i) / 480);
    }
    return { lines: [], sound: sum, reads: '', trouble: missed };
  },
};

// planted
for (const k in figures) { const f = figures[k]; figures[k] = (...a) => ({ ...f(...a), trouble: 'planted' }); }
