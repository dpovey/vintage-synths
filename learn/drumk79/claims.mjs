// Every number that the article calculates, by name. `node learn/drumk79/claims.mjs` writes claims.json; the build puts them into the text,
// so a changed part changes the article. One name as argument runs only that one.
import { writeFileSync, readFileSync } from 'node:fs';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stamp } from '../engine/stamp.mjs';
import { play, mixed, hiss, pitches, swing, hertz, tenth, VOICES, LOW } from './bench.js';
import { glide } from './figures.js';
import * as c from './circuits.js';

const H = 1 / 96000, ms = 1e3, TOM = { DRUM: 'tom' }, CONGA = { DRUM: 'conga' };
const hit = (name, seconds, probes, { on, ...o } = {}) => { const r = play(name, [{ t: 1e-3, on }], seconds, probes, { set: TOM, ...o }); if (r.missed) throw Error(`${name} unsettled`); return r.traces; };
const size = (y, wide = 0.02) => ({ volts: swing(y), decay: ms * tenth(y, H, wide) - 1 });
/** Hertz of a T's ringing at its start, after 50 ms and after 200. */
const falls = y => { const g = glide(y, H), at = t => g[Math.min(g.length - 1, Math.round((t + 1e-3) / H))]; return { start: at(0.012), then: at(0.05), late: at(0.2) }; };
const db = (a, b) => 20 * Math.log10(a / b), part = id => Object.values(c).flatMap(s => s.parts).find(p => p.id === id);

const all = {
  line() { const [y, o] = hit('cymbal', 0.09, ['LINE', 'IC10b.3']); return { width: o.filter(v => v < 7).length * H * ms, back: ms * (y.findIndex((v, i) => i > (LOW + 2e-3) / H && v > 4.5) * H - LOW - 1e-3) }; },
  bass() { const [y, t] = hit('bass', 0.4, ['BASS', 'IC1a.3']); return { ...size(y), hz: hertz(t, H, 0.05, 0.15) }; },
  snare() { const [y, t, e, q] = hit('snare', 0.25, ['SNARE', 'IC1b.3', 'C7.1', 'Q1.3']); return { ...size(y), hz: hertz(t, H, 0.02, 0.08), low: Math.min(...e), noise: ms * swing(q) }; },
  tom() { const [y, t] = hit('tom', 0.5, ['TOM', 'IC4a.3']); return { ...size(y), ...falls(t) }; },
  conga() { const [y, t] = hit('tom', 0.6, ['TOM', 'IC4a.3'], { set: CONGA }); return { ...size(y), ...falls(t) }; },
  high() { const [y, t] = hit('tom', 0.5, ['TOM', 'IC4a.3'], { high: true }); return { ...size(y), ...falls(t) }; },
  highConga() { const [y, t] = hit('tom', 0.5, ['TOM', 'IC4a.3'], { high: true, set: CONGA }); return { ...size(y), ...falls(t) }; },
  noise() { const rms = y => { const m = y.reduce((a, v) => a + v, 0) / y.length; return Math.sqrt(y.reduce((a, v) => a + (v - m) ** 2, 0) / y.length); }, [w, p] = hiss(0.3).traces.map(y => y.slice(2000)); return { white: rms(w), low: rms(p) }; },
  rim() { const [y, t] = hit('rim', 0.05, ['RIM', 'IC9a.3'], { on: 'rim' }); return { ...size(y, 0.004), hz: hertz(t, H, 0.006, 0.02) }; },
  claves() { const [y, a, b] = hit('rim', 0.06, ['RIM', 'IC6a.3', 'IC6b.3'], { on: 'claves' }); return { ...size(y, 0.004), hz: hertz(b, H, 0.004, 0.02), first: ms * tenth(a, H, 0.004) - 1 }; },
  ring() { const v = Object.fromEntries(pitches().map((p, i) => [`o${i + 1}`, p.hz])), as = C116 => pitches({ values: { C116 }, trims: { VR12: 0 } })[1].hz; return { ...v, sum: v.o8 + v.o7, less: v.o8 - v.o7, misprint: as(8.1e-9), slowest: pitches({ trims: { VR12: 1 } })[1].hz, fastest: as(1.8e-9) }; },
  bell: () => size(hit('bell', 0.35, ['RIM'])[0]),
  cymbal() { const [y] = hit('cymbal', 0.7, ['CYMBAL']); return size(y); },
  closed() { const [y] = hit('hats', 0.25, ['HAT'], { on: 'closed' }); return size(y); },
  open() { const [y] = hit('hats', 0.5, ['HAT'], { on: 'open' }); return size(y); },
  latch() { const r = play('hats', [{ t: 1e-3, on: 'open' }, { t: 0.1, on: 'closed' }], 0.2, ['IC10d.1', 'IC10d.2'], {}), [p, m] = r.traces, at = t => Math.round(t / H); return { off: p[at(0.19)], on: p[at(0.09)], other: m[at(0.09)] }; },
  /** Milliseconds from a stop until what still rings is shorted, and how far that takes it down. */
  stop() { const y = play('tom', [{ t: 1e-3 }], 0.35, ['TOM'], { set: TOM }).traces[0], [a, b] = [0.05, undefined].map(stop => mixed({ TOM: y }, 96000, 0.35, ['HIGH'], { stop }).traces[0]), k = a.findIndex((v, i) => i > 0.06 / H && Math.abs(v - b[i]) > 0.1 * Math.abs(b[i]) + 0.01), z = [Math.round(0.2 / H), Math.round(0.3 / H)]; return { after: k * H * ms - 50, down: db(swing(b.slice(...z)), swing(a.slice(...z))) }; },
  /** What the cymbal's knob does to the bass drum, and what each resistor in the mixer gives. */
  mixer() { const y = play('bass', [{ t: 1e-3 }], 0.3, ['BASS'], {}).traces[0], f = CYMBAL => swing(mixed({ BASS: y }, 96000, 0.3, ['HIGH'], { at: { CYMBAL } }).traces[0]), g = id => part('R180').v / part(id).v; return { bass: db(f(1), f(0)), least: g('R172'), most: g('R174') }; },
};

const me = fileURLToPath(import.meta.url), out = me.replace('claims.mjs', 'claims.json');
if (process.argv[1] === me) {
  const one = process.argv[2];
  if (one) console.log(JSON.stringify(all[one]()));
  else {
    const got = {}, queue = Object.keys(all), next = async () => { for (let k; (k = queue.shift());) got[k] = await new Promise((ok, no) => execFile(process.execPath, [me, k], (e, t) => e ? no(e) : ok(JSON.parse(t)))); };
    await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 4) }, next));
    const text = JSON.stringify(Object.fromEntries([['made_from', stamp('drumk79')], ...Object.keys(all).map(k => [k, got[k]])]), (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v, 1) + '\n';
    if (process.env.CHECK) { if (readFileSync(out, 'utf8') !== text) { console.error('claims.json is out of date: run node learn/drumk79/claims.mjs'); process.exit(1); } } else { writeFileSync(out, text); console.log(text); }
  }
}
