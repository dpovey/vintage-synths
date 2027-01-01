// What the article's figures start with.
export const START = {
  maker: 'Eminent', values: {},
  at: { 'SUSTAIN LENGTH': 0.5, CRESCENDO: 1, 'VOLUME BASS': 0.7, VOLUME: 0.8 },
  set: { VIOLA: 'on', VIOLIN: 'on', BRASS: 'trumpet', CONTRABASS: 'on', CELLO: 'on', MODULATION: 'on', KEY: 'down' },
  key: 60, year: 1979, look: 'wave', order: 'together', fade: 15.6, down: 'both', pull: 0, moves: 'both',
  chords: ['Am', 'F', 'C', 'G'], lines: 3, jack: 'LOW',
};
/** For learn/checks/figures.mjs: states that the knobs alone don't reach. */
export const more = {
  key: [{ look: 'end' }, { year: 1976 }, { key: 36 }, { key: 84 }], tabs: [{ key: 36 }, { key: 84 }], brass: [{ set: { ...START.set, BRASS: 'horn' } }, { key: 84 }],
  trigger: [{ order: 'apart' }], amplifier: [{ fade: 0 }, { fade: 1 }], lowest: ['low', 'high', 'none'].map(down => ({ down })), bass: [{ look: 'end' }], sweeps: [{ moves: 'slow' }, { moves: 'fast' }], line: [{ pull: -5 }, { pull: 5 }],
  output: [{ set: { ...START.set, MODULATION: 'off' } }], listen: [{ lines: 1, moves: 'slow' }, { set: { ...START.set, MODULATION: 'off', BRASS: 'horn' }, jack: 'HIGH' }],
};
