// What the article's figures start with.
const n = (note, more) => ({ on: true, note, accent: false, slide: false, ...more }), rest = { on: false, note: 36, accent: false, slide: false }, A = { accent: true }, S = { slide: true };
export const START = {
  values: {}, at: { TUNING: 0.5, 'CUT OFF FREQ': 0.45, RESONANCE: 0.8, 'ENV MOD': 0.5, DECAY: 0.4, ACCENT: 0.8 },
  code: 23, slide: true, cv: 2.75, accents: [false, false, true, false, true, true],
  pattern: [n(33), n(33, A), n(45, S), n(33), rest, n(33), n(36, A), n(38, { ...S, ...A }), n(40), n(33), rest, n(45, A), n(43, S), n(33), n(31, A), rest],
};
