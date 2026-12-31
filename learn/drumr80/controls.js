// The knobs and choices under each figure, the button that strikes the drum, and the pattern to hear. `kit` is what engine/page.js lends.
import * as c from './circuits.js';
export const workers = 4;
export const slow = ['cymbal', 'hats'];
const RATE = 48000;
/** Volts to a loudspeaker: not quite a half for each volt, less where it would clip. */
const buffer = (ctx, y, gain) => { const b = ctx.createBuffer(1, y.length, RATE), c = b.getChannelData(0), rest = y[0], n = y.length; let top = 0; for (const v of y) top = Math.max(top, Math.abs(v - rest)); const g = Math.min(gain, 0.9 / top); for (let i = 0; i < n; i++) c[i] = (y[i] - rest) * g; return b; };
let air; const open = () => { air ??= new AudioContext(); air.resume(); return air; };

export function controls({ state, make, group, press, pick, toss, knobRow, changed, latest }) {
  const strike = (k, label = 'Strike') => {
    let now; const go = built => async () => { const ctx = open(), r = await latest(k, built); if (!r?.sound || r.trouble) return; now?.stop(); now = ctx.createBufferSource(); now.buffer = buffer(ctx, r.sound, 0.45); now.connect(ctx.destination); now.start(); };
    const before = make('button', { type: 'button', textContent: 'As Roland built it', hidden: true, onclick: go(true) }); setInterval(() => { if (before.hidden === changed()) before.hidden = !changed(); }, 200);
    return make('div', { className: 'strike' }, make('button', { type: 'button', className: 'play', textContent: label, onclick: go(false) }), before);
  };
  const accent = k => group('Step', press('Accented', !!state.hard[k], v => { state.hard[k] = v; }));
  const voice = (k, ...rest) => () => [strike(k), ...rest.map(x => typeof x === 'function' ? x() : knobRow(x)), accent(k), knobRow('ACCENT')];
  return {
    trigger: () => [knobRow('ACCENT')],
    bass: voice('bass', 'BASS TONE', 'BASS DECAY', 'BASS LEVEL'),
    snare: voice('snare', 'SNARE TONE', 'SNAPPY', 'SNARE LEVEL'),
    tom: voice('tom', () => toss('Switch', [['Low tom', 'tom'], ['Low conga', 'conga']], 'LOW'), 'TUNING', 'TOM LEVEL'),
    rim: voice('rim', () => toss('Switch', [['Rim shot', 'rim'], ['Claves', 'claves']], 'RIM'), 'RIM LEVEL'),
    clap: voice('clap', 'CLAP LEVEL'), maracas: voice('maracas', 'CLAP LEVEL'),
    bell: voice('bell', 'BELL LEVEL'), cymbal: voice('cymbal', 'CYMBAL TONE', 'CYMBAL DECAY', 'CYMBAL LEVEL'),
    hats: voice('hats', () => pick('Hi-hats', [['Open', 'open'], ['Closed', 'closed'], ['Open, then closed', 'both']], 'hats'), 'OPEN DECAY', 'OPEN LEVEL', 'CLOSED LEVEL'),
    mixer: () => [strike('mixer', 'Play'), knobRow('MASTER VOLUME')],
  };
}

const ROWS = { AC: 'Accent', BD: 'Bass drum', SD: 'Snare drum', LT: ['LOW', { tom: 'Low tom', conga: 'Low conga' }], RS: ['RIM', { rim: 'Rim shot', claves: 'Claves' }], CP: ['PAIR', { clap: 'Hand clap', maracas: 'Maracas' }], CB: 'Cow bell', CY: 'Cymbal', OH: 'Open hi-hat', CH: 'Closed hi-hat' };
export function hear(hear, { state, make, $, knobRow, flip, ask, changed }) {
  const grid = $('.steps', hear), play = $('.play', hear), tell = $('.tell', hear), names = Object.keys(ROWS), drums = names.slice(1); let ctx, node, last = '', turn = 0; const made = {};
  grid.classList.add('rows');
  for (const k of names) {
    const [sw, words] = Array.isArray(ROWS[k]) ? ROWS[k] : [null, null], name = make('span', { className: 'name', textContent: words ? '' : ROWS[k] });
    if (words) { const b = make('button', { type: 'button', title: 'The panel’s switch', onclick: () => flip(sw, Object.keys(words).find(x => x !== state.set[sw])) }); setInterval(() => { const w = words[state.set[sw]]; if (b.textContent !== w) b.textContent = w; }, 100); name.append(b); }
    grid.append(make('div', { className: 'line' }, name, ...state.pattern[k].map((on, i) => { const b = make('button', { type: 'button', className: i % 8 < 4 ? 'a' : 'b' }); b.setAttribute('aria-label', `${words ? words[state.set[sw]] : ROWS[k]}, step ${i + 1}`); b.setAttribute('aria-pressed', !!on); b.onclick = () => { const v = +!state.pattern[k][i]; state.pattern[k][i] = v; b.setAttribute('aria-pressed', !!v); }; return b; })));
  }
  $('.controls', hear).append(...Object.keys(state.at).filter(k => k !== 'MASTER VOLUME').map(knobRow));
  const put = () => {
    const ys = drums.map(k => made[k]?.sound).filter(Boolean); if (!ctx || !ys.length) { node?.s.stop(); node = null; return; } const y = new Float32Array(ys[0].length); for (const v of ys) for (let i = 0; i < y.length; i++) y[i] += v[i];
    const s = ctx.createBufferSource(); s.buffer = buffer(ctx, y, 0.35); s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % s.buffer.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
  };
  // a drum is calculated again only if something that it hears has changed: its row, the accents under it, its parts, the switches or a knob
  const hears = Object.fromEntries(Object.entries({ BD: ['bass'], SD: ['snare', 'noise'], LT: ['tom', 'noise'], RS: ['rim'], CP: ['clap', 'maracas', 'noise'], CB: ['bell', 'metal'], CY: ['cymbal', 'metal'], OH: ['hats', 'metal'], CH: ['hats', 'metal'] }).map(([k, sheets]) => { const ps = ['trigger', 'mixer', ...sheets].flatMap(x => c[x].parts); return [k, [new Set(ps.map(p => p.id)), new Set(ps.map(p => p.knob))]]; }));
  const of = (all, some) => Object.entries(all).filter(([x]) => some.has(x) && x !== 'MASTER VOLUME');
  const key = k => JSON.stringify([state.pattern[k], state.pattern[k].map((on, i) => on || k === 'OH' ? state.pattern.AC[i] : 0), k === 'OH' ? state.pattern.CH : 0, of(state.values, hears[k][0]), of(state.at, hears[k][1]), state.set[{ LT: 'LOW', RS: 'RIM', CP: 'PAIR' }[k]]]);
  const sound = async () => {
    const mine = ++turn, t = performance.now(), todo = drums.filter(k => made[k]?.key !== key(k)); if (!todo.length) { put(); return; } tell.textContent = 'Calculating the drums from their parts…'; let bad = false;
    const queue = [...todo], one = async w => { for (let k; mine === turn && (k = queue.shift());) { const as = key(k), r = await ask('row', { ...state, row: k }, undefined, w); if (r.trouble) bad = true; made[k] = { key: as, sound: r.trouble ? null : r.sound }; if (mine === turn) put(); } };
    await Promise.all(Array.from({ length: workers }, (_, w) => one(w))); if (mine !== turn || !ctx) return;
    const n = todo.filter(k => state.pattern[k].includes(1)).length; put();
    tell.textContent = bad ? 'With these values a drum’s calculation doesn’t settle, so it is silent. Put a part back.' : `${n} ${n === 1 ? 'drum' : 'drums'} calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`;
  };
  play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); last = now(); sound(); };
  const now = () => JSON.stringify([state.values, state.at, state.pattern, state.set]); setInterval(() => { if (!ctx) return; const x = now(); if (x !== last) { last = x; sound(); } }, 250);
}
