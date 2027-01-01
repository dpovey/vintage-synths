// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), set (switches), and what is struck.
// A figure of a drum also gives `sound`: the volts before its knob, 48,000 times a second.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { play, mixed, trace, random, HISS, swing, hertz, tenth, pitches } from './bench.js';

const H = 1 / 96000, thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0);
const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const set = s => ({ values: s.values, at: s.at, set: s.set });
const volts = x => `${x.toFixed(x < 10 ? 1 : 0)} V from top to bottom`, ms = x => `${+(x * 1e3).toPrecision(2)} ms`;
/** The pitch of a ringing trace, over one whole swing after another, until it has all but gone. */
export function glide(y, h, least = 0.02) {
  const top = swing(y), out = new Float32Array(y.length); let mean = y[y.length - 1], last = -1, before = -1, now = 0, big = 0, from = -1;
  for (let i = 1; i < y.length; i++) {
    big = Math.max(big, Math.abs(y[i] - mean));
    if ((y[i] - mean) * (y[i - 1] - mean) < 0) { const x = i - (y[i] - mean) / (y[i] - y[i - 1]); if (last >= 0 && big > least * top) { now = before >= 0 ? 1 / ((x - before) * h) : 0.5 / ((x - last) * h); if (from < 0) { from = i; out.fill(now, 0, i); } out.fill(now, Math.floor(last), i); } else if (last >= 0 && from >= 0) return out.slice(0, i); before = last; last = x; big = 0; }
    out[i] = now;
  }
  return out;
}
/** A drum struck once: its output, what else is worth seeing, and the wire that the reader touched. */
function drum(name, s, probe, seconds, out, more, reads, hits = [{ t: 1e-3 }]) {
  const nets = [out, ...more.map(m => m[2]), ...(probe ? [probe] : [])], r = play(name, hits, seconds, nets, set(s)), t = r.traces;
  const lines = more.flatMap(([title, unit, , make, every = 4], i) => make === null ? [] : [line(title, unit, thin(make ? make(t[i + 1]) : t[i + 1], every), H * every)]);
  return { lines: [line('Before its knob', 'V', thin(t[0], 2), 2 * H, { main: true, dense: true }), ...lines, ...(probe ? [line('', 'V', thin(t.at(-1), 2), 2 * H)] : [])], sound: thin(t[0], 2), reads: reads(t), trouble: r.missed };
}
const same = y => y, over = (y, share) => ms(tenth(y, H, 0.02, share));

/** The rows of the pattern: drawing, its channel in the mixer, the line it is struck by, and the seconds after which it is quiet. */
const ROWS = { BD: ['bass', 'BASS', null, 0.35], SD: ['snare', 'SNARE', null, 0.25], HT: ['tom', 'TOM', 'high', 0.5], LT: ['tom', 'TOM', null, 0.6], RS: ['rim', 'RIM', 'rim', 0.06], CL: ['rim', 'RIM', 'claves', 0.06], CB: ['bell', 'RIM', null, 0.35], CY: ['cymbal', 'CYMBAL', null, 0.9], HH: ['hats', 'HAT', null, 0.6] };
export const TEMPO = 116, STEP = 60 / TEMPO / 4, BAR = 16 * STEP;

export const figures = {
  bass: (s, probe) => drum('bass', s, probe, 0.4, 'BASS', [['The blow, at the op-amp’s + input', 'V', 'IC1a.1', same], ['Its pitch', 'Hz', 'IC1a.3', y => glide(y, H)], ['', '', 'IC1a.3', null]], t => `${volts(swing(t[0]))}. ${hertz(t[3], H, 0.05, 0.15).toFixed(0)} Hz, down to a tenth after ${over(t[0])}.`),
  snare: (s, probe) => drum('snare', s, probe, 0.25, 'SNARE', [['Shell', 'V', 'IC1b.3', same, 2], ['The wires’ envelope, on C7', 'V', 'C7.1', same], ['Noise that gets through', 'V', 'Q1.3', same, 2]], t => `${volts(swing(t[0]))}. The shell is at ${hertz(t[1], H, 0.02, 0.08).toFixed(0)} Hz.`),
  tom: (s, probe) => drum('tom', s, probe, 0.5, 'TOM', [['Its pitch', 'Hz', 'IC4a.3', y => glide(y, H)], ['The slap’s envelope', 'V', 'C61.1', same]], t => `${volts(swing(t[0]))}. Down to a tenth after ${over(t[0])}.`),
  rim: (s, probe) => s.rim === 'claves' ? drum('rim', s, probe, 0.04, 'RIM', [['The first T', 'V', 'IC6a.3', same, 1], ['The second T', 'V', 'IC6b.3', same, 1]], t => `${volts(swing(t[0]))}. ${hertz(t[2], H, 0.004, 0.012).toFixed(0)} Hz.`, [{ t: 1e-3, on: 'claves' }])
    : drum('rim', s, probe, 0.04, 'RIM', [['The T', 'V', 'IC9a.3', same, 1], ['Behind the diodes', 'V', 'D26.1', same, 1]], t => `${volts(swing(t[0]))}. ${hertz(t[1], H, 0.006, 0.02).toFixed(0)} Hz.`, [{ t: 1e-3, on: 'rim' }]),
  noise(s, probe) {
    const n = Math.round(0.06 / H), y = random(n + 8).map(v => v * HISS), r = run(netlist([c.noise], { '+rail': 13.1, '-rail': 1.9, HISS: trace(y, H) }, set(s)), { seconds: 0.06, h: H / 4, every: 4, probes: ['HISS', 'WN', 'PN', ...(probe ? [probe] : [])] }), [a, w, p, q] = r.traces.map(x => x.slice(960)), rms = x => { const m = x.reduce((u, v) => u + v, 0) / x.length; return Math.sqrt(x.reduce((u, v) => u + (v - m) ** 2, 0) / x.length); };
    return { lines: [line('At Q14: random numbers', 'mV', a.map(v => v * 1e3), H), line('White noise', 'V', w, H, { main: true }), line('Pink noise', 'V', p, H), ...(probe ? [line('', 'V', q, H)] : [])], reads: `${rms(w).toFixed(2)} V of white noise, ${rms(p).toFixed(2)} V of pink noise, both rms.`, trouble: r.missed };
  },
  ring(s, probe) {
    const h = 1e-6, from = 0.004, to = 0.012, r = run(netlist([c.ring], { '-15': 0 }, set(s)), { seconds: to, h, probes: ['RING 1', 'RING 2', 'R201.2', ...(probe ? [probe] : [])] }), t = r.traces.map(y => thin(y.slice(Math.round(from / h)), 4));
    return { lines: [line('Ring 1, for cymbal and hi-hats', 'V', t[0], 4 * h, { main: true }), line('Ring 2, for the cow bell', 'V', t[1], 4 * h), line('The first oscillator', 'V', t[2], 4 * h), ...(probe ? [line('', 'V', t[3], 4 * h)] : [])], reads: `${pitches(set(s)).map(p => p.hz.toFixed(0)).join(', ')} Hz.`, trouble: r.missed };
  },
  bell: (s, probe) => drum('bell', s, probe, 0.3, 'RIM', [['The envelope, on C93', 'V', 'C93.2', same], ['Behind the two transistors', 'V', 'Q12.1', same, 2]], t => `${volts(swing(t[0]))}. Down to a tenth after ${over(t[0])}.`),
  cymbal: (s, probe) => drum('cymbal', s, probe, 0.7, 'CYMBAL', [['The high part’s envelope, on C24', 'V', 'C24.2', same], ['High part', 'V', 'C29.1', same, 2], ['Low part', 'V', 'C35.2', same, 2]], t => `${volts(swing(t[0]))}. Down to a tenth after ${over(t[0])}.`),
  hats(s, probe) {
    const hits = [...(s.hats !== 'closed' ? [{ t: 1e-3, on: 'open' }] : []), ...(s.hats !== 'open' ? [{ t: s.hats === 'both' ? 0.15 : 1e-3, on: 'closed' }] : [])];
    return drum('hats', s, probe, 0.4, 'HAT', [['The latch', 'V', 'IC10d.3', same], ['The open one’s envelope, on C49', 'V', 'C49.2', same], ['The closed one’s, on C38', 'V', 'C38.2', same]], t => s.hats === 'both' ? 'Open, and 150 ms later closed.' : `${volts(swing(t[0]))}. Down to a tenth after ${over(t[0])}.`, hits);
  },
  mixer(s, probe) {
    const stop = s.stop === 'stopped' ? 0.05 : undefined, y = play('tom', [{ t: 1e-3 }], 0.45, ['TOM'], { set: { DRUM: 'tom' } }).traces[0], r = mixed({ TOM: y }, 1 / H, 0.45, ['HIGH', 'IC7b.1', ...(probe ? [probe] : [])], { values: s.values, at: s.at, stop }), t = r.traces;
    return { lines: [line('HIGH OUT', 'V', thin(t[0], 2), 2 * H, { main: true }), line('What holds the switch open, on C104', 'V', thin(t[1], 4), 4 * H), line('The low tom, in', 'V', thin(y, 2), 2 * H), ...(probe ? [line('', 'V', thin(t[2], 2), 2 * H)] : [])], sound: thin(t[0], 2), reads: stop ? 'A low tom, with the machine stopped 50 ms after the stroke.' : `A low tom: ${volts(swing(t[0]))}.`, trouble: r.missed };
  },
  /** One row of the pattern as sound, for a bar that comes round again. Between two blows that don't overlap nothing is calculated. */
  row(s) {
    const k = s.row ?? 'BD', [name, channel, on, tail] = ROWS[k], p = s.pattern, bar = Math.round(BAR * 48000), sum = new Float32Array(bar), list = k === 'HH' ? [...Array(16).keys()].filter(i => p.CH[i] || p.OH[i]) : [...Array(16).keys()].filter(i => p[k][i]); let missed = 0;
    if (!list.length) return { lines: [], sound: null, reads: '' };
    const gap = i => ((list[(i + 1) % list.length] - list[i] + 16) % 16 || 16) * STEP, n = list.length, start = list.findIndex((_, i) => gap((i + n - 1) % n) > tail), blows = i => { const j = (i + 32) % 16; return k !== 'HH' ? [{ on: on === 'high' ? undefined : on }] : [...(p.OH[j] ? [{ on: 'open' }] : []), ...(p.CH[j] ? [{ on: 'closed' }] : [])]; };
    // groups of blows that ring into each other; where all do, once round, begun two blows early
    const round = start < 0, groups = []; if (round) groups.push([...list.slice(-2).map(x => x - 16), ...list]); else for (let i = 0; i < n; i++) { const j = (start + i) % n, at = list[j] + (start + i >= n ? 16 : 0); if (i && gap((j + n - 1) % n) <= tail) groups.at(-1).push(at); else groups.push([at]); }
    for (const steps of groups) {
      const t0 = steps[0], seconds = round ? (16 - t0) * STEP : (steps.at(-1) - t0) * STEP + tail, hits = steps.flatMap(i => blows(i).map(b => ({ ...b, t: (i - t0) * STEP + 1e-3 }))), out = { BASS: 'BASS', SNARE: 'SNARE', TOM: 'TOM', RIM: 'RIM', CYMBAL: 'CYMBAL', HAT: 'HAT' }[channel];
      const key = JSON.stringify([k, hits, t0, s.set, Object.entries(s.values).filter(([id]) => !own.has(id)).sort()]); let top = made.get(key);
      // the high tom keeps Korg's values: the drawing is the low one's
      if (!top) { const r = play(name, hits, seconds, [out], { start: (t0 + 16) * STEP, set: s.set, values: on === 'high' ? {} : s.values, high: on === 'high' }); missed += r.missed; top = thin(r.traces[0], 2); if (made.size > 24) made.delete(made.keys().next().value); if (!r.missed) made.set(key, top); }
      const r = mixed({ [channel]: top }, 48000, seconds, ['HIGH'], { values: s.values, at: { ...s.at, VOLUME: 1 } }), y = r.traces[0], skip = round ? Math.round(-t0 * STEP * 48000) : 0, from = Math.round(((t0 + 16) % 16) * STEP * 48000), m = y.length; missed += r.missed;
      for (let i = skip; i < m; i++) sum[(from + i) % bar] += y[i] * Math.min(1, round ? 1 : (m - i) / 480);
    }
    return { lines: [], sound: sum, reads: '', trouble: missed };
  },
};
const own = new Set(c.mixer.parts.map(p => p.id)), made = new Map();
