// Makes an article one HTML file that needs nothing else: node learn/build.mjs bassr81 [OUT]   (CHECK=1: only reads and checks)
// A page of the guide is made the same way: node learn/build.mjs guide/volts. LINKS=file.json says where the other pages are, by name; without it they are beside this one.
// {claims.name:2} is a calculated number with two decimals (:a without its sign, :-2 rounded to hundreds). [^name] or [^name p. 5] is a reference.
import { readFileSync as read, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname, resolve, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { stamp } from './engine/stamp.mjs';
const here = dirname(fileURLToPath(import.meta.url)), synth = process.argv[2], out = resolve(process.argv[3] ?? `${here}/../target/learn/${synth}.html`), dir = `${here}/${synth}`, guide = synth.startsWith('guide/');
const stop = why => { console.error(`FAIL ${synth}: ${why}`); process.exit(1); };
const claims = JSON.parse(read(`${dir}/claims.json`, 'utf8')), refs = JSON.parse(read(`${dir}/references.json`, 'utf8')); let page = read(`${dir}/article.html`, 'utf8');

if (claims.made_from !== stamp(synth)) stop(`its numbers are out of date: run node learn/${synth}/claims.mjs`); delete claims.made_from;

// numbers
const used = new Set();
page = page.replace(/\{(\w+)\.(\w+)(?::(-?\d*)(a?))?\}/g, (_, a, b, d, abs) => {
  let v = claims[a]?.[b]; if (typeof v !== 'number') stop(`no calculated number ${a}.${b}`); used.add(a); if (abs) v = Math.abs(v);
  const n = d === undefined || d === '' ? 0 : +d, r = n < 0 ? Math.round(v / 10 ** -n) * 10 ** -n : v; return r.toLocaleString('en', { minimumFractionDigits: Math.max(0, n), maximumFractionDigits: Math.max(0, n) }).replace('-', '−');
});
// references, numbered as they are first used; the same one with another page is the same number
const order = [], uses = {};
page = page.replace(/\[\^([\w-]+)(?: ([^\]]+))?\]/g, (_, k, where) => { if (!refs[k]) stop(`no reference ${k}`); if (!order.includes(k)) order.push(k); const n = order.indexOf(k) + 1; (uses[k] ??= []).push(`u-${k}-${(uses[k]?.length ?? 0) + 1}`); return `<sup class="ref"><a href="#r-${k}" id="${uses[k].at(-1)}">[${n}${where ? `, ${where}` : ''}]</a></sup>`; });
for (const k of Object.keys(refs)) if (!order.includes(k)) stop(`the reference ${k} is never used`);
page = page.replace('<!--references-->', `<ol class="refs">${order.map(k => `<li id="r-${k}">${refs[k]} <span class="back">${uses[k].map((u, i) => `<a href="#${u}" aria-label="Back to where it is used, ${i + 1}">${uses[k].length > 1 ? String.fromCharCode(97 + i % 26) : '↑'}</a>`).join(' ')}</span></li>`).join('')}</ol>`);
// the guide: its lessons' titles are in path.mjs, a lesson that has a section is ready, and pages link by name: page:volts, lesson:capacitor, article:drumr80#metal
if (guide) {
  const { PARTS, LESSONS, CLOSING } = await import('./guide/path.mjs'), links = process.env.LINKS ? JSON.parse(read(process.env.LINKS, 'utf8')) : {}, own = synth.slice(6), at = new Map(LESSONS.map((l, i) => [l.id, { ...l, n: i + 1 }]));
  const sections = p => existsSync(`${here}/guide/${p}/article.html`) ? [...read(`${here}/guide/${p}/article.html`, 'utf8').matchAll(/<section id="([\w-]+)"/g)].map(m => m[1]) : [], ready = new Map(PARTS.flatMap(([p]) => sections(p).map(l => [l, p])));
  const to = (p, l = '') => p === own ? l || '#top' : `${links[p] ?? `${p}.html`}${l}`, lesson = id => { if (!ready.has(id)) stop(`the lesson ${id} isn't ready`); return to(ready.get(id), `#${id}`); };
  page = page.replace(/<section id="([\w-]+)">/g, (all, id) => { const l = at.get(id); if (l?.part !== own) stop(`the path has no lesson ${id} here`); return `${all}\n<h2><span class="number">${l.n}</span> ${l.title}</h2>`; })
    .replace(/href="(page|lesson|article):([\w-]+)(#[\w-]+)?"/g, (_, kind, name, where = '') => `href="${kind === 'page' ? to(name) : kind === 'lesson' ? lesson(name) : `${links[name] ?? `../${name}.html`}${where}`}"`)
    .replace('<!--guide-->', () => { const row = l => { const n = `<i><b>${at.get(l.id).n}</b></i><span>${l.title}</span>`; return ready.has(l.id) ? `<li><a href="${lesson(l.id)}" data-lesson="${l.id}">${n}</a></li>` : `<li><span>${n.replace(/<\/?span>/g, '')}</span></li>`; }, part = ([p, name]) => `<h3>${name}</h3><ol class="lessons">${LESSONS.filter(l => l.part === p).map(row).join('')}</ol>`, has = ([p]) => LESSONS.some(l => l.part === p && ready.has(l.id)); return `<details class="all" open><summary>Lessons</summary>${PARTS.filter(has).map(part).join('')}<details><summary>Still to come</summary>${PARTS.filter(p => !has(p)).map(part).join('')}<p>${CLOSING.title}</p></details></details>`; });
}
// contents
const heads = [...page.matchAll(/<h2 id="([\w-]+)">(.*?)<\/h2>/g)]; page = page.replace('<!--contents-->', `<ol>${heads.map(h => `<li><a href="#${h[1]}">${h[2]}</a></li>`).join('')}</ol>`);
for (const [, id] of page.matchAll(/href="#([\w-]+)"/g)) if (!page.includes(`id="${id}"`)) stop(`nothing is called #${id}`);
// the program: each module a function, those it needs before it
const seen = new Map(), given = new Map(), bundle = [], from = (file, f) => f.startsWith('@/') ? `${dir}/${f.slice(2)}` : resolve(dirname(file), f);
const take = file => {
  if (seen.has(file)) return seen.get(file); let s = read(file, 'utf8'); let name = `m_${basename(file, '.js')}`; while ([...seen.values()].includes(name)) name += '_'; const gives = []; seen.set(file, name);
  s = s.replace(/^import \* as (\w+) from '(.+?)';/gm, (_, n, f) => `const ${n} = ${take(from(file, f))};`).replace(/^import \{(.+?)\} from '(.+?)';/gm, (_, n, f) => { const m = take(from(file, f)); for (const x of n.split(',').map(x => x.trim().split(' as ')[0])) if (!given.get(m).includes(x)) stop(`${basename(file)} asks ${m} for ${x}, which it doesn't export in a statement of its own`); return `const {${n.replaceAll(' as ', ': ')}} = ${m};`; })
    .replace(/^export (const|function|class) (\w+)/gm, (_, k, n) => { gives.push(n); return `${k} ${n}`; });
  if (/^(import|export) |; import /m.test(s)) stop(`the build doesn't understand an import or export in ${basename(file)}`);
  given.set(name, gives); bundle.push(`const ${name} = (() => {\n${s}\nreturn { ${gives.join(', ')} };\n})();`); return name;
};
take(`${here}/engine/${guide ? 'guide' : 'page'}.js`); const program = bundle.join('\n'); if (program.includes('</script')) stop('the program would end its own tag');
const data = (f, type) => `data:${type};base64,${read(f).toString('base64')}`;
const fonts = [['Saira', 'saira-regular', 400], ['Saira', 'saira-semibold', 600], ['Michroma', 'michroma', 400]].map(([family, n, w]) => `@font-face{font-family:${family};font-weight:${w};font-display:swap;src:url(${data(`${here}/../site/fonts/${n}.woff2`, 'font/woff2')}) format("woff2")}`).join('');
page = page.replace(/src="picture:([^"]+)"/g, (_, f) => `src="${data(`${here}/../${f}`, 'image/png')}"`).replace('/*style*/', () => fonts + read(`${here}/engine/page.css`, 'utf8') + (guide ? read(`${here}/engine/guide.css`, 'utf8') : '')).replace('<!--program-->', () => `<script id="engine">${program}</script>`);
for (const k of Object.keys(claims)) if (!used.has(k)) console.log(`note: the calculated ${k} isn't used in the text`);
if (/[{[]\^?\w+\.\w+[:}]/.test(page.split('<script')[0].replace(/<style[\s\S]*?<\/style>/g, ''))) stop('something was left unfilled');
if (process.env.CHECK) console.log(`ok  ${synth}: ${order.length} references, ${guide ? page.match(/<section id=/g).length + ' lessons' : heads.length + ' sections'}`); else { mkdirSync(dirname(out), { recursive: true }); writeFileSync(out, page); console.log(`${out}  ${(page.length / 1024).toFixed(0)} KB, ${order.length} references`); }
