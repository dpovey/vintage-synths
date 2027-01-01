// A drawing that is its own netlist. Parts have places, wires have points, and what is connected follows from where they touch:
// ends on ends, or an end on a wire. Wires that only cross don't touch. So what is drawn is what is calculated.
//
// Places are in grid units. Turned: 'v' (default) or 'h'; mx mirrors left and right; up has an amplifier's inputs the other way round, flip a transistor's collector and emitter.

const PINS = {
  R: [[0, -2], [0, 2]], P: [[0, -2], [2, 0], [0, 2]], Q: [[1, -2], [-2, 0], [1, 2]], J: [[1, -2], [-2, 0], [1, 2]],
  A: [[-3, 1], [-3, -1], [3, 0]], G: [[-3, -1], [-3, 1], [0, -2], [3, 0]], B: [[-2, 0], [2, 0]], S: [[-2, 0], [2, 0], [0, 2]],
  K: [[-3, 1], [-3, -1], [3, 0]], I: [[-2, 0], [2, 0]], N: [[-3, -1], [-3, 1], [3, 0]],
  L: [[-5, 0], [-2, -3], [2, -3], [5, 0]],
};
PINS.C = PINS.D = PINS.W = PINS.R; PINS.U = PINS.Q;

export function pins(p) {
  let q = PINS[p.t];
  if (p.t === 'Q' && !!p.pnp !== !!p.flip) q = [q[2], q[1], q[0]];
  if ('AGK'.includes(p.t) && p.up) q = [q[1], q[0], ...q.slice(2)];
  if (p.t === 'S' && p.turn === 'v') q = [[0, -2], [0, 2], [-2, 0]];
  else if (p.turn === 'h') q = q.map(([x, y]) => [y, -x]);
  if (p.back) q = [q[1], q[0], ...q.slice(2)];
  if (p.mx) q = q.map(([x, y]) => [-x, y]);
  return q.map(([x, y]) => [x + p.x, y + p.y]);
}

/** {parts, wires, marks, boxes}: a box {x0, y0, x1, y1, text} only says what is inside one chip. Marks are supplies {net, x, y} and tags {tag, x, y, side}, which join what has the same name. */
export function sheet({ parts, wires, supplies = [], tags = [], boxes = [] }) {
  const lines = wires.map(w => w.trim().split(/\s+/).map(p => p.split(',').map(Number)));
  const spots = [];   // everything that can be joined
  parts.forEach(p => pins(p).forEach((at, i) => spots.push({ at, p, i })));
  supplies.forEach(s => spots.push({ at: [s.x, s.y], name: s.net })); tags.forEach(s => spots.push({ at: [s.x, s.y], name: s.tag }));
  const root = [], find = i => root[i] === i ? i : (root[i] = find(root[i])), join = (a, b) => { root[find(a)] = find(b); };
  const n = lines.length; for (let i = 0; i < n + spots.length; i++) root.push(i);
  const on = ([x, y], l) => l.some((a, i) => { const b = l[i + 1]; return b && (a[0] === b[0] ? x === a[0] && (y - a[1]) * (y - b[1]) <= 0 : y === a[1] && (x - a[0]) * (x - b[0]) <= 0); });
  const same = (a, b) => a[0] === b[0] && a[1] === b[1], faults = [];
  lines.forEach((l, i) => l.forEach((a, k) => { const b = l[k + 1]; if (b && a[0] !== b[0] && a[1] !== b[1]) faults.push(`a slanted wire at ${a}`); }));
  spots.forEach((s, k) => { lines.forEach((l, i) => { if (on(s.at, l)) join(n + k, i); }); spots.forEach((o, j) => { if (j > k && same(s.at, o.at)) join(n + k, n + j); }); });
  lines.forEach((l, i) => { for (const e of [l[0], l[l.length - 1]]) lines.forEach((o, j) => { if (j !== i && on(e, o)) join(i, j); }); });
  // names: a supply's or tag's, or the first pin's
  const name = new Map();
  spots.forEach((s, k) => { if (!s.name) return; const r = find(n + k), was = name.get(r); if (was && was !== s.name) { if (!(was === 'gnd' || s.name === 'gnd' || '+-'.includes(was[0]) || '+-'.includes(s.name[0]))) return; faults.push(`${was} and ${s.name} are joined at ${s.at}`); } name.set(r, was ?? s.name); });
  spots.forEach((s, k) => { const r = find(n + k); if (!name.has(r)) name.set(r, s.p ? `${s.p.id}.${s.i + 1}` : `w${r}`); });
  // two tags on one net are one net
  const alias = new Map(); tags.forEach((t, i) => { const k = n + parts.reduce((a, p) => a + pins(p).length, 0) + supplies.length + i, nm = name.get(find(k)); if (nm !== t.tag) alias.set(t.tag, nm); });
  const of = i => name.get(find(i));
  let k = n; const nets = parts.map(p => pins(p).map(() => of(k++)));
  const count = new Map(); nets.flat().concat(supplies.map(s => s.net), tags.map(t => t.tag)).forEach(x => count.set(x, (count.get(x) ?? 0) + 1));
  parts.forEach((p, i) => { nets[i].forEach((x, j) => { if (count.get(x) < 2 && !p.open?.includes(j + 1)) faults.push(`${p.id} pin ${j + 1} goes nowhere`); }); if (nets[i][0] === nets[i][1] && p.t !== 'Q') faults.push(`${p.id} is shorted`); });
  const ids = parts.map(p => p.id); ids.forEach((x, i) => { if (ids.indexOf(x) !== i) faults.push(`two parts are called ${x}`); });
  lines.forEach((l, i) => { for (const e of [l[0], l[l.length - 1]]) if (!spots.some(s => same(s.at, e)) && !lines.some((o, j) => j !== i && on(e, o))) faults.push(`a wire ends in the air at ${e}`); });
  // no wire may run through a part it isn't part of
  for (const p of parts) {
    const flat = p.turn === 'h' || p.t === 'S' && p.turn !== 'v', [w, h] = 'RCDPW'.includes(p.t) ? (flat ? [1.2, 0.6] : [0.6, 1.2]) : p.t === 'S' ? (flat ? [1.2, 0.8] : [0.8, 1.2]) : 'AGKN'.includes(p.t) ? [2.4, 1.6] : p.t === 'L' ? [4.2, 2.2] : [0.8, 1.2];
    for (const l of lines) l.forEach((a, i) => { const b = l[i + 1]; if (b && Math.max(a[0], b[0]) > p.x - w && Math.min(a[0], b[0]) < p.x + w && Math.max(a[1], b[1]) > p.y - h && Math.min(a[1], b[1]) < p.y + h) faults.push(`a wire runs through ${p.id}`); });
    for (const o of parts) if (o !== p && Math.abs(o.x - p.x) < 2 && Math.abs(o.y - p.y) < 2) faults.push(`${p.id} and ${o.id} are on top of each other`);
  }
  // dots where three or more meet
  const dots = new Map();
  const ways = at => lines.reduce((a, l) => { const e = [l[0], l[l.length - 1]].filter(q => same(q, at)).length; return a + (e || (on(at, l) ? 2 : 0)); }, 0) + spots.filter(s => same(s.at, at)).length;
  for (const at of [...spots.map(s => s.at), ...lines.flatMap(l => [l[0], l[l.length - 1]])]) if (ways(at) > 2) dots.set(at.join(), at);
  return { parts, lines, supplies, tags, boxes, dots: [...dots.values()], lineNets: lines.map((_, i) => of(i)), nets, alias, faults };
}

/** The netlist for the solver, from one or more sheets that share tags, with the sources given. `off`: ids to leave out. */
export function netlist(sheets, sources, { values = {}, at = {}, trims = {}, extra = [], move = {}, set = {} } = {}) {
  const alias = new Map(sheets.flatMap(s => [...s.alias])), real = x => { while (alias.has(x)) x = alias.get(x); return x; };
  const parts = sheets.flatMap(s => s.parts.map((p, i) => p.dead ? null : ({ ...p, n: s.nets[i].map(real), v: values[p.id] ?? p.v, at: trims[p.id] ?? (p.knob && at[p.knob] !== undefined ? at[p.knob] : p.at), ...(p.t === 'W' ? { closed: p.when.includes(set[p.sw]) } : {}) })).filter(Boolean));
  // a contact that a voltage works, as a finger works a key: `by` is that voltage's net
  for (const p of parts.filter(p => p.t === 'W' && p.by)) Object.assign(p, { t: 'S', n: [...p.n, real(p.by)], ron: p.ron ?? 1 });
  const pin = x => { const m = x.match(/^(.+)\.(\d)$/), p = m && parts.find(p => p.id === m[1]); return p ? p.n[m[2] - 1] : real(x); };
  // `move` puts a pin on another net, for trying a different reading of the print: { 'VR2.1': '+12' }
  for (const [k, to] of Object.entries(move)) { const [, id, i] = k.match(/^(.+)\.(\d)$/), p = parts.find(p => p.id === id); p.n = p.n.map((x, j) => j === i - 1 ? to : x); }
  parts.push(...extra.map(p => ({ ...p, n: p.n.map(pin) })));
  // a switching transistor's own few picofarads and its base's resistance: without them it would flip within no time at all
  for (const p of parts.filter(p => p.cj)) {
    const b = `${p.id}~b`; parts.push({ id: `${p.id}~rb`, t: 'R', n: [p.n[1], b], v: 500 }, { id: `${p.id}~be`, t: 'C', n: [b, p.n[2]], v: p.store ?? p.cj }, { id: `${p.id}~bc`, t: 'C', n: [b, p.n[0]], v: p.cj });
    p.outer = p.n[1]; p.n = [p.n[0], b, p.n[2]];
  }
  // and what leaks through a transistor that is off, where nothing else holds a net
  for (const p of parts.filter(p => p.leak)) parts.push({ id: `${p.id}~leak`, t: 'R', n: [p.n[0], p.n[2]], v: p.leak });
  // a field-effect transistor's gate is a junction too, which matters where the gate is driven above its ends
  for (const p of parts.filter(p => p.junction)) for (const [k, i] of [['gd', 0], ['gs', 2]]) parts.push({ id: `${p.id}~${k}`, t: 'D', is: 1e-14, nn: 1, n: p.pch ? [p.n[i], p.n[1]] : [p.n[1], p.n[i]] });
  // a unijunction transistor [base 2, emitter, base 1]: a bar of `rbb` ohms, tapped at `eta` of its length, and once the emitter is above the tap, a pair of transistors that draws up to `gain` times its current out of the bar there, so that the emitter's voltage falls as its current rises; `bulk` ohms make that less at larger currents, so that it stops again below some milliamperes
  for (const p of parts.filter(p => p.t === 'U')) {
    const [b2, e, b1] = p.n, tap = `${p.id}~t`, k = `${p.id}~k`;
    parts.push({ id: `${p.id}~2`, t: 'R', n: [b2, tap], v: (1 - p.eta) * p.rbb }, { id: `${p.id}~1`, t: 'R', n: [tap, b1], v: p.eta * p.rbb }, { id: `${p.id}~p`, t: 'Q', pnp: true, n: [k, tap, `${p.id}~e`] }, { id: `${p.id}~s`, t: 'R', n: [e, `${p.id}~e`], v: p.sat }, { id: `${p.id}~n`, t: 'Q', n: [tap, k, `${p.id}~b`] }, { id: `${p.id}~r`, t: 'R', n: [`${p.id}~b`, b1], v: p.bulk }, { id: `${p.id}~v`, t: 'D', is: 1e-14 / p.gain, nn: 1, n: [k, b1] }, { id: `${p.id}~c`, t: 'C', n: [k, b1], v: 1e-10 }, { id: `${p.id}~d`, t: 'C', n: [tap, b1], v: 1e-10 });
  }
  // where an op-amp's supplies are given, its output goes no further: from its inner net, two diodes to a little inside them
  for (const p of parts.filter(p => p.t === 'A' && p.rails)) parts.push({ id: `${p.id}~hi`, t: 'D', n: [`${p.id}~`, '+rail'] }, { id: `${p.id}~lo`, t: 'D', n: ['-rail', `${p.id}~`] });
  // or `limits`, the two voltages between which it can go: a comparator's, or those of an amplifier with supplies of its own
  const limits = {}; for (const p of parts.filter(p => p.t === 'A' && p.limits)) { const [hi, lo] = p.limits.map(v => (limits[`limit ${v}`] = v, `limit ${v}`)); parts.push({ id: `${p.id}~hi`, t: 'D', n: [`${p.id}~`, hi] }, { id: `${p.id}~lo`, t: 'D', n: [lo, `${p.id}~`] }); }
  for (const p of parts.filter(p => p.t === 'K')) p.n = [...p.n, '-15'];
  const used = new Set(parts.flatMap(p => p.n));
  const all = { '+12': 12, '+5.3': 16 / 3, '+15': 15, '-15': -15, '+18': 18, '+5': 5, '+rail': 12.9, '-rail': -12.9, ...limits, ...sources };
  return [...parts, ...Object.entries(all).filter(([n]) => used.has(real(n))).map(([n, v]) => ({ id: `V${n}`, t: 'V', n: [real(n)], v }))];
}
