// The figures of the lessons on volts.
import { scope, spectrum, note, say, tune, nice, eng, colours } from '../../engine/instruments.js';
import { Voice, fineness } from '../../engine/live.js';
import { netlist } from '../../engine/sheet.js';
import { ohms } from '../../engine/solver.js';
import * as c from './circuits.js';
import * as tr from '../../drumr80/circuits.js';
import { rest, NINE, TOP, TUNE, TONE, RIDING, GULP, jobs, bits, rhythm, beating, oscillators, lone } from './bench.js';

const volts = v => `${(Math.abs(v) < .005 ? 0 : v).toFixed(2).replace('-', '−')} V`, both = x => x < .99e-8 || x >= .999e-6 ? eng(x, 'F') : `${eng(x, 'F')} = ${+(x * 1e6).toPrecision(3)} µF`, whole = x => Math.round(x).toLocaleString('en');
/** Colours each wire by its volts, from grey at 0 to amber at `top`. */
const heat = (d, top, at) => { for (const w of d.svg.querySelectorAll('.wire')) { const p = w.querySelector('path:not(.grip)'); p.style.stroke = `color-mix(in srgb, var(--hot) ${Math.round(100 * Math.max(0, Math.min(1, at(w.dataset.net) / top)))}%, var(--ghost))`; p.style.strokeWidth = 2.2; } };
/** What the probes read, the last twenty seconds of it, a thousand times a second. */
const tape = n => { let ys = Array.from({ length: n }, () => []); return { get ys() { return ys; }, get length() { return ys[0].length; }, cut: 0, add(feed) { for (let i = 0; i < feed.length; i++) ys[i % n].push(feed[i]); if (ys[0].length > 24000) { const d = ys[0].length - 16000; ys = ys.map(y => y.slice(d)); this.cut += d; } }, last: k => ys[k].at(-1) ?? 0 }; };

export const figures = {
  /* ---- lesson 4 ---- */
  divider(root, kit) {
    const { make } = kit, SHEETS = { two: c.two, knob: c.turned, load: c.loaded }; let kind = 'two', at = .5, flow, speeds = []; const v = { R1: 10e3, R2: 10e3, R3: 10e3 }, tell = kit.task(root, false), long = x => { const y = +x.toPrecision(2); return `${eng(y, 'Ω')}${y >= 1000 ? ` = ${whole(y)} Ω` : ''}`; };
    const d = kit.drawing(SHEETS.two, 'A voltage divider', { values: v, room: [4.5, 0, 0, 1] }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const change = () => {
      const s = SHEETS[kind], net = rest(s, NINE, { values: v, at: { knob: at } }), sheet = { ...s, parts: s.parts.map(p => p.id === 'P1' ? { ...p, at } : p) }, mid = (sheet === s ? net : rest(sheet, NINE, { values: v }))('middle'); d.render(v, {}, s);
      kit.level(d.over, { x: 5, y: 2, h: 10, hi: 9 })(mid); kit.label(d.over, 6.5, 2.6, 'volts v')('9 V'); kit.label(d.over, 6.5, 12, 'volts v')('0 V'); kit.label(d.over, 5.5, 13.4, 'volts v', 'middle')('middle'); heat(d, 9, n => n === '+9' ? 9 : n === 'gnd' ? 0 : mid);
      const low = kind === 'two' ? v.R2 : v.R3 && 10e3 * at + 10, i1 = kind === 'two' ? mid / v.R2 : mid / low + (kind === 'load' ? mid / v.R3 : 0), i2 = mid / low, main = [[10, 2], [10, 12]];
      flow = kit.flow(d.over, kind === 'load' ? [[[10, 2], [10, 7]], [[10, 7], [10, 12]], [[12, 7], [15, 7], [15, 12]]] : [main]); speeds = kind === 'load' ? [i1, i2, mid / v.R3] : [i1]; d.over.classList.toggle('still-now', kit.calm.matches);
      read.textContent = `${volts(mid)} in the middle`; more.textContent = kind === 'load' ? `${volts(9 * at)} without the load` : `${+(i1 * 1000).toPrecision(2)} mA flows: 9 V ÷ ${eng(kind === 'two' ? v.R1 + v.R2 : 10e3, 'Ω')}`; if (kind === 'two' && Math.abs(mid - 3) < .1) tell('There: the lower one has a third of the total resistance, so it gets a third of the volts.', true); else tell('');
      for (const [k, e] of [['two', a.el], ['two', b.el], ['knob', turn.el], ['load', turn.el], ['load', load.el]]) if (k === kind || e !== turn.el) e.hidden = k !== kind; else if (kind === 'two') e.hidden = true;
    };
    const res = (id, words) => kit.slider({ label: words, min: 1e3, max: 1e6, step: .01, value: v[id], log: true, show: long, on: x => { v[id] = +x.toPrecision(2); change(); } }), a = res('R1', 'Upper resistor R1'), b = res('R2', 'Lower resistor R2'), load = res('R3', 'Load R3'), turn = kit.slider({ label: 'Knob P1', min: 0, max: 1, step: .01, value: .5, show: x => `${Math.round(100 * x)} %`, on: x => { at = x; change(); } });
    const which = kit.choice('In the drawing', [['Two resistors', 'two'], ['A knob', 'knob'], ['A knob and a load', 'load']], kind, x => { kind = x; change(); });
    kit.motion(root, ms => speeds.forEach((i, k) => flow.move(k, Math.min(8, i * 55 * ms))));
    return { shape: 'side', start: change, parts: [d.el, make('div', { className: 'controls' }, which.el, a.el, b.el, turn.el, load.el, make('p', { className: 'now' }, read, more))] };
  },
  volume(root, kit) {
    const { make } = kit, shift = .001; let at = .5; const job = kit.circuit(() => jobs.volume(at)), n = 800, wave = k => Float32Array.from({ length: n + 1 }, (_, i) => k * TONE.amp * Math.sin(2 * Math.PI * TONE.hz * i * .01 / n));
    const ratio = () => rest({ ...c.volume, parts: [{ ...c.volume.parts[0], at }] }, { in: 1 })('out'), d = kit.drawing(c.volume, 'A knob between a tone and the output'), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const see = kit.screen('Oscilloscope: the tone before and after the knob', e => scope(e, { div: shift, lanes: [{ names: [['Before', colours().ghost], ['After', colours().hot]], lo: -1.15, hi: 1.15, marks: [[1, '1 V'], [-1, '−1 V', true]], traces: [{ y: wave(1), h: .01 / n, colour: colours().ghost }, { y: wave(ratio()), h: .01 / n }] }] }));
    const change = () => { const k = ratio(); job.set({ at: { P1: at } }); read.textContent = `${eng(+(k * TONE.amp).toFixed(3), 'V')} of 1 V`; more.textContent = k < .002 ? 'Nothing left' : `${(20 * Math.log10(k)).toFixed(1).replace('-', '−').replace(/^−0\.0$/, '0')} dB`; see.paint(); };
    const turn = kit.slider({ label: 'Knob P1', min: 0, max: 1, step: .01, value: at, show: x => `${Math.round(100 * x)} %`, on: x => { at = x; change(); } }), play = kit.player(() => job.build, { level: .25 });
    return { shape: 'three', players: [play], start: change, parts: [d.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el, kit.button('Half', () => { at = turn.value = .5; change(); })), turn.el, make('p', { className: 'now' }, read, more)), see.el] };
  },
  /* one circuit, three drawings: a wire that is touched lights up in all */
  ways(root, kit) {
    const { make } = kit, three = [[c.wired, 'Every wire drawn'], [c.marked, 'With signs for ground'], [c.named, 'With a name for the middle']], read = make('p', { className: 'under2', attr: { 'aria-live': 'polite' } }), WORDS = { top: 'The 9 V side.', middle: 'The middle: R1, R2 and R3 meet here.', ground: 'Ground, 0 V.' };
    const role = (s, net) => { const [r1, r2] = s.parts.map((_, i) => s.nets[i]); return net === r1[0] ? 'top' : net === r1[1] ? 'middle' : net === r2[1] ? 'ground' : null; };
    const ds = three.map(([s, t]) => { const d = kit.drawing(s, t); for (const p of s.parts) d.find(p.id)?.setAttribute('aria-label', `${p.id}, 10 kΩ`); return { d, s, t }; }), light = k => { for (const { d, s } of ds) for (const w of d.svg.querySelectorAll('.wire')) w.classList.toggle('lit', role(s, w.dataset.net) === k); read.textContent = WORDS[k]; which.set(k); };
    const which = kit.choice('Light up', [['9 V', 'top'], ['The middle', 'middle'], ['Ground', 'ground']], 'middle', light);
    for (const { d, s } of ds) d.el.addEventListener('click', e => { const w = e.target.closest('.wire'); if (w) light(role(s, w.dataset.net)); });
    return { shape: 'trio', start: () => light('middle'), parts: [...ds.map(({ d, t }) => make('div', {}, make('p', { className: 'over-it', textContent: t }), d.el)), make('div', { className: 'controls' }, which.el, read)] };
  },
  ladder(root, kit) {
    const { make } = kit, on = [0, 0, 1, 0, 1, 0], tell = kit.task(root), job = kit.circuit(() => jobs.ladder(on)), d = kit.drawing(c.ladder, 'Six switches on a ladder of resistors'); d.el.classList.add('scrolls'); let tune1 = 0, own = false;
    const read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), X = [6, 12, 18, 24, 30, 36], says = X.map(x => kit.label(d.over, x + .5, 10.3, 'volts')), sources = Object.keys(bits(on)), keys = kit.screen('The tone’s place on a keyboard', e => { const hz = now(); spectrum(e, { lo: 98, hi: 4400, wide: 5, bars: [{ hz, db: 0, name: note(hz).name, colour: colours().hot }] }); }, 'spectrum small');
    let out = 0; const now = () => TUNE.base * 2 ** (TUNE.octaves * out);
    const change = () => {
      const net = rest(c.ladder, bits(on)); out = net('out'); job.set({ values: Object.fromEntries(sources.map(k => [`V${k}`, bits(on)[k]])) }); on.forEach((v, i) => { says[i](v ? '5.33 V' : '0 V'); toggles[i].show(!!v); }); heat(d, TOP, net);
      const steps = on.reduce((a, v, i) => a + (v << i), 0); read.textContent = `${out.toFixed(3)} V`; more.textContent = `${tune(now())}, ${say(now())}`; keys.paint(); if (own && steps === 12) tell('Four steps and eight steps: twelve semitones, and exactly 1 V.', true); else tell(own && !tune1 && steps ? `That is ${steps} semitone${steps > 1 ? 's' : ''} up.` : '');
    };
    const toggles = on.map((v, i) => kit.toggle(String(i + 1), !!v, x => { stop(); on[i] = +x; own = true; change(); }, { attr: { 'aria-label': `Switch ${i + 1}` } })), stop = () => { clearInterval(tune1); tune1 = 0; song.show(false); };
    const RIFF = [24, 24, 36, 27, 24, 34, 31, 27], song = kit.toggle('Let it play', false, x => { if (!x) return stop(); own = false; tell(''); play.start(); let k = 0; const step = () => { const n = RIFF[k++ % RIFF.length]; on.forEach((_, i) => { on[i] = n >> i & 1; }); change(); }; step(); tune1 = setInterval(step, 210); });
    const play = kit.player(() => job.build, { level: .16, told: v => { if (!v && tune1) stop(); } });
    return { shape: 'broad', players: [play], start: change, parts: [make('p', { className: 'swipe', textContent: 'The drawing goes on to the right.' }), d.el, make('div', { className: 'controls' }, make('div', { className: 'choice', attr: { role: 'group', 'aria-label': 'Switches' } }, make('span', { textContent: 'Switches' }), make('div', {}, ...toggles)), make('div', { className: 'go' }, play.el, song, kit.button('All down', () => { stop(); on.fill(0); own = true; change(); })), make('p', { className: 'now' }, read, more)), keys.el] };
  },

  /* ---- lesson 5 ---- */
  fill(root, kit) {
    const { make } = kit, v = { R1: 100e3, C1: 2.2e-6 }, tell = kit.task(root); let swapped = false, key = 'down', touched = false, auto = 0, past = tape(1), own, cast = null, level, flow, went = 0, seen = true, live = false;
    const RC = () => v.R1 * v.C1, sheet = () => swapped ? c.edge : c.fill, top = () => key === 'up' ? 5 : 0, stored = () => swapped ? top() - past.last(0) : past.last(0), job1 = () => ({ ...jobs.fill(swapped, key, v), ...past.length && { state: { caps: [stored()] } } });
    // `live`: what is played is what is shown. Until the sound has opened, the page's own goes on
    const job = kit.circuit(() => { live = true; return { ...jobs.fill(swapped, key, v), state: own.state }; }, f => { if (!live) return; past.add(f); if (kit.calm.matches && past.length % 250 < f.length) { lay(); see.paint(); } }), d = kit.drawing(c.fill, 'A switch, a resistor and a capacitor', { values: v, set: { key } }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    // `cast`: the last throw, if nothing was turned since: when it was, and from where to where the voltage goes
    const div = () => nice(Math.max(.4, Math.min(10, 4 * RC())) / 10), see = kit.screen('Oscilloscope: the voltage after the resistor, climbing fast at first and then ever slower', e => { const n = div() * 1e4, from = Math.max(0, past.length - n); scope(e, { div: div(), lanes: [{ name: 'Curve', lo: swapped ? -5.6 : -.3, hi: 5.6, marks: [[5, '5 V', true], [0, '0 V'], ...cast ? [[cast.from + (cast.to - cast.from) * (1 - Math.exp(-1)), swapped ? '37 % left' : '63 % of the way', cast.to > cast.from]] : []], traces: [{ y: past.ys[0], h: .001, from }] }], upright: cast ? [[(cast.at - past.cut - from) / 1000 + RC(), 'R × C']] : [] }); });
    const show = () => { d.render(v, { key }, sheet()); level = kit.level(d.over, { x: swapped ? 9.5 : 11.4, y: swapped ? 8.6 : 9, h: 4, lo: 0, hi: 5 }); flow = kit.flow(d.over, swapped ? [[[4, 7], [8, 7]], [[12, 7], [14, 7], [14, 13]]] : [[[4, 7], [14, 7], [14, 10]]]); d.over.classList.toggle('still-now', kit.calm.matches); lay(); };
    const lay = () => { const u = stored(); level(Math.max(0, u)); flow.set(0, u * 14); if (swapped) flow.set(1, u * 14); };
    const words = () => { read.textContent = `R × C = ${eng(RC(), 's')}`; more.textContent = `${eng(v.R1, 'Ω')} × ${eng(v.C1, 'F')}`; const off = RC() - .022; if (!touched || swapped) tell(''); else if (Math.abs(off) < .0012) tell('That is the TB-303’s slide. It has 100 kΩ and 0.22 µF.', true); else tell(`Too ${off > 0 ? 'slow' : 'fast'} for the TB-303.`); };
    const change = () => { const x = { values: v }; cast = null; job.set(x); own.set(x); words(); show(); see.paint(); }, begin = () => { own = new Voice(job1(), 1000); };
    const run = n => { own.fill(new Float32Array(n)); past.add(own.take()); }, throwIt = () => { const was = stored(); key = key === 'up' ? 'down' : 'up'; const x = { closed: { W1: key === 'up', W2: key === 'down' } }; job.set(x); own.set(x); cast = { at: past.length + past.cut, from: swapped ? top() - was : was, to: swapped ? 0 : top() }; if (kit.calm.matches && !live) run(Math.round(div() * 9000)); show(); see.paint(); };
    const lever = kit.button('Throw the switch', () => throwIt(), { className: 'lever' }), again = kit.toggle('Keep switching', false, x => { clearInterval(auto); auto = 0; if (x) { throwIt(); auto = setInterval(() => { if (!document.hidden && seen) throwIt(); }, Math.max(450, Math.min(10000, 4.5 * RC() * 1000))); } });
    new IntersectionObserver(e => { seen = e.at(-1).isIntersecting; }).observe(root);
    const rePace = () => { if (auto) { again.click(); again.click(); } }, res = kit.slider({ label: 'Resistor R1', min: 1e4, max: 4.7e5, step: .005, value: v.R1, log: true, show: x => eng(+x.toPrecision(2), 'Ω'), on: x => { v.R1 = +x.toPrecision(2); touched = true; change(); } }), cap = kit.slider({ label: 'Capacitor C1', min: 1e-8, max: 4.7e-6, step: .005, value: v.C1, log: true, show: x => both(+x.toPrecision(2)), on: x => { v.C1 = +x.toPrecision(2); touched = true; change(); } }); for (const s of [res, cap]) s.input.addEventListener('change', rePace);
    const fresh = () => { past = tape(1); cast = null; begin(); run(1500); }, order = kit.choice('Which comes first', [['Resistor', false], ['Capacitor', true]], false, x => { const was = play.on; if (was) play.stop(); swapped = x; fresh(); show(); see.paint(); words(); if (was) play.start(); });
    const play = kit.player(() => job.build, { level: .16, told: x => { live = false; if (!x) begin(); } });
    kit.motion(root, ms => { if (!live) { went += ms; const n = Math.floor(went); went -= n; if (n) run(n); } if (past.length) { lay(); see.paint(); } });
    return { shape: 'three', players: [play], start() { fresh(); show(); words(); see.paint(); }, parts: [d.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, lever, play.el, again), res.el, cap.el, order.el, make('p', { className: 'now' }, read, more)), see.el] };
  },
  between(root, kit) {
    const { make } = kit; let has = true; const d = kit.drawing(c.between, 'A capacitor between two parts of a circuit'), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), H = 2e-5; let ys;
    const work = () => { const v = new Voice({ parts: netlist([has ? c.between : c.direct], { in: RIDING }), out: 'in', probes: ['in', has ? 'out' : 'in'], settle: true }, 1 / H); v.every = 1; v.fill(new Float32Array(5000)); v.take(); while (Math.sin(2 * Math.PI * RIDING.hz * v.t) > .04 || Math.cos(2 * Math.PI * RIDING.hz * v.t) < 0) v.fill(new Float32Array(1)); v.take(); v.fill(new Float32Array(1001)); const f = v.take(); ys = [0, 1].map(k => f.filter((_, i) => i % 2 === k)); };
    const see = kit.screen('Oscilloscope: the tone rides on 5 volts before the capacitor and around 0 after it', e => scope(e, { div: .002, lanes: [{ names: [['Before', colours().cool], ['After', colours().hot]], lo: -1.8, hi: 7.6, marks: [[5, '5 V', true], [0, '0 V', true]], traces: [{ y: ys[0], h: H, colour: colours().cool }, { y: ys[1], h: H }] }] }));
    const change = () => { d.render({}, {}, has ? c.between : c.direct); work(); const lo = Math.min(...ys[1]), hi = Math.max(...ys[1]); read.textContent = `${eng(+lo.toFixed(1), 'V')} to ${eng(+hi.toFixed(1), 'V')}`; more.textContent = has ? 'after: the wiggle, without the 5 V' : 'after: the same as before'; see.paint(); };
    const which = kit.choice('Between them', [['A capacitor', true], ['A wire', false]], true, x => { has = x; change(); });
    return { shape: 'three', start: change, parts: [d.el, make('div', { className: 'controls' }, which.el, make('p', { className: 'now' }, read, more)), see.el] };
  },
  store(root, kit) {
    const { make } = kit, full = rest(c.bare, NINE)('s'); let has = false, past = tape(1), own, went = 0, low = full, live = false; const d = kit.drawing(c.bare, 'An oscillator and a drum on one battery', { set: { gulp: false } }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const job1 = () => ({ ...jobs.store(has, false), ...past.length && { state: { caps: has ? [past.last(0)] : [] } } }), take = f => { past.add(f); low = Math.min(low, ...f); if (kit.calm.matches) see.paint(); }, job = kit.circuit(() => { live = true; return { ...jobs.store(has, false), state: own.state }; }, f => { if (live) take(f); });
    const begin = () => { own = new Voice(job1(), 1000); }, fresh = () => { past = tape(1); begin(); past.add(Array(1000).fill(own.s.volts('s'))); low = full; }, run = n => { own.fill(new Float32Array(n)); take(own.take()); };
    const see = kit.screen('Oscilloscope: the supply’s voltage, which dips when the drum takes its gulp', e => scope(e, { div: .1, lanes: [{ name: 'Supply', lo: -.4, hi: 10, marks: [[full, eng(+full.toFixed(1), 'V')], [0, '0 V']], traces: [{ y: past.ys[0], h: .001, from: Math.max(0, past.length - 1000) }] }] }));
    const show = gulp => d.render({}, { gulp }, has ? c.stored : c.bare), words = () => { const sagged = low < full - .3; read.textContent = sagged ? `Down to ${eng(+low.toFixed(1), 'V')}` : eng(+full.toFixed(1), 'V'); more.textContent = !sagged ? 'at rest' : has ? 'The capacitor fills in' : 'The oscillator goes flat'; };
    let hit = 0; const go = () => { if (hit) return; low = full; const x = { hold: { W1: GULP } }; if (live) job.set(x); else { own.set(x); if (kit.calm.matches) run(500); } show(true); hit = setTimeout(() => { hit = 0; show(false); words(); }, 200); };
    const which = kit.choice('Beside the supply', [['Nothing', false], ['A capacitor', true]], false, x => { const was = play.on; if (was) play.stop(); has = x; fresh(); show(false); words(); see.paint(); if (was) play.start(); });
    const play = kit.player(() => job.build, { level: .16, told: x => { live = false; if (!x) begin(); } });
    kit.motion(root, ms => { if (!live) { went += ms; const n = Math.floor(went); went -= n; if (n) run(n); } see.paint(); });
    return { shape: 'three', players: [play], start() { fresh(); show(false); words(); see.paint(); }, parts: [d.el, make('div', { className: 'controls' }, which.el, make('div', { className: 'go' }, play.el, kit.button('Hit the drum', go, { className: 'lever' })), make('p', { className: 'now' }, read, more)), see.el] };
  },

  /* ---- lesson 6 ---- */
  startover(root, kit) {
    const { make } = kit, v = { R1: 100e3, C1: 10e-6 }, tell = kit.task(root, false); let found, past = tape(2), own = null, forked = false, tried = false, won = false, fork = null, went = 0; const slow = () => found.hz < 16, roll = () => slow() && !kit.calm.matches, div = () => nice((slow() ? 3.2 : 2.6) / found.hz / 10);
    const job = kit.circuit(() => ({ ...jobs.oscillator(v, fineness(found.hz)), state: own.state }), f => { if (play.on) past.add(f); }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const d = kit.drawing(c.oscillator, 'An inverter with a resistor from its output back to its input, and a capacitor from there to ground', { values: v, touch: { C1: () => cap.input.focus(), R1: () => res.input.focus() } }); let level, flow;
    const see = kit.screen('Oscilloscope: the capacitor’s voltage climbs and falls between two lines, and the output flips each time it meets one', e => { const col = colours(), live = roll(), ys = live ? past.ys : found.ys, h = live ? .001 : found.h, from = live ? Math.max(0, past.length - div() * 1e4) : 0; scope(e, { div: div(), lanes: [{ name: 'Capacitor', share: 1.7, lo: 1.95, hi: 2.95, marks: [[2.7, '2.7 V'], [2.1, '2.1 V', true]], traces: [{ y: ys[0], h, from }] }, { name: 'Output', lo: -.4, hi: 5.4, traces: [{ y: ys[1], h, from, colour: col.cool }] }] }); });
    const bars = kit.screen('Spectrum of the output above a keyboard: mostly odd harmonics, each weaker than the one before', e => {
      if (forked && !won) return spectrum(e, { empty: 'Hidden while you tune by ear' });
      if (slow()) return spectrum(e, { empty: 'Too slow to be a note' }); const n = Math.round(1 / found.hz / found.h), y = found.ys[1], amp = k => { let a = 0, b = 0; for (let i = 0; i < n; i++) { const q = 2 * Math.PI * k * i / n; a += y[i] * Math.cos(q); b += y[i] * Math.sin(q); } return Math.hypot(a, b); }, one = amp(1), all = [];
      for (let k = 1; k * found.hz < 20000 && k < 40; k++) all.push({ hz: k * found.hz, db: 20 * Math.log10(amp(k) / one), name: k <= 9 && k % 2 ? note(k * found.hz).name : '' }); spectrum(e, { bars: all });
    }, 'spectrum');
    const words = () => {
      const f = found.hz, beats = Math.abs(f - 440), there = beats < 1; if (slow()) { read.textContent = `${+f.toPrecision(2)} rounds a second`; more.textContent = f > .6 && f < 5 ? `One round for each beat of a ${Math.round(f * 60)} BPM track` : 'Clicks'; } else { read.textContent = say(f); more.textContent = tune(f); }
      if (forked && !won) { read.textContent = 'By ear'; more.textContent = 'The pitch is hidden while the fork sounds'; } if (!forked || !tried || !play.on) tell(''); else if (there) tell('There: it beats less than once a second. That is within 4 cents of A.', true, () => { won = true; words(); bars.paint(); }); else tell(beats < 15 ? 'Close: do you hear it beat? Now the resistor.' : slow() ? 'Still clicks: a much smaller capacitor.' : 'Still far off: move the capacitor.');
    };
    const show = () => { d.render(v); level = kit.level(d.over, { x: 4.1, y: 6, h: 4, hi: 5, marks: [2.7, 2.1] }); flow = kit.flow(d.over, [[[16, 4], [18, 4], [18, 0], [8, 0], [8, 6]]], 21); d.over.classList.toggle('still-now', !roll()); lay(); }, lay = () => { const u = roll() && past.length ? past.last(0) : 2.4; level(u); flow.set(0, u / .6 * 34); };
    const change = byHand => { tried ||= byHand === true && forked; v.C1 = cap.value; v.R1 = res.value; found = rhythm(beating(v), hz => nice((hz < 16 ? 3.2 : 2.6) / hz / 10) * 10 + 1 / hz); won &&= Math.abs(found.hz - 440) < 1; const x = { values: v }; own?.set(x); job.set({ ...x, fine: fineness(found.hz) }); show(); words(); see.paint(); bars.paint(); };
    const cap = kit.slider({ label: 'Capacitor C1', min: 1e-8, max: 1e-5, step: .0005, value: v.C1, log: true, show: both, on: () => change(true) }), res = kit.slider({ label: 'Resistor R1', min: 2e4, max: 5e5, step: .0002, value: v.R1, log: true, show: x => eng(x, 'Ω'), on: () => change(true) }), nudge = by => { res.value *= 10 ** by; change(true); };
    // the fork sounds beside the circuit, so it is part of what Play starts
    const play = kit.player(() => (at, out) => { const end = job.build(at, out), o = new OscillatorNode(at, { frequency: 440 }), g = new GainNode(at, { gain: forked ? .4 : 0 }); o.connect(g).connect(out); o.start(); fork = g; return () => { end(); o.stop(); if (fork === g) fork = null; }; }, { level: .22, told: x => { if (x) return; own = new Voice({ ...jobs.oscillator(v, 1), state: past.length ? { caps: [past.last(0)], high: past.last(1) > 2.5 } : own.state }, 1000); forked = false; hum.show(false); words(); bars.paint(); } });
    const hum = kit.toggle('Tuning fork, 440 Hz', false, x => { forked = x; tried = won = false; if (x) play.start(); fork?.gain.setTargetAtTime(x ? .4 : 0, fork.context.currentTime, .015); words(); bars.paint(); }, { className: 'fork' });
    kit.motion(root, ms => { if (!roll()) return; if (!play.on) { went += ms; const n = Math.floor(went); went -= n; if (n) { own.fill(new Float32Array(n)); past.add(own.take()); } } if (past.length) { lay(); see.paint(); } });
    return { shape: 'four', players: [play], start() { own = new Voice(jobs.oscillator(v, 1), 1000); own.fill(new Float32Array(2600)); past.add(own.take()); change(); }, parts: [d.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el, hum), cap.el, res.el, make('div', { className: 'nudges' }, kit.button('A touch lower', () => nudge(.0006)), kit.button('A touch higher', () => nudge(-.0006))), make('p', { className: 'now' }, read, more)), see.el, bars.el] };
  },

  /* ---- a real drawing, without its names ---- */
  alone(root, kit) {
    const { make } = kit, S = tr.metal, hidden = { ...S, parts: S.parts.map(({ name, label, knob, note, says, ...p }) => ({ ...p, name: ' ' })), tags: [] }, all = oscillators(S), mine = new Map(all.flatMap((o, i) => o.parts.map(p => [p.id, i]))), got = new Set(), tell = kit.task(root), KIND = { I: 'an inverter', R: 'a resistor', C: 'a capacitor', A: 'an op-amp' }, NOT = { R: 'This resistor doesn’t go round an inverter. Follow its wires.', C: 'This capacitor doesn’t hang on an inverter’s input.', A: 'An op-amp: that is for a later lesson.' }, ohm = p => eng(p.t === 'C' ? p.v : ohms(p), p.t === 'C' ? 'F' : 'Ω');
    let at = null, changed = {}, named = false; const TARGET = 2, hz = (i, values) => rhythm(lone(S, all[i], values)).hz, asked = () => got.size === 6, job = () => ({ parts: lone(S, all[at ?? 0], changed), out: all[at ?? 0].o, full: 5, probes: [all[at ?? 0].i], fine: 3 });
    const read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), sound = kit.circuit(job), touch = Object.fromEntries(S.parts.map(p => [p.id, () => pick(p)]));
    const d = kit.drawing(hidden, 'Six oscillators and two filters from the TR-808, without names', { touch }); d.el.classList.add('scrolls'); const kinds = () => S.parts.forEach(p => { const e = d.find(p.id); e.setAttribute('aria-label', `${KIND[p.t].replace(/^an? /, '')}${p.v ? `, ${ohm(p)}` : ''}${named ? `, ${p.name ?? p.id}` : ''}`); });
    const paint = () => { d.over.innerHTML = ''; all.forEach((o, i) => { if (got.has(i) && (!asked() || i === TARGET)) kit.label(d.over, o.inv.x - .3, o.inv.y + 2.4, 'volts', 'middle')(say(hz(i, i === TARGET ? changed : {}))); }); S.parts.forEach(p => { const i = mine.get(p.id); d.find(p.id).classList.toggle('found', got.has(i) && (!asked() || i === TARGET)); }); all.forEach((o, i) => { for (const n of [o.i, o.o]) d.wires(n).forEach(w => w.classList.toggle('lit', got.has(i) && (!asked() || i === TARGET))); }); };
    const half = kit.button('Half as large', () => turn(.5)), twice = kit.button('Twice as large', () => turn(2)), pair = make('div', { className: 'nudges', hidden: true }, half, twice), names = kit.button('Show the names', () => { named = !named; names.textContent = named ? 'Hide the names' : 'Show the names'; d.render(changed, {}, named ? S : hidden); kinds(); paint(); if (chosen) d.find(chosen.id).classList.add('on'); });
    let chosen = null; const again = () => { if (play.on) { play.stop(); play.start(); } };
    const pick = p => {
      const i = mine.get(p.id); d.svg.querySelectorAll('.on').forEach(e => e.classList.remove('on'));
      if (!asked()) {
        if (i === undefined) { read.textContent = `${got.size} of 6`; more.textContent = NOT[p.t]; return; }
        const had = got.has(i); got.add(i); at = i; play.el.disabled = false; read.textContent = `${got.size} of 6`; more.textContent = got.size < 6 ? had ? 'You have this one already.' : `One of them. It plays ${say(hz(i))}.` : 'All six. Now one is marked: touch a part of it, and make it lower.'; if (asked()) { at = TARGET; changed = {}; names.hidden = false; } paint(); again(); if (asked()) d.find(all[TARGET].inv.id).scrollIntoView({ block: 'center', inline: 'center', behavior: kit.calm.matches ? 'auto' : 'smooth' }); return;
      }
      d.find(p.id).classList.add('on'); chosen = p; const fixed = 'IA'.includes(p.t); pair.hidden = fixed; read.textContent = `${KIND[p.t].replace(/^an? /, '').replace(/^./, x => x.toUpperCase())}${p.v ? `, ${ohm(p)}` : ''}`; more.textContent = fixed ? 'Its value can’t be turned. Try another part.' : 'What do you do to it?'; if (innerWidth < 860) pair.scrollIntoView({ block: 'nearest' });
    };
    const turn = k => {
      const p = chosen, was = hz(TARGET), v = { [p.id]: p.v * k }, now = hz(TARGET, v); changed = v; at = TARGET; again(); read.textContent = `${say(was)} → ${say(now)}`;
      if (mine.get(p.id) !== TARGET) { changed = {}; tell(''); more.textContent = mine.has(p.id) ? 'The marked one doesn’t change. This part belongs to another.' : 'The marked one doesn’t change. This part comes after it.'; } else if (now < was) { more.textContent = 'Lower: it takes longer to fill and to empty.'; tell('You have read a piece of a real schematic, and changed it.', true); } else { more.textContent = 'Higher: it fills faster now. The other way?'; tell(''); } d.render(changed, {}, named ? S : hidden); kinds(); paint(); d.find(p.id).classList.add('on');
    };
    const play = kit.player(() => sound.build, { level: .16 }); play.el.disabled = true; names.hidden = true;
    return { shape: 'exam', players: [play], start() { kinds(); read.textContent = '0 of 6'; more.textContent = 'Touch a part of each oscillator.'; }, parts: [make('div', { className: 'controls' }, make('p', { className: 'now', attr: { 'aria-live': 'polite' } }, read, more), pair, make('div', { className: 'go' }, play.el, names)), make('p', { className: 'swipe', textContent: 'The drawing goes on to the right.' }), d.el] };
  },
};
