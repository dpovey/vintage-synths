// A page of the guide: finds its figures, and gives each the bench: knobs, drawings, instruments and live sound. The figures themselves are in the page's folder, @ here.
import { draw } from './draw.js';
import { Voice } from './live.js';
import { colours, eng } from './instruments.js';
import { figures } from '@/figures.js';

if (typeof document !== 'undefined') {
  const make = (tag, more = {}, ...kids) => { const { data, attr, ...m } = more, e = Object.assign(document.createElement(tag), m); Object.assign(e.dataset, data); for (const [k, v] of Object.entries(attr ?? {})) e.setAttribute(k, v); e.append(...kids); return e; };
  const calm = matchMedia('(prefers-reduced-motion: reduce)'), repaint = new Set();

  /* ---- sound: one figure at a time, and none before somebody asks ---- */
  let at, ready, own = false, now = null;
  const open = async () => {
    at ??= new AudioContext(); ready ??= (async () => {
      const code = document.querySelector('#engine').textContent, blob = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }));
      for (const url of [blob, `data:text/javascript;charset=utf-8,${encodeURIComponent(code)}`]) try { await at.audioWorklet.addModule(url); own = true; break; } catch { /* a page opened from a file may load only the second */ }
      document.documentElement.dataset.sound = own ? 'thread' : 'page';
    })(); await ready; await at.resume(); return at;
  };
  const quiet = () => { const n = now; now = null; n?.stop(); if (at) setTimeout(() => { if (!now) at.suspend(); }, 150); };
  /** Plays what `build(context, out)` makes until something else plays: it gives a function that ends it. `off` is told when it ends. */
  const play = async (build, off, level = .2) => {
    if (now) { const n = now; now = null; n.stop(); } const mine = now = { stop: () => off() }; await open(); if (now !== mine) return false;
    const out = new GainNode(at, { gain: 0 }); out.connect(at.destination); const end = build(at, out); out.gain.setTargetAtTime(level, at.currentTime + .01, .015);
    mine.stop = () => { out.gain.setTargetAtTime(0, at.currentTime, .012); setTimeout(() => { end?.(); out.disconnect(); }, 120); off(); }; return true;
  };
  /** A circuit as something to play: on the sound thread, or in the page where there is none. `told` gets what the probes read, a thousand times a second. */
  const circuit = (job, told) => {
    let node, voice; const later = [];
    return {
      build(at, out) {
        if (own) { const mine = node = new AudioWorkletNode(at, 'circuit', { numberOfInputs: 0, outputChannelCount: [1], processorOptions: JSON.parse(JSON.stringify(job())) }); mine.port.onmessage = e => { if (node === mine) told?.(e.data); }; mine.connect(out); return () => { mine.port.postMessage('end'); mine.disconnect(); if (node === mine) node = null; }; }   // it ends a little after the next may have begun
        const mine = voice = new Voice(job(), at.sampleRate), n = at.createScriptProcessor(1024, 1, 1); n.onaudioprocess = e => { mine.fill(e.outputBuffer.getChannelData(0)); const read = mine.take(); if (voice === mine) told?.(read); }; n.connect(out); return () => { n.disconnect(); if (voice === mine) voice = null; };
      },
      set(change) { node?.port.postMessage(change); voice?.set(change); },
    };
  };
  document.addEventListener('visibilitychange', () => { if (document.hidden) quiet(); }); addEventListener('keydown', e => { if (e.key === 'Escape') quiet(); });

  /* ---- controls ---- */
  const button = (text, act, more) => make('button', { type: 'button', textContent: text, onclick: act, ...more });
  /** A knob in words. `log`: it moves in powers of ten. */
  const slider = ({ label, min, max, step = 'any', value, log, show = String, on }) => {
    const is = x => log ? Math.log10(x) : x, s = make('input', { type: 'range', min: is(min), max: is(max), step: step }), out = make('output'), put = x => { s.value = is(x); told(); }, get = () => log ? 10 ** +s.value : +s.value;
    const told = () => { const t = show(get()); out.textContent = t; s.setAttribute('aria-valuetext', t); }; const name = make('span', { textContent: label }), el = make('label', { className: 'turn' }, name, out, s);
    s.oninput = () => { told(); on?.(get()); }; put(value); return { el, input: s, write(t) { out.textContent = t; s.setAttribute('aria-valuetext', t); }, name, get value() { return get(); }, set value(x) { put(x); }, told };
  };
  /** One of several: [[words, value], …]. */
  const choice = (label, list, value, on) => { const bs = list.map(([t, v]) => button(t, () => { set(v); on(v); }, { className: 'press' })), set = v => bs.forEach((b, i) => b.setAttribute('aria-pressed', list[i][1] === v)); set(value); const el = make('div', { className: 'choice', attr: { role: 'group', 'aria-label': label } }, make('span', { textContent: label }), make('div', {}, ...bs)); return { el, set, bs }; };
  const toggle = (text, on, act, more) => { const b = button(text, () => { const v = b.getAttribute('aria-pressed') !== 'true'; show(v); act(v); }, more), show = v => b.setAttribute('aria-pressed', v); show(on); return Object.assign(b, { show }); };
  /** The button that starts and stops a figure's sound. `source()` gives what to play. */
  const player = (source, { words = ['Play', 'Stop'], level, told } = {}) => {
    let on = false; const show = v => { on = v; b.textContent = words[+v]; b.setAttribute('aria-pressed', v); told?.(v); };
    const b = button(words[0], () => { if (on) return quiet(); show(true); play(source(), () => show(false), level); }, { className: 'play', attr: { 'aria-pressed': false } });
    return { el: b, get on() { return on; }, start() { if (!on) b.click(); }, stop() { if (on) quiet(); } };
  };
  /** Plays something that ends by itself after some seconds. */
  const once = (build, seconds, off) => { let t; return play(build, () => { clearTimeout(t); off?.(); }, .2).then(on => { if (on) { const mine = now; t = setTimeout(() => { if (now === mine) quiet(); }, seconds * 1000); } return on; }); };
  /** A canvas that is drawn again when its size or the colours change, if it is on the screen. */
  const screen = (label, paint, cls = 'scope') => { const c = make('canvas', { attr: { role: 'img', 'aria-label': label } }), el = make('div', { className: cls }, c), go = () => { if (c.isConnected && c.clientWidth) paint(c); }; repaint.add(go); new ResizeObserver(go).observe(c); return { el, canvas: c, paint: go }; };
  /** Runs `tick(milliseconds)` while the figure is on the screen and motion is wanted. */
  const motion = (root, tick) => { let seen = false, last = 0, frame = 0; const go = t => { frame = 0; if (!seen || calm.matches) return; tick(Math.min(100, t - last), t); last = t; frame = requestAnimationFrame(go); }, wake = () => { if (!frame && seen && !calm.matches) { last = performance.now(); frame = requestAnimationFrame(go); } }; new IntersectionObserver(e => { seen = e.at(-1).isIntersecting; wake(); }).observe(root); calm.addEventListener('change', () => { wake(); repaint.forEach(f => f()); }); };

  /* ---- a drawing with something laid over it ---- */
  const NS = 'http://www.w3.org/2000/svg', G = 13;
  /** `parts`: what a touch on each part does; the others only say what they are. `room`: units to leave free at the left, top, right and bottom. */
  const drawing = (sheet, title, { values, set, touch = {}, room = [0, 0, 0, 0] } = {}) => {
    const el = make('div', { className: 'drawing' }); let svg, over;
    const render = (values, set, s = sheet) => {
      el.innerHTML = draw(s, title, values, set); svg = el.firstChild; over = document.createElementNS(NS, 'g'); over.setAttribute('aria-hidden', 'true'); over.setAttribute('class', 'over'); svg.append(over); const [x, y, w, h] = svg.getAttribute('viewBox').split(' ').map(Number), [l, t, r, b] = room.map(v => v * G); svg.setAttribute('viewBox', `${x - l} ${y - t} ${w + l + r} ${h + t + b}`); svg.setAttribute('width', w + l + r); svg.setAttribute('height', h + t + b);
      for (const p of svg.querySelectorAll('.part')) { const f = touch[p.dataset.part]; if (f) { p.addEventListener('click', f); p.addEventListener('keydown', e => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); f(); } }); } else { p.removeAttribute('tabindex'); p.setAttribute('role', 'img'); p.classList.add('still'); } }
    };
    render(values, set); return { el, render, get svg() { return svg; }, get over() { return over; }, find: id => svg.querySelector(`[data-part="${id}"]`), wires: net => svg.querySelectorAll(`.wire[data-net="${net}"]`) };
  };
  /** Dots that move along wires as far as charge does. `lines`: each a list of points in the drawing's units. */
  const flow = (over, lines, gap = 24) => {
    const ways = lines.map(l => { const at = l.map(p => p.map(v => v * G)), legs = at.slice(1).map((b, i) => [at[i], b, Math.hypot(b[0] - at[i][0], b[1] - at[i][1])]), whole = legs.reduce((a, x) => a + x[2], 0), n = Math.max(1, Math.round(whole / gap)); return { legs, whole, moved: 0, dots: Array.from({ length: n }, () => { const c = document.createElementNS(NS, 'circle'); c.setAttribute('r', 2.8); c.setAttribute('class', 'charge'); over.append(c); return c; }) }; });
    const put = w => w.dots.forEach((c, i) => { let d = ((i * w.whole / w.dots.length + w.moved) % w.whole + w.whole) % w.whole; for (const [a, b, l] of w.legs) { if (d <= l) { c.setAttribute('cx', a[0] + (b[0] - a[0]) * d / l); c.setAttribute('cy', a[1] + (b[1] - a[1]) * d / l); break; } d -= l; } });
    ways.forEach(put); return { move(k, by) { ways[k].moved += by; put(ways[k]); }, set(k, to) { ways[k].moved = to; put(ways[k]); } };
  };
  /** A column beside a part that shows volts as a level. */
  const level = (over, { x, y, h, lo = 0, hi, marks = [] }) => { const Y = v => (y + h * (1 - (v - lo) / (hi - lo))) * G, el = document.createElementNS(NS, 'g'); el.innerHTML = `<rect class="tank" x="${x * G}" y="${y * G}" width="${G}" height="${h * G}" rx="2"/><rect class="full" x="${x * G}" width="${G}"/>${marks.map(v => `<path class="mark" d="M${x * G - 4} ${Y(v)}h${G + 8}"/>`).join('')}`; over.append(el); const full = el.querySelector('.full'); return v => { const top = Math.min(Y(v), Y(lo)); full.setAttribute('y', top); full.setAttribute('height', Math.max(0, Y(lo) - top)); }; };
  /** Words on a drawing. */
  const label = (over, x, y, cls = 'volts', side = 'start') => { const t = document.createElementNS(NS, 'text'); t.setAttribute('x', x * G); t.setAttribute('y', y * G); t.setAttribute('text-anchor', side); t.setAttribute('class', cls); over.append(t); return s => { t.textContent = s; }; };

  /* ---- challenges: they measure the circuit, so every right answer counts ---- */
  const KEY = 'music-with-circuits', kept = () => { try { return JSON.parse(localStorage.getItem(KEY) ?? '{}'); } catch { return {}; } }, done = kept();
  const ticks = () => document.querySelectorAll('.contents a[data-lesson]').forEach(a => a.classList.toggle('done', !!done[a.dataset.lesson]));
  /** Where a challenge says how it goes, under the figure's reading: `tell(words, passed, then)`. An answer counts once it has been left alone for a moment, so sweeping past it doesn't. `whole`: passing it is the lesson's tick. */
  const replies = new Map(), task = (root, whole = true) => {
    const id = root.closest('section[id]')?.id, el = make('p', { className: 'task', attr: { 'aria-live': 'polite' } }); replies.set(root, el); let timer, due = '';
    const show = (words, passed) => { if (el.textContent !== words) el.textContent = words; el.classList.toggle('passed', passed); };
    return (words, passed = false, then) => { if (passed && due === words) return; clearTimeout(timer); due = ''; if (!passed) return show(words, false); if (el.classList.contains('passed') && el.textContent === words) return; show('', false); due = words; timer = setTimeout(() => { due = ''; then?.(); show(words, true); if (whole && !done[id]) { done[id] = 1; try { localStorage.setItem(KEY, JSON.stringify(done)); } catch { /* a page in a frame may keep nothing */ } ticks(); } }, 600); };
  };
  ticks(); const menu = document.querySelector('.contents .all'); if (menu && innerWidth <= 1080) menu.open = false;

  const kit = { make, calm, button, slider, choice, toggle, player, once, circuit, screen, motion, drawing, flow, level, label, task, colours, quiet, eng, context: () => at };
  for (const root of document.querySelectorAll('[data-figure]')) {
    const cap = root.querySelector('figcaption'), bits = figures[root.dataset.figure](root, kit), area = make('div', { className: `bench2 ${bits.shape ?? ''}` }, ...(bits.parts ?? [])); root.insertBefore(area, cap); const now = root.querySelector('.now'), heard = make('p', { className: 'unseen', attr: { 'aria-live': 'polite' } }); if (replies.has(root)) now.after(replies.get(root)); root.append(heard); bits.start?.();
    root.addEventListener('click', e => { if (now && e.target.closest('button, .part')) setTimeout(() => { heard.textContent = now.innerText; }, 400); });   // a slider says its own value; what a button did is said here
    new IntersectionObserver(e => { if (!e.at(-1).isIntersecting) bits.players?.forEach(p => p.stop()); }).observe(root);
  }
  const again = () => { colours(true); repaint.forEach(f => f()); }; matchMedia('(prefers-color-scheme: dark)').addEventListener('change', again); new MutationObserver(again).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'class'] }); document.fonts?.ready.then(again);
}
