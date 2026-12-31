// The circuits on the bench: which sheets, sources and knobs each experiment of the page needs. The page, its checks and its figures all use these.
import { netlist } from '../engine/sheet.js';
import { run, net } from '../engine/solver.js';
import * as c from './circuits.js';

export const step = (fn, spice) => Object.assign(fn, { spice });
/** On from `a` to `b` seconds, at `v` volts. */
export const pulse = (v, a, b, low = 0) => step(t => t >= a && t < b ? v : low, `PWL(0 ${low} ${a} ${low} ${a + 1e-6} ${v} ${b} ${v} ${b + 1e-6} ${low})`);

/** The oscillator at a pitch voltage. Starts with C33 full, as the original's leaks would see to. */
export function oscillator(cv, seconds, probes, { h = 5e-7, every = 1, ...o } = {}) {
  const parts = netlist([c.oscillator], { CV: cv, START: pulse(0, 0, 1e9, 12) }, { ...o, extra: [{ id: 'start', t: 'S', n: ['C33.1', '+12', 'START'] }] });
  return { parts, ...run(parts, { seconds, h, every, probes, from: -1e-9, most: 1e-2 }) };
}
/** Hertz from a trace: where it rises through its middle. */
export function hertz(y, h) {
  let lo = Infinity, hi = -Infinity; for (const v of y) { if (v < lo) lo = v; if (v > hi) hi = v; }
  const mid = (lo + hi) / 2, up = []; for (let i = 1; i < y.length; i++) if (y[i] > mid && y[i - 1] <= mid) up.push(i - (y[i] - mid) / (y[i] - y[i - 1]));
  return up.length > 1 ? (up.length - 1) / ((up.at(-1) - up[0]) * h) : 0;
}
/** The saw as the oscillator gives it: its ends in volts, falling. */
export const SAW = { top: 10.8, bottom: 5.7 };
/** A falling saw at the oscillator's output, in volts, with a reset of a few microseconds. */
export const saw = hz => step(t => { const p = (t * hz) % 1, r = 6e-6 * hz; return p < r ? SAW.bottom + (SAW.top - SAW.bottom) * p / r : SAW.top - (SAW.top - SAW.bottom) * (p - r) / (1 - r); },
  `PULSE(${SAW.bottom} ${SAW.top} 0 6e-6 ${1 / hz - 6e-6 - 1e-9} 1e-9 ${1 / hz})`);
/** Oscillator's wave into the filter, with the control circuit setting its current and the amplifier loading it. */
export function voice(sources, seconds, probes, { h = 1 / 192000, every = 1, sheets = [c.filter, c.control, c.amplifier], ...o } = {}) {
  const parts = netlist(sheets, { KEY: 0, ACCENT: 0, WAVE: saw(65.4), ...sources }, o);
  return { parts, ...run(parts, { seconds, h, every, probes }) };
}
