// The knobs and choices under each figure, and the patches to hear. `kit` is what engine/page.js lends.
export const workers = 2;
export const slow = ['trapezoid', 'shaper', 'two'];
export function controls({ pick, toss, knobRow }) {
  const hole = (n, name) => toss(name, [['Pin', 'in'], ['Empty', 'out']], n), column = [['−1 V', -1], ['0 V', 0], ['+1 V', 1]];
  return {
    board: () => [hole('a', 'Row 3, column E'), hole('b', 'Row 3, column H'), hole('c', 'Row 4, column E'), hole('d', 'Row 4, column H')],
    one: () => [knobRow('FREQUENCY 1'), pick('Column I', column, 'pull'), knobRow('SAW LEVEL')],
    sine: () => [knobRow('SHAPE 1'), knobRow('SINE LEVEL')],
    two: () => [pick('Oscillator', [['2', 2], ['3', 3]], 'second'), ...['SHAPE 2', 'TRIANGLE LEVEL', 'SQUARE LEVEL'].map(knobRow)],
    noise: () => [knobRow('NOISE COLOUR'), knobRow('NOISE LEVEL')],
    ladder: () => [pick('Goes in', [['A sawtooth', 'saw'], ['Noise', 'noise'], ['Nothing', 'none']], 'into'), knobRow('FILTER FREQUENCY'), knobRow('RESPONSE')],
    amplifier: () => [knobRow('FILTER LEVEL')],
    ring: () => [pick('A and B', [['two pitches', 'apart'], ['the same pitch', 'same'], ['only A', 'none']], 'pair'), knobRow('RING LEVEL')],
    trapezoid: () => [...['ATTACK', 'ON', 'DECAY', 'OFF'].map(knobRow), pick('Press ATTACK', [['No', 'no'], ['Yes', 'yes']], 'button')],
    shaper: () => [knobRow('SIGNAL LEVEL'), knobRow('DECAY')],
    channel: () => [...['OUTPUT LEVEL', 'TONE', 'PAN'].map(knobRow), pick('Column O', column, 'level')],
    reverb: () => [knobRow('REVERB MIX'), knobRow('REVERB LEVEL')],
  };
}
const PATCHES = [['Filter and envelope', 'filter'], ['Ring modulator', 'ring'], ['The filter sings', 'sings']];
/** Which knobs have a say in each patch. */
const KNOBS = { filter: ['FREQUENCY 1', 'FILTER FREQUENCY', 'RESPONSE', 'ATTACK', 'ON', 'DECAY', 'OFF'], ring: ['FREQUENCY 1', 'SHAPE 1', 'SHAPE 2', 'ATTACK', 'ON', 'DECAY', 'OFF'], sings: ['FILTER FREQUENCY', 'SHAPE 2', 'TRIANGLE LEVEL'] };
const WORDS = { filter: 'Pins: oscillator 1 to H, filter to D.', ring: 'Pins: oscillator 1 to E, oscillator 2 to F, ring modulator to D.', sings: 'Pin: oscillator 3 to N. RESPONSE is full up, and nothing goes into the filter.' };
/** The rms that every patch is played at, and the highest peak. */
const LOUD = 0.11, TOP = 0.7;
export function hear(hear, { state, make, $, knobRow, pick, refresh, ask, changed }) {
  const play = $('.play', hear), tell = $('.tell', hear), rows = {}, pins = make('p', { className: 'pins' }); let ctx, node, dirty = true, busy = false;
  for (const k of new Set(Object.values(KNOBS).flat())) rows[k] = knobRow(k);
  const show = () => { pins.textContent = WORDS[state.patch]; for (const k in rows) rows[k].style.display = KNOBS[state.patch].includes(k) ? '' : 'none'; };
  $('.controls', hear).append(pick('Patch', PATCHES, 'patch'), pins, ...Object.values(rows)); show();
  const sound = async () => {
    if (busy) { dirty = true; return; } busy = true; dirty = false; tell.textContent = 'Calculating the circuits, 96,000 times for each second of sound…';
    const t = performance.now(), r = await ask('listen', state, undefined, 1); busy = false; if (!ctx) return; if (dirty) return sound(); if (r.trouble) { tell.textContent = 'With these values the calculation doesn’t settle. Put a part back.'; return; }
    const y = r.sound, n = y.length, b = ctx.createBuffer(1, n, r.rate), c = b.getChannelData(0); let sum = 0, top = 0; for (const v of y) { top = Math.max(top, Math.abs(v)); sum += v * v; }
    if (top < 2e-3) { node?.s.stop(); node = null; tell.textContent = 'Silence: nothing gets through with these knobs.'; return; }
    const g = Math.min(LOUD / Math.sqrt(sum / n), TOP / top); for (let i = 0; i < n; i++) c[i] = y[i] * g * Math.min(1, i / 400, (n - i) / 400);
    const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % b.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
    tell.textContent = `${(n / r.rate).toFixed(1)} s of sound, calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`;
  };
  play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); sound(); };
  const now = () => JSON.stringify([state.values, state.at, state.patch]); let last = now(); setInterval(() => { const x = now(); if (x !== last) { last = x; show(); if (ctx) sound(); } }, 250);
}
