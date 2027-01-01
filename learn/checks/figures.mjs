// Every figure at the knobs' ends and with every wire probed: it has to settle and give numbers. node learn/checks/figures.mjs bassr81
// Runs as eight processes, or as many as SYNTH_CORES says. With 2of3, the second third of the work. The same circuit isn't solved twice (once.mjs); with ANEW=1 it is.
import { fork } from 'node:child_process'; import { fileURLToPath } from 'node:url'; import module from 'node:module';
import { keep, UNLIKE } from './once.mjs';
const [on, part] = process.argv.slice(2), once = new URL('once.mjs', import.meta.url).href;
// before node 22.15 nothing can take the solver's place, and each is solved
module.registerHooks?.({ resolve: (what, from, next) => { const r = next(what, from); return r.url.endsWith('/learn/engine/solver.js') && from.parentURL !== once ? { ...r, url: once } : r; } });
const { figures } = await import(`../${on}/figures.js`), c = await import(`../${on}/circuits.js`), { START, more = {} } = await import(`../${on}/start.js`);
const turned = x => ({ ...START, at: Object.fromEntries(Object.keys(START.at).map(n => [n, x])) });
// each piece of work is a figure, or a row of a pattern, in all its states: many of them are the same circuit
const pieces = new Map();
for (const k of Object.keys(figures)) for (const s of [START, turned(0), turned(1), ...(more[k] ?? []).map(s => ({ ...START, ...s }))]) {
  const name = `${k} ${s.row ?? ''}`, nets = s === START && c[k] ? [...new Set(c[k].lineNets)] : [];
  pieces.set(name, [...(pieces.get(name) ?? []), [k, s], ...nets.map(net => [k, s, net])]);
}
const work = [...pieces.values()];

/** What is wrong with a figure in this state, or nothing. */
function wrong([k, s, net]) {
  const r = figures[k](s, net), ys = [...(r.sound ? [r.sound] : []), ...(r.lines ?? []).map(l => l.y)];
  return r.trouble || (!ys.length && r.sound !== null) || ys.some(y => !y.length || y.some(v => !Number.isFinite(v))) ? `${r.trouble}` : '';
}
const ONCE = !process.env.ANEW;
function tried(f) { keep(ONCE, f[1] === START ? c[f[0]]?.lineNets : []); try { return wrong(f); } catch (e) { if (e !== UNLIKE) return e.message; } keep(false); try { return wrong(f); } catch (e) { return e.message; } }
if (process.send) process.on('message', i => {
  const bad = work[i].flatMap(f => { const w = tried(f), [k, s, net] = f; return w ? [`FAIL ${k} ${net ?? `with the knobs at ${Object.values(s.at)[0]}`} ${w}`] : []; });
  keep(false); process.send(bad);
});
else {
  // a share has whole pieces, so that no two computers solve the same circuit
  const [, nth, of] = /^(\d+)of(\d+)$/.exec(part ?? '1of1') ?? [], todo = [...work.keys()].filter(i => i % of === nth - 1), count = todo.flatMap(i => work[i]).length; let bad = 0, left = todo.length;
  if (!left) { console.log(`FAIL no such share of the figures: ${part}`); process.exit(1); }
  await Promise.all(Array.from({ length: +(process.env.SYNTH_CORES ?? 8) }, () => new Promise(done => {
    const child = fork(fileURLToPath(import.meta.url), [on]), give = () => todo.length ? child.send(todo.shift()) : child.disconnect();
    child.on('message', found => { left--; bad += found.length; for (const f of found) console.log(f); give(); }); child.on('exit', done); give();
  })));
  console.log(bad || left ? `FAIL ${left ? `${left} pieces weren't tried` : ''}` : `ok  ${count} figures`); process.exit(bad || left ? 1 : 0);
}
