// The article's figures: drawings that can be touched, knobs, scopes, and the pattern to hear. The calculating is done in a worker.
import { draw, shown, called } from './draw.js';
// What belongs to one article is in its own folder, @ here: the drawings, how the knobs stand, what a figure calculates, and its knobs and sounds.
import * as circuits from '@/circuits.js';
import { START } from '@/start.js';
import { figures } from '@/figures.js';
import { controls as own, hear as listening, slow, workers as many } from '@/controls.js';

if (typeof document === 'undefined') onmessage = e => { const { id, fig, state, probe } = e.data; let r; try { r = figures[fig](state, probe); } catch (x) { r = { lines: [], reads: '', trouble: 1, error: String(x) }; } postMessage({ id, ...r }); };
else {
  const $ = (q, at = document) => at.querySelector(q), $$ = (q, at = document) => [...at.querySelectorAll(q)];
  const make = (tag, more = {}, ...kids) => { const { data, ...m } = more, e = Object.assign(document.createElement(tag), m); Object.assign(e.dataset, data); e.append(...kids); return e; };
  const code = $('#engine').textContent, waiting = new Map(); let count = 0;
  const hire = () => { try { const w = new Worker(URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))); w.onmessage = e => { waiting.get(e.data.id)?.(e.data); waiting.delete(e.data.id); }; return w; } catch { return null; } };
  const workers = Array.from({ length: many }, hire), jobs = new Map();
  /** Calculates in a worker, or here where the page may not start one. */
  const ask = (fig, state, probe, w = 0) => new Promise(done => { const id = ++count, ok = r => { jobs.delete(id); done(r); }, job = { id, fig, state: JSON.parse(JSON.stringify(state)), probe }; if (workers[w]) { waiting.set(id, ok); jobs.set(id, { job, w }); workers[w].postMessage(job); } else setTimeout(() => ok(figures[fig](job.state, probe))); });
  /** Ends what worker `w` calculates for a figure, whose answer is no longer wanted; its other jobs begin again in a new one. */
  const drop = (fig, w) => { if (!workers[w]) return; workers[w].terminate(); workers[w] = hire(); for (const [id, x] of [...jobs]) if (x.w === w) { if (x.job.fig === fig) { const ok = waiting.get(id); waiting.delete(id); ok({ dropped: true }); } else workers[w].postMessage(x.job); } };

  const state = { set: {}, ...JSON.parse(JSON.stringify(START)) }, parts = new Map(Object.entries(circuits).flatMap(([k, s]) => s.parts.map(p => [p.id, { p, sheet: k }])));
  const figs = $$('figure[data-sheet]').map(el => ({ el, k: el.dataset.sheet, probe: null, ghost: null, seen: false, stale: true }));
  const changed = () => Object.keys(state.values).length > 0;

  /* ---- the scope ---- */
  const eng = (v, unit) => `${(+v.toPrecision(3)).toLocaleString('en', { maximumFractionDigits: 3 }).replace('-', '−')} ${unit}`;
  function scope(f) {
    const holder = $('.scope', f.el), r = f.last; if (!r) return;
    const W = Math.max(280, holder.clientWidth), each = 92, H = r.lines.length * each + 20, L = 8, cv = $('canvas', holder), d = devicePixelRatio || 1, g = cv.getContext('2d'), css = getComputedStyle(holder), col = n => css.getPropertyValue(n).trim();
    cv.width = W * d; cv.height = H * d; cv.style.height = `${H}px`; g.setTransform(d, 0, 0, d, 0, 0); g.clearRect(0, 0, W, H); g.font = '400 13px Jost, Futura, sans-serif';
    const sec = Math.max(...r.lines.map(l => l.y.length * l.h)), w = W - 2 * L; let words = [];
    r.lines.forEach((l, n) => {
      const top = n * each + 22, h = each - 32, old = f.ghost?.lines[n], both = old ? [l, old] : [l], tr = v => l.log ? Math.log(Math.max(v, 1e-9)) : v; let a = Infinity, b = -Infinity;
      for (const t of both) for (const v of t.y) { const x = tr(v); if (x < a) a = x; if (x > b) b = x; }
      const least = l.log ? 0.1 : l.unit === 'mV' ? 0.5 : 0.02; if (b - a < least) { const m = (a + b) / 2; a = m - least / 2; b = m + least / 2; }
      const Y = v => top + h - (tr(v) - a) / (b - a) * h;
      g.fillStyle = col('--trace-back'); g.fillRect(L, top - 3, w, h + 6);
      const plot = (t, colour, wide) => {
        g.strokeStyle = colour; g.lineWidth = wide; g.lineJoin = 'round'; g.beginPath(); const N = t.y.length, per = N * t.h / sec * w / N;
        if (per > 0.34) t.y.forEach((v, i) => g[i ? 'lineTo' : 'moveTo'](L + i * per, Y(v)));
        else { let px = -1, lo = 0, hi = 0; t.y.forEach((v, i) => { const x = Math.floor(i * per); if (x !== px) { if (px >= 0) { g.lineTo(L + px, Y(lo)); g.lineTo(L + px, Y(hi)); } px = x; lo = hi = v; } else { lo = Math.min(lo, v); hi = Math.max(hi, v); } }); }
        g.stroke();
      };
      if (old) plot(old, col('--ghost'), 1.2); plot(l, l.probe ? col('--hot') : l.main ? col('--trace') : col('--ink'), l.main ? 1.8 : 1.4);
      let lo = Infinity, hi = -Infinity; for (const v of l.y) { if (v < lo) lo = v; if (v > hi) hi = v; }
      const name = l.name || f.probeName, range = `${eng(lo, l.unit)} to ${eng(hi, l.unit)}`; words.push(`${name}: ${range}`);
      g.fillStyle = l.probe || !l.name ? col('--hot') : col('--ink'); g.fillText(name, L, top - 8); g.fillStyle = col('--quiet'); g.textAlign = 'right'; g.fillText(range, W - L, top - 8); g.textAlign = 'left';
    });
    g.fillStyle = col('--quiet'); g.fillText('0', L, H - 3); g.textAlign = 'right'; g.fillText(`${+(sec * 1e3).toPrecision(3)} ms`, W - L, H - 3); g.textAlign = 'left';
    cv.setAttribute('aria-label', words.join('. '));
  }
  async function calculate(f) {
    if (f.busy) { f.again = true; if (performance.now() - f.since > 3000) drop(f.k, slow.includes(f.k) ? 1 : 0); return; } f.busy = true; f.since = performance.now(); f.stale = false; f.el.classList.add('busy');
    const mine = { ...state, values: { ...state.values } }, probe = f.probe, w = slow.includes(f.k) ? 1 : 0;
    const as = JSON.stringify([{ ...mine, values: {} }, probe]), before = () => f.built?.as === as ? f.built.r : ask(f.k, { ...mine, values: {} }, probe ?? undefined, w).then(r => r.dropped ? r : (f.built = { as, r }).r);   // as the maker built it: only the knobs change that
    const [r, was] = await Promise.all([ask(f.k, mine, probe ?? undefined, w), changed() ? before() : null]);
    if (r.dropped || was?.dropped) { f.busy = f.again = false; return calculate(f); }
    f.last = r; f.ghost = was; r.lines.forEach(l => { if (!l.name) l.probe = true; }); f.busy = false; f.el.classList.remove('busy');
    $('.reads', f.el).textContent = r.trouble ? 'With these values the calculation doesn’t settle. Put a part back.' : r.reads + (was ? ` Grey: ${START.grey ?? `as ${START.maker ?? 'Roland'} built it`}.` : '');
    scope(f); if (f.again) { f.again = false; calculate(f); }
  }
  let timer; const refresh = () => { figs.forEach(f => f.stale = true); clearTimeout(timer); timer = setTimeout(() => figs.filter(f => f.seen).forEach(calculate), 90); };

  /* ---- a part's card ---- */
  const card = make('aside', { className: 'card', hidden: true }); card.setAttribute('role', 'dialog'); card.setAttribute('aria-label', 'Part'); let opener;
  const close = (back = false) => { card.hidden = true; $$('.on').forEach(e => e.classList.remove('on')); if (back) opener?.()?.focus(); };
  function place(f, el) {
    f.el.append(card); card.hidden = false; card.style.left = card.style.top = ''; if (innerWidth < 760) return;
    const box = f.el.getBoundingClientRect(), r = el.getBoundingClientRect(), w = card.offsetWidth, h = card.offsetHeight; let x = r.right + 14; if (x + w > innerWidth - 12) x = Math.max(12, r.left - w - 14);
    const y = Math.min(Math.max(r.top - 20, 12), Math.max(12, innerHeight - h - 12)); card.style.left = `${x - box.left}px`; card.style.top = `${y - box.top}px`;
  }
  const KIND = { R: 'resistor', C: 'capacitor', Q: 'transistor', J: 'field-effect transistor', U: 'unijunction transistor', D: 'diode', P: 'potentiometer', A: 'op-amp', G: 'voltage-controlled amplifier', S: 'switch, 4066', B: 'buffer', K: 'comparator', I: 'inverter', N: 'NAND gate', L: 'bucket-brigade delay line', W: 'switch' };
  function open(f, id, keep) {
    const { p } = parts.get(id), el = $(`[data-part="${id}"]`, f.el); if (!keep) opener = () => $(`[data-part="${id}"]`, f.el); $$('.on').forEach(e => e.classList.remove('on')); el.classList.add('on');
    const v = shown(p, state.values), kind = p.xor ? 'exclusive-or gate' : p.t === 'Q' ? `${p.pnp ? 'PNP' : 'NPN'} ${KIND.Q}` : p.trim ? 'trimmer' : p.t === 'I' && p.up !== p.down ? 'Schmitt trigger' : KIND[p.t];
    const shut = make('button', { type: 'button', className: 'shut', textContent: '×', onclick: () => close(true) }); shut.setAttribute('aria-label', 'Close');
    card.replaceChildren(shut, make('h4', { textContent: called(p) }), make('p', { className: 'kind', textContent: [kind, v].filter(Boolean).join(', ') }), make('p', { textContent: p.says })); if (p.note) card.append(make('p', { className: 'note', textContent: p.note }));
    const knob = p.knob && state.at[p.knob] !== undefined;
    if (knob) card.append(knobRow(p.knob));
    else if ((p.t === 'R' && !p.trim) || p.t === 'C') {
      const now = make('output', { textContent: v }), s = make('input', { type: 'range', min: -1, max: 1, step: 0.01, value: Math.log10((state.values[id] ?? p.v) / p.v) }); s.setAttribute('aria-label', `Value of ${called(p)}`);
      const put = make('button', { type: 'button', textContent: 'Put back', hidden: state.values[id] === undefined, onclick: () => { change(id, undefined); open(f, id, true); } });
      s.oninput = () => { const x = Math.abs(s.value) < 0.025 ? undefined : +(p.v * 10 ** s.value).toPrecision(2); change(id, x); now.textContent = shown(p, state.values); $('.kind', card).textContent = [kind, now.textContent].join(', '); put.hidden = x === undefined; $(`[data-part="${id}"]`, f.el)?.classList.add('on'); s.setAttribute('aria-valuetext', now.textContent); };
      card.append(make('label', { className: 'turn' }, make('span', { textContent: 'Change it' }), s, now), put);
    }
    if (!keep) place(f, el); $('.shut', card).focus({ preventScroll: true });
  }
  function change(id, v) { if (v === undefined) delete state.values[id]; else state.values[id] = v; render(figs.find(f => f.k === parts.get(id).sheet)); told(); refresh(); }
  function told() {
    const bar = $('#changed'), ids = Object.keys(state.values); bar.hidden = !ids.length;
    bar.replaceChildren(make('span', { textContent: `Changed: ${ids.map(i => `${called(parts.get(i).p)} ${shown(parts.get(i).p, state.values)}`).join(', ')}` }), make('button', { type: 'button', textContent: 'Put all back', onclick: () => { state.values = {}; figs.forEach(render); close(); told(); refresh(); } }));
  }

  /* ---- knobs and choices ---- */
  function knobRow(name) {
    const s = make('input', { type: 'range', min: 0, max: 1, step: 0.01, value: state.at[name], data: { knob: name } }), out = make('output', { textContent: Math.round(state.at[name] * 10 * 10) / 10 });
    s.oninput = () => { state.at[name] = +s.value; $$(`[data-knob="${name}"]`).forEach(o => { if (o !== s) o.value = s.value; o.parentElement.querySelector('output').textContent = Math.round(s.value * 100) / 10; }); refresh(); };
    return make('label', { className: 'turn' }, make('span', { textContent: name }), s, out);
  }
  const press = (label, on, act) => { const b = make('button', { type: 'button', textContent: label, className: 'press' }); const show = v => b.setAttribute('aria-pressed', v); show(on); b.onclick = () => { const v = b.getAttribute('aria-pressed') !== 'true'; act(v, b); show(v); refresh(); }; return b; };
  const group = (label, ...kids) => { const g = make('div', { className: 'choice' }, make('span', { textContent: label }), make('div', {}, ...kids)); g.setAttribute('role', 'group'); g.setAttribute('aria-label', label); return g; };
  const pick = (label, list, key) => { const bs = list.map(([t, v]) => { const b = make('button', { type: 'button', textContent: t, className: 'press' }); b.setAttribute('aria-pressed', state[key] === v); b.onclick = () => { state[key] = v; bs.forEach(o => o.setAttribute('aria-pressed', o === b)); refresh(); }; return b; }); return group(label, ...bs); };
  /** A choice that also moves switches in the drawings: kept in state.set. */
  const throws = [], flip = (key, v) => { state.set[key] = v; figs.forEach(render); throws.forEach(f => f()); refresh(); }, toss = (label, list, key = label) => { const bs = list.map(([t, v]) => { const b = make('button', { type: 'button', textContent: t, className: 'press' }); b.onclick = () => flip(key, v); return [b, v]; }); const show = () => bs.forEach(([b, v]) => b.setAttribute('aria-pressed', state.set[key] === v)); throws.push(show); show(); return group(label, ...bs.map(b => b[0])); };
  /** What a figure last calculated, once it is up to date; `built`: with the maker's parts. */
  const latest = async (k, built) => { const f = figs.find(f => f.k === k); if (f.stale) calculate(f); while (f.stale || f.busy) await new Promise(ok => setTimeout(ok, 20)); return built ? f.ghost : f.last; };
  const kit = { state, make, $, $$, group, press, pick, toss, flip, knobRow, refresh, ask, changed, latest }, controls = own(kit);

  /* ---- the drawings ---- */
  function render(f) { const h = $('.drawing', f.el), x = h.scrollLeft; h.innerHTML = draw(circuits[f.k], f.el.dataset.title, state.values, state.set); h.scrollLeft = x; probe(f); }
  function probe(f) { $$('.wire', f.el).forEach(w => w.classList.toggle('probed', w.dataset.net === f.probe)); $('.unprobe', f.el).hidden = !f.probe; }
  for (const f of figs) {
    const off = make('button', { type: 'button', className: 'unprobe', textContent: 'Take the probe off', hidden: true, onclick: () => { f.probe = null; probe(f); calculate(f); } }), cv = make('canvas'); cv.setAttribute('role', 'img');
    const bench = make('div', { className: 'bench' }, make('div', { className: 'controls' }, ...(controls[f.k]?.() ?? [])), make('div', { className: 'scope' }, cv, make('p', { className: 'under' }, make('span', { className: 'reads', textContent: 'Calculating…' }), off)));
    const cap = $('figcaption', f.el); const d = make('div', { className: 'drawing', tabIndex: -1 }); f.el.insertBefore(make('p', { className: 'swipe', textContent: 'The drawing goes on to the right.' }), cap); f.el.insertBefore(d, cap); f.el.insertBefore(bench, cap); render(f);
    const large = make('button', { type: 'button', className: 'larger', textContent: 'Larger drawing', hidden: true, onclick: () => { const on = d.classList.toggle('full'); large.textContent = on ? 'Whole drawing' : 'Larger drawing'; } }); f.el.insertBefore(large, d);
    new ResizeObserver(() => { const s = $('.sheet', d); if (!d.classList.contains('full')) large.hidden = s.clientWidth > .8 * s.getAttribute('width'); }).observe(d);
    d.addEventListener('click', e => { const part = e.target.closest('.part'), wire = e.target.closest('.wire'); if (part) return open(f, part.dataset.part); if (!wire) return close(); f.probe = f.probe === wire.dataset.net ? null : wire.dataset.net; f.probeName = 'The wire you touched'; probe(f); calculate(f); });
    d.addEventListener('keydown', e => { const part = e.target.closest?.('.part'); if (part && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); open(f, part.dataset.part); } });
    new IntersectionObserver(es => es.forEach(e => { f.seen = e.isIntersecting; if (f.seen && f.stale) calculate(f); }), { rootMargin: '300px' }).observe(f.el);
    new ResizeObserver(() => scope(f)).observe($('.scope', f.el));
  }
  addEventListener('keydown', e => { if (e.key === 'Escape' && !card.hidden) close(true); });
  document.addEventListener('click', e => { const a = e.target.closest('[data-try]'); if (!a) return; const t = JSON.parse(a.dataset.try), f = figs.find(f => f.k === t.fig); Object.assign(state.values, t.values ?? {}); if (t.set) { Object.assign(state.set, t.set); throws.forEach(f => f()); } for (const [k, v] of Object.entries(t.at ?? {})) { state.at[k] = v; $$(`[data-knob="${k}"]`).forEach(o => { o.value = v; o.parentElement.querySelector('output').textContent = v * 10; }); } figs.forEach(render); told(); refresh(); $('.bench', f.el).scrollIntoView({ block: 'center' }); });
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => figs.forEach(scope)); document.fonts?.ready.then(() => figs.forEach(scope));

  const hear = $('#hear'); if (hear) listening(hear, kit);
}
