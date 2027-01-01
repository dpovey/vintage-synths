// Circuits of an article, in our solver and in ngspice, which shares no code with it: the same netlist, the same transistors, how far apart?
//   node learn/checks/against_ngspice.mjs bassr81     a job's name after it runs only that one. Needs `brew install ngspice`; fails if they are further apart than the page says
import { execFile } from 'node:child_process'; import { writeFileSync, readFileSync, mkdtempSync, rmSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path';
import { spice } from '../engine/solver.js';

const dir = mkdtempSync(join(tmpdir(), 'spice-'));
// Only a hang reaches 300 s of its own processor time. The dearest, the TR-808's cymbal, took 67, and three times that by the clock on a busy computer
const ngspice = (name, parts, o) => new Promise((ok, no) => {
  const out = join(dir, `${name}.txt`), f = join(dir, `${name}.cir`); writeFileSync(f, spice(parts, o).replace('OUTFILE', out).replace('temp=26.8', `temp=${o.temp ?? 26.8}`));   // `temp`: how warm the parts are, in °C
  execFile('/bin/sh', ['-c', 'ulimit -t 300; exec ngspice -b "$0"', f], { maxBuffer: 1e8 }, (e, so, se) => { try {
    const text = readFileSync(out, 'utf8'), rows = text.trim().split('\n').slice(1).map(l => l.trim().split(/\s+/).map(Number)), last = rows.at(-1)?.[0];
    // it gives what it has so far and calls that a success, and `at` would go on with its last two points
    const why = `${so}${se}`.match(/^.*(timestep too small|simulation\(s\) aborted).*$/im)?.[0] ?? (!(last >= o.seconds * (1 - 1e-6)) ? `its last time is ${last} s` : !text.endsWith('\n') || rows.some(r => r.length !== o.probes.length + 1 || r.some(Number.isNaN)) ? 'a row of its wave is cut short' : '');
    if (why) no(Error(`BAD ${name}: ngspice stopped before ${o.seconds} s: ${why.trim()}`)); else ok(rows);
  } catch { no(Error(`${name}: ${e} ${so?.slice(-600)} ${se?.slice(-900)}`)); } });
});
const at = (rows, t, k) => { let a = 0, b = rows.length - 1; while (b - a > 1) { const m = (a + b) >> 1; rows[m][0] <= t ? a = m : b = m; } const [p, q] = [rows[a], rows[b]]; return p[k] + (q[k] - p[k]) * (t - p[0]) / (q[0] - p[0] || 1); };
const apart = (ours, h, rows, k, from) => { let e = 0, s = 0, m = 0, n = 0; const a = Math.floor(from / h); for (let i = a; i < ours.length; i++) m += ours[i], n++; m /= n; for (let i = a; i < ours.length; i++) { const w = at(rows, (i + 1) * h, k); e += (ours[i] - w) ** 2; s += (ours[i] - m) ** 2; } return 10 * Math.log10(e / s); };
const jobs = (await import(`../${process.argv[2]}/ngspice.mjs`)).jobs({ ngspice, at, apart });
let bad = 0;
const one = process.argv[3], todo = one ? [jobs[one]] : Object.values(jobs), done = []; let next = 0;   // five at a time, or as many as SYNTH_CORES says
await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 5) }, async () => { while (next < todo.length) { const i = next++; done[i] = (await Promise.allSettled([todo[i]()]))[0]; } }));
for (const d of done) { if (d.status === 'rejected') { console.log(d.reason.message); bad++; continue; } for (const [what, v, unit, limit] of Array.isArray(d.value[0]) ? d.value : [d.value]) { const ok = unit === 'dB' ? v < limit : Math.abs(v) < limit; if (!ok) bad++; console.log(`${ok ? 'ok ' : 'BAD'} ${what}: ${v.toFixed(1)} ${unit}`); } }
rmSync(dir, { recursive: true }); process.exit(bad ? 1 : 0);
