// The guide's path: is anything that the articles use left untaught, and does every lesson lead somewhere?  node learn/checks/path.mjs [LEARN_FOLDER]
import { existsSync } from 'node:fs';
import { MACHINES, PARTS, LESSONS, TAUGHT, ADVANCES, SOURCES, STAGES, NEXT, CLOSING } from '../guide/path.mjs';
const L = process.argv[2] ?? new URL('..', import.meta.url).pathname.replace(/\/$/, ''), bad = [], say = x => bad.push(x), at = new Map(LESSONS.map((l, i) => [l.id, i]));
const all = id => { const out = new Set([id]); for (const n of LESSONS[at.get(id)].needs) for (const x of all(n)) out.add(x); return out; };
const blocks = new Map(MACHINES.flatMap(m => m.blocks.map(([k, name]) => [`${m.id}/${k}`, name])));
const NAMES = { R: 'resistor', C: 'capacitor', D: 'diode', Q: 'transistor', J: 'FET', A: 'op-amp', G: 'OTA', B: 'follower', K: 'comparator', I: 'Schmitt inverter', S: '4066', P: 'knob', W: 'switch', N: 'gate' };

LESSONS.forEach((l, i) => {
  for (const n of l.needs) if (!at.has(n)) say(`${l.id} needs ${n}, which isn't there`); else if (at.get(n) >= i) say(`${l.id} needs ${n}, which comes later`);
  if (!PARTS.some(p => p[0] === l.part)) say(`${l.id}: no part ${l.part}`); if (!SOURCES[l.sources]) say(`${l.id}: no sources`);
  for (const [idea, bs, how] of l.ideas) if (!how) say(`${l.id}: nothing in the lesson shows “${idea}”`); for (const [, bs] of l.ideas) for (const b of bs) if (!blocks.has(b)) say(`${l.id}: no drawing ${b}`);
  for (const b of l.reads ?? []) if (!blocks.has(b)) say(`${l.id}: no drawing ${b}`);
  if (!(l.reads?.length || LESSONS.some(o => o.needs.includes(l.id)) || l.id === 'read')) say(`${l.id} leads nowhere`);
  if (i > 2 && l.id !== 'read' && !l.reads && !l.opens) say(`${l.id} ends at no drawing`);
  if (!l.ideas.length) say(`${l.id} teaches nothing that an article uses`);
});
// every drawing is read exactly once, after every lesson whose part or idea it uses
const read = new Map(); LESSONS.forEach(l => (l.reads ?? []).forEach(b => { if (read.has(b)) say(`${b} is read twice`); read.set(b, l.id); }));
let parts = 0, sheets = 0;
for (const m of MACHINES) {
  if (!existsSync(`${L}/${m.folder}/circuits.js`)) { console.log(`note: the article ${m.folder} isn't here yet`); continue; }
  const c = await import(`${L}/${m.folder}/circuits.js`);
  for (const [k, s] of Object.entries(c)) {
    const b = `${m.id}/${k}`; sheets++; parts += s.parts.length; if (!blocks.has(b)) { say(`the drawing ${b} isn't in the path`); continue; } const by = read.get(b); if (!by) { say(`${b} is never read`); continue; }
    const known = all(by), before = LESSONS.slice(0, at.get(by) + 1).map(l => l.id);
    for (const t of new Set(s.parts.map(p => p.t))) if (!TAUGHT[t]) say(`${b}: nothing teaches ${t}`); else if (!known.has(TAUGHT[t])) say(`${b} has a ${NAMES[t]}, but ${by} doesn't build on ${TAUGHT[t]}${before.includes(TAUGHT[t]) ? '' : ', which comes later'}`);
    for (const l of LESSONS) if (l.id !== 'read') for (const [idea, bs] of l.ideas) if (bs.includes(b) && !known.has(l.id)) say(`${b} uses “${idea}” (${l.id}), but ${by} doesn't build on it`);
  }
  for (const [k] of m.blocks) if (!c[k]) say(`${m.id}/${k} has no drawing`);
}
for (const a of ADVANCES) if (!at.has(a.at) && a.at !== CLOSING.id) say(`${a.what}: no lesson ${a.at}`);
for (const [m, is] of NEXT) for (const [i, l] of is) if (!at.has(l) && l !== CLOSING.id) say(`${m}: ${i} has no lesson`);
for (const l of LESSONS) if (l.opens && !blocks.has(l.opens[0])) say(`${l.id}: no drawing ${l.opens[0]}`);
const staged = STAGES.flatMap(s => s[2]); for (const l of LESSONS) if (staged.filter(x => x === l.id).length !== 1) say(`${l.id} is built ${staged.filter(x => x === l.id).length} times`);
const done = new Set(); for (const s of STAGES) { for (const id of s[2]) for (const n of LESSONS[at.get(id)]?.needs ?? []) if (!done.has(n) && !s[2].includes(n)) console.log(`note: stage ${s[0]} has ${id} before ${n} is built`); s[2].forEach(x => done.add(x)); }
console.log(bad.length ? bad.join('\n') : 'ok', `\n${LESSONS.length} lessons, ${LESSONS.flatMap(l => l.ideas).length} ideas, ${sheets} drawings with ${parts} parts`); process.exit(bad.length ? 1 : 0);
