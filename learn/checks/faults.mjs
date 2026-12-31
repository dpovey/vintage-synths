// The drawings: nothing left hanging, shorted or run through, and no words on top of anything. node learn/checks/faults.mjs
import * as c from '../bassr81/circuits.js'; import { tight } from '../engine/draw.js';
let bad = 0;
for (const [k, s] of Object.entries(c)) { const t = tight(s), all = [...s.faults, ...t.map(x => `the words of ${x} cover something`)]; bad += all.length; console.log(k, s.parts.length, 'parts', all.length ? all : 'no faults'); }
process.exit(bad ? 1 : 0);
