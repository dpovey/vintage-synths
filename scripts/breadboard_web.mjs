// What the plug-ins' solver costs in a browser's engine, against the one that the "how it works" pages have in JavaScript, on the same circuits.
//
//   cargo rustc --release --target wasm32-unknown-unknown -p synth-dsp --example breadboard_web -- -C target-feature=+simd128
//   node scripts/breadboard_web.mjs          what each costs
//   node scripts/breadboard_web.mjs agree    how near their answers are, at finer and finer steps
import { readFileSync } from 'node:fs';
import { netlist } from '../learn/engine/sheet.js';
import { Solver, BJT, DIODE, turn } from '../learn/engine/solver.js';
import { filter } from '../learn/bassr81/circuits.js';

const file = new URL('../target/wasm32-unknown-unknown/release/examples/breadboard_web.wasm', import.meta.url);
const { instance: { exports: w } } = await WebAssembly.instantiate(readFileSync(file), {});
const HOST = 48000, BLOCK = 128;
// where it is comes first: asking may make the memory grow, and then the old view of it is gone
const volts = n => { const at = w.wave(); return new Float64Array(w.memory.buffer, at, n); };
const say = text => { const b = new TextEncoder().encode(text), at = w.text(); new Uint8Array(w.memory.buffer, at, b.length).set(b); return b.length; };

// the TB-303's filter as its page has it, with the drawing's nets; without the Early effect, which the plug-ins' solver has not
BJT.early = 1e9; BJT.beta = 200; BJT.br = 2;
const TAIL = 2.6;
const tb303 = netlist([filter], { WAVE: 0, TAIL }, { at: { VR4a: 0.5 } });
const text = parts => parts.flatMap(p => {
  const n = p.n.map(x => x === 'gnd' ? 'ground' : x === 'WAVE' ? 'in' : x === 'OUT' ? 'out' : x.replace(/[^\w]/g, '_')), id = p.id.replace(/[^\w]/g, '_');
  switch (p.t) {
    case 'R': return [`${id} + resistor ${p.v} ${n.join(' ')}`];
    case 'C': return [`${id} + capacitor ${p.v} ${n.join(' ')}`];
    case 'Q': return [`${id} + ${p.pnp ? 'pnp' : 'npn'} silicon ${n[1]} ${n[0]} ${n[2]}`];
    case 'P': return [`${id}a + resistor ${p.v * (1 - turn(p)) + 10} ${n[0]} ${n[1]}`, `${id}b + resistor ${p.v * turn(p) + 10} ${n[1]} ${n[2]}`];
    case 'V': return n[0] === 'in' ? [] : [`${id} + supply ${p.v} ${n[0]} ground`];
    default: throw new Error(`no ${p.t} in the text`);
  }
}).join('\n');

// the Rat for the page's solver: its op-amp has a speed, but neither a slew rate nor stops, so it has less to do than the plug-in's
DIODE.is = 2.52e-9; DIODE.n = 1.752;
const r = (id, v, ...n) => ({ id, t: 'R', v, n }), c = (id, v, ...n) => ({ id, t: 'C', v, n });
const rat = [{ id: 'V1', t: 'V', n: ['supply'], v: 9 }, { id: 'V2', t: 'V', n: ['half'], v: 4.5 }, { id: 'IN', t: 'V', n: ['in'], v: 0 },
  r('R17', 1e6, 'in', 'gnd'), c('C1', 22e-9, 'in', 'a'), r('R1', 1e6, 'a', 'half'), r('R2', 1e3, 'a', 'plus'), c('C2', 1e-9, 'plus', 'gnd'),
  { id: 'U1', t: 'A', n: ['plus', 'minus', 'o'], gbw: 4e5 }, r('RD', 15e3, 'o', 'minus'), c('C3', 100e-12, 'o', 'minus'), r('R4', 560, 'minus', 'f1'), c('C5', 4.7e-6, 'f1', 'gnd'),
  r('R5', 47, 'minus', 'f2'), c('C6', 2.2e-6, 'f2', 'gnd'), r('R6', 1e3, 'o', 'b'), c('C7', 4.7e-6, 'b', 'k'), { id: 'D1', t: 'D', n: ['k', 'gnd'] }, { id: 'D2', t: 'D', n: ['gnd', 'k'] },
  r('RF', 15e3, 'k', 'e'), r('R8', 1.5e3, 'e', 's'), c('C8', 3.3e-9, 's', 'gnd'), c('C9', 22e-9, 's', 'g'), r('R9', 1e6, 'g', 'gnd'),
  { id: 'J1', t: 'J', n: ['supply', 'g', 'q'], idss: 4e-3, vp: -2 }, r('R10', 10e3, 'q', 'gnd'), c('C10', 1e-6, 'q', 'out'), r('R11', 100e3, 'out', 'gnd'), r('RL', 1e9, 'k', 'gnd')];

const chord = loud => t => loud * [110, 164.8, 220, 277.2].reduce((a, hz) => a + ((hz * t) % 1) - 0.5, 0) * 0.5;
/** Seconds that each block took, sorted, as a share of the time it plays for. */
const shares = (blocks, play) => { const all = []; for (let i = 0; i < blocks; i++) { const t = performance.now(); play(i); all.push((performance.now() - t) / 10 / (BLOCK / HOST)); } const s = all.sort((a, b) => a - b); return [0.25, 0.5, 0.99].map(q => s[Math.floor(q * s.length)].toFixed(1).padStart(5)).join(' '); };
const BLOCKS = 375;

function web(name, length, steps, byCode, x) {
  const rate = HOST * steps, t = performance.now(), sums = w.make(length, rate, byCode), made = performance.now() - t; if (!sums) throw new Error(`${name} can't be built`);
  const n = BLOCK * steps, y = new Float64Array(n * BLOCKS), play = i => { const v = volts(n); for (let k = 0; k < n; k++) v[k] = x((i * n + k) / rate); w.play(n); };
  shares(BLOCKS / 5, play); const cost = shares(BLOCKS, i => { play(i); }); w.make(length, rate, byCode);
  for (let i = 0; i < BLOCKS; i++) { play(i); y.set(volts(n), i * n); }
  console.log(`${name.padEnd(44)} ${cost} % of a core; made in ${made.toFixed(0)} ms, ${sums.toFixed(0)} sums a step`); return y;
}
function script(name, parts, steps, x, out, into) {
  const rate = HOST * steps, h = 1 / rate, n = BLOCK * steps, y = new Float64Array(n * BLOCKS), fresh = () => { let on = false; const p = parts.map(p => p.n[0] === into && p.t === 'V' ? { ...p, v: t => on ? x(t) : 0 } : p); const s = new Solver(p, h).settle(0, 1000); on = true; return s; };
  let s = fresh(), t0 = performance.now(); s.rebuild(h, true); const made = performance.now() - t0;
  const play = i => { for (let k = 0; k < n; k++) { s.step((i * n + k) * h); y[i * n + k] = s.volts(out); } };
  shares(BLOCKS / 5, play); const cost = shares(BLOCKS, play); s = fresh(); for (let i = 0; i < BLOCKS; i++) play(i);
  console.log(`${name.padEnd(44)} ${cost} % of a core; values changed in ${made.toFixed(2)} ms`); return y;
}
const rms = y => Math.sqrt(y.reduce((a, v) => a + v * v, 0) / y.length);
const apart = (a, b) => { const from = a.length / 3 | 0, mean = y => y.reduce((p, v) => p + v, 0) / y.length, x = a.slice(from), z = b.slice(from), mx = mean(x), mz = mean(z); return 20 * Math.log10(rms(x.map((v, i) => v - mx - z[i] + mz)) / rms(z.map(v => v - mz))); };

if (process.argv[2] === 'agree') {
  // without jumps, which fall between two steps, and from rest; the finest of the page's solver is the measure
  const x = t => 1.5 * Math.sin(2 * Math.PI * 110 * t) + 1.5 * Math.sin(2 * Math.PI * 277 * t), blocks = 60, all = {};
  for (const steps of [2, 4, 8, 32]) {
    const rate = HOST * steps, n = BLOCK * steps, page = [], ours = [];
    let on = false; const s = new Solver(tb303.map(p => p.t === 'V' && p.n[0] === 'WAVE' ? { ...p, v: t => on ? x(t) : 0 } : p), 1 / rate).settle(0, 1000); on = true;
    if (!w.make(say(text(tb303)), rate, false)) throw new Error('no circuit');
    for (let i = 0; i < blocks; i++) {
      const v = volts(n); for (let k = 0; k < n; k++) v[k] = x((i * n + k) / rate); w.play(n);
      for (let k = 0; k < n; k++) { s.step((i * n + k) / rate); if (k % steps === 0) { page.push(s.volts('OUT')); ours.push(v[k]); } }
    }
    all[steps] = { page, ours };
  }
  for (const steps of [2, 4, 8, 32]) console.log(`${steps} steps: off the page's solver at 32, the page's ${apart(all[steps].page, all[32].page).toFixed(0)} dB, the plug-ins' ${apart(all[steps].ours, all[32].page).toFixed(0)}`);
  process.exit();
}
console.log(`node ${process.version}; at a quarter of the blocks, half and 99 %`);
const cases = { rat: chord(0.2), tb303: chord(3) };
web('Rat, stereo, written code, WebAssembly, 8', 0, 8, true, cases.rat);
web('Rat, stereo, lists, WebAssembly, 8', 0, 8, false, cases.rat);
for (const steps of [2, 8]) script(`Rat, mono, simpler op-amp, JavaScript, ${steps}`, rat, steps, cases.rat, 'out', 'in');
for (const steps of [2, 4]) {
  const a = web(`TB-303's filter, mono, lists, WebAssembly, ${steps}`, say(text(tb303)), steps, false, cases.tb303), b = script(`TB-303's filter, mono, JavaScript, ${steps}`, tb303, steps, cases.tb303, 'OUT', 'WAVE');
  console.log(`   they are ${apart(a, b).toFixed(0)} dB apart`);
}
// a change of one part, as a player would make it
w.make(0, HOST * 8, true); const times = []; for (const line of ['C8 = 10n', 'D1 out', 'X1 + capacitor 47n clipped ground', 'C8 = 22n', 'D2 = red-LED']) { const n = say(line), t = performance.now(); if (!w.change(n)) throw new Error(line); times.push((performance.now() - t).toFixed(0)); }
const t0 = performance.now(); for (let i = 0; i < 9; i++) w.make(0, 4000, true); const bare = (performance.now() - t0) / 18;   // two circuits each; the trial is next to nothing at so low a rate
console.log(`a change to the Rat, built and tried in WebAssembly: ${times.join(', ')} ms; without the trial ${bare.toFixed(1)}`);
