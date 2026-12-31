// What the article's figures start with. The pattern is ours; a row's steps are 0 (rest) or 1.
const row = s => [...s.replace(/ /g, '')].map(x => +(x === 'x'));
export const START = {
  values: {}, set: { LOW: 'tom', RIM: 'rim', PAIR: 'clap' }, hard: {}, hats: 'both',
  at: { ACCENT: 0.5, 'BASS TONE': 0.5, 'BASS DECAY': 0.6, 'BASS LEVEL': 0.8, 'SNARE TONE': 0.5, SNAPPY: 0.6, 'SNARE LEVEL': 0.7, TUNING: 0.5, 'TOM LEVEL': 0.7, 'RIM LEVEL': 0.7, 'CLAP LEVEL': 0.7, 'BELL LEVEL': 0.6, 'CYMBAL TONE': 0.5, 'CYMBAL DECAY': 0.4, 'CYMBAL LEVEL': 0.6, 'OPEN DECAY': 0.5, 'OPEN LEVEL': 0.6, 'CLOSED LEVEL': 0.7, 'MASTER VOLUME': 0.7 },
  pattern: {
    AC: row('x... x..x ..x. x...'), BD: row('x..x ..x. x... ..x.'), SD: row('.... x... .... x...'), LT: row('.... .... .... ..xx'), RS: row('...x .... .x.. ....'),
    CP: row('.... .... .... x...'), CB: row('.... ..x. ...x ....'), CY: row('.... .... .... ....'), OH: row('.... .... ..x. ....'), CH: row('x.x. x.x. x... x.x.'),
  },
};
/** Other states that learn/checks/figures.mjs tries: accents, and the switches the other way. */
const other = { LOW: 'conga', RIM: 'claves', PAIR: 'maracas' }, loud = k => ({ hard: { [k]: true } });
export const more = {
  ...Object.fromEntries(['bass', 'snare', 'clap', 'maracas', 'bell', 'cymbal', 'hats'].map(k => [k, [loud(k)]])), tom: [loud('tom'), { set: other }], rim: [loud('rim'), { set: other }], hats: [loud('hats'), { hats: 'open' }, { hats: 'closed' }],
  row: Object.keys(START.pattern).filter(k => k !== 'AC').flatMap(row => [{ row }, { row, set: other }, { row, pattern: { ...START.pattern, [row]: START.pattern[row].map(() => 1) } }]),
};
