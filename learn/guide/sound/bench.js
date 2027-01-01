// What the lessons on sound calculate: harmonics and the waves that they add up to. The page and its numbers use the same.
export const BASE = 110;
export const COUNT = 16;
export const FLOOR = -48;
const odd = k => k % 2;
/** How strong each harmonic of a wave is, the first being 1; a triangle's alternate in sign. */
export const SHAPES = { sine: k => +(k === 1), saw: k => 1 / k, square: k => odd(k) / k, triangle: k => odd(k) * (k % 4 === 1 ? 1 : -1) / k ** 2 };
export const shape = name => Array.from({ length: COUNT }, (_, i) => SHAPES[name](i + 1));
/** Where harmonic k is when all are pushed out of line: from 0, in tune, upwards. */
export const place = (k, push) => BASE * k ** (1 + push);
export const decibels = x => 20 * Math.log10(Math.max(1e-9, Math.abs(x)));
/** The sum of the harmonics over `seconds`. */
export const wave = (amps, push, seconds, n) => { const y = new Float32Array(n); amps.forEach((a, i) => { if (a) { const w = 2 * Math.PI * place(i + 1, push) * seconds / n; for (let j = 0; j < n; j++) y[j] += a * Math.sin(w * j); } }); return y; };
/** Are these a square's harmonics, near enough for the ear? Gives how many of the even ones still sound, and how many odd ones have moved. */
export const square = amps => !(amps[0] > 0) ? { even: 8, odd: 8 } : ({ even: amps.filter((a, i) => i % 2 && decibels(a / amps[0]) > -40).length, odd: amps.filter((a, i) => !(i % 2) && Math.abs(decibels(a / amps[0] * (i + 1))) > 2).length });
/** White noise that is the same each time. */
export const hiss = n => { let s = 1; return Float32Array.from({ length: n }, () => (s = s * 48271 % 2147483647) / 1073741824 - 1); };
/** The strength of a signal around each frequency given, in decibels below the strongest. */
export const strengths = (y, rate, hz) => { const p = hz.map(f => { let a = 0, b = 0; const w = 2 * Math.PI * f / rate; for (let i = 0; i < y.length; i++) { a += y[i] * Math.cos(w * i); b += y[i] * Math.sin(w * i); } return Math.hypot(a, b); }), top = Math.max(...p); return p.map(decibels).map(d => d - decibels(top)); };

/* ---- lesson 3: a synthesizer in four boxes ---- */
/** How far the envelope has come, 0 to 1, at any time since the key went down. `gated`: it waits at the top until the key comes up; otherwise it falls at once. `fall` is the time until a twentieth is left. */
export class Envelope {
  constructor(rise, fall, gated) { Object.assign(this, { rise, fall, gated }); this.log = [{ t: -1e9, from: 0, up: false }]; }
  at(t) {
    let i = this.log.length - 1; while (i && this.log[i].t > t) i--; const { t: t0, from, up } = this.log[i], tau = this.fall / 3; if (!up) return from * Math.exp(-(t - t0) / tau);
    const v = from + (t - t0) / this.rise; if (v < 1) return v; return this.gated ? 1 : Math.exp(-(t - t0 - (1 - from) * this.rise) / tau);
  }
  rising(t) { const l = this.log.at(-1); return l.up && t < l.t + (1 - l.from) * this.rise; }
  /** A key down or up at `t`, and the same on an AudioParam. `was`: the envelope before, where this one goes on. */
  down(t, param, was = this) {
    const from = was.at(t), mid = was.rising(t); this.log = [{ t: -1e9, from: 0, up: false }, { t, from, up: true }]; if (!param) return this;
    param.cancelScheduledValues(t); mid ? param.linearRampToValueAtTime(from, t) : param.setValueAtTime(from, t); const top = t + (1 - from) * this.rise; param.linearRampToValueAtTime(1, top); if (!this.gated) param.setTargetAtTime(0, top, this.fall / 3); return this;
  }
  up(t, param) {
    if (!this.gated) return this; const from = this.at(t), mid = this.rising(t); this.log.push({ t, from, up: false }); if (!param) return this;
    param.cancelScheduledValues(t); mid ? param.linearRampToValueAtTime(from, t) : param.setValueAtTime(from, t); param.setTargetAtTime(0, t, this.fall / 3); return this;
  }
}
/** The filter is two low-passes, each of two stages: their sharpness in the decibels that a BiquadFilterNode takes. Together they are flat up to the cutoff. */
export const SHARP = [0.5412, 1.3066].map(q => 20 * Math.log10(q));
/** What the filter makes of a pure tone: [real, imaginary], as the browser's own filters calculate it. */
export const filtered = (hz, cut, rate = 48000) => SHARP.reduce(([x, y], q) => {
  if (cut >= rate / 2) return [x, y]; const w = 2 * Math.PI * cut / rate, a = Math.sin(w) / 2 / 10 ** (q / 20), c = Math.cos(w), p = 2 * Math.PI * hz / rate, z = (b0, b1, b2) => [b0 + b1 * Math.cos(p) + b2 * Math.cos(2 * p), -b1 * Math.sin(p) - b2 * Math.sin(2 * p)], [n, m] = z((1 - c) / 2, 1 - c, (1 - c) / 2), [d, e] = z(1 + a, -2 * c, 1 - a), s = d * d + e * e, u = (n * d + m * e) / s, v = (m * d - n * e) / s; return [x * u - y * v, x * v + y * u];
}, [1, 0]);
export const sawing = k => 2 / Math.PI / k;
/** The harmonics after each box at one moment: `e` is where the envelope stands. knobs: {hz, cut, opens (octaves), without: a Set of boxes that a wire has replaced} */
export const boxes = ({ hz, cut, opens, without }, e, count = 40) => {
  const tone = Array.from({ length: count }, (_, i) => without.has('tone') || (i + 1) * hz > 16000 ? [0, 0] : [sawing(i + 1), 0]), now = cut * 2 ** (opens * e), after = without.has('filter') ? tone : tone.map(([a], i) => a ? filtered((i + 1) * hz, now).map(v => a * v) : [0, 0]), loud = without.has('loudness') ? 1 : e;
  return { tone, filter: after, loudness: after.map(([a, b]) => [a * loud, b * loud]) };
};
/** What is still missing for a plucked bass, or nothing: judged by what a trigger would do with these knobs. */
export function pluck({ hz, cut, opens, rise, fall, without }) {
  if (without.size) return 'All four boxes, please.'; const e = new Envelope(rise, fall, false).down(0), bright = t => cut * 2 ** (opens * e.at(t)) / hz;
  if (hz > 135) return 'A bass is lower: the keys at the left.'; if (rise > .04) return 'A pluck starts at once: a shorter rise.'; if (e.at(.08) < .15) return 'Only a click is left: a longer fall.'; if (e.at(1.2) > .1) return 'It hangs on: a shorter fall.';
  if (bright(.6) > 8) return 'Its harmonics stay too long: a lower cutoff, or a shorter fall.'; if (bright(rise) < 8) return 'It has no bite: let the envelope open the filter.'; if (bright(rise) < 2 * bright(.6)) return 'The filter hardly moves: let the envelope open it further.'; return '';
}
