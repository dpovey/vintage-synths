// The numbers in the lessons on sound. `node learn/guide/sound/claims.mjs` writes claims.json.
import { writeFileSync } from 'node:fs'; import { stamp } from '../../engine/stamp.mjs'; import { note } from '../../engine/instruments.js';
import { BASE, decibels, filtered, pluck, Envelope } from './bench.js';
const cents = r => 1200 * Math.log2(r), beside = k => { const c = cents(k); return c - 100 * Math.round(c / 100); };
const all = {
  steps: { semitone: 100 * (2 ** (1 / 12) - 1), octave: 12 },
  harmonic: { third: beside(3), fifth: beside(5), seventh: beside(7) },
  saw: { last: decibels(1 / 16) },
};
if (note(BASE).name !== 'A2' || note(BASE * 5).name !== 'C♯5') throw Error('the text’s notes are wrong');
if (Math.abs(decibels(Math.hypot(...filtered(500, 500))) + 3.01) > .02 || Math.abs(decibels(Math.hypot(...filtered(4000, 500))) + 72) > 1.5) throw Error('the filter isn’t 3 dB down at its cutoff and 24 dB an octave above it');
{ const bass = { hz: 55, cut: 120, opens: 4, rise: .002, fall: .5, gated: false, without: new Set() }; if (pluck(bass) || !pluck({ ...bass, cut: 12000 }) || !pluck({ ...bass, cut: 430, opens: .1 }) || !pluck({ ...bass, fall: 1.4, cut: 200, opens: 7 }) || Math.abs(new Envelope(.1, .6, true).down(0).up(1).at(1.6) - Math.exp(-3)) > 1e-9) throw Error('the envelope or the challenge is wrong'); }
writeFileSync(new URL('claims.json', import.meta.url), JSON.stringify({ made_from: stamp('guide/sound'), ...all }, null, 1) + '\n');
