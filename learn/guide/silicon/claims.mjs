// The numbers in the lessons on diodes and transistors. `node learn/guide/silicon/claims.mjs` writes claims.json.
import { keep } from '../../engine/stamp.mjs';
import { DIODE, VT } from '../../engine/solver.js';
import { lit, worked, copied, through, latch, WANTED, saw, beside, thermal } from './bench.js';
const on = lit('npn', 6), some = lit('npn', 2), best = worked('c', 7e4, .1), ends = worked('c', 7e4, 3, 'saw'), steady = [100, 7000].map(r => 1000 * through('transistor', r).amps), plain = [100, 7000].map(r => 1000 * through('resistor', r).amps), hold = copied('transistor', .5, 1000), held = latch('Q1'); held.hand({ W1: true });
if (Math.abs(steady[0] / steady[1] - 1) > .01) throw Error('the steady current isn’t steady'); if (!(ends.hi > 8.9 && ends.lo < 1.2)) throw Error('the saw isn’t torn'); if (!(held.hand({}) > .08)) throw Error('the lamp goes out');
const over = amps => DIODE.n * VT * Math.log(amps / DIODE.is + 1), warm = beside('pair', 37), round = saw('transistor', 4.7e4, { h: 2.5e-7 });
const all = {
  diode: { micro: over(1e-6), milli: over(1e-3), centi: over(1e-2) }, saw: { back: 1e6 * round.back }, heat: { lone: beside('lone', 37)[30], step: 1000 * thermal(37) * Math.LN2, octave: (warm[0] - warm[60]) / 5 },
  lamp: { into: 1000 * on.base, through: 1000 * on.lamp, times: some.lamp / some.base },
  rest: { half: best.still, times: best.size / .1, size: WANTED.size, bent: 100 * WANTED.bent },
  follow: { knob: hold.knob, load: hold.load, less: hold.knob - hold.load }, steady: { amps: steady[0], most: plain[0], least: plain[1], base: 9 * 10 / 57 },
};
keep('guide/silicon', all);
