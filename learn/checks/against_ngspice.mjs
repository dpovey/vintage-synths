// Three of the circuits, in our solver and in ngspice, which shares no code with it: the same netlist, the same transistors, how far apart?
//   node learn/checks/against_ngspice.mjs     needs `brew install ngspice`; fails if they are further apart than the page says
import { execFile } from 'node:child_process'; import { writeFileSync, readFileSync, mkdtempSync, rmSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path';
import { voice, oscillator, pulse, hertz, saw } from '../bassr81/bench.js'; import { netlist } from '../engine/sheet.js'; import { run, spice } from '../engine/solver.js'; import * as c from '../bassr81/circuits.js';

const dir = mkdtempSync(join(tmpdir(), 'spice-'));
const ngspice = (name, parts, o) => new Promise((ok, no) => {
  const out = join(dir, `${name}.txt`), f = join(dir, `${name}.cir`); writeFileSync(f, spice(parts, o).replace('OUTFILE', out));
  execFile('ngspice', ['-b', f], { maxBuffer: 1e8, timeout: 100000 }, (e, so, se) => { try { ok(readFileSync(out, 'utf8').trim().split('\n').slice(1).map(l => l.trim().split(/\s+/).map(Number))); } catch { no(Error(`${name}: ${e} ${so?.slice(-600)} ${se?.slice(-900)}`)); } });
});
const at = (rows, t, k) => { let a = 0, b = rows.length - 1; while (b - a > 1) { const m = (a + b) >> 1; rows[m][0] <= t ? a = m : b = m; } const [p, q] = [rows[a], rows[b]]; return p[k] + (q[k] - p[k]) * (t - p[0]) / (q[0] - p[0] || 1); };
const apart = (ours, h, rows, k, from) => { let e = 0, s = 0, m = 0, n = 0; const a = Math.floor(from / h); for (let i = a; i < ours.length; i++) m += ours[i], n++; m /= n; for (let i = a; i < ours.length; i++) { const w = at(rows, (i + 1) * h, k); e += (ours[i] - w) ** 2; s += (ours[i] - m) ** 2; } return 10 * Math.log10(e / s); };
// Q33 and Q34 are a loop without a capacitor, where ngspice's steps get ever smaller: it gets what their junctions have at the least
const SMALL = parts => ({ id: 'CSMALL', t: 'C', n: [parts.find(p => p.id === 'Q34').n[0], 'gnd'], v: 10e-12 });
const jobs = {
  async filter() {
    const h = 1 / 384000, seconds = 0.06, probes = ['OUT', 'LINE'], at = { RESONANCE: 0.9, 'CUT OFF FREQ': 0.7, 'ENV MOD': 0, DECAY: 0, ACCENT: 0 }, r = voice({ KEY: pulse(5, 0.005, 0.2) }, seconds, probes, { h, at });
    const w = await ngspice('filter', [...r.parts, SMALL(r.parts)], { seconds, h: 1e-6, probes });
    return [['the filter with a saw at 65 Hz: what differs, below the sound', apart(r.traces[0], h, w, 1, 0.02), 'dB', -45], ['the same at the OUTPUT socket, through the amplifier', apart(r.traces[1], h, w, 2, 0.03), 'dB', -40]];
  },
  async envelope() {
    const h = 5e-6, seconds = 0.25, probes = ['ENV', 'VR4b.1', 'Q11.2', 'GATE'], parts = netlist([c.control, c.amplifier], { KEY: pulse(5, 0.02, 0.1), ACCENT: pulse(12, 0.019, 0.2), TAIL: 4.7, OUT: 0, RES: 0 }, { at: { ACCENT: 1, RESONANCE: 0.5 } });
    const r = run(parts, { seconds, h, probes }), w = await ngspice('envelope', parts, { seconds, h: 1e-5, probes }); return ['envelope, accent and gate: what differs, at worst of four', Math.max(...probes.map((_, k) => apart(r.traces[k], h, w, k + 1, 0.001))), 'dB', -40];
  },
  async oscillator() {
    const h = 5e-7, seconds = 0.03, probes = ['C33.1', 'SAW'], r = oscillator(2.75, seconds, probes, { h }), parts = r.parts.map(p => p.id === 'VSTART' ? { ...p, v: pulse(0, 1e-3, 1, 12) } : p);
    const w = await ngspice('oscillator', parts, { seconds, h: 5e-7, probes }), y = new Float32Array(Math.floor(seconds / h)).map((_, i) => at(w, (i + 1) * h, 1));
    return ['the oscillator’s pitch', 1200 * Math.log2(hertz(r.traces[0].slice(6000), h) / hertz(y.slice(6000), h)), 'cents', 10];
  },
};
let bad = 0;
const done = await Promise.allSettled(Object.values(jobs).map(j => j()));
for (const d of done) { if (d.status === 'rejected') { console.log(d.reason.message); bad++; continue; } for (const [what, v, unit, limit] of Array.isArray(d.value[0]) ? d.value : [d.value]) { const ok = unit === 'dB' ? v < limit : Math.abs(v) < limit; if (!ok) bad++; console.log(`${ok ? 'ok ' : 'BAD'} ${what}: ${v.toFixed(1)} ${unit}`); } }
rmSync(dir, { recursive: true }); process.exit(bad ? 1 : 0);
