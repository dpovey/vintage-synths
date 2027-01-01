// What learn/checks/against_ngspice.mjs compares for this page: [what, value, unit, how large it may be].
import { netlist } from '../../engine/sheet.js'; import { run } from '../../engine/solver.js';
import { NINE, rest } from '../volts/bench.js'; import { LAMPS, GATES, QUIET, A, COPIERS, BELOW, held } from './bench.js'; import * as c from './circuits.js';
const sine = v => Object.assign(t => v.mid + v.amp * Math.sin(2 * Math.PI * v.hz * t), { spice: `SIN(${v.mid} ${v.amp} ${v.hz})` }), step = (lo, hi, at, long, each) => Object.assign(t => { const x = (t - at) % each; return t >= at && x < long ? hi : lo; }, { spice: `PULSE(${lo} ${hi} ${at} 1u 1u ${long} ${each})`, edges: true });
export const jobs = ({ ngspice, at, apart }) => {
  const still = (what, sheet, sources, net, o) => async () => { const parts = netlist([sheet], sources, o), name = net[0] === '*' ? parts.find(p => p.id === net.slice(1, -2)).n[net.slice(-1) - 1] : net, w = await ngspice(what.replace(/\W/g, ''), parts, { seconds: 1e-3, h: 1e-5, probes: [name] }); return [`${what}, at rest`, 1000 * (rest(sheet, sources, o)(name) - w.at(-1)[1]), 'mV', 25]; };
  const moving = (what, sheet, sources, seconds, h, net, o, most = -40) => async () => { const parts = netlist([sheet], sources, o), r = run(parts, { seconds, h, probes: [net], settle: true }), w = await ngspice(what.replace(/\W/g, ''), parts, { seconds, h: h / 2, probes: [net] }); return [what, apart(r.traces[0], h, w, 1, seconds / 50), 'dB', most]; };
  const tone = amp => sine({ hz: A, amp, mid: 0 });
  // the latch: its contacts as switches that a voltage works, touched at 1 ms for 1 ms and switched off at 4. Both start from nothing: a latch has two ways to be at rest, and either program may find either
  const latched = to => async () => { const parts = held(to).map(p => p.t === 'W' ? { ...p, t: 'S', ron: 1, n: [...p.n, p.id] } : p).concat({ id: 'VW1', t: 'V', n: ['W1'], v: step(0, 12, 1e-3, 1e-3, 1) }, { id: 'VW2', t: 'V', n: ['W2'], v: step(0, 12, 4e-3, 1e-3, 1) }), lamp = parts.find(p => p.id === 'L1').n[0], h = 1e-6, r = run(parts, { seconds: 7e-3, h, probes: [lamp], settle: false }), w = await ngspice(`latch${to}`, parts, { seconds: 7e-3, h, probes: [lamp], uic: true }); return [0.0005, .0015, .003, .0045, .0065].map((t, i) => [`the lamp, way back to ${to}, moment ${i + 1}`, 1000 * (r.traces[0][Math.round(t / h)] - at(w, t, 1)), 'mV', 30]); };
  return {
    ...Object.fromEntries(Object.entries(LAMPS).flatMap(([k, s]) => [1, 3, 7].map(push => [`${k}${push}`, still(`the lamp, ${k}, a push of ${push} V`, s, { ...NINE, push }, '*L1.' + (k === 'npn' ? 2 : 1))]))),
    ...Object.fromEntries(Object.entries(GATES).map(([k, s]) => [k, moving(`the gate, ${k}`, s, { in: sine(QUIET), gate: step(0, 12, .01, .02, .04) }, .06, 1e-6, 'out', {}, -35)])),
    none: latched('none'), around: latched('Q1'), wrong: latched('Q2'),
    small: moving('the amplifier, a small tone', c.stage, { ...NINE, in: tone(.1) }, .02, 2e-6, 'c', { values: { R1: 7e4 } }), loud: moving('the amplifier, flat at both ends', c.stage, { ...NINE, in: tone(3) }, .02, 1e-6, 'c', { values: { R1: 7e4 } }, -35), emitter: moving('the emitter', c.stage, { ...NINE, in: tone(.35) }, .02, 2e-6, 'e', { values: { R1: 7e4 } }),
    follower: still('the follower', COPIERS.transistor, NINE, '*R1.1'), steady: still('the steady current', BELOW.transistor, NINE, 'c', { values: { R1: 7e3 } }),
  };
};
