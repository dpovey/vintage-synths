// The figures of the lessons on sound.
import { scope, spectrum, note, hertz, black, say, tune, word, pen, colours } from '../../engine/instruments.js';
import { BASE, COUNT, FLOOR, shape, place, decibels, wave, square, hiss, strengths } from './bench.js';

/** A row of keys to press. `on(hertz)`. */
function keyboard({ make }, on, from = 48, to = 84) {
  const whites = []; for (let k = from; k <= to; k++) if (!black(k)) whites.push(k); const w = 100 / whites.length, keys = new Map(); let mid = 69;
  const el = make('div', { className: 'keys', attr: { role: 'group', 'aria-label': 'Keyboard. The arrow keys move along it' } });
  for (let k = from; k <= to; k++) { const b = make('button', { type: 'button', className: black(k) ? 'black' : 'white', tabIndex: k === mid ? 0 : -1, textContent: k % 12 ? '' : note(hertz(k)).name, onclick: () => on(hertz(k)), attr: { 'aria-label': note(hertz(k)).name } }), i = whites.filter(x => x < k).length; b.style.left = `${black(k) ? i * w - w * .3 : i * w}%`; b.style.width = `${black(k) ? w * .6 : w}%`; el.append(b); keys.set(k, b); }
  el.onkeydown = e => { const d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key]; if (!d || !keys.has(mid + d)) return; e.preventDefault(); keys.get(mid).tabIndex = -1; mid += d; keys.get(mid).tabIndex = 0; keys.get(mid).focus(); on(hertz(mid)); };
  return { el, show(hz) { const n = note(hz), exact = Math.abs(n.cents) < 1; keys.forEach((b, k) => { b.classList.toggle('on', k === n.key); b.setAttribute('aria-pressed', k === n.key && exact); }); if (keys.has(n.key)) { keys.get(mid).tabIndex = -1; mid = n.key; keys.get(mid).tabIndex = 0; } } };
}
const sine = (hz, amp, seconds, n = 800) => Float32Array.from({ length: n + 1 }, (_, i) => amp * Math.sin(2 * Math.PI * hz * i * seconds / n));

export const figures = {
  /* ---- one tone: a cone, the air, the wave, the keys ---- */
  tone(root, kit) {
    let hz = 440, db = 0, osc, amp, turn = 0; const { make } = kit, swing = () => 10 ** (db / 20);
    const spots = hiss(4000), air = kit.screen('A loudspeaker’s cone moves in and out, and bands of crowded air travel away from it', c => {
      const [g, w, h] = pen(c), col = colours(), metres = w < 600 ? .8 : 1.6, x0 = 74, wide = w - x0, length = 343 / hz / metres * wide, far = Math.min(17, length / 6.8) * swing(), y0 = h / 2, d = far * Math.sin(turn);
      g.fillStyle = col.cool; for (let i = 0; i < 2000; i++) { const x = (spots[2 * i] + 1) / 2 * wide, y = (spots[2 * i + 1] + 1) / 2 * h; g.globalAlpha = .8; g.fillRect(x0 + x + far * Math.sin(turn - 2 * Math.PI * x / length), y, 2.3, 2.3); } g.globalAlpha = 1;
      g.fillStyle = col.paper; g.fillRect(0, 0, x0 - 6 + d, h); g.fillStyle = col.ink; g.fillRect(8, y0 - 15, 16, 30); g.fillStyle = col.hot; g.fillRect(24 + d, y0 - 8, 12, 16); g.beginPath(); g.moveTo(36 + d, y0 - 9); g.lineTo(62 + d, y0 - 44); g.lineTo(62 + d, y0 + 44); g.lineTo(36 + d, y0 + 9); g.fill(); g.strokeStyle = col.ink; g.lineWidth = 2.5; g.beginPath(); g.moveTo(24, y0 - 15); g.lineTo(62, y0 - 52); g.moveTo(24, y0 + 15); g.lineTo(62, y0 + 52); g.stroke();
      const t = `${metres} m of air, slowed down 300 times`; g.fillStyle = col.paper; g.fillRect(w - g.measureText(t).width - 16, h - 24, w, 24); word(g, t, w - 8, h - 8, col.quiet, 'right');
    }, 'air');
    const wave = kit.screen('Oscilloscope: the tone’s wave over ten thousandths of a second', c => scope(c, { div: .001, lanes: [{ name: 'What the loudspeaker is told', lo: -1.1, hi: 1.1, traces: [{ y: sine(hz, swing(), .01), h: .01 / 800 }] }] }));
    const read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), change = () => { osc?.frequency.setTargetAtTime(hz, osc.context.currentTime, .008); amp?.gain.setTargetAtTime(swing(), amp.context.currentTime, .015); read.textContent = say(hz); more.textContent = tune(hz); keys.show(hz); air.paint(); wave.paint(); };
    const set = x => { hz = x; pitch.value = x; pitch.write(say(x)); change(); }, keys = keyboard(kit, set, innerWidth < 600 ? 60 : 48), pitch = kit.slider({ label: 'Frequency', min: 130, max: 1050, step: .0005, value: hz, log: true, show: say, on: x => { hz = x; change(); } });
    const loud = kit.slider({ label: 'Loudness', min: -30, max: 0, step: 2, value: 0, show: x => x ? `−${-x} dB, ${Math.round(100 * 10 ** (x / 20))} % of the swing` : '0 dB, the full swing', on: x => { db = x; change(); } });
    const play = kit.player(() => (at, out) => { const o = osc = new OscillatorNode(at, { frequency: hz }); amp = new GainNode(at, { gain: swing() }); o.connect(amp).connect(out); o.start(); return () => { o.stop(); if (osc === o) osc = amp = null; }; });
    kit.motion(root, ms => { turn = (turn + 2 * Math.PI * hz / 300 * ms / 1000) % (2 * Math.PI); air.paint(); });
    return { shape: 'tone', players: [play], start: change, parts: [air.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el, kit.button('Octave up', () => { if (hz * 2 < 1051) set(hz * 2); }), kit.button('Octave down', () => { if (hz / 2 > 129) set(hz / 2); })), pitch.el, loud.el, make('p', { className: 'now' }, read, more)), wave.el, keys.el] };
  },

  /* ---- two tones ---- */
  beat(root, kit) {
    const A = 440, { make } = kit; let ratio = 1, off = 12, hidden = null, won = false, osc; const two = () => A * ratio * 2 ** ((off + (hidden ?? 0)) / 1200), tell = kit.task(root);
    const cover = c => { const [g, w, h] = pen(c); word(g, 'Hidden while you tune by ear', w / 2, h / 2, colours().quiet, 'center'); };
    const close = kit.screen('Oscilloscope: the two waves close up', c => hidden !== null ? cover(c) : scope(c, { div: .001, lanes: [{ names: [['First', colours().hot], ['Second', colours().cool]], lo: -1.1, hi: 1.1, traces: [{ y: sine(A, 1, .01), h: .01 / 800, colour: colours().hot }, { y: sine(two(), 1, .01), h: .01 / 800, colour: colours().cool }] }] }));
    const sum = kit.screen('Oscilloscope: both together over one second; it swells as often as they beat', c => { if (hidden !== null) return cover(c); const n = 24000, a = sine(A, .5, 1, n), b = sine(two(), .5, 1, n); scope(c, { div: .1, lanes: [{ name: 'Both together', lo: -1.1, hi: 1.1, traces: [{ y: a.map((v, i) => v + b[i]), h: 1 / n, colour: colours().ink, wide: 1 }] }] }); });
    const read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const change = () => {
      const f = two(), beats = Math.abs(f - A * ratio); osc?.frequency.setTargetAtTime(f, osc.context.currentTime, .01);
      if (hidden !== null) { if (!play.on) tell('Press Play: this one is for your ears.'); else if (Math.abs(off + hidden) < 2) tell(`In tune: they differ by ${Math.abs(two() - A).toFixed(1)} Hz, less than two cents.`, true, () => { off = +(off + hidden).toFixed(2); hidden = null; fine.value = off; won = true; change(); }); else tell(''); } else if (won) won = false; else tell('');
      if (hidden !== null) { read.textContent = 'By ear'; more.textContent = 'Turn until it stops beating'; } else { read.textContent = `${A} and ${say(f)}`; const r = { 1: 'the same note', 1.5: 'a fifth, 3 to 2', 2: 'an octave, 2 to 1' }[ratio]; more.textContent = beats < .05 ? r[0].toUpperCase() + r.slice(1) : ratio === 1 ? `${beats.toFixed(1)} beats a second` : `Nearly ${r}`; }
      fine.el.classList.toggle('secret', hidden !== null); close.paint(); sum.paint();
    };
    const fine = kit.slider({ label: 'Second tone', min: -50, max: 50, step: .25, value: off, show: x => hidden !== null ? '' : `${x > 0 ? '+' : x < 0 ? '−' : ''}${Math.abs(x)} cents`, on: x => { off = x; change(); } });
    const which = kit.choice('The second tone is near', [['the same note', 1], ['a fifth up', 1.5], ['an octave up', 2]], ratio, x => { ratio = x; hidden = null; fine.told(); change(); });
    const play = kit.player(() => (at, out) => { const a = new OscillatorNode(at, { frequency: A }), g = new GainNode(at, { gain: .5 }); o = osc = new OscillatorNode(at, { frequency: two() }); a.connect(g); o.connect(g).connect(out); a.start(); o.start(); return () => { a.stop(); o.stop(); if (osc === o) osc = null; }; }, { told: () => { if (hidden !== null) change(); } });
    const go = kit.button('Put it out of tune', () => { ratio = 1; which.set(1); off = 0; hidden = (Math.random() < .5 ? -1 : 1) * (18 + 22 * Math.random()); fine.value = 0; play.start(); change(); });
    return { shape: 'side', players: [play], start: change, parts: [make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el, go), which.el, fine.el, make('div', { className: 'nudges' }, kit.button('A touch lower', () => { off = Math.max(-50, off - .5); fine.value = off; change(); }), kit.button('A touch higher', () => { off = Math.min(50, off + .5); fine.value = off; change(); })), make('p', { className: 'now' }, read, more)), make('div', { className: 'stack' }, close.el, sum.el)] };
  },

  /* ---- sixteen harmonics ---- */
  stack(root, kit) {
    const { make } = kit; let amps = shape('saw'), name = 'saw', push = 0, picked = 1, hand = false, playing = [], alone = 0, map; const tell = kit.task(root), noise = () => name === 'noise';
    const NOISE = hiss(65536), BANDS = Array.from({ length: 150 }, (_, i) => 100 * 28 ** (i / 149)), bands = strengths(NOISE.subarray(0, 4096), 48000, BANDS).map((d, i) => [BANDS[i], d - 3]);
    const bars = kit.screen('Sixteen bars over a keyboard, one for each harmonic. Drag a bar, or choose one with the buttons and set its strength', c => {
      const col = colours(); map = spectrum(c, { lo: 98, hi: 2850, floor: FLOOR, wide: c.clientWidth < 600 ? 5 : 9, fill: noise() ? bands : null, bars: noise() ? [] : amps.map((a, i) => ({ hz: place(i + 1, push), db: Math.max(FLOOR, decibels(a)), name: note(place(i + 1, push)).name, colour: alone ? alone === i + 1 ? col.hot : col.ghost : picked === i + 1 ? col.hot : col.cool })) });
    }, 'spectrum harmonics');
    const trace = kit.screen('Oscilloscope: the wave that the harmonics add up to', c => { const n = 2400, y = noise() ? NOISE.subarray(0, 960) : wave(amps, push, .02, n), top = Math.max(1e-6, ...y.map(Math.abs)); scope(c, { div: .002, lanes: [{ name: noise() ? 'Noise' : 'All of them together', lo: -1.1, hi: 1.1, traces: [{ y: y.map(v => v / top), h: noise() ? 1 / 48000 : .02 / n }] }] }); });
    const read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const heard = () => { const t = amps.reduce((a, x) => a + x * x, 0); return amps.map(a => a / Math.max(.8, Math.sqrt(t)) * .8); };   // equally loud whatever the shape, as nearly as power says
    const change = () => {
      const h = heard(); playing.forEach(([o, g], i) => { o.frequency.setTargetAtTime(place(i + 1, push), o.context.currentTime, .01); g.gain.setTargetAtTime(h[i], g.context.currentTime, .015); });
      const hz = place(picked, push); read.textContent = noise() ? 'Every frequency' : `Harmonic ${picked}: ${say(hz)}`; more.textContent = noise() ? 'so no note' : tune(hz); strength.name.textContent = `Strength of harmonic ${picked}`; strength.value = Math.max(FLOOR, decibels(amps[picked - 1])); which.set(hand ? null : name); for (const e of [strength.input, before, after, single]) e.disabled = noise();
      const s = square(amps); if (!hand || name !== 'saw') tell(''); else if (!s.even && !s.odd) push ? tell('Now bring them back in line.') : tell('That is a square: the odd ones alone, each as strong as 1 ÷ its number.', true); else if (s.odd) tell('For a square, leave 1, 3, 5 and so on as the saw has them.'); else tell(`${s.even} that a square doesn’t have still sound${s.even === 1 ? 's' : ''}.`);
      bars.paint(); trace.paint();
    };
    const set = (i, db) => { const sign = Math.sign(amps[i - 1]) || 1; amps[i - 1] = db <= FLOOR + .5 ? 0 : sign * 10 ** (Math.min(0, db) / 20); if (noise()) return; hand = true; change(); };
    const which = kit.choice('Start from', [['Pure', 'sine'], ['Saw', 'saw'], ['Square', 'square'], ['Triangle', 'triangle'], ['Noise', 'noise']], name, x => { const was = noise(); if (!play.on) kit.quiet(); name = x; hand = false; tell(''); if (!noise()) amps = shape(x); change(); if (play.on && (was || noise())) { play.stop(); play.start(); } });
    const strength = kit.slider({ label: 'Strength of harmonic 1', min: FLOOR, max: 0, step: 1, value: 0, show: x => x <= FLOOR ? 'off' : x ? `−${-x} dB` : '0 dB', on: x => set(picked, x) });
    const pick = i => { picked = Math.min(COUNT, Math.max(1, i)); change(); }, before = kit.button('◂ Lower one', () => pick(picked - 1)), after = kit.button('Higher one ▸', () => pick(picked + 1));
    const line = kit.slider({ label: 'Pushed out of line', min: 0, max: .15, step: .005, value: 0, show: x => x ? `harmonic 2 at × ${(2 ** (1 + x)).toFixed(2)}` : 'in line', on: x => { push = x; change(); } });
    const all = (at, out) => { if (noise()) { const b = at.createBuffer(1, NOISE.length, 48000); b.copyToChannel(NOISE, 0); const n = new AudioBufferSourceNode(at, { buffer: b, loop: true }), g = new GainNode(at, { gain: .6 }); n.connect(g).connect(out); n.start(); return () => n.stop(); } const h = heard(); const mine = playing = h.map((a, i) => { const o = new OscillatorNode(at, { frequency: place(i + 1, push) }), g = new GainNode(at, { gain: a }); o.connect(g).connect(out); return [o, g]; }); const t = at.currentTime + .02; mine.forEach(p => p[0].start(t)); return () => { mine.forEach(p => p[0].stop()); if (playing === mine) playing = []; }; };
    const play = kit.player(() => all), strike = kit.button('Strike', () => kit.once((at, out) => { const g = new GainNode(at, { gain: 1 }); g.connect(out); g.gain.setTargetAtTime(0, at.currentTime + .03, .45); return all(at, g); }, 2.6));
    let timers = []; const single = kit.button('One by one', () => {
      const six = amps.map((a, i) => i + 1).filter(k => amps[k - 1]).slice(0, 6), each = .62; timers.forEach(clearTimeout); timers = [];
      kit.once((at, out) => { const t0 = at.currentTime + .05, h = heard(), os = amps.map((a, i) => { const o = new OscillatorNode(at, { frequency: place(i + 1, push) }), g = new GainNode(at, { gain: 0 }), n = six.indexOf(i + 1); if (n >= 0) { g.gain.setTargetAtTime(.6, t0 + n * each, .012); g.gain.setTargetAtTime(0, t0 + (n + 1) * each - .06, .015); } g.gain.setTargetAtTime(h[i], t0 + six.length * each + .1, .012); o.connect(g).connect(out); o.start(t0); return o; });
        six.forEach((k, n) => timers.push(setTimeout(() => { alone = picked = k; change(); }, 50 + n * each * 1000))); timers.push(setTimeout(() => { alone = 0; change(); }, 50 + six.length * each * 1000)); return () => os.forEach(o => o.stop()); }, six.length * each + 2.2, () => { timers.forEach(clearTimeout); alone = 0; change(); });
    });
    const c = bars.canvas; let held = 0, from = 0, moved = false; const kept = []; const at = e => { const r = c.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; }, lift = e => { const [, y] = at(e); set(held, FLOOR * (1 - (map.base - y) / map.tall)); };
    c.addEventListener('pointerdown', e => { if (noise()) return; const [x, y] = at(e); if (y > map.base + 20) return; let best = 30; held = 0; amps.forEach((_, i) => { const d = Math.abs(map.X(place(i + 1, push)) - x); if (d < best) { best = d; held = i + 1; } }); if (!held) return; e.preventDefault(); c.setPointerCapture(e.pointerId); picked = held; from = y; moved = false; change(); });
    c.addEventListener('pointermove', e => { if (!held || !c.hasPointerCapture(e.pointerId)) return; if (Math.abs(at(e)[1] - from) > 4) moved = true; if (moved) lift(e); });
    c.addEventListener('pointerup', () => { if (held && !moved) { const i = held - 1; if (amps[i]) { kept[i] = amps[i]; set(held, FLOOR); } else { amps[i] = kept[i] ?? 1 / held; hand = true; change(); } } held = 0; }); c.addEventListener('pointercancel', () => { held = 0; });   // a tap switches it off, or on again
    return { shape: 'harm', players: [play], start: change, parts: [bars.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el, single, strike), which.el, line.el, make('p', { className: 'now' }, read, more), make('div', { className: 'nudges' }, before, after), strength.el), trace.el] };
  },
};
