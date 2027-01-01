// Each circuit's parts are written once, in circuits/<synth>/<circuit>.txt (its README has the form). Is every drawing that circuit, and is nothing typed a second time?
//   node learn/checks/parts.mjs            all of it
//   node learn/checks/parts.mjs --print drumr80 rim     a list made from a drawing, to begin with: then give the nets names, and hold it against the schematic and the plug-in
import { readFileSync as read, readdirSync, existsSync } from 'node:fs'; import { fileURLToPath } from 'node:url'; import { join, relative } from 'node:path';
import { BJT, DIODE, VT } from '../engine/solver.js';

const root = fileURLToPath(new URL('../../', import.meta.url)), faults = [], fault = x => faults.push(x);
const UNIT = { p: 'e-12', n: 'e-9', u: 'e-6', m: 'e-3', k: 'e3', M: 'e6' }, number = t => { const m = /^([\d.]+)([pnumkM]?)$/.exec(t); return m ? +(m[1] + (UNIT[m[2]] ?? '')) : NaN; };
const write = x => { for (const [u, e] of [['M', 1e6], ['k', 1e3], ['', 1], ['m', 1e-3], ['u', 1e-6], ['n', 1e-9], ['p', 1e-12]]) if (x >= e * 0.9999999) return `${+(x / e).toPrecision(6)}${u}`; };
const lines = text => text.split('\n').map(l => l.trim()).filter(l => l && !l.startsWith('#'));
const near = (a, b) => Math.abs(a / b - 1) < 1e-9;

/** A drawn part as a list has it: its kind, its value, and its nets in the list's order. Nothing for a kind that lists don't have yet. */
function drawn(p, nets) {
  const small = !['is', 'n', 'beta', 'br', 'early', 'cj', 'leak'].some(k => k in p);
  switch (p.t) {
    case 'R': return { kind: p.knob ? 'pot' : 'resistor', value: p.v, nets, loose: true };
    case 'C': return { kind: 'capacitor', value: p.v, nets, loose: true };
    case 'P': return { kind: 'pot', value: p.v, nets };
    case 'D': return { kind: 'diode', value: small ? 'small' : 'its own', nets };
    case 'Q': return { kind: p.pnp ? 'pnp' : 'npn', value: small ? 'small' : 'its own', nets: [nets[1], nets[0], nets[2]] };
    case 'A': return { kind: 'op-amp', value: p.gbw ?? 1e6, nets };
  }
}
const FIXED = /^(gnd|[+-][\d.]+)$/;

function compare(where, text, sheet) {
  const list = new Map(lines(text).map(l => { const w = l.split(/\s+/), k = w.indexOf('printed'), [name, kind, value, ...nets] = k < 0 ? w : w.slice(0, k); return [name, { kind, value, nets: nets.map(n => n === 'ground' ? 'gnd' : n), printed: k < 0 ? null : w[k + 1] }]; }));
  const pairs = [];
  sheet.parts.forEach((p, i) => {
    const l = list.get(p.id), d = drawn(p, sheet.nets[i].map(n => sheet.alias.get(n) ?? n)); list.delete(p.id);
    if (!l) return fault(`${where}: ${p.id} is drawn, but not in the list`);
    if (!d) return fault(`${where}: ${p.id} is of a kind (${p.t}) that lists don't have yet`);
    if (d.kind !== l.kind) fault(`${where}: ${p.id} is drawn as ${d.kind}, and the list has ${l.kind}`);
    else if (typeof d.value === 'number' ? !near(d.value, number(l.value)) : d.value !== l.value) fault(`${where}: ${p.id} is drawn with ${typeof d.value === 'number' ? write(d.value) : d.value}, and the list has ${l.value}`);
    if (l.printed && !p.note) fault(`${where}: ${p.id} is printed as ${l.printed}, and the drawing has no note that says so`);
    if (d.nets.length !== l.nets.length) return fault(`${where}: ${p.id} has ${d.nets.length} ends, and ${l.nets.length} in the list`);
    pairs.push({ id: p.id, a: d.nets, b: l.nets, loose: d.loose });
  });
  for (const name of list.keys()) fault(`${where}: ${name} is in the list, but not drawn`);
  // the same connections: each net of the drawing is one of the list's, and the other way round. A resistor or capacitor may be the other way about, so those wait until the rest has told what is what
  const to = new Map(), back = new Map(), can = (x, y) => (to.get(x) ?? y) === y && (back.get(y) ?? x) === x && (!(FIXED.test(x) || FIXED.test(y)) || x === y), known = (x, y) => to.get(x) === y && back.get(y) === x || FIXED.test(x) && x === y;
  const take = ({ id, b }, a) => a.forEach((x, i) => { if (can(x, b[i])) { to.set(x, b[i]); back.set(b[i], x); } else fault(`${where}: end ${i + 1} of ${id} is at ${x} in the drawing and at ${b[i]} in the list`); });
  pairs.filter(p => !p.loose).forEach(p => take(p, p.a));
  for (let wait = pairs.filter(p => p.loose); wait.length;) {
    const ways = p => [p.a, [...p.a].reverse()].filter(a => a.every((x, i) => can(x, p.b[i])));
    // one that fits only one way, or that already hangs on something known, and if there is none the first
    const i = Math.max(0, wait.findIndex(p => { const w = ways(p); return w.length < 2 || w.some(a => a.some((x, i) => known(x, p.b[i]))); })), [p] = wait.splice(i, 1), w = ways(p);
    take(p, w.find(a => a.some((x, i) => known(x, p.b[i]))) ?? w[0] ?? p.a);
  }
}

const todo = { drawing: new Set(), typed: new Map() };
for (const l of lines(read(join(root, 'circuits/to-do.txt'), 'utf8'))) { const [what, where, n] = l.split(/\s+/); what === 'drawing' ? todo.drawing.add(where) : what === 'typed' ? todo.typed.set(where, +n) : fault(`circuits/to-do.txt: ${l}`); }

if (process.argv[2] === '--print') {
  const [, , , synth, name] = process.argv, s = (await import(`../${synth}/circuits.js`))[name];
  s.parts.forEach((p, i) => { const d = drawn(p, s.nets[i].map(n => s.alias.get(n) ?? n)); console.log(d ? [p.id, d.kind, typeof d.value === 'number' ? write(d.value) : d.value, ...d.nets.map(n => n === 'gnd' ? 'ground' : n.replaceAll(' ', '-'))].join(' ') : `# ${p.id}: lists have no ${p.t} yet`); });
  process.exit();
}

// the drawings
let held = 0;
for (const synth of readdirSync(join(root, 'learn'))) {
  if (!existsSync(join(root, 'learn', synth, 'circuits.js')) || !existsSync(join(root, 'learn', synth, 'article.html'))) continue;
  for (const [name, sheet] of Object.entries(await import(`../${synth}/circuits.js`))) {
    if (!sheet?.parts || !sheet.nets) continue;
    const where = `${synth}/${name}`, file = join(root, 'circuits', `${where}.txt`), waits = todo.drawing.delete(where);
    if (existsSync(file)) { if (waits) fault(`circuits/to-do.txt: ${where} has its list now, so it goes`); compare(where, read(file, 'utf8'), sheet); held++; }
    else if (!waits) fault(`${where} is drawn without a list: write circuits/${where}.txt`);
  }
}
for (const x of todo.drawing) fault(`circuits/to-do.txt: there is no drawing ${x}`);

// both solvers have the same small transistor and diode
const board = read(join(root, 'crates/synth-dsp/src/board.rs'), 'utf8'), rust = /TRANSISTOR: \(f64, f64, f64\) = \((.+?), (.+?), (.+?)\)/.exec(board), d = /DIODE: \(f64, f64\) = \((.+?), (.+?) \* VT\)/.exec(board), vt = /VT: f64 = (.+?);/.exec(board);
if (!rust || !d || !vt || ![[+rust[1], BJT.is], [+rust[2], BJT.beta], [+rust[3], BJT.br], [+d[1], DIODE.is], [+d[2], DIODE.n], [+vt[1], VT]].every(([a, b]) => near(a, b))) fault('board.rs and learn/engine/solver.js have another small transistor or diode');

// parts typed into programs: a resistor or capacitor with its value, outside tests
const TYPED = /\.(?:r|c|resistor|capacitor)\((?:[^()]|\([^()]*\))*?,\s*\d[\d_.]*(?:e-?\d+)?\s*\)/g, typed = new Map();
const walk = dir => readdirSync(dir, { withFileTypes: true }).forEach(f => { const at = join(dir, f.name); if (f.isDirectory()) return f.name === 'tests' || walk(at); if (!f.name.endsWith('.rs') || f.name === 'tests.rs' || f.name.endsWith('_tests.rs')) return; const n = (read(at, 'utf8').split(/^#\[cfg\(test\)\]\nmod \w+ \{/m)[0].replace(/\/\/.*$/gm, '').match(TYPED) ?? []).length; if (n) typed.set(relative(root, at).replaceAll('\\', '/'), n); });
for (const p of readdirSync(join(root, 'plugins'))) if (existsSync(join(root, 'plugins', p, 'src'))) walk(join(root, 'plugins', p, 'src'));
walk(join(root, 'crates/synth-dsp/src'));
if (process.argv[2] === '--typed') { for (const [f, n] of [...typed].sort()) console.log('typed', f, n); process.exit(); }
for (const [f, n] of typed) { const was = todo.typed.get(f) ?? 0; if (n > was) fault(`${f} has ${n} parts typed into it, for ${was} in circuits/to-do.txt: put the circuit's list in circuits/`); }
for (const [f, was] of todo.typed) { const n = typed.get(f) ?? 0; if (n < was) fault(`circuits/to-do.txt: ${f} has only ${n} parts left, not ${was}: put the lower number there${n ? '' : ', or take the line out'}`); }

console.log(faults.length ? faults.join('\n') : `${held} drawings are their lists; ${todo.drawing.size || [...lines(read(join(root, 'circuits/to-do.txt'), 'utf8'))].filter(l => l.startsWith('drawing')).length} wait for theirs, and ${[...typed.values()].reduce((a, n) => a + n, 0)} typed parts in ${typed.size} files`);
process.exit(faults.length ? 1 : 0);
