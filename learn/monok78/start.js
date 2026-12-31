// What the article's figures start with.
const n = note => ({ on: true, note }), rest = { on: false, note: 48 };
export const START = {
  maker: 'Korg', values: {},
  at: {
    'MASTER TUNE': 0.5, 'EG1/EXT': 0.3, 'MG/T.EXT': 0.3, PW: 0.3, 'VCO 1 LEVEL': 1, 'VCO 2 LEVEL': 1,
    'HIGH-PASS CUTOFF': 0, 'HIGH-PASS PEAK': 0, 'HIGH-PASS EG2': 0, 'HIGH-PASS MG': 0, 'LOW-PASS CUTOFF': 0.5, 'LOW-PASS PEAK': 0.7, 'LOW-PASS EG2': 0, 'LOW-PASS MG': 0.5,
    VOLUME: 1, 'WAVE FORM': 0.5, FREQUENCY: 0.3, 'SIGNAL LEVEL': 0.9, THRESHOLD: 0.8, 'LOW CUT': 0.3, 'CV ADJUST': 1,
  },
  set: { SCALE: '8′', 'WAVE 1': 'saw', 'WAVE 2': 'ring' },
  key: 60, apart: 7, sound: 'saw', held: 'steps', play: 220,
  pattern: [n(48), rest, n(48), n(60), rest, n(48), n(51), rest], filter: 'early', cable: 'none',
};
/** For learn/checks/figures.mjs: states that the knobs alone don't reach. */
const quiet = { sound: 'none', at: { ...START.at, 'LOW-PASS PEAK': 1, 'HIGH-PASS PEAK': 1 } };
export const more = {
  oscillator: [{ key: 48 }, { key: 84 }, ...['noise', 'pulse', 'triangle'].map(w => ({ set: { ...START.set, 'WAVE 1': w } })), ...['4′', '32′'].map(x => ({ set: { ...START.set, SCALE: x } }))],
  ring: ['saw', 'square', 'narrow'].map(w => ({ set: { ...START.set, 'WAVE 2': w } })),
  high: [quiet], low: [quiet], lateHigh: [quiet], lateLow: [quiet], hold: [{ held: 'slope' }], tracker: [{ play: 880 }],
  listen: [{ filter: 'late' }, { cable: 'loop' }, { cable: 'hold', filter: 'late' }],
};
