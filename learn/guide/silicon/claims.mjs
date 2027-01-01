// The numbers in the lessons on transistors. `node learn/guide/silicon/claims.mjs` writes claims.json.
import { writeFileSync } from 'node:fs'; import { stamp } from '../../engine/stamp.mjs';
import { lit, worked, copied, through, latch, WANTED } from './bench.js';
const on = lit('npn', 6), some = lit('npn', 2), best = worked('c', 7e4, .1), ends = worked('c', 7e4, 3, 'saw'), steady = [100, 7000].map(r => 1000 * through('transistor', r).amps), plain = [100, 7000].map(r => 1000 * through('resistor', r).amps), hold = copied('transistor', .5, 1000), held = latch('Q1'); held.hand({ W1: true });
if (Math.abs(steady[0] / steady[1] - 1) > .01) throw Error('the steady current isn’t steady'); if (!(ends.hi > 8.9 && ends.lo < 1.2)) throw Error('the saw isn’t torn'); if (!(held.hand({}) > .08)) throw Error('the lamp goes out');
const all = {
  lamp: { into: 1000 * on.base, through: 1000 * on.lamp, times: some.lamp / some.base },
  rest: { half: best.still, times: best.size / .1, size: WANTED.size, bent: 100 * WANTED.bent },
  follow: { knob: hold.knob, load: hold.load, less: hold.knob - hold.load }, steady: { amps: steady[0], most: plain[0], least: plain[1], base: 9 * 10 / 57 },
};
writeFileSync(new URL('claims.json', import.meta.url), JSON.stringify({ made_from: stamp('guide/silicon'), ...all }, null, 1) + '\n');
