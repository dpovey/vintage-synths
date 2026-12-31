// Makes an article one HTML file that needs nothing else: node learn/build.mjs bassr81 [OUT]   (CHECK=1: only reads and checks)
// {claims.name:2} is a calculated number with two decimals (:a without its sign, :-2 rounded to hundreds). [^name] or [^name p. 5] is a reference.
import { readFileSync as read, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, resolve, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { stamp } from './engine/stamp.mjs';
const here = dirname(fileURLToPath(import.meta.url)), synth = process.argv[2], out = resolve(process.argv[3] ?? `${here}/../target/learn/${synth}.html`), dir = `${here}/${synth}`;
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
// contents
const heads = [...page.matchAll(/<h2 id="([\w-]+)">(.*?)<\/h2>/g)]; page = page.replace('<!--contents-->', `<ol>${heads.map(h => `<li><a href="#${h[1]}">${h[2]}</a></li>`).join('')}</ol>`);
for (const [, id] of page.matchAll(/href="#([\w-]+)"/g)) if (!page.includes(`id="${id}"`)) stop(`nothing is called #${id}`);
// the program: each module a function, those it needs before it
const seen = new Map(), given = new Map(), bundle = [], from = (file, f) => f.startsWith('@/') ? `${dir}/${f.slice(2)}` : resolve(dirname(file), f);
const take = file => {
  if (seen.has(file)) return seen.get(file); let s = read(file, 'utf8'); const name = `m_${basename(file, '.js')}`, gives = []; seen.set(file, name);
  s = s.replace(/^import \* as (\w+) from '(.+?)';/gm, (_, n, f) => `const ${n} = ${take(from(file, f))};`).replace(/^import \{(.+?)\} from '(.+?)';/gm, (_, n, f) => { const m = take(from(file, f)); for (const x of n.split(',').map(x => x.trim().split(' as ')[0])) if (!given.get(m).includes(x)) stop(`${basename(file)} asks ${m} for ${x}, which it doesn't export in a statement of its own`); return `const {${n.replaceAll(' as ', ': ')}} = ${m};`; })
    .replace(/^export (const|function|class) (\w+)/gm, (_, k, n) => { gives.push(n); return `${k} ${n}`; });
  if (/^(import|export) /m.test(s)) stop(`the build doesn't understand an import or export in ${basename(file)}`);
  given.set(name, gives); bundle.push(`const ${name} = (() => {\n${s}\nreturn { ${gives.join(', ')} };\n})();`); return name;
};
take(`${here}/engine/page.js`); const program = bundle.join('\n'); if (program.includes('</script')) stop('the program would end its own tag');
const data = (f, type) => `data:${type};base64,${read(f).toString('base64')}`;
const fonts = [['book', 400], ['medium', 500]].map(([n, w]) => `@font-face{font-family:Jost;font-weight:${w};font-display:swap;src:url(${data(`${here}/../site/fonts/jost-${n}.woff2`, 'font/woff2')}) format("woff2")}`).join('');
page = page.replace(/src="picture:([^"]+)"/g, (_, f) => `src="${data(`${here}/../${f}`, 'image/png')}"`).replace('/*style*/', () => fonts + read(`${here}/engine/page.css`, 'utf8')).replace('<!--program-->', () => `<script id="engine">${program}</script>`);
for (const k of Object.keys(claims)) if (!used.has(k)) console.log(`note: the calculated ${k} isn't used in the text`);
if (/[{[]\^?\w+\.\w+[:}]/.test(page.split('<script')[0].replace(/<style[\s\S]*?<\/style>/g, ''))) stop('something was left unfilled');
if (process.env.CHECK) console.log(`ok  ${synth}: ${order.length} references, ${heads.length} sections`); else { mkdirSync(dirname(out), { recursive: true }); writeFileSync(out, page); console.log(`${out}  ${(page.length / 1024).toFixed(0)} KB, ${order.length} references`); }
