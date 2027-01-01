// The knobs and choices under each figure, and the patches to hear. `kit` is what engine/page.js lends.
export const workers = 2;
export const slow = ['ramp', 'slopes', 'timers', 'clock', 'wheel'];
export function controls({ pick, toss, knobRow }) {
  const hole = (n, name) => toss(name, [['Pin', 'in'], ['Empty', 'out']], n), mode = () => toss('The switch', [['FREE RUN', 'free'], ['HOLD-ON', 'hold'], ['SINGLE CYCLE', 'single'], ['MULTI CYCLE', 'multi']], 'MODE');
  return {
    buffer: () => [hole('a', 'Keyboard'), hole('b', 'Slow oscillator'), hole('c', 'Envelope'), knobRow('FREQUENCY')],
    ramp: () => [knobRow('FREQUENCY'), pick('SYNC, from another oscillator', [['Nothing', 0], ['310 Hz', 310], ['330 Hz', 330], ['420 Hz', 420], ['645 Hz', 645], ['960 Hz', 960]], 'other')],
    current: () => [knobRow('FILTER FREQUENCY')],
    highpass: () => [pick('Goes in', [['A sawtooth', 'saw'], ['Noise', 'noise'], ['Nothing', 'none']], 'into'), knobRow('FILTER FREQUENCY'), knobRow('RESPONSE'), toss('The soldered wire', [['High', 'high'], ['Band', 'band'], ['Low', 'low']], 'link')],
    bank: () => [pick('Goes in', [['A sawtooth', 'saw'], ['Noise', 'noise']], 'into'), knobRow('500 Hz'), knobRow('1 kHz')],
    slew: () => [knobRow('SLEW RATE')],
    slopes: () => ['ATTACK', 'DECAY'].map(knobRow),
    timers: () => [mode(), ...['DELAY', 'ATTACK', 'ON', 'DECAY'].map(knobRow)],
    modulator: () => [knobRow('LEVEL'), pick('Pin on the voltage board', [['−1 V', -1], ['0 V', 0], ['+1 V', 1]], 'level')],
    clock: () => [knobRow('MEAN TIME'), knobRow('VARIANCE')],
    wheel: () => [knobRow('RANGE')],
    follower: () => [knobRow('FOLLOWER RANGE')],
  };
}
const PATCHES = [['Filter and envelope', 'filter'], ['Falling into step', 'step'], ['Random notes', 'chance']];
/** Which knobs have a say in each patch. */
const ENVELOPE = ['DELAY', 'ATTACK', 'ON', 'DECAY'], KNOBS = { filter: ['FREQUENCY', 'FILTER FREQUENCY', 'RESPONSE', ...ENVELOPE], step: ['FREQUENCY'], chance: ['FREQUENCY', 'MEAN TIME', 'VARIANCE', 'RANGE', ...ENVELOPE] };
const WORDS = { filter: 'Pins: oscillator to high-pass filter, filter to an envelope shaper, whose trapezoid I opens the shaper’s own amplifier. A key is held for half a second, twice.', step: 'Pin: the other oscillator’s sine to SYNC. You hear both. The other one glides from 285 to 365 Hz.', chance: 'Pins: the random key to the envelope, the random voltage to the oscillator, the oscillator to the envelope shaper.' };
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
