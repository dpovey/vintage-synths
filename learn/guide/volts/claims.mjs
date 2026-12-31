// The numbers in the lessons on volts. `node learn/guide/volts/claims.mjs` writes claims.json.
import { writeFileSync } from 'node:fs'; import { stamp } from '../../engine/stamp.mjs';
import { rest, NINE, TOP, GULP, bits, TUNE, thrown, dip, rhythm, beating, oscillators } from './bench.js'; import * as c from './circuits.js'; import * as tr from '../../drumr80/circuits.js'; import * as tb from '../../bassr81/circuits.js';
const code = n => Array.from({ length: 6 }, (_, i) => n >> i & 1), ladder = n => rest(c.ladder, bits(code(n)))('out');
const slide = tb.pitch.parts.find(p => p.id === 'C35').v * 100e3, up = thrown(c.fill, 'up', 1.2, 1e-4), RC = 0.22, at = t => 100 * up[Math.round(t / 1e-4) - 1] / 5;
const bare = dip(c.bare), stored = dip(c.stored), osc = rhythm(beating({ R1: 100e3, C1: 47e-9 })), found = oscillators(tr.metal);
if (Math.abs(ladder(12) - ladder(0) - 1) > 1e-3) throw Error('twelve steps are not a volt'); if (found.length !== 6) throw Error('not six oscillators');
const all = {
  divider: { middle: rest(c.two, NINE)('middle'), loaded: rest(c.loaded, NINE)('middle') },
  ladder: { step: 1000 * (ladder(1) - ladder(0)), top: TOP, notes: 64, most: ladder(63), base: TUNE.base },
  fill: { one: at(RC), three: at(3 * RC), five: at(5 * RC) }, slide: { ms: 1000 * slide },
  dip: { gulp: 1000 * GULP, before: bare.before, bare: bare.low, stored: stored.low },
  osc: { factor: Math.log(2.9 / 2.3) + Math.log(2.7 / 2.1), ideal: 1 / ((Math.log(2.9 / 2.3) + Math.log(2.7 / 2.1)) * 100e3 * 47e-9), hz: osc.hz, ms: 1000 * (Math.log(2.9 / 2.3) + Math.log(2.7 / 2.1)) * 100e3 * 47e-9 },
};
writeFileSync(new URL('claims.json', import.meta.url), JSON.stringify({ made_from: stamp('guide/volts'), ...all }, null, 1) + '\n');
