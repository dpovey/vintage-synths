// What learn/checks/against_ngspice.mjs compares for this article: [what, value, unit, how large it may be].
import { column, oscillator, highpass, bank, slew, envelope, modulator, follower, clock, wheel, sine, corners, step, hertz, ends, swing, stepFor } from './bench.js';
/** A rising saw without corners that either simulator could miss, and the same for ngspice. */
const saw = (hz, v) => step(t => { const p = (t * hz) % 1, r = 2e-5 * hz; return p < 1 - r ? -v + 2 * v * p / (1 - r) : v - 2 * v * (p - 1 + r) / r; }, `PULSE(${-v} ${v} 0 ${1 / hz - 2e-5} 2e-5 1e-9 ${1 / hz})`);
export const jobs = ({ ngspice: simulator, at, apart }) => {
  /** ngspice can stop on its way and still say that all went well: its last time has to be the one asked for. */
  const ngspice = async (name, parts, o) => { const w = await simulator(name, parts, o), end = w.at(-1)?.[0] ?? 0; if (!(end > o.seconds * 0.9999)) throw Error(`${name}: ngspice stopped at ${end} s of ${o.seconds}`); return w; };
  /** The same circuit in both, from rest: what differs at each probe, in decibels below the sound. */
  const same = async (name, go, seconds, probes, words, { h = 1 / 384000, step = 2e-6, from = 0.02, limit = -40 } = {}) => {
    const r = go(seconds, probes, h), w = await ngspice(name, r.parts, { seconds, h: step, probes }); return probes.map((p, k) => [`${words}: what differs at ${p}, below the sound`, apart(r.traces[k], h, w, k + 1, from), 'dB', limit]);
  };
  const again = (w, seconds, h, k) => new Float32Array(Math.floor(seconds / h)).map((_, i) => at(w, (i + 1) * h, k)), cents = (a, b, h) => 1200 * Math.log2(hertz(a, h) / hertz(b, h));
  /** Circuits that go round by themselves: their pace and their two ends. A tip that lasts less than a step is there in one run and not in the next, so `tips` leaves out what the voltage is
      below, and above, for that share of the time. */
  const round = (name, go, seconds, h, probe, words, { step = 1e-6, from = 0.3, pace = 15, off = 80, uic, tips = 0 } = {}) => async () => {
    const ends = y => { const s = Float32Array.from(y).sort(), k = Math.round(s.length * tips); return [s[k], s.at(-1 - k)]; };
    const r = go(seconds, [probe], h), w = await ngspice(name, r.parts, { seconds, h: step, probes: [probe], uic }), cut = y => y.slice(Math.floor(y.length * from)), a = cut(r.traces[0]), b = cut(again(w, seconds, h, 1)); if (!hertz(b, h)) throw Error(`${name}: it stands still in ngspice`);
    return [[`${words}: its pace`, cents(a, b, h), 'cents', pace], ['its lowest voltage', 1e3 * (ends(a)[0] - ends(b)[0]), 'mV', off], ['its highest', 1e3 * (ends(a)[1] - ends(b)[1]), 'mV', off]];
  };
  const KEY = corners([[0, 0], [2e-3, 0], [2.1e-3, 2]]), zero = { DELAY: 0, ATTACK: 0, ON: 0, DECAY: 0 };
  return {
    column: () => same('column', (s, p, h) => column({ KEYS: sine(50, 0.5), SLOW: sine(120, 0.3) }, s, p, { h }), 0.06, ['CV'], 'an oscillator’s column'),
    ramp: round('ramp', (s, p, h) => oscillator(s, p, { h }), 0.025, stepFor(320), 'RAMP', 'the ramp', { tips: 0.005 }),
    pulled: round('pulled', (s, p, h) => oscillator(s, p, { h, sync: sine(331.3, 1) }), 0.12, 4e-7, 'RAMP', 'the ramp in step with 331.3 Hz', { from: 0.6, tips: 0.005 }),   // the ramp's lowest tip lasts 0.1 µs
    highpass: () => same('highpass', (s, p, h) => highpass({ SOUND: saw(110, 0.5) }, s, p, { h, at: { 'FILTER FREQUENCY': 0.6, RESPONSE: 0.45 } }), 0.06, ['hT5.3', 'OUT'], 'the high-pass filter with a sawtooth at 110 Hz'),
    sings: round('sings', (s, p, h) => highpass({ SOUND: corners([[0, 0], [1e-3, 0], [1.1e-3, 0.3], [2e-3, 0.3], [2.1e-3, 0]]) }, s, p, { h, at: { 'FILTER FREQUENCY': 0.6, RESPONSE: 1 } }), 0.15, 1 / 384000, 'OUT', 'the high-pass filter as it sings', { step: 2e-6, from: 0.5, pace: 5, off: 200 }),
    bank: () => same('bank', (s, p, h) => bank(saw(110, 0.5), s, p, { h }), 0.06, ['OUT'], 'two bands of the octave bank'),
    slew: () => same('slew', (s, p, h) => slew(corners([[0, 0], [5e-3, 0], [5.1e-3, 1], [0.05, 1], [0.0501, -1]]), s, p, { h }), 0.1, ['OUT'], 'the slew limiter', { h: 1e-5, step: 2e-6, from: 1e-3 }),
    async envelope() {
      const seconds = 0.05, h = 2e-6, probes = ['TRAP I', 'TRAP II'], r = envelope(seconds, probes, { h, mode: 'free', at: zero }), w = await ngspice('envelope', r.parts, { seconds, h: 1e-6, probes }), cut = y => y.slice(5000);
      return probes.flatMap((p, k) => { const a = cut(r.traces[k]), b = cut(again(w, seconds, h, k + 1)); return [[`${p} in FREE RUN: its pace`, cents(a, b, h), 'cents', 20], ['its lowest voltage', 1e3 * (ends(a)[0] - ends(b)[0]), 'mV', 80], ['its highest', 1e3 * (ends(a)[1] - ends(b)[1]), 'mV', 80]]; });
    },
    single: () => same('single', (s, p, h) => envelope(s, p, { h, mode: 'single', at: { ...zero, DECAY: 0.1 }, sources: { KEY } }), 0.02, ['TRAP I'], 'one press in SINGLE CYCLE', { h: 2e-6, step: 1e-6, from: 1e-3, limit: -30 }),
    modulator: () => same('modulator', (s, p, h) => modulator({ SOUND: sine(440, 0.5) }, s, p, { h, pins: { 'COL L': 0.5 } }), 0.1, ['OUT'], 'the amplifier behind a LEVEL knob', { from: 0.06 }),
    follower: () => same('follower', (s, p, h) => follower(sine(440, 0.5), s, p, { h }), 0.15, ['OUT'], 'the envelope follower', { h: 1 / 192000, from: 1e-3 }),
    clock: round('clock', (s, p, h) => clock(s, p, { h }), 0.35, 1e-5, 'wC4.1', 'the clock of the random voltages', { step: 2e-6, uic: true }),   // at rest its unijunction transistor could stay half open for good
    wheel: round('wheel', (s, p, h) => wheel(s, p, { h, sources: { NOISE: sine(20000, 1), HOLD: 6.3 } }), 6e-3, 2e-7, 'OUT', 'the wheel while it turns', { step: 1e-7 }),
  };
};
