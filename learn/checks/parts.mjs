// Each circuit's parts are written once, in circuits/<synth>/<circuit>.txt (circuits/README.md has the form). Is every drawing that circuit, does a plug-in read each list, and is
// nothing typed a second time?
//   node learn/checks/parts.mjs            all of it
//   node learn/checks/parts.mjs --print drumr80 rim     a list made from a drawing, to begin with: then give the nets names, and hold it against the schematic and the plug-in
//   node learn/checks/parts.mjs --typed    how many calls for parts each file of a program has, as circuits/to-do.txt counts them
import { readFileSync as read, readdirSync, existsSync } from 'node:fs'; import { fileURLToPath } from 'node:url'; import { join, relative } from 'node:path';
import { BJT, DIODE, VT } from '../engine/solver.js'; import { netlist } from '../engine/sheet.js';

const root = fileURLToPath(new URL('../../', import.meta.url)), faults = [], fault = x => faults.push(x);
const UNIT = { G: 'e9', p: 'e-12', n: 'e-9', u: 'e-6', m: 'e-3', k: 'e3', M: 'e6' }, number = t => { const m = /^([\d.]+)([pnumkMG]?)$/.exec(t); return m ? +(m[1] + (UNIT[m[2]] ?? '')) : NaN; };
const write = x => { for (const [u, e] of [['M', 1e6], ['k', 1e3], ['', 1], ['m', 1e-3], ['u', 1e-6], ['n', 1e-9], ['p', 1e-12]]) if (x >= e * 0.9999999) return `${+(x / e).toPrecision(6)}${u}`; };
const lines = text => text.split('\n').map(l => l.trim()).filter(l => l && !l.startsWith('#'));
const near = (a, b) => a === b || Math.abs(a / b - 1) < 1e-9, earth = n => n === 'ground' ? 'gnd' : n, word = x => x.replaceAll(' ', '-');

// circuits/types.txt: what a part has that goes by a type, and what the articles' solver calls it
const TYPES = new Map(lines(read(join(root, 'circuits/types.txt'), 'utf8')).map(l => { const [kind, name, ...n] = l.split(/\s+/); return [`${kind} ${name}`, Object.fromEntries(n.map(x => { const [k, v] = x.split('='); return [k, +v]; }))]; }));
{ const of = lines(read(join(root, 'circuits/types.txt'), 'utf8')).map(l => l.split(/\s+/).slice(0, 2).join(' ')); for (const t of new Set(of.filter((t, i) => of.indexOf(t) !== i))) fault(`circuits/types.txt has ${t} twice`); }
const transistor = p => ({ is: p.is ?? BJT.is, gain: p.beta ?? BJT.beta, reverse: p.br ?? BJT.br });
const NUMBERS = { D: p => ({ is: p.is ?? DIODE.is, slope: p.nn ?? DIODE.n }), Q: transistor, J: p => ({ amperes: p.idss, shut: Math.abs(p.vp) }), I: p => ({ high: p.high, up: p.up, down: p.down }), N: p => ({ high: p.high, turns: p.mid }), L: p => ({ stages: p.stages }) };
// by the numbers that a drawn part can have: a type may have more, for a plug-in
const typed_as = (kind, numbers) => [...TYPES].filter(([k, has]) => k.startsWith(`${kind} `) && Object.entries(has).every(([n, v]) => !(n in numbers) || near(v, numbers[n]))).map(([k]) => k.split(' ')[1]);
const KINDS = { R: p => p.taper || p.knob || p.trim ? 'pot' : 'resistor', C: () => 'capacitor', P: () => 'pot', D: () => 'diode', Q: p => p.pnp ? 'pnp' : 'npn', J: p => p.pch ? 'p-channel' : 'n-channel', A: () => 'op-amp', G: () => 'ota', B: () => 'buffer', K: () => 'comparator', I: () => 'inverter', N: p => p.xor ? 'xor' : 'nand', S: () => 'switch', W: () => 'contact', L: () => 'delay-line' };
const ENDS = { resistor: [2], capacitor: [2], coil: [2], diode: [2], contact: [2], 'light-sensor': [2], buffer: [2], inverter: [2], pot: [2, 3], npn: [3], pnp: [3], 'n-channel': [3], 'p-channel': [3], 'op-amp': [3], comparator: [3], nand: [3], xor: [3], switch: [3], ota: [4], chip: [4], 'delay-line': [4, 5], compander: [7], transformer: [5, 6, 7, 8], triode: [3], pentode: [4] };

// What a drawn part may say of itself. First how it is drawn and told, then how the articles' solver treats it, which a list hasn't got: these are named in the README. Anything else is a fault, so
// that a property that changes the sound can't come in unseen. `at` is compared for a trimmer, and for a knob it is only where the article begins.
const DRAWN = 'id t x y turn mx up flip back name says note label under open kind knob at trim sw when by'.split(' ');
const HELD = { R: 'v taper down', C: 'v', P: 'v taper down', D: 'is nn', Q: 'pnp is beta br', J: 'pch idss vp', A: 'gbw', I: 'high up down', N: 'high mid xor', S: 'ron', L: 'stages' };
const SOLVER = { Q: 'cj store leak breaks dead', J: 'junction', A: 'rails limits', G: 'ee signs', K: 'edges', W: 'by' };

/** A drawn part as a list has it: its kind, its value (or `types`, those whose numbers it has), and its nets in the list's order. */
function drawn(p, nets) {
  const kind = KINDS[p.t]?.(p);
  if (!kind) return;
  if (p.t === 'Q' || p.t === 'J') nets = [nets[1], nets[0], nets[2]];
  const d = { kind, nets, loose: 'RCWS'.includes(p.t) };
  if (kind === 'pot') {
    // with a wiper the other way round is the other end on top
    const taper = p.taper ?? 'B', d3 = p.t === 'P' && p.down;
    return { ...d, nets: d3 ? [...nets].reverse() : nets, value: p.v, taper, falls: p.t === 'R' && !!p.down, at: p.trim ? p.at : undefined };
  }
  if ('RC'.includes(p.t)) return { ...d, value: p.v };
  if (p.t === 'A') return { ...d, value: p.gbw ?? 1e6 };
  if (p.t === 'S') return { ...d, value: p.ron ?? 100 };
  if (p.t === 'W') return { ...d, text: word(`${p.sw}=${p.when.join('|')}`) };
  return NUMBERS[p.t] ? { ...d, types: typed_as(kind, NUMBERS[p.t](p)), its: p.kind } : { ...d, text: word(p.name ?? p.id) };
}
/** The names of a sheet's parts in its list: as the original has them, without the letter that keeps two boards' parts apart in the article, unless the sheet has both. */
function names(sheet) {
  const short = sheet.parts.map(p => word(p.id.replace(/^[a-z]+(?=[A-Z])/, '')));
  return sheet.parts.map((p, i) => short.filter(x => x === short[i]).length > 1 ? word(p.id) : short[i]);
}
/** The sheet's tags where something comes in or goes out: those that stand once, and those that other sheets of the article have too. What stands twice in one sheet alone may only join two places of it. */
const edges = (sheet, others = []) => { const all = sheet.tags.map(t => t.tag); return [...new Set(all)].filter(t => all.indexOf(t) === all.lastIndexOf(t) || others.some(o => o !== sheet && o.tags.some(x => x.tag === t))); };
const sheets_of = async synth => Object.entries(await import(`../${synth}/circuits.js`)).filter(([, s]) => s?.parts && s.nets);
/** The volts of its supplies, as the articles' solver gets them. */
const supplies = sheet => netlist([sheet], {}).filter(p => p.t === 'V' && sheet.nets.flat().includes(p.id.slice(1))).map(p => [p.id.slice(1), p.v]);
const real = (sheet, n) => { while (sheet.alias.has(n)) n = sheet.alias.get(n); return n; };

/** A list's text: its parts by name, its versions, edges and supplies. Says what is wrong with it. */
function listed(where, text, version) {
  const l = { parts: new Map(), versions: [], edges: new Map(), supplies: {}, only: null }, all = lines(text).map(x => x.split(/\s+/)), seen = new Set();
  l.versions = all.find(w => w[0] === 'versions')?.slice(1) ?? [];
  const column = version ? l.versions.indexOf(version) : 0;
  if (column < 0) fault(`${where}: the drawing is of the version ${version}, which the list hasn't got`);
  for (const w of all) {
    if (w[0] === 'versions') continue;
    if (w[0] === 'article-only') { l.only = w.slice(1).join(' '); if (w.length < 4) fault(`${where}: why has only the article this circuit?`); continue; }
    if (w[0] === 'input' || w[0] === 'output') { if (w.length !== 3) fault(`${where}: ${w.join(' ')}: a net, and what the article calls it`); l.edges.set(w[2], earth(w[1])); continue; }
    if (w[0] === 'supply') { l.supplies[w[1]] = +w[2]; continue; }
    const k = w.indexOf('printed'), printed = k < 0 ? null : w[k + 1], rest = k < 0 ? [...w] : w.slice(0, k);
    if (k >= 0 && w.length !== k + 2) fault(`${where}: ${w[0]}: after printed comes one value`);
    const a = rest.indexOf('at', 3), at = a < 0 ? undefined : +rest[a + 1]; if (a >= 0) { if (a !== rest.length - 2 || !(at >= 0 && at <= 1)) fault(`${where}: ${w[0]}: after at comes where its trimmer stands, 0 to 1`); rest.length = a; }
    const falls = rest.at(-1) === 'falls' && !!rest.pop(), [name, kind, value = '', ...nets] = rest, each = value.split('/');
    if (seen.has(name)) fault(`${where}: ${name} is in the list twice`);
    seen.add(name);
    if (/^x/i.test(name)) fault(`${where}: ${name}: names with X are for the parts that a player adds`);
    if (at !== undefined && kind !== 'pot') fault(`${where}: ${name} is no trimmer`);
    if (!ENDS[kind]?.includes(nets.length)) { fault(`${where}: ${w.join(' ')}: no part, or not with so many ends`); continue; }
    if (each.length > 1 && each.length !== l.versions.length) fault(`${where}: ${name} has ${each.length} values for ${l.versions.length} versions`);
    for (const v of each) if (v !== 'none' && (['resistor', 'capacitor', 'coil', 'op-amp', 'switch'].includes(kind) ? !(number(v) > 0) : kind === 'pot' ? !(number(v.replace(/[ABC]$/, '')) > 0) : /^(diode|npn|pnp|[np]-channel|chip|inverter|nand|xor|delay-line|compander|triode|pentode)$/.test(kind) && !TYPES.has(`${kind} ${v}`))) fault(`${where}: ${name} is a ${kind} of ${v}, which is no number, or no type in circuits/types.txt`);
    if (kind === 'transformer' && !TYPES.has(`${kind} ${value}`)) fault(`${where}: ${name} is a ${kind} of ${value}, which is no type in circuits/types.txt`);
    const all_printed = printed?.split('/') ?? [];
    if (all_printed.length > 1 && all_printed.length !== l.versions.length) fault(`${where}: ${name} is printed with ${all_printed.length} values for ${l.versions.length} versions`);
    const v = each[each.length > 1 ? Math.max(0, column) : 0];
    // one for each version too, where some are as they are printed
    const p = all_printed.length > 1 ? all_printed[Math.max(0, column)] : printed;
    if (v !== 'none') l.parts.set(name, { kind, value: v, nets: nets.map(earth), falls, at, printed: p === v ? null : p });
  }
  return l;
}

const FIXED = /^(gnd|[+-][\d.]+)$/;
/** Is there one net of the list for each of the drawing's, and the other way round? `pairs`: {id, a, b, loose}. A resistor or capacitor may lie the other way about, so those wait until the rest
 *  has told what is what; `turned` says which guesses to make the other way. Gives the faults and how often it guessed. */
function joined(where, pairs, turned) {
  const to = new Map(), back = new Map(), bad = [], can = (x, y) => (to.get(x) ?? y) === y && (back.get(y) ?? x) === x && (!(FIXED.test(x) || FIXED.test(y)) || x === y), known = (x, y) => to.get(x) === y && back.get(y) === x || FIXED.test(x) && x === y;
  const take = ({ id, b }, a) => a.forEach((x, i) => { if (can(x, b[i])) { to.set(x, b[i]); back.set(b[i], x); } else bad.push(`${where}: end ${i + 1} of ${id} is at ${x} in the drawing and at ${b[i]} in the list`); });
  pairs.filter(p => !p.loose).forEach(p => take(p, p.a));
  let guesses = 0;
  for (let wait = pairs.filter(p => p.loose); wait.length;) {
    const ways = p => { const [x, y, ...on] = p.a; return [p.a, [y, x, ...on]].filter(a => a.every((x, i) => can(x, p.b[i]))); };
    // one that fits only one way, or that already hangs on something known, and if there is none the first
    const sure = wait.findIndex(p => { const w = ways(p); return w.length < 2 || w.some(a => a.some((x, i) => known(x, p.b[i]))); }), [p] = wait.splice(Math.max(0, sure), 1), w = ways(p);
    const way = w.find(a => a.some((x, i) => known(x, p.b[i])));
    if (!way && w.length > 1) { take(p, w[turned >> guesses & 1]); guesses++; } else take(p, way ?? w[0] ?? p.a);
  }
  return { bad, guesses };
}

/** Does a note tell what is printed? A value by its number, with the taper's letter if that is given; a type by its name. */
const prints = (note, printed, told) => { const taper = /^[\d.]+[kM]?([ABC])$/.exec(printed)?.[1], x = number(taper ? printed.slice(0, -1) : printed); return Number.isNaN(x) ? note.includes(printed) : told.some(y => near(y, x)) && (!taper || new RegExp(`(^|[^A-Za-z]|k)${taper}(?![A-Za-z])`).test(note)); };
function compare(where, sheet, l, others) {
  const pairs = [], id_of = names(sheet), left = new Map(l.parts);
  sheet.parts.forEach((p, i) => {
    const id = id_of[i], is = left.get(id), d = drawn(p, sheet.nets[i].map(n => real(sheet, n))); left.delete(id);
    if (!is) return fault(`${where}: ${id} is drawn, but not in the list`);
    if (!d) return fault(`${where}: ${id} is of a kind (${p.t}) that lists don't have yet`);
    const more = Object.keys(p).filter(k => p[k] !== undefined && ![...DRAWN, ...(HELD[p.t] ?? '').split(' '), ...(SOLVER[p.t] ?? '').split(' ')].includes(k));
    if (more.length) fault(`${where}: ${id} is drawn with ${more.join(' and ')}, which learn/checks/parts.mjs doesn't know`);
    const value = d.kind === 'pot' ? is.value.replace(/[ABC]$/, '') : is.value;
    if (d.kind !== is.kind) fault(`${where}: ${id} is drawn as ${d.kind}, and the list has ${is.kind}`);
    else if (d.types) {
      if (TYPES.has(`${is.kind} ${value}`) && !d.types.includes(value)) fault(`${where}: ${id} isn't drawn with the numbers that circuits/types.txt has for ${value}`);
      if (d.its && d.its !== value.split(':')[0]) fault(`${where}: ${id} is drawn as ${d.its}, and the list has ${value}`);
    } else if (d.text !== undefined ? d.text !== value : !near(d.value, number(value))) fault(`${where}: ${id} is drawn with ${d.text ?? write(d.value)}, and the list has ${value}`);
    if (d.taper && (d.taper !== (/[ABC]$/.exec(is.value)?.[0] ?? 'B') || d.falls !== is.falls)) fault(`${where}: ${id} is drawn with the taper ${d.taper}${d.falls ? ' falls' : ''}, and the list has ${is.value}${is.falls ? ' falls' : ''}`);
    if (d.taper && (d.at === undefined ? is.at !== undefined : is.at === undefined || Math.abs(d.at - is.at) > 1e-9)) fault(`${where}: ${id} is drawn ${d.at === undefined ? 'as no trimmer' : `with its trimmer at ${d.at}`}, and the list has ${is.at === undefined ? 'no place for it' : `it at ${is.at}`}`);
    // what the original has printed is told at the part, with the same number
    const told = [...(p.note ?? '').matchAll(/(\d*\.?\d+) ?([pnµkM]?)(?=[FΩ\s.,;:”]|$)/g)].map(m => number(m[1].replace(/^\./, '0.') + m[2].replace('µ', 'u')));
    if (is.printed === 'nothing' ? !p.note : is.printed && !prints(p.note ?? '', is.printed, told)) fault(`${where}: ${id} is printed with ${is.printed}, and the drawing's note doesn't say so`);
    if (!is.printed && 'RCP'.includes(p.t) && /^(Printed (as )?|The print (has|says) )[“.\d]/.test(p.note ?? '') && !near(told[0], p.v)) fault(`${where}: ${id}'s note says what is printed, and the list doesn't`);
    if (d.nets.length !== is.nets.length) return fault(`${where}: ${id} has ${d.nets.length} ends, and ${is.nets.length} in the list`);
    pairs.push({ id, a: d.nets, b: is.nets, loose: d.loose });
  });
  for (const name of left.keys()) fault(`${where}: ${name} is in the list, but not drawn`);
  const ways = new Map(l.edges);
  const must = edges(sheet, others);
  for (const t of new Set(sheet.tags.map(t => t.tag))) { const net = ways.get(word(t)); ways.delete(word(t)); if (net) pairs.push({ id: `the edge ${t}`, a: [real(sheet, t)], b: [net] }); else if (must.includes(t)) fault(`${where}: something comes in or goes out at ${t}, and the list has no such input or output`); }
  for (const t of ways.keys()) fault(`${where}: the list has an input or output ${t}, and the drawing has none`);
  for (const [n, v] of supplies(sheet)) if (Math.abs((l.supplies[n] ?? +n) / v - 1) > 1e-3) fault(`${where}: ${n} is ${v} V in the drawing, and ${l.supplies[n] ?? +n} V in the list`);
  for (const n of Object.keys(l.supplies)) if (!sheet.nets.flat().includes(n)) fault(`${where}: the list has a supply ${n}, and the drawing has none`);
  const first = joined(where, pairs, 0);
  let good = !first.bad.length;
  for (let turned = 1; !good && turned < 1 << Math.min(8, first.guesses); turned++) good = !joined(where, pairs, turned).bad.length;
  if (!good) faults.push(...first.bad);
}

const todo = { drawing: new Set(), typed: new Map(), kept: new Map() };
for (const l of lines(read(join(root, 'circuits/to-do.txt'), 'utf8'))) {
  const [what, where, n, ...why] = l.split(/\s+/);
  if (what === 'drawing') todo.drawing.add(where); else if (what === 'typed') todo.typed.set(where, +n); else if (what === 'kept' && why.length) todo.kept.set(where, +n); else fault(`circuits/to-do.txt: ${l}`);
}

if (process.argv[2] === '--print') {
  const [, , , synth, name] = process.argv, all = await sheets_of(synth), s = all.find(([n]) => n === name)[1], id = names(s);
  // a net is called after the transistor or amplifier that it is an end of, or else as in the drawing
  const PIN = { Q: ['c', 'b', 'e'], J: ['d', 'g', 's'], A: ['plus', 'minus', 'out'] }, called = new Map(), plain = n => n === 'gnd' ? 'ground' : word(n);
  for (const t of ['A', 'Q', 'J']) s.parts.forEach((p, i) => { if (p.t === t) for (const k of t === 'A' ? [2, 1, 0] : [1, 0, 2]) { const n = real(s, s.nets[i][k]); if (!FIXED.test(n) && s.parts.some(q => n.replace(/\.\d$/, '') === q.id) && !called.has(n)) called.set(n, `${id[i]}.${PIN[t][k]}`); } });
  // a pin's net is called after its part, by the name that the part has in the list
  const net = n => { const m = /^(.+)(\.\d)$/.exec(n), i = m && !FIXED.test(n) ? s.parts.findIndex(p => p.id === m[1]) : -1; return called.get(n) ?? (i < 0 ? plain(n) : id[i] + m[2]); };
  for (const t of edges(s, all.map(x => x[1]))) console.log(`input|output ${net(real(s, t))} ${word(t)}`);
  for (const [n, v] of supplies(s)) if (!near(+n, v)) console.log(`supply ${n} ${v}`);
  s.parts.forEach((p, i) => { const d = drawn(p, s.nets[i].map(n => real(s, n))); console.log(d ? [id[i], d.kind, d.types?.find(x => !d.its || x.split(':')[0] === d.its) ?? d.text ?? (d.types ? `${d.its ?? ''}?${JSON.stringify(NUMBERS[p.t](p))}` : write(d.value) + (d.taper ?? '')), ...d.nets.map(net), ...(d.falls ? ['falls'] : []), ...(d.at === undefined ? [] : ['at', d.at])].join(' ') : `# ${id[i]}: lists have no ${p.t} yet`); });
  process.exit();
}

// The programs: which lists they read, and how often they call for a part themselves, with a value or a name from anywhere. Tests may, and so may the solver, `Board` and `Parts`.
const PART = /\.(?:r|c|d|resistor|capacitor|inductor|diode|npn|pnp|npn_follower|follower|n_channel|p_channel|junction|transistor|triode|pentode|amplifier|slow_amplifier|op_amp|swept|moving|pot)\(/g, LIST = /include_str!\(\s*(?:concat!\(\s*env!\("CARGO_MANIFEST_DIR"\),\s*)?"[^"]*\/circuits\/([\w-]+\/[\w-]+)\.txt"/g;
const OWN = /^crates\/synth-dsp\/src\/(solver|circuit|steps|bench|board|parts)(\.rs|\/)/, typed = new Map(), readers = new Map();
const walk = dir => readdirSync(dir, { withFileTypes: true }).forEach(f => {
  const at = join(dir, f.name), file = relative(root, at).replaceAll('\\', '/');
  if (f.isDirectory()) return f.name === 'tests' || walk(at);
  if (!f.name.endsWith('.rs') || f.name === 'tests.rs' || f.name.endsWith('_tests.rs') || OWN.test(file)) return;
  const text = read(at, 'utf8').split(/^#\[cfg\(test\)\]\nmod \w+ \{/m)[0].replace(/\/\/.*$/gm, '');
  // a call whose value is a listed part's own, `p.number()` or `p.of_type(..)`, is none
  const n = [...text.matchAll(PART)].filter(m => { let i = m.index + m[0].length; const from = i; for (let open = 1; open && i < text.length; i++) open += text[i] === '(' ? 1 : text[i] === ')' ? -1 : 0; return !/\.(number|of_type)\(/.test(text.slice(from, i)); }).length;
  if (n) typed.set(file, n);
  for (const m of text.matchAll(LIST)) readers.set(m[1], file);
});
for (const p of readdirSync(join(root, 'plugins'))) if (existsSync(join(root, 'plugins', p, 'src'))) walk(join(root, 'plugins', p, 'src'));
for (const c of ['synth-dsp', 'synth-kit']) walk(join(root, 'crates', c, 'src'));   // those that make sound
if (process.argv[2] === '--typed') { for (const [f, n] of [...typed].sort()) console.log('typed', f, n); process.exit(); }
for (const [f, n] of typed) {
  const was = (todo.typed.get(f) ?? 0) + (todo.kept.get(f) ?? 0);
  if (n > was) fault(`${f} calls for ${n} parts itself, for ${was} in circuits/to-do.txt: take them from the circuit's list in circuits/`);
}
for (const [f, was] of [...todo.typed, ...todo.kept]) { const n = typed.get(f) ?? 0, all = (todo.typed.get(f) ?? 0) + (todo.kept.get(f) ?? 0); if (n < all) fault(`circuits/to-do.txt: ${f} has only ${n} parts left, not ${all}: put the lower number there${n ? '' : ', or take the line out'}`); }

// the lists, and the drawings
let held = 0; const lists = new Map(), alone = new Set();
for (const d of readdirSync(join(root, 'circuits'), { withFileTypes: true })) if (d.isDirectory()) for (const f of readdirSync(join(root, 'circuits', d.name))) if (f.endsWith('.txt')) {
  const where = `${d.name}/${f.replace(/\.txt$/, '')}`, text = read(join(root, 'circuits', d.name, f), 'utf8'), l = listed(where, text);
  lists.set(where, text); if (l.only) alone.add(where);
  if (!l.only && !readers.has(where)) fault(`circuits/${where}.txt: no program reads it. If none can, it says so: article-only, and why`);
  if (l.only && readers.has(where)) fault(`circuits/${where}.txt says article-only, and ${readers.get(where)} reads it`);
}
for (const synth of readdirSync(join(root, 'learn'))) {
  if (!existsSync(join(root, 'learn', synth, 'circuits.js')) || !existsSync(join(root, 'learn', synth, 'article.html'))) continue;
  const all = await sheets_of(synth);
  for (const [name, sheet] of all) {
    const where = `${synth}/${name}`, waits = todo.drawing.delete(where);
    if (lists.has(where)) {
      if (waits) fault(`circuits/to-do.txt: ${where} has its list now, so it goes`);
      const known = faults.length, l = listed(where, lists.get(where), sheet.version); if (!sheet.version) faults.length = known;   // said already
      compare(where, sheet, l, all.map(x => x[1])); alone.delete(where); held++;
    } else if (!waits) fault(`${where} is drawn without a list: write circuits/${where}.txt`);
  }
}
for (const x of alone) fault(`circuits/${x}.txt is article-only, and no article has the drawing`);
for (const x of todo.drawing) fault(`circuits/to-do.txt: there is no drawing ${x}`);

// both solvers and circuits/types.txt have the same small transistor and diode
const vt = /VT: f64 = (.+?);/.exec(read(join(root, 'crates/synth-dsp/src/board.rs'), 'utf8'));
if (!vt || !near(+vt[1], VT)) fault('board.rs and learn/engine/solver.js have another thermal voltage');
for (const [kind, t] of [['npn', 'Q'], ['pnp', 'Q'], ['diode', 'D']]) if (!typed_as(kind, NUMBERS[t]({})).includes('small')) fault(`learn/engine/solver.js has another small ${kind} than circuits/types.txt`);

const waiting = lines(read(join(root, 'circuits/to-do.txt'), 'utf8')).filter(l => l.startsWith('drawing')).length;
console.log(faults.length ? faults.join('\n') : `${held} drawings are their lists; ${waiting} wait for theirs, and programs call for ${[...todo.typed.values()].reduce((a, n) => a + n, 0)} parts themselves, in ${todo.typed.size} files`);
process.exit(faults.length ? 1 : 0);
