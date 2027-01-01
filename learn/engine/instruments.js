// The bench's instruments, drawn on canvases: an oscilloscope, a spectrum over a keyboard, and how notes and values are written.
const NAMES = ['C', 'C♯', 'D', 'E♭', 'E', 'F', 'F♯', 'G', 'A♭', 'A', 'B♭', 'B'];
/** The nearest key to a frequency: its name, its number (A above middle C is 69) and how many cents beside it. */
export const note = hz => { const n = 69 + 12 * Math.log2(hz / 440), k = Math.round(n); return { name: `${NAMES[((k % 12) + 12) % 12]}${Math.floor(k / 12) - 1}`, cents: Math.round((n - k) * 100), key: k }; };
export const hertz = key => 440 * 2 ** ((key - 69) / 12);
export const black = key => [1, 3, 6, 8, 10].includes(((key % 12) + 12) % 12);
/** 1, 2 or 5 times a power of ten, at least x. */
export const nice = x => { const p = 10 ** Math.floor(Math.log10(x)), m = x / p; return (m <= 1.0001 ? 1 : m <= 2.0001 ? 2 : m <= 5.0001 ? 5 : 10) * p; };
/** 4700 as 4.7 k… */
export const eng = (x, unit) => { if (!x) return `0 ${unit}`; const a = Math.abs(x); for (const [k, n] of [[1e6, 'M'], [1e3, 'k'], [1, ''], [1e-3, 'm'], [1e-6, 'µ'], [1e-9, 'n'], [1e-12, 'p']]) if (a >= k * 0.9995 || k === 1e-12) return `${+(x / k).toPrecision(3)} ${n}${unit}`.replace('-', '−'); };
export const tune = hz => { const n = note(hz); return n.cents ? `${n.name}, ${Math.abs(n.cents)} cents ${n.cents < 0 ? 'flat' : 'sharp'}` : n.name; };
export const volts = v => `${(Math.abs(v) < .005 ? 0 : v).toFixed(2).replace('-', '−')} V`;
/** Colours each wire by its volts, from grey at 0 to amber at `top`. */
export const heat = (d, top, at) => { for (const w of d.svg.querySelectorAll('.wire')) { const p = w.querySelector('path:not(.grip)'); p.style.stroke = `color-mix(in srgb, var(--hot) ${Math.round(100 * Math.max(0, Math.min(1, at(w.dataset.net) / top)))}%, var(--ghost))`; p.style.strokeWidth = 2.2; } };
export const say = hz => `${hz < 1000 ? hz.toFixed(1) : Math.round(hz).toLocaleString('en')} Hz`;

/** Makes a canvas as sharp as the screen and gives its pen and size. */
export function pen(c) {
  const r = c.getBoundingClientRect(), k = devicePixelRatio || 1, W = Math.round(r.width * k), H = Math.round(r.height * k); if (c.width !== W || c.height !== H) { c.width = W; c.height = H; }
  const g = c.getContext('2d'); g.setTransform(k, 0, 0, k, 0, 0); g.clearRect(0, 0, r.width, r.height); g.font = '400 13px Jost, Futura, sans-serif'; g.lineJoin = 'round'; g.textAlign = 'left'; return [g, r.width, r.height];
}
let seen; /** The page's colours, read once for each theme. */
export const colours = again => { if (!seen || again) { const css = getComputedStyle(document.documentElement), is = n => css.getPropertyValue(n).trim(); seen = { line: is('--line'), quiet: is('--quiet'), hot: is('--trace'), cool: is('--cool'), ink: is('--ink'), paper: is('--paper'), ghost: is('--ghost'), raised: is('--raised'), soft: is('--hot-soft') }; } return seen; };
/** Words that stay readable over a trace. */
export function word(g, t, x, y, colour, align = 'left') { const c = colours(); g.textAlign = align; g.lineWidth = 4; g.strokeStyle = c.paper; g.strokeText(t, x, y); g.fillStyle = colour; g.fillText(t, x, y); }

/** An oscilloscope with ten divisions of `div` seconds. lanes: [{name, traces: [{y, h, from, colour, wide}], lo, hi, marks: [[volts, words, below]], share}]; each trace starts `from` steps into y. `upright`: moments to mark, [seconds, words]. */
export function scope(canvas, { lanes, div, upright = [], words = `${eng(div, 's')} a division` }) {
  const [g, w, h] = pen(canvas), c = colours(), x0 = 8, x1 = w - 8, foot = h - 22, all = lanes.reduce((a, l) => a + (l.share ?? 1), 0); let top = 8;
  g.strokeStyle = c.line; g.globalAlpha = .55; g.lineWidth = 1; g.beginPath(); for (let i = 0; i <= 10; i++) { const x = Math.round(x0 + (x1 - x0) * i / 10) + .5; g.moveTo(x, 8); g.lineTo(x, foot); } g.stroke(); g.globalAlpha = 1;
  const X = t => x0 + (x1 - x0) * t / div / 10;
  for (const l of lanes) {
    const tall = (foot - 8) * (l.share ?? 1) / all, a = top + 20, b = top + tall - 6, Y = v => b - (b - a) * (v - l.lo) / (l.hi - l.lo); l.Y = Y;
    g.setLineDash([5, 4]); g.strokeStyle = c.quiet; g.lineWidth = 1; g.beginPath(); for (const [v] of l.marks ?? []) { g.moveTo(x0, Y(v)); g.lineTo(x1, Y(v)); } g.stroke(); g.setLineDash([]);
    g.save(); g.beginPath(); g.rect(x0, top, x1 - x0, tall); g.clip();
    for (const t of l.traces) {
      if (!t.y.length) continue; g.strokeStyle = t.colour ?? c.hot; g.lineWidth = t.wide ?? 2.2; g.beginPath(); const from = t.from ?? 0, step = (x1 - x0) * t.h / div / 10, first = Math.max(0, Math.floor(from)), last = Math.min(t.y.length - 1, Math.ceil(from + (x1 - x0) / step));
      if (step > 0.5) for (let i = first; i <= last; i++) g[i === first ? 'moveTo' : 'lineTo'](x0 + (i - from) * step, Y(t.y[i]));
      else { let px = -1, lo = 0, hi = 0; for (let i = first; i <= last; i++) { const x = Math.floor((i - from) * step), v = t.y[i]; if (x !== px) { if (px >= 0) { g.lineTo(x0 + px, Y(lo)); g.lineTo(x0 + px, Y(hi)); } px = x; lo = hi = v; } else { if (v < lo) lo = v; if (v > hi) hi = v; } } }
      g.stroke();
    }
    g.restore(); for (const [v, t, below] of l.marks ?? []) if (t) word(g, t, x1 - 4, Y(v) + (below ? 14 : -5), c.quiet, 'right');
    let x = x0 + 4; for (const [t, colour] of l.names ?? [[l.name, l.traces[0]?.colour ?? c.hot]]) { word(g, t, x, top + 13, colour); x += g.measureText(t).width + 14; } top += tall;
  }
  for (const [t, words] of upright) { const x = X(t); if (x < x0 || x > x1) continue; g.setLineDash([2, 3]); g.strokeStyle = c.ink; g.lineWidth = 1.2; g.beginPath(); g.moveTo(x, 26); g.lineTo(x, foot); g.stroke(); g.setLineDash([]); if (x < x1 - 60) word(g, words, x + 5, 22, c.ink); else word(g, words, x - 5, 22, c.ink, 'right'); }
  word(g, words, x1 - 4, h - 5, c.quiet, 'right');
}

/** Bars over a keyboard, from `lo` to `hi` hertz. bars: [{hz, db, name, colour, hollow}], `floor`: the decibels at the foot. Gives the function from hertz to x, and the bars' top and foot. */
export function spectrum(canvas, { bars, lo = 20, hi = 20000, floor = -48, fill, wide = 3, empty, every }) {
  const [g, w, h] = pen(canvas), c = colours(), a = Math.log2(lo), b = Math.log2(hi), X = f => 8 + (w - 16) * (Math.log2(f) - a) / (b - a), base = h - 36, key = (w - 16) / (b - a) / 12, tall = base - 26;
  g.fillStyle = c.line; const from = Math.ceil(12 * Math.log2(lo / 440) + 69), to = Math.floor(12 * Math.log2(hi / 440) + 69); for (let n = from; n <= to; n++) if (black(n)) g.fillRect(X(hertz(n)) - key / 2, base + 2, key, 10);
  g.strokeStyle = c.quiet; g.lineWidth = 1; g.strokeRect(8.5, base + 1.5, w - 17, 16); let last = -99; for (let n = Math.ceil(from / 12) * 12; n <= to; n += 12) { const x = X(hertz(n)); if (x - last < 30 || x < 16 || x > w - 16) continue; last = x; word(g, `C${n / 12 - 1}`, x, h - 4, c.quiet, 'center'); }
  if (fill) { g.fillStyle = c.cool; g.globalAlpha = .75; g.beginPath(); g.moveTo(8, base); fill.forEach(([f, db]) => g.lineTo(X(f), base - Math.max(0, 1 - db / floor) * tall)); g.lineTo(X(fill.at(-1)[0]), base); g.fill(); g.globalAlpha = 1; }
  let free = -99; for (const q of bars ?? []) { const top = base - Math.max(0, 1 - q.db / floor) * tall, x = X(q.hz); if (q.hz > hi) continue; g.fillStyle = q.colour ?? c.cool; g.fillRect(x - wide / 2, top, wide, base - top); if (q.name) { const half = g.measureText(q.name).width / 2; if (x - half > free && x + half < w - 2) { word(g, q.name, x, top - 6, q.colour ?? c.ink, 'center'); free = x + half + 5; } } }
  if (empty) word(g, empty, 12, base - 14, c.quiet); return { X, base, tall, floor };
}
/** What probes have read, the latest 16,000 values or more of each. `cut`: how many have been let go. */
export const tape = n => { let ys = Array.from({ length: n }, () => []); return { get ys() { return ys; }, get length() { return ys[0].length; }, cut: 0, add(feed) { for (let i = 0; i < feed.length; i++) ys[i % n].push(feed[i]); if (ys[0].length > 24000) { const d = ys[0].length - 16000; ys = ys.map(y => y.slice(d)); this.cut += d; } }, last: k => ys[k].at(-1) ?? 0 }; };
