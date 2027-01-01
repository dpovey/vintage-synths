// The knobs and choices under each figure, the button that strikes the drum, and the pattern to hear. `kit` is what engine/page.js lends.
import * as c from './circuits.js';
export const workers = 4;
export const slow = ['cymbal', 'hats', 'ring'];
const RATE = 48000;
/** Volts to a loudspeaker, less where it would clip. */
const buffer = (ctx, y, gain) => { const b = ctx.createBuffer(1, y.length, RATE), c = b.getChannelData(0), rest = y[0], n = y.length; let top = 0; for (const v of y) top = Math.max(top, Math.abs(v - rest)); const g = Math.min(gain, 0.9 / top); for (let i = 0; i < n; i++) c[i] = (y[i] - rest) * g; return b; };
let air; const open = () => { air ??= new AudioContext(); air.resume(); return air; };

export function controls({ state, make, pick, toss, knobRow, changed, latest }) {
  const strike = (k, label = 'Strike') => {
    let now; const go = built => async () => { const ctx = open(), r = await latest(k, built); if (!r?.sound || r.trouble) return; now?.stop(); now = ctx.createBufferSource(); now.buffer = buffer(ctx, r.sound, 0.25); now.connect(ctx.destination); now.start(); };
    const before = make('button', { type: 'button', textContent: 'As Korg built it', hidden: true, onclick: go(true) }); setInterval(() => { if (before.hidden === changed()) before.hidden = !changed(); }, 200);
    return make('div', { className: 'strike' }, make('button', { type: 'button', className: 'play', textContent: label, onclick: go(false) }), before);
  };
  const voice = (k, ...rest) => () => [strike(k), ...rest.map(x => x())];
  return {
    bass: voice('bass'), snare: voice('snare'), tom: voice('tom', () => toss('The rhythm’s switch', [['Low tom', 'tom'], ['Low conga', 'conga']], 'DRUM')), rim: voice('rim', () => pick('Struck', [['Rim shot', 'rim'], ['Claves', 'claves']], 'rim')),
    bell: voice('bell'), cymbal: voice('cymbal'), hats: voice('hats', () => pick('Hi-hats', [['Open', 'open'], ['Closed', 'closed'], ['Open, then closed', 'both']], 'hats')),
    mixer: voice('mixer', () => pick('The machine', [['Runs on', 'running'], ['Is stopped', 'stopped']], 'stop'), () => knobRow('TOM, CONGA'), () => knobRow('CYMBAL'), () => knobRow('VOLUME')),
  };
}

const drum = (tom, conga) => ['DRUM', { tom, conga }], ROWS = { BD: 'Bass drum', SD: 'Snare drum', HT: drum('High tom', 'High conga'), LT: drum('Low tom', 'Low conga'), RS: 'Rim shot', CL: 'Claves', CB: 'Cow bell', CY: 'Cymbal', OH: 'Open hi-hat', CH: 'Closed hi-hat' };
/** What is calculated by itself: the two hi-hats are one circuit. */
const DRUMS = ['BD', 'SD', 'HT', 'LT', 'RS', 'CL', 'CB', 'CY', 'HH'], SHEETS = { BD: ['bass'], SD: ['snare', 'noise'], HT: ['noise'], LT: ['tom', 'noise'], RS: ['rim'], CL: ['rim'], CB: ['bell', 'ring', 'rim'], CY: ['cymbal', 'ring'], HH: ['hats', 'ring'] };
export function hear(hear, { state, make, $, knobRow, flip, ask, changed }) {
  const grid = $('.steps', hear), play = $('.play', hear), tell = $('.tell', hear); let ctx, node, last = '', turn = 0; const made = {};
  grid.classList.add('rows');
  for (const k of Object.keys(ROWS)) {
    const [sw, words] = Array.isArray(ROWS[k]) ? ROWS[k] : [null, null], name = make('span', { className: 'name', textContent: words ? '' : ROWS[k] });
    if (words) { const b = make('button', { type: 'button', title: 'The rhythm’s switch: toms or congas', onclick: () => flip(sw, Object.keys(words).find(x => x !== state.set[sw])) }); setInterval(() => { const w = words[state.set[sw]]; if (b.textContent !== w) b.textContent = w; }, 100); name.append(b); }
    grid.append(make('div', { className: 'line' }, name, ...state.pattern[k].map((on, i) => { const b = make('button', { type: 'button', className: i % 8 < 4 ? 'a' : 'b' }); b.setAttribute('aria-label', `${words ? words[state.set[sw]] : ROWS[k]}, step ${i + 1}`); b.setAttribute('aria-pressed', !!on); b.onclick = () => { const v = +!state.pattern[k][i]; state.pattern[k][i] = v; b.setAttribute('aria-pressed', !!v); }; return b; })));
  }
  $('.controls', hear).append(...Object.keys(state.at).filter(k => k !== 'VOLUME').map(knobRow));
  const put = () => {
    const ys = DRUMS.map(k => made[k]?.sound).filter(Boolean); if (!ctx || !ys.length) { node?.s.stop(); node = null; return; } const y = new Float32Array(ys[0].length); for (const v of ys) for (let i = 0; i < y.length; i++) y[i] += v[i];
    const s = ctx.createBufferSource(); s.buffer = buffer(ctx, y, 0.12); s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % s.buffer.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
  };
  // a drum is calculated again only if something that it hears has changed: its row, its parts or the mixer's, the switch, or a knob: all six are at one wire
  const hears = Object.fromEntries(DRUMS.map(k => [k, new Set(['mixer', ...SHEETS[k]].flatMap(x => c[x].parts).map(p => p.id))])), { VOLUME: _, ...none } = state.at;
  const key = k => JSON.stringify([k === 'HH' ? [state.pattern.CH, state.pattern.OH] : state.pattern[k], Object.entries(state.values).filter(([x]) => hears[k].has(x)), Object.keys(none).map(x => state.at[x]), /T$/.test(k) ? state.set.DRUM : 0]);
  const rests = k => !(k === 'HH' ? [...state.pattern.CH, ...state.pattern.OH] : state.pattern[k]).includes(1);
  const sound = async () => {
    const mine = ++turn, t = performance.now(), todo = DRUMS.filter(k => made[k]?.key !== key(k)); if (!todo.length) { put(); return; } tell.textContent = 'Calculating the drums from their parts…'; let bad = false;
    // the same drum always goes to the same worker, which remembers it when only a knob is turned
    const one = async w => { for (const k of todo.filter(k => DRUMS.indexOf(k) % workers === w)) { if (mine !== turn) return; const as = key(k), r = await ask('row', { ...state, row: k }, undefined, w); if (r.trouble) bad = true; made[k] = { key: as, sound: r.trouble ? null : r.sound }; if (mine === turn) put(); } };
    await Promise.all(Array.from({ length: workers }, (_, w) => one(w))); if (mine !== turn || !ctx) return;
    const n = todo.filter(k => !rests(k)).length; put();
    tell.textContent = bad ? 'With these values a drum’s calculation doesn’t settle, so it is silent. Put a part back.' : `${n} ${n === 1 ? 'drum' : 'drums'} calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`;
  };
  play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); last = now(); sound(); };
  const now = () => JSON.stringify([state.values, state.at, state.pattern, state.set]); setInterval(() => { if (!ctx) return; const x = now(); if (x !== last) { last = x; sound(); } }, 250);
}
