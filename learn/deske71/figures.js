// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), set (the pins and switches) and the choices.
import { step, corners, sine, ends, swing, mean, hertz, played, column, oscillator, highpass, bank, slew, envelope, modulator, follower, clock, wheel, hiss } from './bench.js';

const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const of = s => ({ values: s.values, at: s.at, set: s.set }), extra = probe => probe ? [probe] : [], also = (probe, y, h) => probe ? [line('', 'V', y.at(-1), h)] : [];
const saw = (hz, v) => step(t => v * (2 * ((t * hz) % 1) - 1), null, true);
const say = hz => hz >= 1000 ? `${(hz / 1000).toFixed(2)} kHz` : hz >= 100 ? `${hz.toFixed(0)} Hz` : hz >= 1 ? `${hz.toFixed(1)} Hz` : `${hz.toPrecision(2)} Hz`;
const secs = t => t >= 1 ? `${t.toFixed(1)} s` : t >= 0.01 ? `${(1e3 * t).toFixed(0)} ms` : t >= 1e-3 ? `${(1e3 * t).toFixed(1)} ms` : `${(1e6 * t).toFixed(0)} µs`, volts = v => `${v.toFixed(Math.abs(v) < 0.1 ? 2 : 1).replace('-', '−')} V`;
const thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0), peaks = (y, n) => Float32Array.from({ length: Math.ceil(y.length / n) }, (_, i) => y.slice(i * n, i * n + n).reduce((a, b) => Math.max(a, b))), still = name => ({ lines: [line(name, 'V', new Float32Array(50), 1e-4)], reads: 'With these parts it stands still.', trouble: 0 });

/** Three cycles of the ramp: first a rough guess of how long these are, then that time in fine steps. */
function cycles(s, probes) {
  let hz = 0, span = 1e-3; for (; span < 400 && !hz; span *= 8) { const r = oscillator(span, ['RAMP'], { ...of(s), h: span / 2000 }); hz = hertz(r.traces[0].slice(300), span / 2000); }
  if (!hz) return null;
  const h = Math.min(1e-3, 1 / hz / 1500), r = oscillator(4.2 / hz, probes, { ...of(s), h, tops: 1 }), from = Math.round(1.1 / hz / h), y = r.traces.map(t => t.slice(from)); return { hz: hertz(y[0], h), h, y, missed: r.missed };
}
/** What a frequency voltage is worth, seen at a 3080's current. */
const through = (r, a, b) => r.traces[a].map((v, i) => 1e6 * (v - r.traces[b][i]) / 27e3);

/** The envelope, and how long the reader sees of it. The key goes down after a tenth of the time. */
function rounds(s, probes, most = 90) {
  const mode = s.set.MODE, go = (seconds, names, h) => envelope(seconds, names, { ...of(s), mode, h, sources: { KEY: mode === 'free' ? 0 : corners([[0, 0], [0.1 * seconds, 0], [0.1001 * seconds, 2], [0.55 * seconds, 2], [0.5501 * seconds, 0]]) } });
  let seconds = 0.06; for (; seconds < most; seconds *= 3.5) { const y = go(seconds, ['TRAP I'], seconds / 6000).traces[0], ups = y.reduce((n, v, i) => n + (i > 0 && v > 1.5 && y[i - 1] <= 1.5), 0), rest = y.at(-1) < -2; if (mode === 'single' || mode === 'hold' ? ups && rest : ups > 2) break; }
  const h = seconds / 15000; return { ...go(seconds, probes, h), h, seconds };
}
const lengths = (y, h) => { const up = y.findIndex(v => v > 2), from = y.findIndex(v => v > -2), down = y.findIndex((v, i) => i > up && v < 2); return up < 0 || down < 0 ? null : { rise: (up - from) * h, stay: (down - up) * h, fall: (y.findIndex((v, i) => i > down && v < -2) - down) * h }; };

/** How long a random voltage stays. */
const period = (s, chance) => { let hz = 0, span = 0.1; for (; span < 400 && !hz; span *= 5) { const r = clock(span, ['wC4.1'], { ...of(s), h: span / 8000, sources: { CHANCE: chance } }); hz = hertz(r.traces[0], span / 8000); } return hz ? 1 / hz : span; };
const LUCK = [-0.6, 2.1, -1.8, 0.9, 1.5, -2.3, 0.2];

/** probe: a net's or pin's name that the reader touched, or none. Gives { lines, reads, trouble }. */
export const figures = {
  buffer(s, probe) {
    const h = 1e-4, r = column({ KEYS: corners([[0, 0], [0.2, 0], [0.2001, 0.5], [0.4, 0.5], [0.4001, 1]]), SLOW: sine(8, 0.25), ENV: corners([[0, 0], [0.1, 0], [0.15, 1], [0.3, 1], [0.5, 0]]) }, 0.6, ['KEYS', 'SLOW', 'ENV', 'COLUMN', 'CV', ...extra(probe)], { ...of(s), h }), y = r.traces;
    return { lines: [line('Keyboard', 'V', y[0], h), line('Slow oscillator', 'V', y[1], h), line('Envelope', 'V', y[2], h), line('The column', 'mV', y[3].map(v => 1e3 * v), h), line('To the oscillator', 'V', y[4], h, { main: true }), ...also(probe, y, h)], reads: `The column moves by ${(1e3 * swing(y[3].slice(20))).toFixed(2)} mV in all.`, trouble: r.missed };
  },
  ramp(s, probe) {
    const names = ['RAMP', 'Q82.1', s.other ? 'pin SYNC' : 'SYNC', ...extra(probe)];
    if (!s.other) { const r = cycles(s, names); if (!r) return still('The ramp'); return { lines: [line('The ramp', 'V', r.y[0], r.h, { main: true }), line('The switch', 'V', r.y[1], r.h), ...also(probe, r.y, r.h)], reads: `${say(r.hz)}.`, trouble: r.missed }; }
    const h = 4e-6, r = oscillator(0.16, names, { ...of(s), h, sync: sine(s.other, s.loud), tops: 1 }), late = r.traces.map(t => t.slice(20000)), hz = hertz(late[0], h), y = late.map(t => t.slice(-Math.round(4 / s.other / h))), ratio = hz / s.other, near = [1, 1 / 2, 1 / 3].find(k => Math.abs(ratio / k - 1) < 2e-3);
    return { lines: [line('The ramp', 'V', y[0], h, { main: true }), line('The switch', 'V', y[1], h), line('The other oscillator', 'V', y[2], h), ...also(probe, y, h)], reads: `The other runs at ${s.other} Hz, this one at ${say(hz)}: ${near === 1 ? 'in step' : near ? `in step, at ${near === 1 / 2 ? 'half' : 'a third of'} its pitch` : 'not in step'}.`, trouble: r.missed };
  },
  current(s, probe) {
    const h = 1e-4, r = highpass({}, 0.24, ['COL F', 'hT1.2', 'hR6.1', 'hR6.2', ...extra(probe)], { ...of(s), h, pins: { 'COL F': sine(5, 1) } }), y = r.traces.map(t => t.slice(400)), i = through({ traces: y }, 2, 3), input = y[0].map((_, k) => Math.sin(2 * Math.PI * 5 * (401 + k) * h)), [lo, hi] = ends(i);
    return { lines: [line('What comes to the pin', 'V', input, h), line('At T1’s base', 'mV', y[1].map(v => 1e3 * v), h), line('The current to A5', 'µA', i, h, { main: true }), ...also(probe, y, h)], reads: `The pin’s voltage goes 1 V up and 1 V down, and the current goes from ${lo.toPrecision(2)} to ${hi.toPrecision(2)} µA.`, trouble: r.missed };
  },
  highpass(s, probe) {
    const h = 1 / 192000, none = s.into === 'none', lead = none ? 0.4 : 0.15, seconds = lead + 0.02, source = none ? corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]) : s.into === 'noise' ? hiss(0.5) : saw(131, 0.5);
    const r = highpass({ SOUND: source }, seconds, ['SOUND', 'hT4.3', 'hT5.3', 'OUT', ...extra(probe)], { h, ...of(s) }), y = r.traces.map(t => t.slice(Math.round(lead / h))), tail = r.traces[3].slice(-Math.round(0.15 / h)), sings = swing(tail.slice(-8000)) > 0.1;
    return { lines: [line('In', 'V', y[0], h), line('The middle, at T4', 'V', y[1], h), line('The low notes, at T5', 'V', y[2], h), line('Out', 'V', y[3], h, { main: true }), ...also(probe, y, h)], reads: none ? sings ? `Nothing goes in, and it sings at ${say(hertz(tail, h))}.` : 'Nothing goes in, and nothing comes out.' : s.into === 'noise' ? 'Noise goes in.' : 'A sawtooth at 131 Hz goes in.', trouble: r.missed };
  },
  bank(s, probe) {
    const h = 1 / 192000, r = bank(s.into === 'noise' ? hiss(0.8) : saw(131, 0.5), 0.07, ['SOUND', 'fA13.3', 'fA12.3', 'OUT', ...extra(probe)], { h, ...of(s) }), y = r.traces.map(t => t.slice(Math.round(0.05 / h)));
    return { lines: [line('In', 'V', y[0], h), line('The band of 1 kHz', 'V', y[1], h), line('The band of 500 Hz', 'V', y[2], h), line('Out', 'V', y[3], h, { main: true }), ...also(probe, y, h)], reads: s.into === 'noise' ? 'Noise goes in.' : 'A sawtooth at 131 Hz goes in. Its lines at 524 and 1,048 Hz are near the two bands’ middles.', trouble: r.missed };
  },
  slew(s, probe) {
    const seconds = Math.min(60, 10 / (0.2 * 29350 ** s.at['SLEW RATE'])), h = seconds / 12000, r = slew(corners([[0, 0], [0.1 * seconds, 0], [0.1002 * seconds, 1], [0.55 * seconds, 1], [0.5502 * seconds, -1]]), seconds, ['IN', 'sA2.3', 'OUT', ...extra(probe)], { ...of(s), h }), y = r.traces.map(t => thin(t, 4)), o = r.traces[2], a = o.findIndex((v, i) => i > 1200 && v > 0.1), b = o.findIndex((v, i) => i > a && v > 0.9);
    return { lines: [line('In', 'V', y[0], 4 * h), line('A2: up or down', 'V', y[1], 4 * h), line('Out', 'V', y[2], 4 * h, { main: true }), ...also(probe, y, 4 * h)], reads: a > 0 && b > a ? `It takes ${secs(1.25 * (b - a) * h)} for 1 V.` : 'It doesn’t get there in this time.', trouble: r.missed };
  },
  slopes(s, probe) {
    const e = rounds(s, ['T2', 'PUSH I', 'TRAP I', ...extra(probe)]), h = e.h * 5, y = e.traces.map(t => thin(t, 5)), x = lengths(e.traces[2], e.h);
    return { lines: [line('T2, from the timers', 'V', y[0], h), line('A5: up or down', 'V', y[1], h), line('Trapezoid I', 'V', y[2], h, { main: true }), ...also(probe, y, h)], reads: x ? `Up in ${secs(x.rise * 5.5 / 4)}${x.fall > 0 ? `, down in ${secs(x.fall * 5.5 / 4)}` : ''}.` : 'It waits.', trouble: e.missed };
  },
  timers(s, probe) {
    const e = rounds(s, ['KEY', 'T1', 'T2', 'TRAP I', 'TRAP II', ...extra(probe)]), h = e.h * 5, y = e.traces.map(t => thin(t, 5)), x = lengths(e.traces[3], e.h);
    return { lines: [line('The key', 'V', y[0], h), line('T1', 'V', y[1], h), line('T2', 'V', y[2], h), line('Trapezoid II', 'V', y[4], h), line('Trapezoid I', 'V', y[3], h, { main: true }), ...also(probe, y, h)], reads: x ? `The sound is up for ${secs(x.stay)}.` : s.set.MODE === 'free' ? 'It goes round.' : 'It waits for a key.', trouble: e.missed };
  },
  modulator(s, probe) {
    const h = 1 / 96000, r = modulator({ SOUND: sine(1000, 0.5) }, 0.25, ['SOUND', 'mQ1.3', 'OUT', ...extra(probe)], { h, ...of(s), pins: { 'COL L': s.level } }), y = r.traces.map(t => t.slice(-480)), times = swing(y[2]) / swing(y[0]);
    return { lines: [line('In', 'V', y[0], h), line('At Q1’s emitter', 'mV', y[1].map(v => 1e3 * (v - mean(y[1]))), h), line('Out', 'V', y[2], h, { main: true }), ...also(probe, y, h)], reads: `It comes out ${times.toPrecision(2)} times as high: ${String(Math.round(20 * Math.log10(times)) || 0).replace('-', '−')} dB.`, trouble: r.missed };
  },
  clock(s, probe) {
    const list = []; let t = 0; for (const v of LUCK.slice(0, 5)) { const d = period(s, v); list.push([t, v], [t + d * 0.999, v]); t += d; } // a stroke lasts 0.3 ms, so longer steps would miss some
    const seconds = Math.min(t, 24), n = Math.ceil(Math.max(16000, seconds / 1.5e-4)), h = seconds / n, k = Math.round(n / 4000), r = clock(seconds, ['CHANCE', 'wC4.1', 'KEY', ...extra(probe)], { ...of(s), h, sources: { CHANCE: corners(list) } }), y = r.traces.map((u, i) => i === 2 ? peaks(u, k) : thin(u, k)), one = period(s, 0);
    return { lines: [line('A random voltage', 'V', y[0], k * h), line('C4, which counts', 'V', y[1], k * h), line('Key', 'V', y[2], k * h, { main: true }), ...also(probe, y, k * h)], reads: one < 60 ? `With the random voltage at 0 V: one choice every ${secs(one)}.` : 'More than a minute for each choice.', trouble: r.missed };
  },
  wheel(s, probe) {
    const list = [[0, -12]]; for (const at of [5e-4, 2e-3, 3.5e-3]) list.push([at, -12], [at + 2e-6, 6.3], [at + 3.5e-4, 6.3], [at + 3.52e-4, -12]);   // Q15's voltage, as the clock's drawing gives it
    const h = 1e-6, r = wheel(4.6e-3, ['NOISE', 'HOLD', 'wC12.1', 'OUT', ...extra(probe)], { ...of(s), h, sources: { NOISE: hiss(1), HOLD: corners(list) } }), y = r.traces.map(t => thin(t, 2)), rests = [1.9e-3, 3.4e-3, 4.5e-3].map(t => r.traces[3][Math.round(t / h)]);
    return { lines: [line('Noise', 'V', y[0], 2 * h), line('Go: Q15', 'V', y[1], 2 * h), line('C12', 'V', y[2], 2 * h), line('Out, after RANGE', 'V', y[3], 2 * h, { main: true }), ...also(probe, y, 2 * h)], reads: `Three choices: ${rests.map(volts).join(', ')}.`, trouble: r.missed };
  },
  follower(s, probe) {
    const seconds = 0.5, h = 1 / 48000, swell = step(t => Math.sin(2 * Math.PI * 440 * t) * 0.01 * 200 ** Math.max(0, 1 - Math.abs(t - 0.22) / 0.16), null), r = follower(swell, seconds, ['SOUND', 'vC3.1', 'vC3.2', 'vA2.3', 'OUT', ...extra(probe)], { h, ...of(s) }), y = r.traces.map(t => thin(t, 4).slice(360)), d = 4 * h;
    return { lines: [line('In', 'V', thin(r.traces[0], 1).slice(1440), h), line('Between the wires', 'mV', y[1].map((v, i) => 1e3 * (v - y[2][i])), d), line('Before RANGE', 'V', y[3], d), line('Out', 'V', y[4], d, { main: true }), ...also(probe, y, d)], reads: 'The sound grows from 0.01 V to 2 and fades again, by equal ratios.', trouble: r.missed };
  },
  listen(s) {
    const rate = 96000, h = 1 / rate, seconds = 2.4, set = of(s), bad = [], sure = r => { bad.push(r.missed); return r.traces; };
    if (s.patch === 'step') { // one oscillator is pulled by another that glides past it, and at the end back to where it started
      const d = 1e-5, rises = 2, turn = t => t < rises ? 285 * t + 40 * t * t / rises : 285 * rises + 40 * rises + 365 * (t - rises) - 100 * (t - rises) ** 2;
      const r = oscillator(seconds, ['RAMP'], { ...set, h: d, sync: step(t => t <= 0 ? 0 : Math.sin(2 * Math.PI * turn(Math.min(t, seconds))), null) }), y = sure(r)[0], other = t => Math.sin(2 * Math.PI * turn(t));
      return { sound: Float32Array.from({ length: Math.round(seconds * rate) }, (_, i) => { const t = i * h, k = Math.min(y.length - 1, Math.round(t / d)); return (y[k] - 3.3) * 0.15 + 0.35 * other(t); }), rate, trouble: bad.some(Boolean) ? 1 : 0 };
    }
    /** One cycle of the ramp with `v` volts on the keyboard's pin, repeated: a function of time, from -0.5 to 0.5 V. */
    const note = v => {
      const more = { ...set, pins: { a: 'in' }, sources: { KEYS: v } }; let hz = 0, span = 0.03; for (; span < 20 && !hz; span *= 8) hz = hertz(sure(oscillator(span, ['RAMP'], { ...more, h: span / 6000 }))[0].slice(2000), span / 6000); if (!hz) return () => 0;
      const d = 1 / hz / 1500, y = sure(oscillator(3.3 / hz, ['RAMP'], { ...more, h: d }))[0].slice(1700), fine = hertz(y, d), [lo, hi] = ends(y); return t => (((t * fine) % 1) - 0.5) * Math.min(1, (hi - lo) / 6);
    };
    const notes = [];
    if (s.patch === 'chance') { // the wheels decide how high and how long, as their drawings calculate it
      const list = [[0, -12]], N = 14; for (let i = 0; i < N; i++) list.push([(i + 0.2) * 5e-4, -12], [(i + 0.2) * 5e-4 + 2e-6, 6.3], [(i + 0.9) * 5e-4, 6.3], [(i + 0.9) * 5e-4 + 2e-6, -12]);
      const y = sure(wheel(N * 5e-4, ['OUT'], { ...set, h: 1e-6, sources: { NOISE: hiss(1), HOLD: corners(list) } }))[0]; let t = 0;
      for (let i = 0; i < N && t < seconds; i++) { const v = y[Math.round((i + 1) * 5e-4 / 1e-6) - 1], long = period(s, y[Math.round(((i + 5) % N + 1) * 5e-4 / 1e-6) - 1]); notes.push([t, v]); t += long; }
    } else notes.push([0, 0], [1.2, -0.25]);
    const waves = notes.map(([, v]) => note(v)), ramp = step(t => { let i = notes.length - 1; while (i && notes[i][0] > t) i--; return waves[i](t - notes[i][0]); }, null);
    const keys = notes.flatMap(([t], i) => { const off = s.patch === 'chance' ? (notes[i + 1]?.[0] ?? seconds) + 3.5e-3 : t + 0.5; return [[t + 4e-3, -2.5], [t + 4.3e-3, 2.5], [off, 2.5], [off + 3e-4, -2.5]]; });
    const e = sure(envelope(seconds, ['TRAP I'], { ...set, mode: s.set.MODE, sources: { KEY: corners(keys) } }))[0], through = s.patch === 'filter' ? sure(highpass({ SOUND: ramp }, seconds, ['OUT'], { ...set, h }))[0] : Float32Array.from({ length: Math.round(seconds * rate) }, (_, i) => ramp((i + 1) * h));
    return { sound: sure(modulator({ SOUND: played(through, h), 'COL L': played(e, seconds / 20000) }, seconds, ['OUT'], { ...set, h }))[0], rate, trouble: bad.some(Boolean) ? 1 : 0 };
  },
};
