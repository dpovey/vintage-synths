// Every figure at the knobs' ends and with every wire probed: it has to settle and give numbers. node learn/checks/figures.mjs bassr81
// Runs as eight processes, or as many as SYNTH_CORES says; with a job's number as second argument, only that one. With 2of3, the second third of the figures.
import { execFile } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const [on, ...more_words] = process.argv.slice(2), share = /^(\d+)of(\d+)$/.exec(more_words.find(w => w.includes('of'))), mine = more_words.find(w => !w.includes('of')), { figures } = await import(`../${on}/figures.js`), c = await import(`../${on}/circuits.js`), { START } = await import(`../${on}/start.js`);
const { more = {} } = await import(`../${on}/start.js`);
const JOBS = +(process.env.SYNTH_CORES ?? 8), turned = x => ({ ...START, at: Object.fromEntries(Object.keys(START.at).map(n => [n, x])) });
const all = Object.keys(figures).flatMap(k => [[k, START], [k, turned(0)], [k, turned(1)], ...(more[k] ?? []).map(s => [k, { ...START, ...s }]), ...(c[k] ? [...new Set(c[k].lineNets)].map(net => [k, START, net]) : [])]).filter((_, i) => !share || i % share[2] === share[1] - 1);
if (!all.length || (share && (+share[1] < 1 || +share[1] > +share[2]))) { console.log(`FAIL no such share of the figures: ${process.argv.slice(3).join(' ')}`); process.exit(1); }
if (mine) {
  let bad = 0;
  all.forEach(([k, s, net], i) => { if (i % JOBS !== +mine) return; const what = `${k} ${net ?? `with the knobs at ${Object.values(s.at)[0]}`}`; try { const r = figures[k](s, net), ys = [...(r.sound ? [r.sound] : []), ...(r.lines ?? []).map(l => l.y)]; if (r.trouble || (!ys.length && r.sound !== null) || ys.some(y => !y.length || y.some(v => !Number.isFinite(v)))) { bad++; console.log('FAIL', what, r.trouble); } } catch (e) { bad++; console.log('FAIL', what, e.message); } });
  process.exit(bad ? 1 : 0);
}
let bad = false; await Promise.all([...Array(JOBS).keys()].map(i => new Promise(ok => execFile(process.execPath, [fileURLToPath(import.meta.url), on, i, ...(share ? [share[0]] : [])], (e, out) => { if (e) bad = true; if (out) console.log(out.trim()); ok(); }))));
console.log(bad ? 'FAIL' : `ok  ${all.length} figures`); process.exit(bad ? 1 : 0);
