// The article's figures: drawings that can be touched, knobs, scopes, and the pattern to hear. The calculating is done in a worker.
import { draw, shown, called } from './draw.js';
import * as circuits from '../bassr81/circuits.js';
import { START } from '../bassr81/start.js';
import { figures } from '../bassr81/figures.js';

if (typeof document === 'undefined') onmessage = e => { const { id, fig, state, probe } = e.data; let r; try { r = figures[fig](state, probe); } catch (x) { r = { lines: [], reads: '', trouble: 1, error: String(x) }; } postMessage({ id, ...r }); };
else {
  const $ = (q, at = document) => at.querySelector(q), $$ = (q, at = document) => [...at.querySelectorAll(q)];
  const make = (tag, more = {}, ...kids) => { const { data, ...m } = more, e = Object.assign(document.createElement(tag), m); Object.assign(e.dataset, data); e.append(...kids); return e; };
  const code = $('#engine').textContent, waiting = new Map(); let count = 0;
  const hire = () => { try { const w = new Worker(URL.createObjectURL(new Blob([code], { type: 'text/javascript' }))); w.onmessage = e => { waiting.get(e.data.id)?.(e.data); waiting.delete(e.data.id); }; return w; } catch { return null; } };
  const workers = [hire(), hire()];
  /** Calculates in a worker, or here where the page may not start one. */
  const ask = (fig, state, probe, w = 0) => new Promise(ok => { const id = ++count, job = { id, fig, state: JSON.parse(JSON.stringify(state)), probe }; if (workers[w]) { waiting.set(id, ok); workers[w].postMessage(job); } else setTimeout(() => ok(figures[fig](job.state, probe))); });

  const state = JSON.parse(JSON.stringify(START)), parts = new Map(Object.entries(circuits).flatMap(([k, s]) => s.parts.map(p => [p.id, { p, sheet: k }])));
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
    if (f.busy) { f.again = true; return; } f.busy = true; f.stale = false; f.el.classList.add('busy');
    const mine = { ...state, values: { ...state.values } }, probe = f.probe, w = f.k === 'amplifier' ? 1 : 0;
    const [r, was] = await Promise.all([ask(f.k, mine, probe ?? undefined, w), changed() ? ask(f.k, { ...mine, values: {} }, probe ?? undefined, w) : null]);
    f.last = r; f.ghost = was; r.lines.forEach(l => { if (!l.name) l.probe = true; }); f.busy = false; f.el.classList.remove('busy');
    $('.reads', f.el).textContent = r.trouble ? 'With these values the calculation doesn’t settle. Put a part back.' : r.reads + (was ? ' Grey: as Roland built it.' : '');
    scope(f); if (f.again) { f.again = false; calculate(f); }
  }
  let timer; const refresh = () => { figs.forEach(f => f.stale = true); clearTimeout(timer); timer = setTimeout(() => figs.filter(f => f.seen).forEach(calculate), 90); };

  /* ---- a part's card ---- */
  const card = make('aside', { className: 'card', hidden: true }); card.setAttribute('role', 'dialog'); card.setAttribute('aria-label', 'Part'); let opener;
  const close = (back = false) => { card.hidden = true; $$('.on').forEach(e => e.classList.remove('on')); if (back) opener?.focus(); };
  function place(f, el) {
    f.el.append(card); card.hidden = false; card.style.left = card.style.top = ''; if (innerWidth < 760) return;
    const box = f.el.getBoundingClientRect(), r = el.getBoundingClientRect(), w = card.offsetWidth, h = card.offsetHeight; let x = r.right + 14; if (x + w > innerWidth - 12) x = Math.max(12, r.left - w - 14);
    const y = Math.min(Math.max(r.top - 20, 12), Math.max(12, innerHeight - h - 12)); card.style.left = `${x - box.left}px`; card.style.top = `${y - box.top}px`;
  }
  const KIND = { R: 'resistor', C: 'capacitor', Q: 'transistor', J: 'field-effect transistor', D: 'diode', P: 'potentiometer', A: 'op-amp', G: 'voltage-controlled amplifier', S: 'switch, 4066', B: 'buffer' };
  function open(f, id, keep) {
    const { p } = parts.get(id), el = $(`[data-part="${id}"]`, f.el); if (!keep) opener = el; $$('.on').forEach(e => e.classList.remove('on')); el.classList.add('on');
    const v = shown(p, state.values), kind = p.t === 'Q' ? `${p.pnp ? 'PNP' : 'NPN'} ${KIND.Q}` : p.trim ? 'trimmer' : KIND[p.t];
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
  const accents = (from = 0) => group('Accents', ...state.accents.slice(from).map((a, i) => { const b = press(String(i + from + 1), a, v => { state.accents[i + from] = v; $$(`[data-accent="${i + from}"]`).forEach(o => o.setAttribute('aria-pressed', v)); }); b.dataset.accent = i + from; return b; }));
  const controls = {
    pitch: () => [group('Bits', ...[5, 4, 3, 2, 1, 0].map(k => press(String(k + 1), !!(state.code >> k & 1), () => { state.code ^= 1 << k; }))), group('Slide', press('On', state.slide, (v, b) => { state.slide = v; }))],
    oscillator: () => [pick('Key', [['low C', 1], ['A', 2.75], ['C, 3 octaves up', 4]], 'cv'), knobRow('TUNING')],
    filter: () => ['CUT OFF FREQ', 'RESONANCE'].map(knobRow),
    control: () => [accents(), ...['CUT OFF FREQ', 'RESONANCE', 'ENV MOD', 'DECAY', 'ACCENT'].map(knobRow)],
    amplifier: () => [accents(3), ...['CUT OFF FREQ', 'RESONANCE', 'DECAY', 'ACCENT'].map(knobRow)],
  };

  /* ---- the drawings ---- */
  function render(f) { const h = $('.drawing', f.el), x = h.scrollLeft; h.innerHTML = draw(circuits[f.k], f.el.dataset.title, state.values); h.scrollLeft = x; probe(f); }
  function probe(f) { $$('.wire', f.el).forEach(w => w.classList.toggle('probed', w.dataset.net === f.probe)); $('.unprobe', f.el).hidden = !f.probe; }
  for (const f of figs) {
    const off = make('button', { type: 'button', className: 'unprobe', textContent: 'Take the probe off', hidden: true, onclick: () => { f.probe = null; probe(f); calculate(f); } }), cv = make('canvas'); cv.setAttribute('role', 'img');
    const bench = make('div', { className: 'bench' }, make('div', { className: 'controls' }, ...controls[f.k]()), make('div', { className: 'scope' }, cv, make('p', { className: 'under' }, make('span', { className: 'reads', textContent: 'Calculating…' }), off)));
    const cap = $('figcaption', f.el); const d = make('div', { className: 'drawing', tabIndex: -1 }); f.el.insertBefore(make('p', { className: 'swipe', textContent: 'The drawing goes on to the right.' }), cap); f.el.insertBefore(d, cap); f.el.insertBefore(bench, cap); render(f);
    d.addEventListener('click', e => { const part = e.target.closest('.part'), wire = e.target.closest('.wire'); if (part) return open(f, part.dataset.part); if (!wire) return close(); f.probe = f.probe === wire.dataset.net ? null : wire.dataset.net; f.probeName = 'The wire you touched'; probe(f); calculate(f); });
    d.addEventListener('keydown', e => { const part = e.target.closest?.('.part'); if (part && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); open(f, part.dataset.part); } });
    new IntersectionObserver(es => es.forEach(e => { f.seen = e.isIntersecting; if (f.seen && f.stale) calculate(f); }), { rootMargin: '300px' }).observe(f.el);
    new ResizeObserver(() => scope(f)).observe($('.scope', f.el));
  }
  addEventListener('keydown', e => { if (e.key === 'Escape' && !card.hidden) close(true); });
  document.addEventListener('click', e => { const a = e.target.closest('[data-try]'); if (!a) return; const t = JSON.parse(a.dataset.try), f = figs.find(f => f.k === t.fig); Object.assign(state.values, t.values ?? {}); for (const [k, v] of Object.entries(t.at ?? {})) { state.at[k] = v; $$(`[data-knob="${k}"]`).forEach(o => { o.value = v; o.parentElement.querySelector('output').textContent = v * 10; }); } figs.forEach(render); told(); refresh(); $('.bench', f.el).scrollIntoView({ block: 'center' }); });
  matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => figs.forEach(scope)); document.fonts?.ready.then(() => figs.forEach(scope));

  /* ---- hear it ---- */
  const hear = $('#hear');
  if (hear) {
    const NAMES = ['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'], grid = $('.steps', hear), play = $('.play', hear), tell = $('.tell', hear); let ctx, node, dirty = true, busy = false;
    $('.controls', hear).append(...['CUT OFF FREQ', 'RESONANCE', 'ENV MOD', 'DECAY', 'ACCENT'].map(knobRow));
    state.pattern.forEach((p, i) => {
      const box = (t, key) => { const b = make('button', { type: 'button', textContent: t, title: key }); b.setAttribute('aria-label', `Step ${i + 1}, ${key}`); b.setAttribute('aria-pressed', p[key]); b.onclick = () => { p[key] = !p[key]; b.setAttribute('aria-pressed', p[key]); refresh(); }; return b; };
      const sel = make('select', { onchange: () => { p.on = sel.value !== ''; if (p.on) p.note = +sel.value; refresh(); } }, make('option', { value: '', textContent: '–' }), ...[...Array(37).keys()].map(k => make('option', { value: 24 + k, textContent: NAMES[k % 12] + (Math.floor(k / 12) + 1) }))); sel.value = p.on ? p.note : ''; sel.setAttribute('aria-label', `Step ${i + 1}, note`);
      grid.append(make('div', { className: 'step' }, make('span', { textContent: i + 1 }), sel, box('Acc', 'accent'), box('Sl', 'slide')));
    });
    const sound = async () => {
      if (busy) { dirty = true; return; } busy = true; dirty = false; tell.textContent = 'Calculating every part, 192,000 times for each second of sound…';
      const t = performance.now(), r = await ask('listen', state, undefined, 1); busy = false; if (!ctx) return; if (r.trouble) { tell.textContent = 'With these values the calculation doesn’t settle. Put a part back.'; return; }
      const y = r.sound, b = ctx.createBuffer(1, y.length, r.rate), c = b.getChannelData(0), mean = y.reduce((a, v) => a + v, 0) / y.length; let top = 0; for (const v of y) top = Math.max(top, Math.abs(v - mean)); const g = Math.min(9, 0.85 / top), n = y.length; for (let i = 0; i < n; i++) c[i] = (y[i] - mean) * g * Math.min(1, i / 60, (n - i) / 240);
      const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % b.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
      tell.textContent = `${(n / r.rate).toFixed(2)} s of sound, calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`; if (dirty) sound();
    };
    play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); sound(); };
    let last = JSON.stringify([state.values, state.at, state.pattern]); setInterval(() => { const now = JSON.stringify([state.values, state.at, state.pattern]); if (now !== last) { last = now; if (ctx) sound(); } }, 250);
  }
}
