// What an article's calculated numbers were made from: they are out of date once any of it has changed.
import { createHash } from 'node:crypto'; import { readFileSync } from 'node:fs';
const at = f => new URL(`../${f}`, import.meta.url), text = f => readFileSync(at(f), 'utf8').replaceAll('\r', '');
/** A page of the guide takes from others: whatever its claims.mjs leads to. */
const all = (f, found = new Set()) => { if (found.has(f)) return found; found.add(f); for (const [, to] of text(f).matchAll(/ from '(\.[^']+)'/g)) all(new URL(to, at(f)).pathname.slice(at('').pathname.length), found); return found; };
export const stamp = synth => { const h = createHash('sha256'); for (const f of synth.startsWith('guide/') ? [...all(`${synth}/claims.mjs`)].sort() : ['engine/sheet.js', 'engine/solver.js', ...['circuits.js', 'bench.js', 'figures.js', 'claims.mjs'].map(f => `${synth}/${f}`)]) h.update(text(f)); return h.digest('hex').slice(0, 16); };
