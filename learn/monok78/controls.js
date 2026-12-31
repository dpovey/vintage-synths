// The knobs and choices under each figure, and the pattern to hear. `kit` is what engine/page.js lends.
export const workers = 2;
export const slow = ['oscillator', 'tracker'];
export function controls({ pick, toss, knobRow }) {
  const into = () => pick('Goes in', [['A saw', 'saw'], ['Nothing', 'none']], 'sound'), filter = f => () => [into(), ...['CUTOFF', 'PEAK', 'EG2'].map(k => knobRow(`${f} ${k}`))];
  return {
    pitch: () => [toss('SCALE', [['4′', '4′'], ['8′', '8′'], ['16′', '16′'], ['32′', '32′']]), ...['MASTER TUNE', 'EG1/EXT', 'MG/T.EXT'].map(knobRow)],
    oscillator: () => [pick('Key', [['low C', 48], ['middle C', 60], ['top C', 84]], 'key'), toss('SCALE', [['4′', '4′'], ['8′', '8′'], ['16′', '16′'], ['32′', '32′']]), toss('WAVE FORM', [['Triangle', 'triangle'], ['Saw', 'saw'], ['Pulse', 'pulse'], ['Noise', 'noise']], 'WAVE 1'), knobRow('PW'), knobRow('VCO 1 LEVEL')],
    ring: () => [toss('WAVE FORM', [['Saw', 'saw'], ['Square', 'square'], ['Narrow pulse', 'narrow'], ['Ring', 'ring']], 'WAVE 2'), pick('Apart', [['nothing', 0], ['a fifth', 7], ['an octave', 12], ['3 octaves and a bit', 37]], 'apart'), knobRow('VCO 2 LEVEL')],
    high: filter('HIGH-PASS'), low: filter('LOW-PASS'), lateHigh: filter('HIGH-PASS'), lateLow: filter('LOW-PASS'),
    amplifier: () => [knobRow('VOLUME')],
    generator: () => [knobRow('WAVE FORM'), knobRow('FREQUENCY')],
    hold: () => [pick('Patched into IN', [['Noise', 'steps'], ['A slow wave', 'slope']], 'held')],
    follower: () => [knobRow('SIGNAL LEVEL'), knobRow('THRESHOLD')],
    tracker: () => [pick('Played', [['A, 110 Hz', 110], ['A, 220 Hz', 220], ['A, 880 Hz', 880]], 'play'), knobRow('LOW CUT'), knobRow('CV ADJUST')],
  };
}
/** The rms that every setting is played at, and the most that a nearly silent one is made louder. */
const LOUD = 0.09, MOST = 3;
export function hear(hear, { state, make, $, knobRow, pick, refresh, ask, changed }) {
  const NAMES = ['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'], grid = $('.steps', hear), play = $('.play', hear), tell = $('.tell', hear); let ctx, node, dirty = true, busy = false;
  // the sound is played at one loudness, so VOLUME is heard only when it sets how much goes round through the cable
  const volume = knobRow('VOLUME'), show = () => { volume.style.display = state.cable === 'loop' ? '' : 'none'; }; show();
  $('.controls', hear).append(
    pick('Filters', [['Early, KORG35', 'early'], ['Later, LM13600', 'late']], 'filter'), pick('Cable', [['None', 'none'], ['SIGNAL OUT to EXT SIGNAL IN', 'loop'], ['Sample & hold to TOTAL', 'hold']], 'cable'),
    ...['HIGH-PASS CUTOFF', 'HIGH-PASS PEAK', 'LOW-PASS CUTOFF', 'LOW-PASS PEAK', 'LOW-PASS EG2', 'LOW-PASS MG', 'VCO 1 LEVEL', 'VCO 2 LEVEL'].map(knobRow), volume);
  state.pattern.forEach((p, i) => {
    const sel = make('select', { onchange: () => { p.on = sel.value !== ''; if (p.on) p.note = +sel.value; refresh(); } }, make('option', { value: '', textContent: '–' }), ...[...Array(37).keys()].map(k => make('option', { value: 48 + k, textContent: NAMES[k % 12] + (Math.floor(k / 12) + 3) }))); sel.value = p.on ? p.note : ''; sel.setAttribute('aria-label', `Step ${i + 1}, note`);
    grid.append(make('div', { className: 'step' }, make('span', { textContent: i + 1 }), sel));
  });
  const sound = async () => {
    if (busy) { dirty = true; return; } busy = true; dirty = false; tell.textContent = 'Calculating every part, 192,000 times for each second of sound…';
    const t = performance.now(), r = await ask('listen', state, undefined, 1); busy = false; if (!ctx) return; if (dirty) return sound(); if (r.trouble) { tell.textContent = 'With these values the calculation doesn’t settle. Put a part back.'; return; }
    const y = r.sound, b = ctx.createBuffer(1, y.length, r.rate), c = b.getChannelData(0); n = y.length; let top = 0, sum = 0; for (const v of y) { top = Math.max(top, Math.abs(v)); sum += v * v; } const g = Math.min(MOST, LOUD / Math.sqrt(sum / n), 0.9 / top); for (let i = 0; i < n; i++) c[i] = y[i] * g * Math.min(1, i / 60, (n - i) / 240);
    const s = ctx.createBufferSource(); s.buffer = b; s.loop = true; s.connect(ctx.destination); const at = node ? (ctx.currentTime - node.t0) % b.duration : 0; node?.s.stop(); s.start(0, at); node = { s, t0: ctx.currentTime - at };
    tell.textContent = `${(n / r.rate).toFixed(2)} s of sound, calculated in ${((performance.now() - t) / 1e3).toFixed(1)} s${changed() ? ', with your parts' : ''}.`;
  };
  play.onclick = () => { if (ctx) { ctx.close(); ctx = node = null; play.textContent = 'Play'; play.setAttribute('aria-pressed', false); tell.textContent = ''; return; } ctx = new AudioContext(); play.textContent = 'Stop'; play.setAttribute('aria-pressed', true); sound(); };
  const now = () => JSON.stringify([state.values, state.at, state.pattern, state.filter, state.cable]); let last = now(); setInterval(() => { const x = now(); if (x !== last) { last = x; show(); if (ctx) sound(); } }, 250);
}
