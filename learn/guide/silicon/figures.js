// The figures of the lessons on transistors.
import { scope, spectrum, note, nice, eng, colours, volts, heat } from '../../engine/instruments.js';
import * as c from './circuits.js';
import * as tb from '../../bassr81/circuits.js';
import * as tr from '../../drumr80/circuits.js';
import { traces, dB } from '../volts/bench.js';
import { jobs, LAMPS, lit, GATES, gated, HELD, latch, SLIDER, follow, sliding, A, worked, toned, WANTED, COPIERS, copied, BELOW, through } from './bench.js';

const two = x => +x.toPrecision(2), milli = a => eng(a < 5e-7 ? 0 : two(a), 'A'), ohm = x => eng(two(x), 'Ω');
/** A lamp's light around its part. */
const glow = (kit, d, x, y) => { const e = document.createElementNS('http://www.w3.org/2000/svg', 'circle'); e.setAttribute('cx', x * 13); e.setAttribute('cy', y * 13); e.setAttribute('r', 25); e.setAttribute('class', 'glow'); d.over.prepend(e); return amps => { e.style.opacity = Math.min(1, amps / .0877) * .6; }; };
/** The way through a transistor at (x, y), from its upper leg to its lower. */
const legs = (x, y) => [[x + 1, y - 1.23], [x - .54, y - .4], [x - .54, y + .4], [x + 1, y + 1.23]];
/** A real drawing without its names and notes. */
const bare = S => ({ ...S, parts: S.parts.map(({ name, label, knob, note, says, ...p }) => ({ ...p, name: ' ' })), tags: [] });

export const figures = {
  /* ---- lesson 10 ---- */
  lamp(root, kit) {
    const { make } = kit; let kind = 'npn', push = 0, flow, speeds = []; const d = kit.drawing(c.npn, 'A transistor that switches a lamp'), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const change = () => {
      const x = lit(kind, push), up = kind === 'pnp'; d.render({}, {}, LAMPS[kind]); heat(d, 9, x.at); glow(kit, d, 14, up ? 10 : 5)(x.lamp); kit.label(d.over, up ? 3 : 3, up ? 6.6 : 11.6, 'volts', 'middle')(eng(two(push), 'V'));
      flow = kit.flow(d.over, [up ? [[12.4, 5], [3, 5]] : [[3, 10], [12.4, 10]], [[14, 3], ...legs(13, up ? 5 : 10), [14, 12]]]); speeds = [x.base, x.lamp]; d.over.classList.toggle('still-now', kit.calm.matches);
      const state = x.lamp < 5e-4 ? 0 : x.left < .3 ? 2 : 1; read.textContent = ['Off', 'In between', 'On'][state]; more.textContent = state ? `${milli(x.base)} ${up ? 'out of' : 'into'} the base, ${milli(x.lamp)} through the lamp${state === 1 ? `: ${Math.round(x.lamp / x.base / 10) * 10} times as much` : `. The lamp has nearly all 9 V, so ${up ? 'pulling lower' : 'pushing harder'} changes nothing`}` : up ? 'The base is less than 0.6 V below the emitter' : 'The base is less than 0.6 V above the emitter';
    };
    const which = kit.choice('Kind', [['NPN', 'npn'], ['PNP', 'pnp']], kind, x => { kind = x; change(); }), turn = kit.slider({ label: 'Control voltage', min: 0, max: 9, step: .1, value: push, show: x => eng(two(x), 'V'), on: x => { push = x; change(); } });
    kit.motion(root, ms => speeds.forEach((i, k) => flow.move(k, Math.min(8, i * 3 * ms))));
    return { shape: 'side', start: change, parts: [d.el, make('div', { className: 'controls' }, turn.el, which.el, make('p', { className: 'now' }, read, more))] };
  },
  gate(root, kit) {
    const { make } = kit; let kind = 'inway', hz = 3, t; const job = kit.circuit(() => jobs.gate(kind, hz)), d = kit.drawing(c.inway, 'A tone and a switch'), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), div = () => nice(1.6 / hz / 10);
    const see = kit.screen('Oscilloscope: the gate, and the tone that it lets through', e => scope(e, { div: div(), lanes: [{ name: 'Gate', lo: -1, hi: 15, share: .7, marks: [[12, '12 V'], [0, '']], traces: [{ y: t.ys[0], h: t.h, colour: colours().cool }] }, { name: 'Out', lo: -.4, hi: .4, marks: [[0, '']], traces: [{ y: t.ys[1], h: t.h, wide: 1.2 }] }] }));
    const change = () => { t = traces(gated(kind, hz), ['gate', 'out'], hz, div() * 10, .5); d.render({}, {}, GATES[kind]); const high = kind === 'inway'; read.textContent = `Gate high: ${high ? 'sound' : 'silence'}`; more.textContent = high ? 'The switch closes, and the tone gets through' : 'The transistor is on, and the tone goes to ground instead'; see.paint(); };
    const again = () => { const was = play.on; if (was) play.stop(); change(); if (was) play.start(); }, which = kit.choice('The switch', [['In its way', 'inway'], ['To ground', 'toground']], kind, x => { kind = x; again(); }), often = kit.slider({ label: 'Gates a second', min: 1, max: 12, step: 1, value: hz, on: x => { hz = x; change(); } }); often.input.addEventListener('change', () => { if (play.on) again(); });
    const play = kit.player(() => job.build, { level: .2 });
    return { shape: 'three', players: [play], start: change, parts: [d.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el), which.el, often.el, make('p', { className: 'now' }, read, more)), see.el] };
  },
  latch(root, kit) {
    const { make } = kit, tell = kit.task(root); let to = 'none', now = latch(to), amps = now.lamp, busy = 0; const d = kit.drawing(c.loose, 'Two transistors, a button and a lamp', { set: { W1: false, W2: false }, room: [0, 0, 0, 1] }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), BACK = { Q1: '22,13 25,13 25,22 2,22 2,16 4,16', Q2: '18,9 18,14 22,14' };
    const show = (on, words) => {
      amps = now.hand(on); d.render({}, { W1: !!on.W1, W2: !!on.W2 }, HELD[to]); glow(kit, d, 22, 16)(amps); if (BACK[to]) { const p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); p.setAttribute('class', 'back'); p.setAttribute('d', `M${BACK[to].split(' ').map(q => q.split(',').map(x => x * 13).join(' ')).join('L')}`); d.over.append(p); }
      read.textContent = amps > .001 ? `Lit, ${milli(amps)}` : 'Dark'; more.textContent = words;
    };
    const press = (id, then) => { clearTimeout(busy); const was = amps > .001; show({ [id]: true }, id === 'W1' ? 'W1 is closed' : 'W2 takes the push from Q1'); busy = setTimeout(() => then(was), 700); };
    const touch = kit.button('Touch', () => press('W1', was => { show({}, amps > .001 ? 'W1 is open again' : 'The push has gone, and so has the light'); if (to === 'Q1' && amps > .001) tell('It stays: the lamp’s own voltage now pushes Q1, and Q1 keeps Q2 on.', true); else tell(was ? 'It was lit before you touched it.' : 'It goes out as W1 opens.'); }), { className: 'lever' }), off = kit.button('Switch it off', () => press('W2', () => show({}, amps > .001 ? 'Still lit: Q2 holds itself on, without Q1' : 'Nothing pushes Q1 any more')));
    const which = kit.choice('A way back from the lamp', [['None', 'none'], ['To Q2’s base', 'Q2'], ['To Q1’s base', 'Q1']], to, x => { clearTimeout(busy); to = x; now = latch(to); tell(''); show({}, now.lamp > .001 ? 'Nobody has touched it yet' : 'Waiting for a touch'); });
    return { shape: 'side', start: () => show({}, 'Waiting for a touch'), parts: [d.el, make('div', { className: 'controls' }, which.el, make('div', { className: 'go' }, touch, off), make('p', { className: 'now' }, read, more))] };
  },
  /* the TB-303's pitch circuit without names: what do its four switches do? */
  slide(root, kit) {
    const { make } = kit, S = tb.pitch, hidden = bare(S), tell = kit.task(root), RIGHT = follow(true), said = [null, null, null, null], NOTES = [12, 24, 15, 27]; let high = true, timer = 0, k = 0, named = false, solved = false;
    const job = kit.circuit(() => jobs.slide(NOTES[k], high)), d = kit.drawing(hidden, 'The TB-303’s pitch circuit, without names', { room: [2, 1, 1, 1] }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }); d.el.classList.add('scrolls');
    const SPOT = { Q29: [30.4, 18.8], IC12b: [34, 6.6], Q30: [22.2, 15.6], IC12a: [26, 6.6] }, paint = () => { d.render({}, {}, named ? S : hidden); S.parts.forEach(p => d.find(p.id)?.setAttribute('aria-label', `${{ R: 'resistor', C: 'capacitor', Q: 'transistor', A: 'op-amp', S: 'switch, 4066' }[p.t]}${SLIDER.includes(p.id) ? `, number ${SLIDER.indexOf(p.id) + 1}` : ''}${named ? `, ${p.name ?? p.id}` : ''}`)); SLIDER.forEach((id, i) => { d.find(id).classList.add('found'); const [x, y] = SPOT[id]; kit.label(d.over, x, named && id.startsWith('IC') ? y - 1.3 : y, 'volts big', 'middle')(String(i + 1)); }); kit.label(d.over, 25, 21.6, 'volts', 'middle')(high ? 'slide line, 5 V' : 'slide line, 0 V'); };
    const judge = () => { const set = said.filter(x => x !== null).length, good = said.filter((x, i) => x === RIGHT[i]).length; if (set < 4) { read.textContent = `${set} of 4 answered`; tell(''); return; } if (good < 4) { read.textContent = 'Not all right yet'; more.textContent = 'Begin at 1. If it is on, its collector is at ground. What hangs on that?'; tell(''); } else { read.textContent = 'All four'; more.textContent = '1 is on and holds 2’s middle leg and 3’s base at ground, so both are off. Then the resistor pulls 4’s middle leg up: on'; tell('You have read a whole circuit of the TB-303. Through 4 the capacitor hangs on the resistors, so each new pitch has to fill it. Play it, then take the slide line down.', true, () => { solved = true; play.el.disabled = line.disabled = false; names.hidden = false; }); } };
    const asks = SLIDER.map((id, i) => kit.choice(`${i + 1}`, [['On', true], ['Off', false]], null, x => { if (solved) return asks[i].set(RIGHT[i]); said[i] = x; judge(); })), stop = () => { clearInterval(timer); timer = 0; }, line = kit.toggle('Slide line at 5 V', true, x => { high = x; job.set({ values: { VSLIDE: x ? 5 : 0 } }); paint(); read.textContent = x ? 'It slides' : 'It jumps'; more.textContent = x ? 'The capacitor has to fill through the resistors' : 'All four have changed over. Through 2 the copier keeps the capacitor at each note, ready for the next slide'; }), names = kit.button('Show the names', () => { named = !named; names.textContent = named ? 'Hide the names' : 'Show the names'; paint(); });
    const play = kit.player(() => job.build, { level: .16, told: on => { stop(); if (on) timer = setInterval(() => { k = (k + 1) % NOTES.length; const v = sliding(NOTES[k], high); job.set({ values: Object.fromEntries(Object.entries(v).map(([n, x]) => [`V${n}`, x])) }); }, 380); } }); play.el.disabled = line.disabled = true; names.hidden = true;
    return { shape: 'exam loose', players: [play], start() { paint(); d.el.scrollLeft += d.find('R93').getBoundingClientRect().left - d.el.getBoundingClientRect().left - 8; read.textContent = '0 of 4 answered'; more.textContent = 'The slide line is at 5 V'; }, parts: [make('div', { className: 'controls' }, make('div', { className: 'asks' }, ...asks.map(a => a.el)), make('p', { className: 'now', attr: { 'aria-live': 'polite' } }, read, more), make('div', { className: 'go' }, play.el, line, names)), make('p', { className: 'swipe', textContent: 'The drawing goes on to the left.' }), d.el] };
  },

  /* ---- lesson 11 ---- */
  stage(root, kit) {
    const { make } = kit, tell = kit.task(root); let place = 'c', wave = 'pure', R1 = 1e5, amp = .1, x, own = false; const job = kit.circuit(() => jobs.stage(place, R1, amp, wave)), d = kit.drawing(c.stage, 'One transistor as an amplifier'), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), V = v => eng(two(v), 'V');
    const see = kit.screen('Oscilloscope: the tone that goes in, and the voltages at the collector and the emitter', e => { const col = colours(), { ys, h } = x.t, on = place === 'c'; scope(e, { div: .001, lanes: [{ name: 'Tone', lo: -amp * 1.15, hi: amp * 1.15, share: .5, marks: [[0, '']], traces: [{ y: ys[0], h, colour: col.cool }] }, { names: [['Collector', on ? col.hot : col.quiet], ['Emitter', on ? col.quiet : col.hot]], lo: -.3, hi: 10, marks: [[9, '9 V'], [0, '0 V'], [x.still, 'at rest']], traces: [{ y: ys[on ? 2 : 1], h, colour: col.ghost }, { y: ys[on ? 1 : 2], h }] }] }); });
    const bars = kit.screen('Spectrum of what comes out, above a keyboard', e => { const { h } = x; if (h[0] < 1e-3) return spectrum(e, { lo: 100, empty: 'Hardly anything comes out' }); spectrum(e, { lo: 100, bars: h.map((v, k) => ({ hz: A * (k + 1), db: dB(v / h[0]), name: k < 5 && dB(v / h[0]) > -40 ? note(A * (k + 1)).name : '' })) }); }, 'spectrum');
    const change = () => {
      x = worked(place, R1, amp, wave); job.set({ values: { R1, Vin: toned(amp, wave) } }); d.render({ R1 }); const g = x.size / x.goes, off = x.off > .03, full = place === 'c' && x.full > .03, ends = !off && !full ? '' : `. ${off ? `Off for ${Math.round(100 * x.off)} % of the time` : ''}${off && full ? ', and fully' : full ? 'Fully' : ''}${full ? ` on for ${Math.round(100 * x.full)} %` : ''}`; read.textContent = `Rests at ${V(x.still)}`;
      const bent = wave === 'pure' ? `, bent by ${(100 * x.bent).toFixed(x.bent < .0995 ? 1 : 0)} %` : ''; more.textContent = `${V(amp)} in, ${V(x.size)} out: × ${two(g)}${place === 'c' ? ', upside down' : ''}${bent}${ends}`;
      if (!own || place !== 'c' || wave !== 'pure') tell(''); else if (x.size >= WANTED.size && x.bent < WANTED.bent) tell('Loud and clean: it rests near the middle, with room above and below.', true); else tell(x.size < WANTED.size && x.bent < WANTED.bent ? 'Clean. Now louder.' : x.still > 5.6 ? 'It rests too high: no room above.' : x.still < 3.7 ? 'It rests too low: no room below.' : 'Close: a little softer, or a little to one side.'); see.paint(); bars.paint();
    };
    const mine = f => v => { own = true; f(v); change(); }, res = kit.slider({ label: 'Resistor R1', min: 4e4, max: 2.5e5, step: .005, value: R1, log: true, show: ohm, on: mine(v => { R1 = two(v); }) }), loud = kit.slider({ label: 'Tone, volts each way', min: .01, max: 3, step: .01, value: amp, log: true, show: V, on: mine(v => { amp = two(v); }) });
    const where = kit.choice('Listen at the', [['Collector', 'c'], ['Emitter', 'e']], place, v => { place = v; const was = play.on; if (was) play.stop(); change(); if (was) play.start(); }), shape = kit.choice('Tone', [['Pure', 'pure'], ['Saw', 'saw']], wave, v => { wave = v; change(); }), play = kit.player(() => job.build, { level: .22 });
    return { shape: 'four', players: [play], start: change, parts: [make('div', { className: 'left' }, d.el, make('div', { className: 'controls' }, make('div', { className: 'go' }, play.el), res.el, loud.el, where.el, shape.el, make('p', { className: 'now' }, read, more))), see.el, bars.el] };
  },
  copier(root, kit) {
    const { make } = kit; let kind = 'wire', at = .5, R1 = 1e3, flow, speeds = []; const d = kit.drawing(c.wire, 'A knob and a load', { values: { R1 } }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const change = () => {
      const x = copied(kind, at, R1), own = kind === 'transistor', S = COPIERS[kind], sheet = { ...S, parts: S.parts.map(p => p.id === 'P1' ? { ...p, at } : p) }; d.render({ R1 }, {}, sheet); heat(d, 9, x.at); const load = x.load / R1;
      flow = kit.flow(d.over, own ? [[[8, 2], [8, 13]], [[17, 2], ...legs(16, 7), [17, 13]]] : [[[8, 2], [8, 7]], [[8, 7], [8, 13]], [[10, 7], [17, 7], [17, 13]]]); const low = x.knob / (1e4 * at + 10); speeds = own ? [low, load] : [low + load, low, load]; d.over.classList.toggle('still-now', kit.calm.matches);
      read.textContent = `${volts(x.load)} at the load`; more.textContent = own ? x.load < .05 ? 'The knob is too low: hardly any current flows' : `${volts(x.knob - x.load)} below the knob. The load’s current comes from the supply` : `The knob alone would give ${volts(9 * at)}`;
    };
    const which = kit.choice('From the knob to the load', [['A wire', 'wire'], ['A transistor', 'transistor']], kind, x => { kind = x; change(); }), turn = kit.slider({ label: 'Knob P1', min: 0, max: 1, step: .01, value: at, show: x => `${Math.round(100 * x)} %`, on: x => { at = x; change(); } }), res = kit.slider({ label: 'Load R1', min: 300, max: 1e5, step: .001, value: R1, log: true, show: ohm, on: x => { R1 = two(x); change(); } });
    kit.motion(root, ms => speeds.forEach((i, k) => flow.move(k, Math.min(8, i * 40 * ms))));
    return { shape: 'side', start: change, parts: [d.el, make('div', { className: 'controls' }, which.el, turn.el, res.el, make('p', { className: 'now' }, read, more))] };
  },
  steady(root, kit) {
    const { make } = kit; let kind = 'resistor', R1 = 1e3, flow, speed = 0; const d = kit.drawing(c.plain, 'A load, and what its current runs through', { values: { R1 } }), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' });
    const change = () => { const x = through(kind, R1); d.render({ R1 }, {}, BELOW[kind]); heat(d, 9, x.at); flow = kit.flow(d.over, [kind === 'resistor' ? [[17, 2], [17, 12]] : [[17, 2], ...legs(16, 9), [17, 15]]]); speed = x.amps; d.over.classList.toggle('still-now', kit.calm.matches); read.textContent = `${(1000 * x.amps).toFixed(2)} mA`; more.textContent = `The load takes ${volts(R1 * x.amps)}, and ${volts(x.below)} are left below it${kind === 'transistor' && x.amps < 8.8e-4 ? '. That is too little: the transistor is fully on and can do no more' : ''}`; };
    const which = kit.choice('Below the load', [['A resistor', 'resistor'], ['A transistor', 'transistor']], kind, x => { kind = x; change(); }), res = kit.slider({ label: 'Load R1', min: 100, max: 2e4, step: .001, value: R1, log: true, show: ohm, on: x => { R1 = two(x); change(); } });
    kit.motion(root, ms => flow.move(0, Math.min(8, speed * 90 * ms)));
    return { shape: 'side', start: change, parts: [d.el, make('div', { className: 'controls' }, which.el, res.el, make('p', { className: 'now' }, read, more))] };
  },
  /* the TR-808's trigger without names: one of its six transistors is a follower */
  find(root, kit) {
    const { make } = kit, S = tr.trigger, hidden = bare(S), tell = kit.task(root), read = make('strong', { className: 'reading' }), more = make('span', { className: 'more' }), KIND = { R: 'A resistor', C: 'A capacitor', A: 'An op-amp', P: 'A knob', D: 'A diode' }, GROUND = 'Its emitter is tied to ground, so it can’t follow its base.';
    const WHY = { Q33: GROUND, Q31: GROUND, Q39: GROUND, Q34: 'Its emitter is tied to 5 V, so it can’t follow its base. On, it pulls its collector to 5 V.', Q40: 'A PNP. Its emitter is on the pulse’s line, and when its base is pulled down, the pulse gets through.', Q32: 'Its collector goes to the supply, through only 100 Ω, and all that it feeds hangs on its emitter.' }; let named = false;
    const paint = () => { d.render({}, {}, named ? S : hidden); S.parts.forEach(p => d.find(p.id)?.setAttribute('aria-label', `${p.t === 'Q' ? `${p.pnp ? 'PNP' : 'NPN'} transistor` : KIND[p.t].replace(/^An? /, '')}${named ? `, ${p.name ?? p.id}` : ''}`)); }, pick = p => { d.svg.querySelectorAll('.on').forEach(e => e.classList.remove('on')); const e = d.find(p.id); e.classList.add('on'); const right = p.id === 'Q32'; read.textContent = p.t !== 'Q' ? KIND[p.t] : right ? 'The follower' : 'A switch'; more.textContent = WHY[p.id] ?? 'Look for the transistors: six of them, one a PNP.'; if (right) tell('It gives the pulse the strength to strike every drum at once.', true, () => { names.hidden = false; }); else tell(''); };
    const d = kit.drawing(hidden, 'The TR-808’s trigger circuit, without names', { touch: Object.fromEntries(S.parts.map(p => [p.id, () => pick(p)])) }); d.el.classList.add('scrolls'); const names = kit.button('Show the names', () => { named = !named; names.textContent = named ? 'Hide the names' : 'Show the names'; paint(); }); names.hidden = true;
    return { shape: 'exam', start() { paint(); read.textContent = 'Which is the follower?'; more.textContent = 'Touch a transistor.'; }, parts: [make('div', { className: 'controls' }, make('p', { className: 'now', attr: { 'aria-live': 'polite' } }, read, more), make('div', { className: 'go' }, names)), make('p', { className: 'swipe', textContent: 'The drawing goes on to the right.' }), d.el] };
  },
};
