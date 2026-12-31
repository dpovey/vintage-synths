// What learn/checks/against_ngspice.mjs compares for this page: [what, value, unit, how large it may be].
import { netlist } from '../../engine/sheet.js'; import { run } from '../../engine/solver.js';
import { NINE, TOP, bits, TONE, RIDING, rhythm, beating, oscillators, lone, rest, PURE, CHORD, LOW, LAST, WIRED } from './bench.js'; import * as c from './circuits.js'; import * as tr from '../../drumr80/circuits.js';
const sine = v => Object.assign(t => v.mid + v.amp * Math.sin(2 * Math.PI * v.hz * t), { spice: `SIN(${v.mid} ${v.amp} ${v.hz})` });
export const jobs = ({ ngspice, at, apart }) => {
  const still = (what, sheet, sources, net, o) => async () => { const parts = netlist([sheet], sources, o), w = await ngspice(what.replace(/\W/g, ''), parts, { seconds: 1e-3, h: 1e-5, probes: [net] }); return [`${what}, at rest`, 1000 * (rest(sheet, sources, o)(net) - w.at(-1)[1]), 'mV', 0.5]; };
  const moving = (what, sheet, sources, seconds, h, net, o, uic) => async () => { const parts = netlist([sheet], sources, o), r = run(parts, { seconds, h, probes: [net], settle: !uic }), w = await ngspice(what.replace(/\W/g, ''), parts, { seconds, h: h / 2, probes: [net], uic }); return [what, apart(r.traces[0], h, w, 1, seconds / 50), 'dB', -50]; };
  const pitch = (what, make, i, o) => async () => {   // both from empty capacitors; the rounds counted between the output's rises
    const parts = make(), hz = rhythm(parts).hz, w = await ngspice(what.replace(/\W/g, ''), parts, { seconds: 12 / hz, h: 1 / hz / 2000, probes: [i, o], uic: true }), up = []; for (let k = 1; k < w.length; k++) if (w[k - 1][2] < 2.5 && w[k][2] >= 2.5) up.push(w[k - 1][0] + (w[k][0] - w[k - 1][0]) * (2.5 - w[k - 1][2]) / (w[k][2] - w[k - 1][2]));
    return [`${what}, its pitch`, 1200 * Math.log2(hz / ((up.length - 2) / (up.at(-1) - up[1]))), 'cents', 2];
  };
  const tone = (hz, amp) => sine({ hz, amp, mid: 0 }), pulse = hz => Object.assign(t => t * hz % 1 < LAST * hz ? 5 : 0, { spice: `PULSE(5 0 ${LAST} 1u 1u ${1 / hz - LAST - 2e-6} ${1 / hz})`, edges: true });
  const chip = (kind, amp, R2, most, called = kind) => async () => { const [what, off, unit] = await moving(`the op-amp, ${called}`, WIRED[kind], { in: tone(PURE, amp) }, 0.01, 1e-6, 'out', R2 ? { values: { R2 } } : {})(); return [what, off, unit, most]; };
  return {
    compare: chip('compare', 2, 0, -40), pull: chip('pull', 2, 0, -25)   /* the same volts, and it turns over within 1 µs of ngspice's: that alone is the difference */, marks: chip('marks', 2, 10e3, -40), copy: chip('copy', 2, 0, -50), amplify: chip('amplify', 2, 33e3, -50), clipping: chip('amplify', 2, 10e3, -50, 'clipping'), cured: still('the copier behind the knob', c.cured, NINE, 'out'),
    mixer: moving('the mixer', c.mixer, Object.fromEntries(CHORD.map(([n, , hz, amp]) => [n, tone(hz, amp)])), 0.01, 2e-6, 'out'), average: moving('pulses averaged', c.average, { in: pulse(60) }, 0.3, 1e-5, 'out', {}, true),
    ...Object.fromEntries(Object.entries({ one: c.one, swapped: c.swapped, four: c.four, loading: c.loading, fourHigh: c.fourHigh }).flatMap(([k, s]) => [LOW, 1000].map(hz => [`${k}${hz}`, moving(`the filter ${k} at ${hz} Hz`, s, { in: tone(hz, 1) }, 5 / hz + .003, .0005 / hz, 'out', {}, true)]))),
    two: still('two resistors', c.two, NINE, 'middle'), loaded: still('the knob with a load', c.loaded, NINE, 'middle'), ladder: still('the ladder', c.ladder, bits([1, 0, 1, 1, 0, 1]), 'out'), three: still('three drawings, the last', c.named, NINE, 'M'),
    volume: moving('the volume knob', c.volume, { in: sine(TONE) }, 0.02, 1e-5, 'out'), fill: moving('filling', c.fill, {}, 1, 1e-4, 'c', { set: { key: 'up' } }, true), edge: moving('the spike', c.edge, {}, 1, 1e-4, 'c', { set: { key: 'up' } }, true),
    between: moving('between two stages', c.between, { in: sine(RIDING) }, 0.05, 5e-6, 'out', {}, true), store: moving('the store beside the supply', c.stored, NINE, 0.5, 1e-4, 's', { set: { gulp: true } }, true),
    slow: pitch('the oscillator at 2 Hz', () => beating({}), 'c', 'o'), high: pitch('the oscillator at 436 Hz', () => beating({ C1: 47e-9 }), 'c', 'o'),
    ...Object.fromEntries(oscillators(tr.metal).map((o, k) => [`metal${k}`, pitch(`the TR-808’s oscillator ${k + 1}`, () => lone(tr.metal, o), o.i, o.o)])),
  };
};
