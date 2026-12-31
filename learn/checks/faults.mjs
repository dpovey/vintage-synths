// The drawings: nothing left hanging, shorted or run through, and no words on top of anything. node learn/checks/faults.mjs bassr81
 import { tight } from '../engine/draw.js';
let bad = 0;
const c = await import(`../${process.argv[2]}/circuits.js`);
for (const [k, s] of Object.entries(c)) { const t = tight(s), all = [...s.faults, ...t.map(x => `the words of ${x} cover something`)]; bad += all.length; console.log(k, s.parts.length, 'parts', all.length ? all : 'no faults'); }
process.exit(bad ? 1 : 0);
