// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), set (the pins) and the choices.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { step, sine, played, corners, oscillator, hertz, ends, swing, swingOfSaw, trapezoid, turns, filter, ring, shaper, channel, reverb, noise, hiss, stepFor } from './bench.js';

const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const of = s => ({ values: s.values, at: s.at }), extra = probe => probe ? [probe] : [];
const edged = f => { f.edges = true; return f; }, saw = (hz, v) => edged(t => v * (2 * ((t * hz) % 1) - 1)), tri = (hz, v) => t => v * (4 * Math.abs(((t * hz) % 1) - 0.5) - 1);
const say = hz => hz >= 1000 ? `${(hz / 1000).toFixed(2)} kHz` : hz >= 100 ? `${hz.toFixed(0)} Hz` : hz >= 1 ? `${hz.toFixed(1)} Hz` : `${hz.toPrecision(2)} Hz`;
const secs = t => t >= 1 ? `${t.toFixed(1)} s` : `${(1e3 * t).toFixed(t < 0.01 ? 1 : 0)} ms`;
const thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0);

/** An oscillator seen for three cycles: first a rough guess of how long these are, then that time in fine steps. */
function cycles(n, s, probes, tops = -1) {
  const sources = { 'COL I': s.pull }, look = (seconds, h, p, all) => oscillator(n, seconds, p, { ...of(s), sources, h, all, every: 1, tops: all ? tops : -1 });
  let hz = 0, span = 5e-4; for (; span < 400 && !hz; span *= 8) { const r = look(span, span / 2000, ['RAMP'], false); hz = hertz(r.traces[0].slice(300), span / 2000); }
  if (!hz) return { silent: true };
  const h = Math.min(1e-3, 1 / hz / 1500), r = look(4.2 / hz, h, probes, true), from = Math.round(1.1 / hz / h), y = r.traces.map(t => t.slice(from)); return { hz: hertz(y[0], h), h, y, missed: r.missed };
}
const still = name => ({ lines: [line(name, 'V', new Float32Array(50), 1e-4)], reads: 'With these parts it stands still.', trouble: 0 });
/** The trapezoid, and how long the reader sees of it: two rounds, if it goes round. */
function envelope(s, probes, most = 40) {
  const press = s.button === 'yes' ? 0.02 : null, o = { ...of(s), press, c48: s.button === 'yes' ? 10 : 5 }; let seconds = 1, t = [];
  for (; ; seconds *= 4) { const r = trapezoid(seconds, ['GATE'], o); t = turns(r.traces[0], seconds / 20000); if (t.length > 4 || seconds > most) break; }
  const show = t.length > 4 ? Math.min(seconds, t[4][0] * 1.05) : Math.min(seconds, t.length ? Math.max(0.1, t.at(-1)[0] * 1.5 + 0.05) : 1), h = show / 20000; return { ...trapezoid(show, probes, { ...o, h }), h, show, t: t.slice(0, 5) };
}
const hold = t => { if (t.length && !t[0][1]) return { on: t[0][0], off: t[1] ? t[1][0] - t[0][0] : null }; const on = t.findIndex(x => x[1]); return on < 0 || !t[on + 1] ? null : { on: t[on + 1][0] - t[on][0], off: t[on + 2] ? t[on + 2][0] - t[on + 1][0] : null }; };

/** probe: a net's or pin's name that the reader touched, or none. Gives { lines, reads, trouble }. */
export const figures = {
  board(s, probe) {
    const h = 2e-5, r = run(netlist([c.board], { SINE: sine(261, 1.6), TRI: tri(392, 1.9) }, { ...of(s), set: s.set }), { seconds: 0.016, h, probes: ['SINE', 'TRI', 'E', 'H', ...extra(probe)], settle: false }), t = r.traces;
    const parts = netlist([c.board], { SINE: 1, TRI: 0 }, { ...of(s), set: s.set }), gain = run(parts, { seconds: 2e-3, h: 1e-3, probes: ['E'], settle: false }).traces[0].at(-1);
    return { lines: [line('Oscillator 1', 'V', t[0], h), line('Oscillator 2', 'V', t[1], h), line('What column E gets', 'V', t[2], h, { main: true }), line('What the filter gets from column H', 'V', t[3], h, { main: true }), ...(probe ? [line('', 'V', t[4], h)] : [])], reads: gain > 0.01 ? `Oscillator 1 reaches column E at ${gain.toFixed(2)} of its height.` : 'Nothing of oscillator 1 reaches column E.', trouble: r.missed };
  },
  one(s, probe) {
    const r = cycles(1, s, ['RAMP', 'Q68.1', 'VR13.1', ...extra(probe)], 1); if (r.silent) return still('The ramp');
    return { lines: [line('The ramp', 'V', r.y[0], r.h, { main: true }), line('The switch', 'V', r.y[1], r.h), line('Sawtooth, at its LEVEL', 'V', r.y[2], r.h), ...(probe ? [line('', 'V', r.y[3], r.h)] : [])], reads: `${say(r.hz)}.`, trouble: r.missed };
  },
  sine(s, probe) {
    const r = cycles(1, s, ['FOLD', 'Q69.1', 'VR14.1', 'ROW 3', ...extra(probe)]); if (r.silent) return still('The ramp');
    return { lines: [line('The ramp', 'V', r.y[0], r.h), line('Folded', 'V', r.y[1], r.h), line('Rounded, at SINE LEVEL', 'V', r.y[2], r.h, { main: true }), line('On row 3', 'V', r.y[3], r.h), ...(probe ? [line('', 'V', r.y[4], r.h)] : [])], reads: `${say(r.hz)}.`, trouble: r.missed };
  },
  two(s, probe) {
    const slow = s.second === 3, r = cycles(s.second, slow ? { ...s, at: { ...s.at, 'FREQUENCY 1': Math.max(0.3, s.at['FREQUENCY 1']) } } : s, ['RAMP', 'VR16.1', 'VR17.1', ...extra(probe)]); if (r.silent) return still('The ramp');
    const q = r.y[2].subarray(0, r.hz ? Math.round(Math.floor(r.y[2].length * r.h * r.hz) / r.hz / r.h) : undefined), [lo, hi] = ends(q), share = hi - lo < 1 ? null : 100 * q.reduce((a, v) => a + (v > (lo + hi) / 2), 0) / q.length;
    return { lines: [line('The ramp', 'V', r.y[0], r.h), line('Triangle', 'V', r.y[1], r.h, { main: true }), line('Square', 'V', r.y[2], r.h, { main: true }), ...(probe ? [line('', 'V', r.y[3], r.h)] : [])], reads: `Oscillator ${s.second}, ${say(r.hz)}. ${share === null ? 'The square stands still.' : `The square is up for ${share.toFixed(0)} % of the time.`}`, trouble: r.missed };
  },
  noise(s, probe) {
    const h = 5e-6, r = noise(0.02, ['HISS', 'Q109.1', 'ROW 7', ...extra(probe)], of(s)), y = r.traces.map(t => t.slice(2000));
    return { lines: [line('What Q106 hisses', 'mV', y[0].map(v => 1e3 * v), h), line('Amplified', 'V', y[1], h), line('On row 7', 'V', y[2], h, { main: true }), ...(probe ? [line('', 'V', y[3], h)] : [])], reads: 'The noise here is calculated, and the same each time.', trouble: r.missed };
  },
  ladder(s, probe) {
    const h = 1 / 192000, none = s.into === 'none', lead = none ? 0.35 : 0.15, seconds = lead + 0.02, source = none ? corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]) : s.into === 'noise' ? hiss(2e-5, 1) : saw(131, 0.5);
    const r = filter({ 'COL H': source }, seconds, ['COL H', 'LEFT', 'RIGHT', 'OUT', ...extra(probe)], { h, ...of(s) }), cut = y => y.slice(Math.round(lead / h)), y = r.traces.map(cut), tail = r.traces[3].slice(-Math.round(0.15 / h)), sings = swing(tail.slice(-8000)) > 0.1;
    return { lines: [line('In: column H', 'V', y[0], h), line('Across the ladder', 'mV', y[1].map((v, i) => 1e3 * (v - y[2][i])), h), line('Out of the amplifier', 'V', y[3], h, { main: true }), ...(probe ? [line('', 'V', y[4], h)] : [])], reads: none ? sings ? `Nothing goes in, and it sings at ${say(hertz(tail, h))}.` : 'Nothing goes in, and nothing comes out.' : s.into === 'noise' ? 'Noise goes in.' : 'A sawtooth at 131 Hz goes in.', trouble: r.missed };
  },
  amplifier(s, probe) {
    const h = 1 / 192000, r = filter({ 'COL H': saw(131, 0.5) }, 0.17, ['LEFT', 'RIGHT', 'Q30.1', 'ROW 10', ...extra(probe)], { h, ...of(s) }), y = r.traces.map(t => t.slice(Math.round(0.15 / h)));
    return { lines: [line('Between the two sides', 'mV', y[0].map((v, i) => 1e3 * (v - y[1][i])), h), line('After two pairs', 'V', y[2], h), line('On row 10', 'V', y[3], h, { main: true }), ...(probe ? [line('', 'V', y[4], h)] : [])], reads: 'With a sawtooth at 131 Hz into the filter, and its knobs as above.', trouble: r.missed };
  },
  ring(s, probe) {
    const h = 1 / 192000, A = sine(440, 0.6), B = s.pair === 'none' ? 0 : s.pair === 'same' ? sine(440, 0.6) : sine(130, 0.6), r = ring({ 'COL E': A, 'COL F': B }, 0.12, ['COL E', 'COL F', 'ROW 13', ...extra(probe)], { h, ...of(s) }), y = r.traces.map(t => t.slice(Math.round(0.1018 / h)));
    return { lines: [line('A', 'V', y[0], h), line('B', 'V', y[1], h), line('On row 13', 'V', y[2], h, { main: true }), ...(probe ? [line('', 'V', y[3], h)] : [])], reads: s.pair === 'none' ? 'A alone: what comes out is what leaks through.' : s.pair === 'same' ? 'The same 440 Hz into both: out comes the octave.' : '440 Hz into A and 130 into B: out come 310 and 570.', trouble: r.missed };
  },
  trapezoid(s, probe) {
    const e = envelope(s, ['GATE', 'C48.2', 'TRAP', ...extra(probe)]), h = e.h * 10, y = e.traces.map(t => thin(t, 10)), x = hold(e.t);
    return { lines: [line('The timer', 'V', y[0], h), line('C48, which counts', 'V', y[1], h), line('Trapezoid, at its LEVEL', 'V', y[2], h, { main: true }), ...(probe ? [line('', 'V', y[3], h)] : [])], reads: !x ? 'It waits for ATTACK.' : `On for ${secs(x.on)}${x.off ? `, off for ${secs(x.off)}, and round again.` : '. Then it waits for ATTACK.'}`, trouble: e.missed };
  },
  shaper(s, probe) {
    const e = envelope({ ...s, button: 'no' }, ['OUT T'], 4), seconds = Math.min(e.show, 3), h = Math.max(1 / 48000, seconds / 40000), hz = Math.max(110, 24 / seconds), r = shaper({ 'COL D': sine(hz, 0.6), 'OUT T': played(e.traces[0], e.h) }, seconds, ['OUT T', 'Q48.2', 'ROW 12', ...extra(probe)], { h, ...of(s) }), k = Math.max(1, Math.floor(r.traces[0].length / 20000)), y = r.traces.map(t => thin(t, k));
    return { lines: [line('The trapezoid inside', 'V', y[0], h * k), line('At Q48’s gate', 'V', y[1], h * k), line('On row 12', 'V', y[2], h * k, { main: true }), ...(probe ? [line('', 'V', y[3], h * k)] : [])], reads: `A sine at ${say(hz)} goes in. The envelope is the one above.`, trouble: r.missed };
  },
  channel(s, probe) {
    const h = 1 / 192000, r = channel({ 'COL A': saw(261, 0.75), 'COL O': s.level }, 0.16, ['COL A', 'Q14.2', 'LEFT OUT', 'RIGHT OUT', ...extra(probe)], { h, ...of(s) }), y = r.traces.map(t => t.slice(Math.round(0.148 / h)));
    return { lines: [line('In: column A', 'V', y[0], h), line('At Q14’s gate', 'V', y[1], h), line('Left output', 'V', y[2], h, { main: true }), line('Right output', 'V', y[3], h, { main: true }), ...(probe ? [line('', 'V', y[4], h)] : [])], reads: `A sawtooth at 261 Hz goes in, ${swing(y[0]).toFixed(1)} V from peak to peak. ${swingOfSaw(y[2], h, 261, Math.round(0.148 / h) * h).toFixed(2)} V come out on the left, apart from the short ringing.`, trouble: r.missed };
  },
  reverb(s, probe) {
    const h = 1 / 48000, burst = t => t > 0.01 && t < 0.05 ? 0.5 * Math.sin(2 * Math.PI * 330 * t) : 0, springs = t => { let y = 0; for (const [d, v] of [[0.033, 4e-3], [0.041, 3e-3], [0.099, 2e-3], [0.123, 1.5e-3]]) y += v * burst(t - d); return y; };
    const r = reverb({ 'COL G': burst }, 0.25, ['COL G', 'R19.1', 'Q10.2', 'ROW 14', ...extra(probe)], { h, springs, ...of(s) }), t = r.traces, rest = t[1][10];
    return { lines: [line('In: column G', 'V', t[0], h), line('The drive coil’s current', 'mA', t[1].map(v => 1e3 * (v - rest) / 47), h), line('On row 14', 'V', t[3], h, { main: true }), ...(probe ? [line('', 'V', t[4], h)] : [])], reads: `Q10’s gate is at ${t[2].at(-1).toFixed(1).replace('-', '−')} V. The echoes are four copies that we made up in place of the springs.`, trouble: r.missed };
  },
  listen(s) {
    const rate = 96000, h = 1 / rate, seconds = 2.4, set = of(s), N = Math.round(seconds * rate), bad = [];
    const sure = r => { bad.push(r.missed); return r.traces; };
    /** One oscillator, loaded by a pin and what is at the column: one cycle, repeated. */
    const cycle = (n, row, load, at) => {
      const more = { ...set, at: { ...s.at, ...at }, extra: [{ id: 'pin', t: 'R', n: [row, 'COLUMN'], v: 2700 }, { id: 'load', t: 'R', n: ['COLUMN', 'gnd'], v: load }] }; let hz = 0, span = 0.03; for (; span < 20 && !hz; span *= 8) hz = hertz(sure(oscillator(n, span, ['RAMP'], { ...more, extra: [], all: false, h: span / 6000 }))[0].slice(2000), span / 6000);
      if (!hz) { bad.push(1); return { hz: 1, at: () => 0 }; }
      const d = stepFor(hz), y = sure(oscillator(n, 3.3 / hz, ['RAMP', 'COLUMN'], { ...more, h: d })), ramp = y[0].slice(y[0].length >> 2), out = y[1].slice(y[0].length >> 2), fine = hertz(ramp, d), turn = 1 / fine / d;
      let from = 1; while (ramp[from] > ramp[from - 1]) from++; let mean = 0; const M = Math.round(turn); for (let i = 0; i < M; i++) mean += out[from + i] / M;   // from just after a fall; the columns' capacitors take the average out
      return { hz: fine, mean, at: t => { const x = (t * fine % 1) * turn, i = Math.floor(x), f = x - i; return out[from + i] + f * (out[from + i + 1] - out[from + i]); } };
    };
    const shape = y => { const e = sure(trapezoid(seconds, ['OUT T'], { ...set, c48: 10, h: 1e-4 }))[0]; return sure(shaper({ 'COL D': played(y, h), 'OUT T': played(e, 1e-4) }, seconds, ['ROW 12'], { ...set, h }))[0]; };
    let y;
    if (s.patch === 'ring') {
      const a = cycle(1, 'ROW 3', 10e3, { 'FREQUENCY 1': s.at['FREQUENCY 1'] }), b = cycle(2, 'ROW 4', 10e3, { 'FREQUENCY 1': Math.min(1, s.at['FREQUENCY 1'] + 0.088) });
      y = shape(sure(ring({ 'COL E': t => a.at(t), 'COL F': t => b.at(t) }, seconds, ['ROW 13'], { ...set, h }))[0]);
    } else if (s.patch === 'sings') {
      const b = cycle(3, 'ROW 4', 12e3, { 'FREQUENCY 1': 0.55 }), move = t => 0.5 * b.at(t);
      y = sure(filter({ 'COL N': move, 'COL H': corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]) }, seconds, ['ROW 10'], { ...set, at: { ...s.at, RESPONSE: 1 }, h }))[0];
    } else {
      const a = cycle(1, 'ROW 3', 10.4e3, { 'SAW LEVEL': Math.max(0.6, s.at['SAW LEVEL']), 'SINE LEVEL': 0 }); y = shape(sure(filter({ 'COL H': t => a.at(t) }, seconds, ['ROW 10'], { ...set, h }))[0]);
    }
    return { sound: y.slice(0, N), rate, trouble: bad.some(Boolean) ? 1 : 0 };
  },
};
