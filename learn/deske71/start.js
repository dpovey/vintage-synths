// What the article's figures start with.
export const START = {
  maker: 'EMS', grey: 'as we drew it', values: {},
  at: {
    FREQUENCY: 0.5, 'FILTER FREQUENCY': 0.6, RESPONSE: 0.4, '1 kHz': 0.8, '500 Hz': 0.8, 'SLEW RATE': 0.5,
    DELAY: 0.2, ATTACK: 0.4, ON: 0.45, DECAY: 0.55, LEVEL: 0.5, 'MEAN TIME': 0.35, VARIANCE: 0.5, RANGE: 1, 'FOLLOWER RANGE': 1,
  },
  set: { a: 'in', b: 'in', c: 'in', link: 'high', MODE: 'single', button: 'up' },
  other: 0, loud: 1, into: 'saw', level: 0, patch: 'filter',
};
/** For learn/checks/figures.mjs: states that the knobs alone don't reach. */
const mode = MODE => ({ set: { ...START.set, MODE } }), link = link => ({ set: { ...START.set, link } });
export const more = {
  buffer: [{ set: { ...START.set, a: 'out', b: 'out', c: 'out' } }], ramp: [310, 330, 420, 645, 960].map(other => ({ other })),
  highpass: [link('band'), link('low'), { into: 'noise' }, { into: 'none', at: { ...START.at, RESPONSE: 1 } }], bank: [{ into: 'noise' }],
  slopes: ['hold', 'multi', 'free'].map(mode), timers: ['hold', 'multi', 'free'].map(mode), modulator: [{ level: -1 }, { level: 1 }],
  listen: [{ patch: 'step' }, { patch: 'chance' }],
};
