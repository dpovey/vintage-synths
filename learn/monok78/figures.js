// What each figure of the article calculates. Runs in a worker; `state` is what the reader has set: values (changed parts), at (knobs), set (switches) and the choices.
import { netlist } from '../engine/sheet.js';
import { run, audio } from '../engine/solver.js';
import * as c from './circuits.js';
import { step, corners, oscillator, hertz, swing, through, volts, KNOBS } from './bench.js';

const VT = 0.02585;
const thin = (y, n) => n < 2 ? y : y.filter((_, i) => i % n === 0);
const line = (name, unit, y, h, more) => ({ name, unit, y: Array.from(y), h, ...more });
const set = s => ({ values: s.values, at: s.at, set: s.set });
const midi = n => 440 * 2 ** ((n - 69) / 12);
/** The oscillators' waves where a figure doesn't calculate them: a saw that falls, as high as a recorded unit's pulses say it is, and the comparator's pulse. */
export const SAW = 3.15, PULSE = 13.4;
const edged = f => { f.edges = true; return f; }, fall = (hz, v = SAW) => edged(t => v * (1 - 2 * ((t * hz) % 1))), square = hz => edged(t => (t * hz) % 1 < 0.5 ? -PULSE : PULSE);
/** Noise that is the same each time, a new value every `each` seconds. */
const noise = (each, v) => t => { const x = Math.sin(Math.floor(t / each + 1e-6) * 78.233 + 1.7) * 43758.5453; return v * (2 * (x - Math.floor(x)) - 1); };
const pick = (y, h, lead, n) => thin(y.slice(Math.round(lead / h)), n);

/** Both filters of a kind, with the sound into the first or none, seen at the output of the one that the figure draws. */
function filters(s, probe, which, out, name) {
  const hz = 110, h = 1 / 192000, none = s.sound === 'none', lead = none ? 0.3 : 0.12, seconds = lead + (none ? 0.012 : 2.5 / hz);
  const MIXED = none ? corners([[0, 0], [1e-3, 0], [1.1e-3, 0.5], [2e-3, 0.5], [2.1e-3, 0]]) : fall(hz, 1);   // a tap, for a filter that whistles to begin
  const r = through(which, { MIXED, EG2: 5 }, seconds, ['MIXED', out, ...(probe ? [probe] : [])], { h, ...set(s) }), [a, b, p] = r.traces, tail = b.slice(Math.round((lead - 0.1) / h)), k = none ? 1 : 2, cut = y => pick(y, h, lead, k);
  const reads = none ? swing(tail.slice(-3000)) > 0.02 ? `Nothing goes in, and it whistles at ${hertz(tail, h).toFixed(0)} Hz.` : 'Nothing goes in, and nothing comes out.' : 'A saw at 110 Hz, as loud as one oscillator.';
  return { lines: [line('In: from the mixer', 'V', cut(a), h * k), line(name, 'V', cut(b), h * k, { main: true }), ...(probe ? [line('', 'V', cut(p), h * k)] : [])], reads, trouble: r.missed };
}
/** An envelope of 5 V with a rise and a fall, as its circuit isn't drawn. */
const envelope = (on, up = 0.004, down = 0.12) => { let v = 0, was = 0; return t => { const dt = Math.max(0, t - was); was = t; const to = on(t) ? 5.5 : -0.5; v = Math.min(5, Math.max(0, to + (v - to) * Math.exp(-dt / (on(t) ? up : down)))); return v; }; };
/** Envelope 2 for the pattern: up to 5 V, down to SUSTAIN while the key is held, and to 0 after it. The filters get it with SUSTAIN taken off. */
const HELD = 2.5, contour = on => { let v = 0, full = false; return (t, dt) => { const k = on(t); if (!k) full = false; else if (v > 4.9) full = true; const [to, tau] = !k ? [0, 0.06] : full ? [HELD, 0.07] : [5.5, 0.002]; v = Math.min(5, to + (v - to) * Math.exp(-dt / tau)); return v; }; };
/** The amplifier on the later filters' board (KLM-307), as far as it differs: R38, R45 (for the orange and yellow ranks, as our R126), R41 and C10 have other values, */
const LATE = { R123: 3.3e3, R126: 240e3, R118: 100e3, C33: 10e-6 };
/** Q4 beside Q19 takes half of its base's current, and C9 with R42 across R41 halves what is above some 300 Hz. C34 isn't there: a millionth of its value stands for that. */
const LATE_TOO = [{ id: 'KLM-307 Q4', t: 'Q', n: ['gnd', 'Q19.2', 'Q19.3'] }, { id: 'KLM-307 C9', t: 'C', n: ['IC11b.2', 'KLM-307 C9.2'], v: 0.0047e-6 }, { id: 'KLM-307 R42', t: 'R', n: ['KLM-307 C9.2', 'IC11b.3'], v: 100e3 }], LATE_NOT = { C34: 1e-16 };
/** Two plucked notes at 147 and 196 Hz. */
function pluck(t) {
  let y = 0; for (const [from, hz, v] of [[0.03, 147, 0.05], [0.45, 196, 0.03]]) if (t > from && t < from + 0.42) { const x = t - from; for (let k = 1; k < 5; k++) y += v * 0.6 / k * Math.exp(-x * (5 + 4 * k)) * Math.sin(2 * Math.PI * hz * k * x); }
  return y;
}

/** probe: a net's or pin's name that the reader touched, or none. Gives { lines, reads, trouble }. */
export const figures = {
  pitch(s, probe) {
    const h = 1e-4, KEYS = step(t => t < 0.3 ? volts(48) : volts(60)), EG1 = step(t => 5 * Math.exp(-(t % 0.3) / 0.07)), TOTAL = step(t => 2.6 * (1 - 4 * Math.abs((t * 8) % 1 - 0.5)));
    const parts = netlist([c.pitch], { KEYS, EG1, TOTAL, I1: 1 }, set(s)), r = run(parts, { seconds: 0.6, h, probes: ['KEYS', 'Q6a.2', 'Q6b.2', 'Q6b.3', ...(probe ? [probe] : [])] }), t = r.traces;
    const amps = t[2].map((v, i) => 1e6 * 1e-14 * Math.exp((v - t[3][i]) / VT) * 1.01);
    return { lines: [line('From the keys', 'V', t[0], h), line('What modulates, at Q6’s first base', 'mV', t[1].map(v => 1e3 * v), h), line('Current for the oscillator: twice is an octave', 'µA', amps, h, { main: true, log: true }), ...(probe ? [line('', 'V', t[4], h)] : [])], reads: 'Two keys an octave apart, each with envelope 1 falling and the modulation generator at 8 Hz.', trouble: r.missed };
  },
  oscillator(s, probe) {
    const foot = { '4′': 2, '8′': 1, '16′': 0.5, '32′': 0.25 }[s.set.SCALE] ?? 1, hz = midi(s.key) * foot, seconds = 4.2 / hz, h = Math.min(5e-7, seconds / 60000), n = Math.max(1, Math.ceil(seconds / h / 4000));
    const r = oscillator(volts(s.key), seconds, ['C2.2', 'C1.2', 'R75.1', ...(probe ? [probe] : [])], { h, warm: Math.min(0.05, seconds), ...set(s), at: { ...s.at, 'EG1/EXT': 0, 'MG/T.EXT': 0 }, sources: { WHITE: step(noise(2e-5, 2.5)) } }), t = r.traces, got = swing(t[0]) > 1 ? hertz(t[1], h) : 0, lead = got ? Math.min(1.2 / got, seconds / 2) : 0;
    const cut = y => pick(y, h, lead, n);
    return { lines: [line('On C2’s lower end', 'V', cut(t[0]), h * n), line('The saw, behind C1', 'V', cut(t[1]), h * n), line('To the mixer', 'V', cut(t[2]), h * n, { main: true }), ...(probe ? [line('', 'V', cut(t[3]), h * n)] : [])], reads: got ? `${got.toFixed(1)} Hz` : 'It doesn’t run.', trouble: r.missed };
  },
  ring(s, probe) {
    const hz = 130.81, other = hz * 2 ** (s.apart / 12), seconds = 4 / hz, h = 1e-6, r = run(netlist([c.ring], { 'SAW 2': fall(other), 'PULSE 1': square(hz), EXT: 0 }, set(s)), { seconds, h, probes: ['PULSE 1', 'SAW 2', 'MIXED', ...(probe ? [probe] : [])] }), t = r.traces, cut = y => thin(y, 10);
    return { lines: [line('Pulse of the first oscillator', 'V', cut(t[0]), 10 * h), line('Saw of the second', 'V', cut(t[1]), 10 * h), line('Out of the mixer', 'V', cut(t[2]), 10 * h, { main: true }), ...(probe ? [line('', 'V', cut(t[3]), 10 * h)] : [])], reads: `131 Hz and ${other.toFixed(0)} Hz.`, trouble: r.missed };
  },
  high: (s, probe) => filters(s, probe, ['high', 'low'], 'HP OUT', 'Out: to the low-pass'),
  low: (s, probe) => filters(s, probe, ['high', 'low'], 'LP OUT', 'Out: to the amplifier'),
  lateHigh: (s, probe) => filters(s, probe, ['lateHigh'], 'HP OUT', 'Out: to the low-pass'),
  lateLow: (s, probe) => filters(s, probe, ['lateHigh', 'lateLow'], 'LP OUT', 'Out: to the amplifier'),
  amplifier(s, probe) {
    const h = 1 / 96000, EG2 = envelope(t => t > 0.02 && t < 0.15, 0.03, 0.06), r = run(netlist([c.amplifier], { 'LP OUT': fall(220, 0.25), 'EG2 VCA': step(EG2), GAIN: 0 }, set(s)), { seconds: 0.35, h, probes: ['EG2 VCA', 'Q19.2', 'OUT', ...(probe ? [probe] : [])] }), t = r.traces;
    return { lines: [line('Envelope 2', 'V', thin(t[0], 8), 8 * h), line('Q19’s base', 'V', thin(t[1], 8), 8 * h), line('SIGNAL OUT', 'V', t[2], h, { main: true, dense: true }), ...(probe ? [line('', 'V', t[3], h, { dense: true })] : [])], reads: 'A saw at 220 Hz, as loud as the low-pass gives it.', trouble: r.missed };
  },
  generator(s, probe) {
    const x = s.at.FREQUENCY, seconds = 3 / (20.4 * (1e4 * x + 58) / 10058), h = seconds / 30000, r = run(netlist([c.generator], {}, set(s)), { seconds: seconds * 1.3, h, probes: ['MG', 'MG RECT', ...(probe ? [probe] : [])], charge: { C22: 0.5 } }), t = r.traces, cut = y => pick(y, h, seconds * 0.3, 10), hz = swing(t[0].slice(9000)) > 0.5 ? hertz(t[0], h) : 0;
    return { lines: [line('Triangle', 'V', cut(t[0]), 10 * h, { main: true }), line('Rectangle', 'V', cut(t[1]), 10 * h), ...(probe ? [line('', 'V', cut(t[2]), 10 * h)] : [])], reads: hz ? `${hz.toPrecision(3)} Hz` : 'Slower than this picture is long, or stopped.', trouble: r.missed };
  },
  hold(s, probe) {
    const h = 5e-5, IN = s.held === 'steps' ? noise(0.004, 2.5) : t => 2.5 * Math.sin(2 * Math.PI * 0.7 * t), r = run(netlist([c.hold], { 'SH IN': step(IN), CLOCK: edged(t => (t * 8) % 1 < 0.12 ? 4.9 : 0) }, set(s)), { seconds: 1.2, h, probes: ['SH IN', 'CLOCK', 'SH OUT', ...(probe ? [probe] : [])] }), t = r.traces;
    return { lines: [line('IN', 'V', t[0], h), line('CLOCK', 'V', t[1], h), line('OUT', 'V', t[2], h, { main: true }), ...(probe ? [line('', 'V', t[3], h)] : [])], reads: 'Eight clocks a second.', trouble: r.missed };
  },
  follower(s, probe) {
    const h = 1e-5, r = run(netlist([c.follower], { 'EXT IN': step(pluck) }, set(s)), { seconds: 0.9, h, probes: ['AMP OUT', 'ENV', 'TRIG', ...(probe ? [probe] : [])] }), t = r.traces, k = 20;
    return { lines: [line('AMP OUT', 'V', thin(t[0], 5), 5 * h, { dense: true }), line('ENV OUT', 'V', thin(t[1], k), k * h, { main: true }), line('TRIG OUT: 0 V is on', 'V', thin(t[2], k), k * h), ...(probe ? [line('', 'V', thin(t[3], 5), 5 * h, { dense: true })] : [])], reads: 'Two plucked notes of 50 and 30 mV, made up by us.', trouble: r.missed };
  },
  tracker(s, probe) {
    const hz = s.play, h = 5e-7, seconds = 0.07, n = 40, r = run(netlist([c.tracker], { TRACK: step(t => t <= 0 ? 0 : 3 * Math.sin(2 * Math.PI * hz * t)) }, set(s)), { seconds, h, probes: ['TRACK', 'eR37.2', 'F-V', ...(probe ? [probe] : [])] }), t = r.traces, end = t[2].slice(-Math.round(4 / hz / h)), mean = end.reduce((a, v) => a + v, 0) / end.length;
    return { lines: [line('In, from the band filter', 'V', thin(t[0], n), n * h), line('The pulses, all of one length', 'V', thin(t[1], n), n * h), line('CV OUT', 'V', thin(t[2], n), n * h, { main: true }), ...(probe ? [line('', 'V', thin(t[3], n), n * h)] : [])], reads: `${hz} Hz gives ${mean.toFixed(2)} V; the key for that note, ${(hz * 8.386 / 1046.5).toFixed(2)} V. It still wavers by ${Math.round(1200 * Math.log2((mean + swing(end) / 2) / Math.max(0.01, mean - swing(end) / 2)))} cents.`, trouble: r.missed };
  },
  /** The pattern as sound: the oscillators' waves are made up at the heights calculated; the mixer, the filters and the amplifier are calculated part by part. */
  listen(s) {
    const steps = s.pattern, h = 1 / 192000, lead = 0.05, beat = 60 / 118 / 2, total = steps.length * beat, late = s.filter === 'late', at = t => Math.min(steps.length - 1, Math.max(0, Math.floor((t - lead) / beat + 1e-9)));
    let note = steps.find(x => x.on)?.note; if (note === undefined) return { sound: new Float32Array(Math.round(total * 48000)), rate: 48000, trouble: 0 };
    const on = t => t >= lead && steps[at(t)].on && (t - lead) / beat - at(t) < 0.6, EG2 = contour(on), chance = noise(beat / 2, 2.5); let slow = 0, was = -1, p1 = 0, p2 = 0.3, w1 = 0, w2 = 0, env = 0, held = 0;
    const go = t => { if (t === was) return; const dt = Math.max(0, t - Math.max(0, was)); was = t; if (t >= lead && steps[at(t)].on) note = steps[at(t)].note; const hz = midi(note - 12); p1 = (p1 + dt * hz) % 1; p2 = (p2 + dt * hz * 1.004) % 1; w1 = SAW * (1 - 2 * p1); w2 = SAW * (1 - 2 * p2); env = EG2(t, dt); held = chance(Math.max(0, t - lead)); slow = 2.6 * (4 * Math.abs(((t - lead) / total + 1) % 1 - 0.5) - 1); }   // the modulation generator, once in the whole pattern
    , from = f => step(t => { go(t); return f(); });
    // the first oscillator comes in through R4, its level's track and R75: the same as a share of it behind one resistance
    const a = audio(s.at['VCO 1 LEVEL']), { R4 = 1e5, VR13 = 1e5, R75 = 1e5 } = s.values, low = a * VR13, share = low / (R4 + VR13), behind = R75 + low * (1 - share);
    const loop = s.cable === 'loop', src = { ONE: from(() => w1 * share), 'SAW 2': from(() => w2), 'PULSE 1': 0, 'EG2 VCA': from(() => env), EG2: from(() => env - HELD), TOTAL: from(() => s.cable === 'hold' ? held : slow), ...(loop ? {} : { EXT: 0 }) };
    const r = through(['ring', late ? 'lateHigh' : 'high', late ? 'lateLow' : 'low', 'amplifier'], src, lead + total, ['OUT'], { h, every: 4, ...set(s), values: late ? { ...LATE, ...s.values, ...LATE_NOT } : s.values, at: { ...KNOBS, ...s.at }, set: { ...s.set, 'WAVE 2': 'saw' }, extra: [{ id: 'first oscillator', t: 'R', n: ['ONE', 'MIX'], v: behind }, ...(late ? LATE_TOO : []), ...(loop ? [{ id: 'cable', t: 'R', n: ['OUT', 'EXT'], v: 1 }] : [])] });
    return { sound: r.traces[0].slice(Math.round(lead * 48000)), rate: 48000, trouble: r.missed };
  },
};
