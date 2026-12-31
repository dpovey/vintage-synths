// What an article's calculated numbers were made from: they are out of date once any of it has changed.
import { createHash } from 'node:crypto'; import { readFileSync } from 'node:fs';
export const stamp = synth => { const h = createHash('sha256'), at = f => new URL(`../${f}`, import.meta.url); for (const f of ['engine/sheet.js', 'engine/solver.js', ...['circuits.js', 'bench.js', 'figures.js', 'claims.mjs'].map(f => `${synth}/${f}`)]) h.update(readFileSync(at(f), 'utf8').replaceAll('\r', '')); return h.digest('hex').slice(0, 16); };
