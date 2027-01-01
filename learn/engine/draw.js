// Draws a sheet as SVG. One grid unit is G pixels.
import { pins } from './sheet.js';
import { ohms } from './solver.js';
const G = 13;

const near = (x, unit) => `${+x.toPrecision(3)} ${unit}`;
/** A part's value as the drawing writes it; `values` has the reader's. */
export function shown(p, values = {}) {
  const v = values[p.id] ?? (p.trim && p.t === 'R' ? ohms(p) : p.v); if (!v || 'QJUDW'.includes(p.t)) return '';
  if (p.t === 'C') return v >= 0.99e-8 ? near(v * 1e6, 'µF') : v >= 0.99e-9 ? near(v * 1e9, 'nF') : near(v * 1e12, 'pF');
  return v >= 0.999e6 ? near(v / 1e6, 'MΩ') : v >= 999 ? near(v / 1e3, 'kΩ') : near(v, 'Ω');
}
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;');
export const called = p => p.name ?? p.id.replace(/([A-Z]\d+)[ab]$/, '$1');

const signs = p => p.up ? '<path d="M-21-13H-14M-21 13H-14M-17.5-9.5V-16.5"/>' : '<path d="M-21-13H-14M-21 13H-14M-17.5 9.5V16.5"/>';   // + and −
function symbol(p, on) {
  const L = (...a) => `<path d="${a.join('')}"/>`, dot = (x, y, c = 'fill') => `<path class="${c}" d="M${x} ${y}"/>`;
  const zig = 'M0-26V-15L5-12.5-5-7.5 5-2.5-5 2.5 5 7.5-5 12.5 0 15V26', turn = s => `<g transform="rotate(-90)">${s}</g>`;
  const tri = (x, y, a) => `<path class="fill" transform="translate(${x} ${y}) rotate(${a})" d="M0 0L-9-4V4z"/>`;
  let s;
  if (p.t === 'R') s = L(zig) + (p.at !== undefined ? L('M-10 9L9-9') + tri(10, -10, -45) : '');
  if (p.t === 'P') s = L(zig) + L('M26 0H14') + tri(6, 0, 180);
  if (p.t === 'C') s = L('M0-26V-3.5M0 26V3.5') + `<path class="thick" d="M-9-3.5H9M-9 3.5H9"/>`;
  if (p.t === 'D') s = L('M0-26V-6M0 26V6') + `<path class="fill" d="M-7-6H7L0 6z"/>` + `<path class="thick" d="M-7 6H7"/>`;
  if (p.t === 'Q') { const e = !!p.pnp !== !!p.flip ? -1 : 1; s = L('M-26 0H-7') + `<path class="thick" d="M-7-13V13"/>` + L(`M-7 ${-5 * e}L13 ${-16 * e}V${-26 * e}M-7 ${5 * e}L13 ${16 * e}V${26 * e}`) + (p.pnp ? tri(-4, 6.6 * e, 151 * -e) : tri(9, 13.8 * e, 29 * e)); }
  if (p.t === 'J') s = L('M-26 0H-7') + `<path class="thick" d="M-7-13V13"/>` + L('M-7-8H13V-26M-7 8H13V26') + (p.pch ? tri(-20, 0, 180) : tri(-8, 0, 0));
  if (p.t === 'U') s = L('M-26 0H-20L-7 6') + tri(-7, 6, 25) + `<path class="thick" d="M-7-13V13"/>` + L('M-7-8H13V-26M-7 8H13V26');
  if (p.t === 'A' || p.t === 'G') {
    s = `<path class="body" d="M-26-26V26L26 0z"/>` + L('M-39-13H-26M-39 13H-26M26 0H39') + (p.t === 'G' ? L('M0-26V-13') + (p.signs ? signs({ up: !p.up }) : '') : signs(p));
  }
  if (p.t === 'K') s = `<path class="body" d="M-26-26V26L26 0z"/>` + L('M-39-13H-26M-39 13H-26M26 0H39') + signs(p) + '<path d="M0-5V5M0-5H5M0 5H-5"/>';
  if (p.t === 'N' && p.xor) s = `<path class="body" d="M-20-20H-10Q14-20 26 0Q14 20-10 20H-20Q-10 0-20-20z"/>` + L('M-26-20Q-16 0-26 20M-39-13H-23M-39 13H-23M26 0H39');
  else if (p.t === 'N') s = `<path class="body" d="M-20-20H0A20 20 0 0 1 0 20H-20z"/>` + L('M-39-13H-20M-39 13H-20M26 0H39') + '<circle class="body" cx="23" cy="0" r="3"/>';
  if (p.t === 'I' && p.up === p.down) s = `<path class="body" d="M-14-13V13L10 0z"/>` + L('M-26 0H-14M16 0H26') + '<circle class="body" cx="13" cy="0" r="3"/>';
  else if (p.t === 'I') s = `<path class="body" d="M-14-13V13L10 0z"/>` + L('M-26 0H-14M16 0H26') + `<circle class="body" cx="13" cy="0" r="3"/><path d="M-11 4H-5V-4H0"/>`;
  if (p.t === 'L') s = '<rect class="body" x="-52" y="-26" width="104" height="52" rx="4"/>' + L('M-65 0H-52M52 0H65M-26-39V-26M26-39V-26') + [-39, -26, -13, 0, 13, 26].map(x => L(`M${x} -6V6M${x + 4} -6V6M${x + 4} 0H${x + 13}`)).join('');
  if (p.t === 'W') s = L('M0-26V-10M0 26V10') + (on ? L('M0-10V10') : L('M0 10L-9-9')) + '<circle class="fill" cx="0" cy="-10" r="2"/><circle class="fill" cx="0" cy="10" r="2"/>';
  if (p.t === 'B') s = `<path class="body" d="M-14-13V13L14 0z"/>` + L('M-26 0H-14M14 0H26');
  if (p.t === 'S') s = p.turn === 'v' ? `<path class="body" d="M-9-13H9L-9 13H9z"/>` + L('M0-26V-13M0 13V26M-26 0H-5') : `<path class="body" d="M-13-9V9L13-9V9z"/>` + L('M-26 0H-13M13 0H26M0 26V4');
  const flat = p.turn === 'h';
  if (flat) s = turn(s);
  if (p.back) s = `<g transform="rotate(180)">${s}</g>`;
  if (p.mx) s = `<g transform="scale(-1 1)">${s}</g>`;
  return s;
}

/* ---- where the words go: each takes the place that covers least of what is drawn ---- */
const PX = 6.1, LINE = 12;
const box = (x, y, w, h) => [x, y, x + w, y + h];
const cover = (a, b) => Math.max(0, Math.min(a[2], b[2]) - Math.max(a[0], b[0])) * Math.max(0, Math.min(a[3], b[3]) - Math.max(a[1], b[1]));
/** Text of some lines whose middle or edge is at x, y (the first line's foot). */
const text = (lines, x, y, anchor, px = PX) => { const w = Math.max(...lines.map(l => l.length)) * px, x0 = anchor === 'start' ? x : anchor === 'end' ? x - w : x - w / 2; return { lines, x, y, anchor, box: box(x0 - 2, y - 10, w + 4, LINE * lines.length + 2) }; };

function places(p, lines) {
  const n = lines.length, h = LINE * (n - 1), X = p.x * G, Y = p.y * G, at = (x, y, a) => text(lines, X + x, Y + y, a);
  const right = x => [0, -9, 9, -16, 16].map(d => at(x, 4 - h / 2 + d, 'start')), left = x => [0, -9, 9, -16, 16].map(d => at(-x, 4 - h / 2 + d, 'end'));
  const above = y => [0, -12, 12].map(d => at(d, -y - h, 'middle')), below = y => [0, -12, 12].map(d => at(d, y + 9, 'middle'));
  const flat = p.turn === 'h' || p.t === 'S' && p.turn !== 'v';
  if ('AGKN'.includes(p.t)) return [at(4, -20 - h, 'start'), at(4, 28, 'start')];
  if (p.t === 'L') return [at(0, 40, 'middle')];
  if (p.t === 'B' || p.t === 'I' || flat) return p.under ? [...below(13), ...above(13)] : [...above(13), ...below(13)];
  if (p.t === 'P') return p.mx ? [...right(11), ...left(24)] : [...left(11), ...right(24)];
  if ('QJU'.includes(p.t)) return p.mx ? [...left(18), ...right(12)] : [...right(18), ...left(12)];
  return [...right(12), ...left(12)];
}
function lay(s, values) {
  const solid = [], out = [];   // [box, weight]
  for (const l of s.lines) l.forEach((a, i) => { const b = l[i + 1]; if (b) solid.push([box(Math.min(a[0], b[0]) * G - 1, Math.min(a[1], b[1]) * G - 1, Math.abs(a[0] - b[0]) * G + 2, Math.abs(a[1] - b[1]) * G + 2), 9]); });
  for (const p of s.parts) { const flat = p.turn === 'h' || p.t === 'S' && p.turn !== 'v', big = 'AGKN'.includes(p.t), [w, h] = p.t === 'L' ? [52, 26] : big ? [26, 22] : 'QJU'.includes(p.t) ? [13, 20] : flat ? [24, 8] : [8, 24]; solid.push([box(p.x * G - w, p.y * G - h, 2 * w, 2 * h), 3, p]); }
  for (const u of s.supplies) solid.push([box(u.x * G - 8, u.y * G - 4, 16, u.net === 'gnd' ? 18 : 8), 3]);
  for (const b of s.boxes ?? []) solid.push([box(b.x0 * G, b.y0 * G - 3, b.text.length * 8 + 10, 20), 9]);
  const words = [
    ...s.tags.map(t => { const X = t.x * G, Y = t.y * G, a = { l: [-7, 4, 'end'], r: [7, 4, 'start'], u: [0, -8, 'middle'], d: [0, 16, 'middle'] }[t.side]; return { c: 'tag', of: [text([t.text ?? t.tag], X + a[0], Y + a[1], a[2], /^[A-Z ]+$/.test(t.text ?? t.tag) ? 8.6 : PX)] }; }),
    ...s.supplies.filter(u => u.net !== 'gnd').map(u => { const X = u.x * G, Y = u.y * G, l = [`${{ '+5.3': '+5.33' }[u.net] ?? u.net.replace('-', '−')} V`]; return { c: 's', of: [text(l, X, Y - 7, 'middle'), text(l, X + 7, Y + 4, 'start'), text(l, X - 7, Y + 4, 'end'), text(l, X, Y + 16, 'middle')] }; }),
    ...s.parts.map(p => ({ p, c: 'p', of: places(p, [called(p).replace(/ \(.*/, ''), shown(p, values), p.label ?? p.knob ?? ''].filter(Boolean)) })),
  ];
  const chosen = words.map(w => w.of[0]);
  for (let pass = 0; pass < 4; pass++) words.forEach((w, i) => {
    let best = Infinity;
    w.of.forEach((o, k) => { const cost = k * 6 + solid.reduce((a, [b, n, own]) => own && own === w.p ? a : a + n * cover(o.box, b), 0) + chosen.reduce((a, c, j) => j === i ? a : a + 4 * cover(o.box, c.box), 0); if (cost < best) { best = cost; chosen[i] = o; } });
    w.cost = best;
  });
  return words.map((w, i) => ({ ...w, ...chosen[i] }));
}
/** SVG text of a sheet; wires carry data-net, parts data-part. `values` are parts changed by the reader. */
export function draw(s, title, values = {}, set = {}) {
  const words = lay(s, values); let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9; const see = (a, b, c, d) => { x0 = Math.min(x0, a); y0 = Math.min(y0, b); x1 = Math.max(x1, c); y1 = Math.max(y1, d); };
  s.parts.forEach(p => pins(p).forEach(([x, y]) => see(x * G - 9, y * G - 9, x * G + 9, y * G + 9))); s.lines.flat().forEach(([x, y]) => see(x * G - 4, y * G - 4, x * G + 4, y * G + 4)); s.supplies.forEach(u => see(u.x * G - 9, u.y * G - 4, u.x * G + 9, u.y * G + 18)); words.forEach(w => see(...w.box));
  (s.boxes ?? []).forEach(b => see(b.x0 * G, b.y0 * G, b.x1 * G, b.y1 * G)); x0 -= 6; y0 -= 6; x1 += 6; y1 += 6;
  const w = x1 - x0, h = y1 - y0, o = [`<svg class="sheet" viewBox="${x0} ${y0} ${w} ${h}" width="${w}" height="${h}" role="group" aria-label="${esc(title)}">`];
  const say = (t, c = '') => t.lines.map((l, i) => `<text x="${t.x}" y="${t.y + i * LINE}" text-anchor="${t.anchor}" class="${c || (i ? 'v' : '')}">${esc(l)}</text>`).join('');
  for (const b of s.boxes ?? []) o.push(`<rect class="chip" x="${b.x0 * G}" y="${b.y0 * G}" width="${(b.x1 - b.x0) * G}" height="${(b.y1 - b.y0) * G}" rx="5"/><text class="chipname" x="${b.x0 * G + 7}" y="${b.y0 * G + 14}">${esc(b.text)}</text>`);
  s.lines.forEach((l, i) => { const d = 'M' + l.map(([x, y]) => `${x * G} ${y * G}`).join('L'); o.push(`<g class="wire" data-net="${esc(s.lineNets[i])}"><path class="grip" d="${d}"/><path d="${d}"/></g>`); });
  s.dots.forEach(([x, y]) => o.push(`<circle class="dot" cx="${x * G}" cy="${y * G}" r="2.8"/>`));
  s.supplies.forEach(u => { const X = u.x * G, Y = u.y * G; o.push(u.net === 'gnd' ? `<path class="gnd" d="M${X} ${Y}V${Y + 5}M${X - 8} ${Y + 5}H${X + 8}M${X - 5} ${Y + 9}H${X + 5}M${X - 2} ${Y + 13}H${X + 2}"/>` : `<circle class="sup" cx="${X}" cy="${Y}" r="3.2"/>`); });
  s.tags.forEach(t => o.push(`<circle class="port" cx="${t.x * G}" cy="${t.y * G}" r="3.2"/>`));
  words.filter(t => !t.p).forEach(t => o.push(say(t, t.c)));
  words.filter(t => t.p).forEach(t => {
    const p = t.p, v = shown(p, values), r = 'AGKNL'.includes(p.t) ? 30 : 17, moved = { ...t, x: t.x - p.x * G, y: t.y - p.y * G };
    o.push(`<g class="part${p.note ? ' noted' : ''}${values[p.id] !== undefined ? ' changed' : ''}" data-part="${esc(p.id)}" tabindex="0" role="button" aria-label="${esc(`${called(p)}${v ? `, ${v}` : ''}`)}" transform="translate(${p.x * G} ${p.y * G})"><rect class="hit" x="${-r}" y="${-r}" width="${2 * r}" height="${2 * r}" rx="6"/>${symbol(p, p.t === 'W' && p.when.includes(set[p.sw]))}${say(moved)}</g>`);
  });
  return o.join('\n') + '</svg>';
}
/** Words that cover something, for the check. */
export const tight = s => lay(s, {}).filter(w => w.cost > 200).map(w => `${w.lines[0]} (${Math.round(w.cost)})`);
