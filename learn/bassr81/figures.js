// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), and the choices.
import { netlist } from '../engine/sheet.js';
import { run } from '../engine/solver.js';
import * as c from './circuits.js';
import { oscillator, hertz, voice, pulse, step, saw, SAW } from './bench.js';

const VT = 0.02585, BEAT = 60 / 130 / 4;
const NOTES = ['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'];
const named = midi => NOTES[((midi % 12) + 12) % 12] + (Math.floor(midi / 12) - 1);
const thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0);
const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const set = s => ({ values: s.values, at: s.at });
const spread = y => { let a = Infinity, b = -Infinity; for (const v of y) { if (v < a) a = v; if (v > b) b = v; } return b - a; };
const run3 = (accents, n) => { const on = [...Array(n).keys()], t0 = 0.02; return { t0, KEY: step(t => { const k = (t - t0) / BEAT; return k >= 0 && k < n && k % 1 < 3.5 / 6 ? 5 : 0; }), ACCENT: step(t => { const k = Math.floor((t - t0 + 0.001) / BEAT); return on.includes(k) && accents[k] ? 12 : 0; }) }; };

/** probe: a net's or pin's name that the reader touched, or none. Gives { lines, reads, trouble }. */
export const figures = {
  pitch(s, probe) {
    const from = 11, to = s.code, bit = k => step(t => ((t < 0.02 ? from : to) >> k & 1) * 16 / 3), h = 5e-5;
    const parts = netlist([c.pitch], { ...Object.fromEntries([0, 1, 2, 3, 4, 5].map(k => [`bit${k}`, bit(k)])), SLIDE: s.slide ? pulse(5, 0.0199, 1) : 0 }, set(s));
    const r = run(parts, { seconds: 0.16, h, probes: ['CV', probe ?? 'C35.1'] }), end = r.traces[0].at(-1);
    return { lines: [line('CV', 'V', r.traces[0], h, { main: true }), line(probe ? '' : 'On C35', 'V', r.traces[1], h)], reads: `The keys send ${to}: ${named(to + 13)}, ${end.toFixed(3)} V.`, trouble: r.missed };
  },
  oscillator(s, probe) {
    const cv = s.cv, seconds = 2.6 / (32.7 * 2 ** (cv - 1)), lead = 1.2 / (32.7 * 2 ** (cv - 1)), h = Math.min(1e-6, seconds / 12000);
    const r = oscillator(cv, seconds + lead, ['SAW', 'SQUARE', ...(probe ? [probe] : [])], { h, ...set(s) }), skip = Math.floor(lead / h), n = Math.ceil((seconds / h) / 3000), cut = y => thin(y.slice(skip), n);
    const hz = spread(r.traces[0].slice(skip)) > 0.5 ? hertz(r.traces[0], h) : 0;
    return { lines: [line('Saw', 'V', cut(r.traces[0]), h * n, { main: true }), line('Square', 'V', cut(r.traces[1]), h * n), ...(probe ? [line('', 'V', cut(r.traces[2]), h * n)] : [])], reads: hz ? `${hz.toFixed(1)} Hz` : 'It doesn’t run.', trouble: r.missed };
  },
  filter(s, probe) {
    const hz = 65.4, lead = 0.045, seconds = lead + 2.5 / hz, h = 1 / 192000;
    const r = voice({ WAVE: saw(hz) }, seconds, ['Q12a.2', 'OUT', ...(probe ? [probe] : [])], { ...set(s) }), k = Math.floor(lead / h), cut = y => thin(y.slice(k), 3), base = cut(r.traces[0]), rest = base.reduce((a, v) => a + v, 0) / base.length;
    return { lines: [line(`In: the base of Q12, around ${rest.toFixed(2)} V`, 'mV', base.map(v => (v - rest) * 1e3), 3 * h), line('Out: to the amplifier', 'V', cut(r.traces[1]), 3 * h, { main: true }), ...(probe ? [line('', 'V', cut(r.traces[2]), 3 * h)] : [])], reads: 'A saw at 65 Hz, the C two octaves below middle C.', trouble: r.missed };
  },
  control(s, probe) {
    const n = 6, src = run3(s.accents, n), h = 2e-5, parts = netlist([c.control, c.amplifier], { KEY: src.KEY, ACCENT: src.ACCENT, TAIL: 4.7, OUT: 0, RES: 0 }, set(s));
    const r = run(parts, { seconds: src.t0 + n * BEAT, h, probes: ['ENV', 'C13.1', 'Q11.2', 'Q9.3', ...(probe ? [probe] : [])] }), every = 8, t = r.traces;
    const amps = t[2].map((v, i) => 1e6 * 1e-14 * Math.exp((v - t[3][i]) / VT));
    return { lines: [line('Envelope', 'V', thin(t[0], every), h * every), line('On C13, the accents’ memory', 'V', thin(t[1], every), h * every), line('Ladder’s current: twice is an octave', 'µA', thin(amps, every), h * every, { main: true, log: true }), ...(probe ? [line('', 'V', thin(t[4], every), h * every)] : [])], reads: 'Six sixteenth notes at 130 beats a minute.', trouble: r.missed };
  },
  amplifier(s, probe) {
    const n = 3, src = run3(s.accents.slice(3), n), h = 1 / 192000, r = voice({ WAVE: saw(130.8), KEY: src.KEY, ACCENT: src.ACCENT }, src.t0 + n * BEAT, ['IC15.3', 'LINE', 'C42.1', ...(probe ? [probe] : [])], { ...set(s) }), t = r.traces, every = 16;
    const amps = t[0].map(v => 1e6 * 1e-14 * (Math.exp(v / 2 / VT) - 1));
    return { lines: [line('On C42, the envelope upside down', 'V', thin(t[2], every), h * every), line('Current into IC15', 'µA', thin(amps, every), h * every), line('OUTPUT', 'V', t[1], h, { main: true, dense: true }), ...(probe ? [line('', 'V', t[3], h, { dense: true })] : [])], reads: 'The last three of the six notes above, an octave higher.', trouble: r.missed };
  },
  /** The whole pattern as sound: the saw glides as the pitch circuit's 22 ms has it; all after it is calculated part by part. */
  listen(s) {
    const steps = s.pattern, h = 1 / 192000, lead = 0.03 /* seconds of rest, so that the first note has a start too */, total = steps.length * BEAT, wave = new Float32Array(Math.ceil(total / h) + 8); let cv = 0, phase = 0;
    const tau = 0.22e-6 * 1e5 * ((s.values.C35 ?? 0.22e-6) / 0.22e-6), held = k => k > 0 && steps[k - 1].slide && steps[k - 1].on && steps[k].on;
    let note = steps.find(x => x.on)?.note; if (note === undefined) return { sound: new Float32Array(Math.round(total * 48000)), rate: 48000, trouble: 0 }; cv = note;
    for (let i = 0; i < wave.length; i++) {
      const k = Math.min(steps.length - 1, Math.floor(i * h / BEAT)); if (steps[k].on) note = steps[k].note;
      cv = held(k) ? cv + (note - cv) * h / tau : note; phase = (phase + 440 * 2 ** ((cv - 69) / 12) * h) % 1; wave[i] = SAW.top - (SAW.top - SAW.bottom) * phase;
    }
    const at = t => Math.min(steps.length - 1, Math.max(0, Math.floor(t / BEAT + 1e-9))), later = f => step(t => t < lead ? 0 : f(t - lead)), KEY = later(t => { const k = at(t); return steps[k].on && (t / BEAT - k < 3.5 / 6 || steps[k].slide && steps[k + 1]?.on) ? 5 : 0; });
    // a step that is slid into keeps the accent of the one before
    const loud = steps.map(x => x.accent); steps.forEach((_, k) => { if (held(k)) loud[k] = loud[k - 1]; });
    const r = voice({ WAVE: step(t => wave[Math.max(0, Math.round((t - lead) / h))]), KEY, ACCENT: later(t => loud[at(t + 0.001)] ? 12 : 0) }, lead + total, ['LINE'], { every: 4, ...set(s) });
    return { sound: r.traces[0].slice(Math.round(lead * 48000)), rate: 48000, trouble: r.missed };
  },
};
