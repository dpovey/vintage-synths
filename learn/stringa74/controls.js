// The knobs and choices under each figure, and the chords to hear. `kit` is what engine/page.js lends.
export const workers = 2;
export const slow = ['key', 'line', 'bass', 'amplifier'];
const KEYS = [['lowest C', 36], ['C', 48], ['middle C', 60], ['highest C', 84]];
export function controls({ pick, toss, knobRow }) {
  const key = (list = KEYS) => pick('Key', list, 'key'), on = name => toss(name, [['On', 'on'], ['Off', 'off']]), brass = () => toss('BRASS', [['Trumpet', 'trumpet'], ['Horn', 'horn'], ['Off', 'off']]);
  return {
    key: () => [key(), pick('Look at', [['three waves', 'wave'], ['the note’s end', 'end']], 'look'), pick('Diagram of', [['1979', 1979], ['1976', 1976]], 'year'), knobRow('SUSTAIN LENGTH')],
    tabs: () => [key(), on('VIOLA'), on('VIOLIN')],
    brass: () => [key(), brass()],
    amplifier: () => [key(), pick('Crescendo', [['0 V', 0], ['1 V', 1], ['5 V', 5], ['15.6 V, all the way', 15.6]], 'fade')],
    trigger: () => [pick('Two keys', [['overlap', 'together'], ['one after the other', 'apart']], 'order'), knobRow('CRESCENDO')],
    lowest: () => [pick('Down', [['C and G', 'both'], ['C', 'low'], ['G', 'high'], ['nothing', 'none']], 'down')],
    bass: () => [key([['lowest C', 36], ['C', 48], ['highest G', 60]]), pick('Look at', [['four waves', 'wave'], ['the note’s end', 'end']], 'look'), on('CELLO'), on('CONTRABASS'), knobRow('VOLUME BASS')],
    sweeps: () => [pick('Oscillators', [['both', 'both'], ['only the slow one', 'slow'], ['only the fast one', 'fast']], 'moves')],
    line: () => [pick('Sweep', [['−5 V', -5], ['0 V', 0], ['+5 V', 5]], 'pull')],
    output: () => [on('MODULATION'), knobRow('VOLUME')],
  };
}
const CHORDS = ['C', 'Dm', 'Em', 'F', 'G', 'Am', '–'];
/** The most that a soft setting is made louder, and the highest peak. */
const TOP = 0.7;
export function hear(hear, { state, make, $, knobRow, pick, toss, refresh, ask, changed }) {
  const grid = $('.steps', hear), play = $('.play', hear), tell = $('.tell', hear); let ctx, node, dirty = true, busy = false; const on = name => toss(name, [['On', 'on'], ['Off', 'off']]);
  $('.controls', hear).append(
    on('MODULATION'), pick('Delay lines', [['One', 1], ['Two', 2], ['Three', 3]], 'lines'), pick('Sweeps', [['Both', 'both'], ['Slow', 'slow'], ['Fast', 'fast']], 'moves'),
    on('VIOLA'), on('VIOLIN'), toss('BRASS', [['Trumpet', 'trumpet'], ['Horn', 'horn'], ['Off', 'off']]), on('CELLO'), on('CONTRABASS'), ...['CRESCENDO', 'SUSTAIN LENGTH', 'VOLUME BASS'].map(knobRow), pick('Output', [['LOW', 'LOW'], ['HIGH', 'HIGH']], 'jack'));
  state.chords.forEach((x, i) => {
    const sel = make('select', { onchange: () => { state.chords[i] = sel.value; refresh(); } }, ...CHORDS.map(value => make('option', { value, textContent: value }))); sel.value = x; sel.setAttribute('aria-label', `Chord ${i + 1}`);
    grid.append(make('div', { className: 'step' }, make('span', { textContent: i + 1 }), sel));
  });
  const sound = async () => {
    if (busy) { dirty = true; return; } busy = true; dirty = false; tell.textContent = 'Calculating the circuits, 96,000 times for each second of sound…';
    const t = performance.now(), r = await ask('listen', state, undefined, 1); busy = false; if (!ctx) return; if (dirty) return sound(); if (r.trouble) { tell.textContent = 'With these values the calculation doesn’t settle. Put a part back.'; return; }
    const y = r.sound, n = y.length, b = ctx.createBuffer(1, n, r.rate), c = b.getChannelData(0); let sum = 0, top = 0; for (const v of y) { top = Math.max(top, Math.abs(v)); sum += v * v; }
    if (top < 1e-5) { node?.s.stop(); node = null; tell.textContent = 'Silence: every tab is off, or no chord is chosen.'; return; }
    const g = Math.min(0.11 / Math.sqrt(sum / n), TOP / top); for (let i = 0; i < n; i++) c[i] = y[i] * g * Math.min(1, i / 400, (n - i) / 400);
    const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % b.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
    tell.textContent = `${(n / r.rate).toFixed(1)} s of sound, calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`;
  };
  play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); sound(); };
  const now = () => JSON.stringify([state.values, state.at, state.set, state.chords, state.lines, state.moves, state.jack]); let last = now(); setInterval(() => { const x = now(); if (x !== last) { last = x; if (ctx) sound(); } }, 250);
}
