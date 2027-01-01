// What the article's figures start with. The pattern is ours, not one of Korg's; a row's steps are 0 (rest) or 1.
const row = s => [...s.replace(/ /g, '')].map(x => +(x === 'x'));
export const START = {
  maker: 'Korg', values: {}, set: { DRUM: 'tom' }, hats: 'both', rim: 'rim', stop: 'running',
  at: { 'BASS DRUM': 0.9, 'SNARE DRUM': 0.7, CYMBAL: 0.25, 'HI-HAT': 0.5, 'TOM, CONGA': 0.7, 'RIM, CLAVES, BELL': 0.45, VOLUME: 1 },
  pattern: {
    BD: row('x..x .... x.x. ....'), SD: row('.... x... .... x...'), HT: row('.... .... .... ..x.'), LT: row('.... .... .... ...x'), RS: row('..x. .... .x.. ....'), CL: row('.... .... .... ....'),
    CB: row('.... ..x. .... x...'), CY: row('.... .... .... ....'), OH: row('.... .... ..x. ....'), CH: row('x.x. x.x. x..x x.x.'),
  },
};
/** Other states that learn/checks/figures.mjs tries. */
const conga = { DRUM: 'conga' }, full = k => ({ ...START.pattern, [k]: START.pattern[k].map(() => 1) });
export const more = {
  tom: [{ set: conga }], rim: [{ rim: 'claves' }], hats: [{ hats: 'open' }, { hats: 'closed' }], mixer: [{ stop: 'stopped' }],
  row: ['BD', 'SD', 'HT', 'LT', 'RS', 'CL', 'CB', 'CY', 'HH'].flatMap(row => { const p = row === 'HH' ? 'OH' : row; return [{ row }, { row, pattern: full(p) }, ...(/T$/.test(row) ? [{ row, set: conga, pattern: full(p) }] : [])]; }),
};
