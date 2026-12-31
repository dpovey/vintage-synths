// The knobs and choices under each figure, and the pattern to hear. `kit` is what engine/page.js lends.
export const workers = 2;
export const slow = ['amplifier'];
export function controls({ state, $$, group, press, pick, knobRow }) {
  const accents = (from = 0) => group('Accents', ...state.accents.slice(from).map((a, i) => { const b = press(String(i + from + 1), a, v => { state.accents[i + from] = v; $$(`[data-accent="${i + from}"]`).forEach(o => o.setAttribute('aria-pressed', v)); }); b.dataset.accent = i + from; return b; }));
  return {
    pitch: () => [group('Bits', ...[5, 4, 3, 2, 1, 0].map(k => press(String(k + 1), !!(state.code >> k & 1), () => { state.code ^= 1 << k; }))), group('Slide', press('On', state.slide, v => { state.slide = v; }))],
    oscillator: () => [pick('Key', [['low C', 1], ['A', 2.75], ['C, 3 octaves up', 4]], 'cv'), knobRow('TUNING')],
    filter: () => ['CUT OFF FREQ', 'RESONANCE'].map(knobRow),
    control: () => [accents(), ...['CUT OFF FREQ', 'RESONANCE', 'ENV MOD', 'DECAY', 'ACCENT'].map(knobRow)],
    amplifier: () => [accents(3), ...['CUT OFF FREQ', 'RESONANCE', 'DECAY', 'ACCENT'].map(knobRow)],
  };
}
export function hear(hear, { state, make, $, knobRow, refresh, ask, changed }) {
  const NAMES = ['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'], grid = $('.steps', hear), play = $('.play', hear), tell = $('.tell', hear); let ctx, node, dirty = true, busy = false;
  $('.controls', hear).append(...['CUT OFF FREQ', 'RESONANCE', 'ENV MOD', 'DECAY', 'ACCENT'].map(knobRow));
  state.pattern.forEach((p, i) => {
    const box = (t, key) => { const b = make('button', { type: 'button', textContent: t, title: key }); b.setAttribute('aria-label', `Step ${i + 1}, ${key}`); b.setAttribute('aria-pressed', p[key]); b.onclick = () => { p[key] = !p[key]; b.setAttribute('aria-pressed', p[key]); refresh(); }; return b; };
    const sel = make('select', { onchange: () => { p.on = sel.value !== ''; if (p.on) p.note = +sel.value; refresh(); } }, make('option', { value: '', textContent: '–' }), ...[...Array(37).keys()].map(k => make('option', { value: 24 + k, textContent: NAMES[k % 12] + (Math.floor(k / 12) + 1) }))); sel.value = p.on ? p.note : ''; sel.setAttribute('aria-label', `Step ${i + 1}, note`);
    grid.append(make('div', { className: 'step' }, make('span', { textContent: i + 1 }), sel, box('Acc', 'accent'), box('Sl', 'slide')));
  });
  const sound = async () => {
    if (busy) { dirty = true; return; } busy = true; dirty = false; tell.textContent = 'Calculating every part, 192,000 times for each second of sound…';
    const t = performance.now(), r = await ask('listen', state, undefined, 1); busy = false; if (!ctx) return; if (dirty) return sound(); if (r.trouble) { tell.textContent = 'With these values the calculation doesn’t settle. Put a part back.'; return; }
    const y = r.sound, b = ctx.createBuffer(1, y.length, r.rate), c = b.getChannelData(0), mean = y.reduce((a, v) => a + v, 0) / y.length; let top = 0; for (const v of y) top = Math.max(top, Math.abs(v - mean)); const g = Math.min(9, 0.85 / top), n = y.length; for (let i = 0; i < n; i++) c[i] = (y[i] - mean) * g * Math.min(1, i / 60, (n - i) / 240);
    const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % b.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
    tell.textContent = `${(n / r.rate).toFixed(2)} s of sound, calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`;
  };
  play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); sound(); };
  let last = JSON.stringify([state.values, state.at, state.pattern]); setInterval(() => { const now = JSON.stringify([state.values, state.at, state.pattern]); if (now !== last) { last = now; if (ctx) sound(); } }, 250);
}
