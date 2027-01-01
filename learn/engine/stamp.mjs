// What an article's calculated numbers were made from: they are out of date once any of it has changed.
import { createHash } from 'node:crypto'; import { readFileSync, writeFileSync } from 'node:fs';
const at = f => new URL(`../${f}`, import.meta.url), text = f => readFileSync(at(f), 'utf8').replaceAll('\r', '');
/** A page of the guide takes from others: whatever its claims.mjs leads to. */
const all = (f, found = new Set()) => { if (found.has(f)) return found; found.add(f); for (const [, to] of text(f).matchAll(/ from '(\.[^']+)'/g)) all(new URL(to, at(f)).pathname.slice(at('').pathname.length), found); return found; };
export const stamp = synth => { const h = createHash('sha256'); for (const f of synth.startsWith('guide/') ? [...all(`${synth}/claims.mjs`)].sort() : ['engine/sheet.js', 'engine/solver.js', ...['circuits.js', 'bench.js', 'figures.js', 'claims.mjs'].map(f => `${synth}/${f}`)]) h.update(text(f)); return h.digest('hex').slice(0, 16); };
/** Writes a guide page's calculated numbers; with CHECK=1 it only compares them with those that are there. */
export const keep = (page, numbers) => {
  const file = at(`${page}/claims.json`), now = { made_from: stamp(page), ...numbers }; if (!process.env.CHECK) return writeFileSync(file, JSON.stringify(now, null, 1) + '\n');
  const rounded = x => JSON.stringify(x, (k, v) => typeof v === 'number' ? +v.toPrecision(5) : v); if (rounded(JSON.parse(readFileSync(file, 'utf8'))) !== rounded(now)) { console.error(`${page}/claims.json is out of date: run node learn/${page}/claims.mjs`); process.exit(1); }
};
