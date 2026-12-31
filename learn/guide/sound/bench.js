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
