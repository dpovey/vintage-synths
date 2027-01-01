// What the article's figures start with.
export const START = {
  maker: 'EMS', grey: 'as we drew it', values: {},
  at: {
    'FREQUENCY 1': 0.6, 'SHAPE 1': 0.5, 'SINE LEVEL': 0.7, 'SAW LEVEL': 0, 'SHAPE 2': 0.5, 'TRIANGLE LEVEL': 0.7, 'SQUARE LEVEL': 0,
    'NOISE COLOUR': 0.5, 'NOISE LEVEL': 1, 'FILTER FREQUENCY': 0.6, RESPONSE: 0.4, 'FILTER LEVEL': 0.7, 'RING LEVEL': 0.8,
    ATTACK: 0.3, ON: 0.3, DECAY: 0.5, OFF: 0.3, 'TRAPEZOID LEVEL': 1, 'SIGNAL LEVEL': 0.8, 'OUTPUT LEVEL': 0.5, TONE: 0.5, PAN: 0.5, 'REVERB MIX': 0.5, 'REVERB LEVEL': 1,
  },
  set: { a: 'in', b: 'out', c: 'out', d: 'in', 'ATTACK BUTTON': 'up' },
  pull: 0, second: 2, into: 'saw', pair: 'apart', button: 'no', level: 0, patch: 'filter',
};
/** For learn/checks/figures.mjs: states that the knobs alone don't reach. */
export const more = {
  board: [['in', 'in', 'in', 'in'], ['out', 'out', 'out', 'out']].map(([a, b, c, d]) => ({ set: { ...START.set, a, b, c, d } })),
  one: [{ pull: -1 }, { pull: 1 }], two: [{ second: 3 }], ladder: [{ into: 'none', at: { ...START.at, RESPONSE: 1 } }, { into: 'noise' }],
  ring: [{ pair: 'same' }, { pair: 'none' }], trapezoid: [{ button: 'yes', at: { ...START.at, OFF: 1 } }], channel: [{ level: 1 }, { level: -1 }],
  listen: [{ patch: 'ring' }, { patch: 'sings' }],
};
