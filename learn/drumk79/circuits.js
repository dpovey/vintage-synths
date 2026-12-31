// The KR-55's sound circuits, redrawn from Korg's circuit diagrams (the sound board KLM-199 and, for the outputs, KLM-198), with the numbers printed there.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
// A few parts share a number on Korg's sheets or have none: they have ids of their own here, and `name` is what the page shows.
import { sheet } from '../engine/sheet.js';

const r = (id, x, y, v, turn, says, more) => ({ id, t: 'R', x, y, v, turn, says, ...more });
const c = (id, x, y, v, turn, says, more) => ({ id, t: 'C', x, y, v, turn, says, ...more });
const d = (id, x, y, turn, says, more) => ({ id, t: 'D', x, y, turn, says, ...more });
const q = (id, x, y, says, more) => ({ id, t: 'Q', x, y, says, ...more });
const amp = (id, x, y, says, more) => ({ id, t: 'A', x, y, says, rails: true, ...more });
const comp = (id, x, y, says, more) => ({ id, t: 'K', x, y, says, edges: true, ...more });
const trim = (id, x, y, v, turn, at, says, more) => ({ ...r(id, x, y, v, turn, says), taper: 'B', at, trim: true, ...more });
const at = (net, x, y) => ({ net, x, y }), gnd = (x, y) => at('gnd', x, y), tag = (name, x, y, side = 'r', more) => ({ tag: name, x, y, side, ...more });
const pnp = { pnp: true }, mx = { mx: true }, up = { up: true }, back = { back: true };
/** Puts blocks and loose parts together. */
const all = (...bits) => sheet({ parts: bits.flatMap(b => b.parts ?? []), wires: bits.flatMap(b => b.wires ?? []), supplies: bits.flatMap(b => b.supplies ?? []), tags: bits.flatMap(b => b.tags ?? []) });

/* ---- the blocks that come back ---- */
/** The fall of a trigger line as a short blow: in at X, Y; out at X+11, Y. */
const edge = (X, Y, [C, cv], [Ra, ra, more], D, [Rb, rb, also], says = {}) => ({
  parts: [
    c(C, X + 2, Y, cv, 'h', says.C ?? 'Turns the line’s fall into a short dip, and its rise into a short peak.'), r(Ra, X + 5, Y + 2, ra, 'v', 'With the capacitor it ends the dip.', more),
    d(D, X + 8, Y, 'h', says.D ?? 'Lets only the dip through, so that the drum is struck when the line falls and not again when it rises.', back), r(Rb, X + 11, Y + 2, rb, 'v', says.Rb ?? 'Brings the other side back to rest after the dip.', also),
  ],
  wires: [`${X + 4},${Y} ${X + 6},${Y}`, `${X + 10},${Y} ${X + 11},${Y}`], supplies: [gnd(X + 5, Y + 4), gnd(X + 11, Y + 4)],
});
/** Two resistors that hold the wire at X, Y near half the supply; what the upper one hangs on is at X, Y-4. */
const middle = (X, Y, [Ra, ra], [Rb, rb], from = []) => ({ parts: [r(Ra, X, Y - 2, ra, 'v', 'With the one below it holds the op-amp’s input well between ground and the supply.'), r(Rb, X, Y + 2, rb, 'v', 'With the one above it holds the op-amp’s input well between ground and the supply.')], supplies: [gnd(X, Y + 4), ...from] });
/** A supply of its own for one circuit: from +15 V at X, Y-7 to X, Y. */
const own = (X, Y, [R, rv], [C, cv]) => ({ parts: [r(R, X, Y - 5, rv, 'v', 'With the capacitor it gives this circuit a quiet supply of its own, so that the drums don’t reach each other through it.'), c(C, X - 5, Y, cv, 'v', 'The quiet supply’s store.')], wires: [`${X},${Y - 3} ${X},${Y}`, `${X},${Y - 2} ${X - 5},${Y - 2}`], supplies: [at('+15', X, Y - 7), gnd(X - 5, Y + 2)] });
/** An op-amp with a bridged T in its feedback; what strikes it comes in at X-3, Y-1. The T's middle is at X, Y+8 and its output at X+5, Y. */
const bridged = (X, Y, op, [Rid, Rv, m], [Aid, Av], [Bid, Bv], [Lid, Lv, l], says = {}, low = 0) => ({
  parts: [
    amp(op, X, Y, says.op ?? 'With the T in its feedback this op-amp is on the edge of whistling. A blow at its + input makes it ring at one pitch and die away.', { ...up, name: op.replace(/[a-d]$/, '') }),
    r(Rid, X, Y + 4, Rv, 'h', says.R ?? 'Across the T. The larger, the longer it rings, and the lower.', { under: true, ...m }),
    c(Aid, X - 3, Y + 8, Av, 'h', says.A ?? 'One of the T’s two capacitors. The smaller, the higher the pitch and the shorter the ring.', { under: true }),
    c(Bid, X + 3, Y + 8, Bv, 'h', says.B ?? 'The T’s other capacitor. It does the same.', { under: true }),
    r(Lid, X, Y + 10 + low, Lv, 'v', says.L ?? 'The T’s leg: the smaller, the higher the pitch.', l),
  ],
  wires: [`${X - 3},${Y + 1} ${X - 5},${Y + 1} ${X - 5},${Y + 8}`, `${X - 5},${Y + 4} ${X - 2},${Y + 4}`, `${X + 2},${Y + 4} ${X + 5},${Y + 4}`, `${X + 3},${Y} ${X + 5},${Y} ${X + 5},${Y + 8}`, `${X - 1},${Y + 8} ${X + 1},${Y + 8}`, ...(low ? [`${X},${Y + 8} ${X},${Y + 8 + low}`] : [])],
});
/** An amplifier that adds up the currents at X, Y; its output is at X+7, Y+1. */
const adder = (X, Y, op, [Rf, rf], [Ra, Rb], more = {}) => ({
  parts: [amp(op, X + 3, Y + 1, 'Adds up the currents that arrive at its − input.', more), r(Rf, X + 3, Y - 4, rf, 'h', 'The amplifier’s gain: this resistor over the one that a sound comes in by.'), r(Ra, X + 3, Y + 6, 10e3, 'h', 'With the other 10 kΩ it holds the output at half the supply.'), r(Rb, X, Y + 8, 10e3, 'v', 'With the other 10 kΩ it holds the output at half the supply.')],
  wires: [`${X},${Y} ${X},${Y - 4} ${X + 1},${Y - 4}`, `${X + 5},${Y - 4} ${X + 7},${Y - 4} ${X + 7},${Y + 1}`, `${X + 6},${Y + 1} ${X + 7},${Y + 1}`, `${X},${Y + 2} ${X},${Y + 6} ${X + 1},${Y + 6}`], supplies: [at('+15', X + 5, Y + 6), gnd(X, Y + 10)],
});
/** A comparator that turns a line's fall into a clean pulse: in at X, Y; out at X+22, Y+1. */
const clean = (X, Y, op, [C, cv], [Rt, rt], [Ra, Rb], Rp) => ({
  parts: [
    c(C, X + 6, Y, cv, 'h', 'Passes the line’s fall on as a dip.'), r(Rt, X + 10, Y - 2, rt, 'v', 'Brings the comparator’s input back to 5 V. With the capacitor it sets how long the pulse is.'),
    comp(op, X + 17, Y + 1, 'A comparator. Its output is at the supply until the dip takes its + input below the other one; for that long it pulls down to ground.', { ...up, name: 'IC10' }),
    r(Ra, X + 8, Y + 6, 47e3, 'h', 'With the next one it sets the comparator’s threshold.'), r(Rb, X + 12, Y + 8, 18e3, 'v', 'With the one before it sets the comparator’s threshold, 4.2 V.'), r(Rp, X + 22, Y - 2, 10e3, 'v', 'Holds the comparator’s output up between pulses.'),
  ],
  wires: [`${X},${Y} ${X + 4},${Y}`, `${X + 8},${Y} ${X + 14},${Y}`, `${X + 14},${Y + 2} ${X + 12},${Y + 2} ${X + 12},${Y + 6}`, `${X + 10},${Y + 6} ${X + 12},${Y + 6}`, `${X + 20},${Y + 1} ${X + 22},${Y + 1} ${X + 22},${Y}`], supplies: [at('+5', X + 10, Y - 4), at('+15', X + 6, Y + 6), gnd(X + 12, Y + 10), at('+15', X + 22, Y - 4)],
});
/** A stack of two transistors. The pulse comes in at X, Y; the lower base is on the wire from X+20 to X+23, Y; the ring at X+12, Y-11; out at X+26, Y+5. */
const JUNCTION = { beta: 400, cj: 4.5e-12, store: 8e-12 };
const stack = (X, Y, { D, C: [C, cv], R1, R2: [R2, r2], C2: [C2, c2], Rb: [Rb, rb], low, high, Rp, Cin: [Cin, ci], RL, limit }, says = {}) => ({
  parts: [
    d(D, X + 2, Y, 'h', 'Lets the pulse pull the envelope down and then lets go of it.', back), c(C, X + 6, Y - 3, cv, 'v', says.C ?? 'The envelope: the pulse fills it at once, and then it empties.'),
    ...(R1 ? [r(R1[0], X + 11, Y, R1[1], 'h', 'Empties the envelope’s capacitor, together with the base’s resistors.')] : []),
    r(R2, X + 17, Y, r2, 'h', 'From the envelope to the lower transistor’s base.'), c(C2, X + 17, Y + 4, c2, 'h', 'Passes the start of the envelope on at full strength.', { under: true }), r(Rb, X + 20, Y - 3, rb, 'v', says.Rb ?? 'Keeps the lower transistor shut once the envelope is over, and with the capacitor sets how long the sound lasts.'),
    q(low, X + 25, Y, 'The lower transistor. It lets through as much current as the envelope says.', { ...pnp, ...JUNCTION }), q(high, X + 25, Y - 11, 'The upper transistor. The metal tones switch it on and off, and with it the current for the lower one.', { ...pnp, ...JUNCTION }),
    r(Rp, X + 19, Y - 14, 47e3, 'v', 'Keeps the upper transistor just shut without tones.'), c(Cin, X + 14, Y - 11, ci, 'h', says.Cin ?? 'Lets the tones’ edges through.'), r(RL, X + 26, Y + 7, 10e3, 'v', 'Turns the current into a voltage.'),
    ...(limit ? [d(limit[0], X + 6, Y + 3, 'v', 'Fills the first part of the way back quickly, so that a hard start is followed by a softer tail.', back), r(limit[1][0], X + 3, Y + 5, limit[1][1], 'h', 'With the next one it sets how far the quick part goes.'), r(limit[2][0], X + 6, Y + 7, limit[2][1], 'v', 'With the one before it sets how far the quick part goes.')] : []),
  ],
  wires: [`${X + 4},${Y} ${R1 ? `${X + 9},${Y}` : `${X + 15},${Y}`}`, `${X + 6},${Y - 1} ${X + 6},${Y}`, ...(R1 ? [`${X + 13},${Y} ${X + 15},${Y}`] : []), `${X + 14},${Y} ${X + 14},${Y + 4} ${X + 15},${Y + 4}`, `${X + 19},${Y} ${X + 23},${Y}`, `${X + 19},${Y + 4} ${X + 20},${Y + 4} ${X + 20},${Y}`, `${X + 20},${Y} ${X + 20},${Y - 1}`,
    `${X + 26},${Y - 2} ${X + 26},${Y - 9}`, `${X + 16},${Y - 11} ${X + 23},${Y - 11}`, `${X + 19},${Y - 12} ${X + 19},${Y - 11}`, `${X + 26},${Y + 2} ${X + 26},${Y + 5}`, ...(limit ? [`${X + 6},${Y} ${X + 6},${Y + 1}`, `${X + 5},${Y + 5} ${X + 6},${Y + 5}`] : [])],
  supplies: [at('+15', X + 6, Y - 5), at('+15', X + 20, Y - 5), at('+15', X + 26, Y - 13), at('+15', X + 19, Y - 16), gnd(X + 26, Y + 9), ...(limit ? [at('+15', X + 1, Y + 5), gnd(X + 6, Y + 9)] : [])],
});

/* ---- 1. bass drum ---- */
export const bass = all(edge(2, 10, ['C1', 0.068e-6], ['R1', 47e3], 'D1', ['R2', 47e3]), own(25, 6, ['R31', 10e3], ['C19', 47e-6]), middle(25, 10, ['R4', 22e3], ['R5', 47e3]),
  bridged(34, 11, 'IC1a', ['R6', 470e3], ['C3', 0.1e-6], ['C4', 0.1e-6], ['R7', 1.6e3]), {
    parts: [c('C2', 16, 10, 1e-6, 'h', 'Holds back what is steady.'), r('R3', 21, 10, 10e3, 'h', 'Into the T’s op-amp.'), c('C5', 43, 11, 1e-6, 'h', 'Holds back what is steady.'), r('R8', 48, 11, 1e3, 'h', 'To the BASS DRUM knob.')],
    wires: ['0,10 2,10', '13,10 14,10', '18,10 19,10', '23,10 31,10', '39,11 41,11', '45,11 46,11', '50,11 52,11'], supplies: [gnd(34, 23)], tags: [tag('LINE', 0, 10, 'l'), tag('BASS', 52, 11, 'r', { text: 'TO ITS KNOB' })],
  });

/* ---- 2. snare drum ---- */
export const snare = all(edge(2, 10, ['C8', 0.068e-6], ['R12', 47e3], 'D3', ['R13', 47e3]), middle(25, 10, ['R15', 22e3], ['R16', 47e3], [at('+11.6', 25, 6)]),
  bridged(34, 11, 'IC1b', ['R19', 1e6], ['C11', 0.033e-6], ['C12', 0.033e-6], ['R20', 470]), adder(66, 11, 'IC3a', ['R29', 470e3], ['R27', 'R28']), {
    parts: [
      c('C9', 16, 10, 0.033e-6, 'h', 'Shortens the blow.'), r('R14', 21, 10, 47e3, 'h', 'Into the T’s op-amp.'),
      r('R17', 31, 4, 2.2e6, 'h', 'With the diodes a second way round the T, open only while the ringing is loud: so the pitch starts a little higher and the loud part dies away sooner.'), c('C10', 36, 4, 1e-6, 'h', 'Holds back what is steady.'), d('D5', 41, 4, 'h', 'Conducts while the ringing is loud.'), d('D4', 41, 1, 'h', 'The same for the other half of each swing.', back), r('R18', 41, -3, 2.2e6, 'h', 'A little of that way stays open when the ringing is quiet.'),
      c('C13', 46, 11, 1e-6, 'h', 'Holds back what is steady.'), r('R21', 50, 13, 100e3, 'v', 'Holds this end at ground.'), r('R26', 55, 11, 1.5e6, 'h', 'How much of the shell is heard.'), c('C16', 60, 11, 1e-6, 'h', 'Holds back what is steady.'),
      c('C17', 69, 3, 68e-12, 'h', 'Takes the top off the noise above some 5 kHz.'), c('C18', 77, 12, 1e-6, 'h', 'Holds back what is steady.'), r('R30', 82, 12, 1e3, 'h', 'To the SNARE DRUM knob.'),
      c('C6', 4, 36, 0.068e-6, 'h', 'Turns the line’s fall into a short dip, and its rise into a short peak.'), r('R9', 7, 38, 33e3, 'v', 'With C6 it ends the dip.'), d('D2', 10, 36, 'h', 'Lets only the dip through.', back), r('R10', 15, 36, 100, 'h', 'Lets C7 fill within microseconds.'),
      c('C7', 19, 38, 0.047e-6, 'v', 'The wires’ envelope: pulled below ground at the blow, it comes back slowly.'), r('R11', 23, 36, 1e6, 'h', 'From the envelope into the transistor’s base.'), r('R22', 52, 22, 2.2e6, 'v', 'Adds a little of the shell’s ringing to the envelope, so the wires rattle with it.'),
      q('Q1', 30, 36, 'Lets noise through as far as its base is below ground. There is no gain here: the noise at the collector meets a resistance that the envelope sets.', { ...pnp, beta: 400 }), r('R25', 38, 32, 100e3, 'v', 'The way back for the current through the transistor.'), c('C15', 44, 30, 0.022e-6, 'h', 'Holds back the lows of the noise and the envelope itself.'),
      c('C14', 20, 44, 0.01e-6, 'h', 'Holds back the noise’s lows.'), r('R23', 26, 44, 15e3, 'h', 'With R24 it takes the noise down to a sixteenth: some 40 mV, as much as the transistor takes without bending it.'), r('R24', 31, 46, 1e3, 'v', 'With R23 a divider.'),
    ],
    wires: ['0,10 2,10', '0,10 0,36 2,36', '13,10 14,10', '18,10 19,10', '23,10 31,10', '29,12 29,4', '33,4 34,4', '38,4 39,4', '39,4 39,-3', '43,4 43,-3', '43,4 43,11', '39,11 44,11', '48,11 53,11', '57,11 58,11', '62,11 66,11', '52,11 52,20', '52,24 52,27 27,27 27,36', '66,7 66,3 67,3', '71,3 73,3 73,7', '73,12 75,12', '79,12 80,12', '84,12 86,12',
      '6,36 8,36', '7,36 7,36', '12,36 13,36', '17,36 21,36', '25,36 28,36', '31,34 31,30 42,30', '46,30 64,30 64,11', '31,38 31,44', '28,44 31,44', '22,44 24,44', '16,44 18,44'].filter(w => w !== '7,36 7,36'),
    supplies: [gnd(34, 23), gnd(50, 15), gnd(7, 40), gnd(19, 40), gnd(38, 34), gnd(31, 48)], tags: [tag('LINE', 0, 10, 'l'), tag('WN', 16, 44, 'l', { text: 'WHITE NOISE' }), tag('SNARE', 86, 12, 'r', { text: 'TO ITS KNOB' })],
  });

/* ---- 3. low tom and low conga ---- */
export const tom = all(edge(2, 10, ['C53', 0.01e-6], ['R93', 1e6], 'D15', ['R94', 100e3]), own(27, 6, ['R127', 2.2e3], ['C72', 10e-6]), middle(27, 10, ['R96', 4.7e3], ['R97', 10e3]),
  bridged(36, 11, 'IC4a', ['R101', 1.5e6], ['C56', 0.068e-6], ['C57', 0.068e-6], ['R102', 100], {}, 2), adder(68, 11, 'IC3b', ['R125', 330e3], ['R123', 'R124']), {
    parts: [
      c('C54', 17, 10, 1e-6, 'h', 'Holds back what is steady.'), r('R95', 22, 10, 47e3, 'h', 'Into the T’s op-amp.'),
      r('R98', 33, 3, 1e6, 'h', 'Part of the second way round the T, but only for toms: IC5 shorts it for congas.'), { id: 'IC5a', t: 'W', x: 33, y: 0, turn: 'h', sw: 'DRUM', when: ['conga'], says: 'One of four switches in a 4066, set by the rhythm. Closed, it shortens the ring and raises the pitch: a tom becomes a conga.', note: 'The drawing labels it so that it would be closed for toms. The recorded machine’s four drums only fit as it is here.' },
      r('R99', 38, 3, 2.2e6, 'h', 'With the diodes a second way round the T, open while the ringing is loud: so the pitch falls as the drum dies away.'), c('C55', 43, 3, 1e-6, 'h', 'Holds back what is steady.'), d('D16', 48, 3, 'h', 'Conducts while the ringing is loud.'), d('D17', 48, 0, 'h', 'The same for the other half of each swing.', back),
      trim('VR7', 36, 27, 200, 'v', 0.7, 'Trimmer for the pitch.', { note: 'Korg gives no pitch for the drums. Set so that the pitch is the recorded machine’s.' }), r('R103', 54, 11, 430e3, 'h', 'How much of the ringing is heard.'), c('C58', 59, 11, 0.01e-6, 'h', 'Holds back what is steady.'),
      r('R121', 18, -7, 330e3, 'h', 'Sends the blow itself on, as the sound of the stick.'), c('C69', 24, -7, 0.01e-6, 'h', 'Holds back what is steady.'), c('C71', 79, 12, 10e-6, 'h', 'Holds back what is steady.'), r('R126', 84, 12, 1e3, 'h', 'To the TOM, CONGA knob.'),
      { id: 'IC5b', t: 'W', x: 6, y: 40, turn: 'h', sw: 'DRUM', when: ['conga'], says: 'Another switch of the 4066: only congas are slapped.' }, c('C59', 12, 40, 0.15e-6, 'h', 'Passes the line’s fall on.', { note: 'The high conga has its own, C60, into the same slap.' }), r('R104', 15, 42, 470e3, 'v', 'Brings the capacitor back to rest.'), d('D18', 18, 40, 'h', 'Lets only the fall through.', back), c('C61', 22, 42, 0.22e-6, 'v', 'The slap’s envelope.'), r('R106', 26, 42, 2.2e6, 'v', 'Empties the envelope.'), r('R107', 30, 40, 1e6, 'h', 'From the envelope into the transistor’s base.'),
      q('Q10', 36, 40, 'Lets the low noise through while the envelope pulls its base down: the hand on the skin.', { ...pnp, beta: 400 }), r('R109', 43, 36, 100e3, 'v', 'The way back for the current through the transistor.'), c('C62', 49, 34, 1e-6, 'h', 'Holds back what is steady.', { note: 'Drawn as 1 µF, tantalum.' }), r('R108', 37, 48, 1.5e3, 'v', 'With VR10 a divider.'),
      c('C112', 13, 51, 10e-6, 'h', 'Holds back what is steady.'), r('R196', 19, 51, 2.2e3, 'h', 'Before the noise trimmer.'), trim('VR10', 26, 51, 20e3, 'h', 0.6, 'Trimmer for how loud the slap is.', { note: 'Korg gives no level. 12 kΩ of its 20 make the slap as loud and as even as the recorded one.' }),
    ],
    wires: ['0,10 2,10', '13,10 15,10', '19,10 20,10', '24,10 33,10', '31,12 31,0', '35,3 36,3', '35,3 35,0', '40,3 41,3', '45,3 46,3', '46,3 46,0', '50,0 50,11', '41,11 52,11', '56,11 57,11', '61,11 68,11', '13,10 13,-7 16,-7', '20,-7 22,-7', '26,-7 65,-7 65,11', '75,12 77,12', '81,12 82,12', '86,12 88,12',
      '0,10 0,40 4,40', '8,40 10,40', '14,40 16,40', '20,40 28,40', '32,40 34,40', '37,38 37,34 47,34', '51,34 65,34 65,11', '37,42 37,46', '28,51 32,51 32,45 37,45', '15,51 17,51', '21,51 24,51', '9,51 11,51'],
    supplies: [gnd(36, 29), gnd(15, 44), gnd(22, 44), gnd(26, 44), gnd(43, 38), gnd(37, 50)], tags: [tag('LINE', 0, 10, 'l'), tag('PN', 9, 51, 'l', { text: 'PINK NOISE' }), tag('TOM', 88, 12, 'r', { text: 'TO ITS KNOB' })],
  });

/* ---- 4. rim shot and claves, with the amplifier that the cow bell shares ---- */
export const rim = all(edge(4, 10, ['C75', 0.022e-6], ['R129', 47e3], 'D24', ['R130', 47e3]), own(28, 6, ['R169', 4.7e3], ['C99', 10e-6]), middle(28, 10, ['R132', 4.7e3], ['R133', 10e3]), bridged(37, 11, 'IC9a', ['R134', 470e3], ['C77', 0.0068e-6], ['C78', 0.0068e-6], ['R135', 4.7e3], { op: 'With the T in its feedback it rings. The blow is so hard here that the first swings hit the supply’s limits.' }),
  edge(4, 40, ['C82', 0.022e-6], ['R139', 47e3, { name: 'R149', note: 'The sheet calls three resistors of the claves R149.' }], 'D27', ['R140', 47e3, { name: 'R149', note: 'The sheet calls three resistors of the claves R149.' }]), own(28, 36, ['R170', 2.2e3], ['C100', 10e-6]), middle(28, 40, ['R142', 4.7e3], ['R143', 10e3]), bridged(37, 41, 'IC6a', ['R144', 1e6], ['C84', 0.0033e-6], ['C85', 0.0033e-6], ['R145', 390]),
  middle(55, 41, ['R147', 4.7e3], ['R148', 10e3]), bridged(70, 42, 'IC6b', ['R149', 1e6], ['C88', 0.0033e-6], ['C89', 0.0033e-6], ['R150', 390], { op: 'A second T with the same values, struck by the ringing of the first: a longer swell and a purer tone.' }), adder(101, 11, 'IC9b', ['R167', 470e3], ['R165', 'R166'], { name: 'no number', note: 'The sheet gives this op-amp no number.' }), {
    parts: [
      c('C74', 2, 12, 0.01e-6, 'v', 'Takes spikes off the line.'), c('C76', 19, 10, 0.022e-6, 'h', 'Shortens the blow.'), r('R131', 24, 10, 1e3, 'h', 'Into the T’s op-amp: the bass drum has ten times and the toms 47 times as much here, so the blow is far harder.'),
      c('C79', 46, 11, 0.0068e-6, 'h', 'Holds back the lows.'), r('R136', 51, 11, 100e3, 'h', 'Into the diodes.'), d('D26', 55, 13, 'v', 'With D25 it cuts the ringing to a square of about a volt.'), d('D25', 59, 13, 'v', 'With D26 it cuts the ringing to a square of about a volt.', back), c('C80', 63, 11, 0.001e-6, 'h', 'Keeps only the square’s edges: the crack.'), r('R137', 67, 13, 100e3, 'v', 'With C80 a high-pass.'), r('R138', 72, 11, 10e3, 'h', 'Into the amplifier.'),
      c('C81', 2, 42, 0.01e-6, 'v', 'Takes spikes off the line.'), c('C83', 19, 40, 0.022e-6, 'h', 'Holds back what is steady.'), r('R141', 24, 40, 68e3, 'h', 'Into the first T.', { name: 'no number', note: 'The sheet gives this resistor no number.' }), c('C86', 46, 41, 0.01e-6, 'h', 'Holds back what is steady.'), r('R146', 51, 41, 390e3, 'h', 'From the first T to the second.'), c('C87', 60, 43, 0.01e-6, 'v', 'Rounds what strikes the second T.'),
      c('C90', 79, 42, 1e-6, 'h', 'Holds back what is steady.'), r('R151', 83, 44, 100e3, 'v', 'Holds this end at ground.'), d('D28', 88, 42, 'h', 'With D29 it holds back whatever is below half a volt, so the ring ends short.'), d('D29', 88, 45, 'h', 'With D28 it holds back whatever is below half a volt, so the ring ends short.', back), r('R152', 93, 42, 1e6, 'h', 'Into the amplifier.'),
      c('C97', 98, 11, 1e-6, 'h', 'Holds back what is steady.'), c('C98', 112, 12, 10e-6, 'h', 'Holds back what is steady.'), r('R168', 117, 12, 1e3, 'h', 'To the knob that the three share.'),
    ],
    wires: ['0,10 4,10', '15,10 17,10', '21,10 22,10', '26,10 34,10', '42,11 44,11', '48,11 49,11', '53,11 61,11', '65,11 70,11', '74,11 96,11', '100,11 101,11', '0,40 4,40', '15,40 17,40', '21,40 22,40', '26,40 34,40', '42,41 44,41', '48,41 49,41', '53,41 67,41', '75,42 77,42', '81,42 86,42', '85,42 85,45 86,45', '90,42 91,42', '90,45 91,45 91,42', '95,42 95,11', '95,11 95,2', '108,12 110,12', '114,12 115,12', '119,12 121,12'],
    supplies: [gnd(2, 14), gnd(37, 23), gnd(55, 15), gnd(59, 15), gnd(67, 15), gnd(2, 44), gnd(37, 53), gnd(60, 45), gnd(70, 54), gnd(83, 46)],
    tags: [tag('LINE', 0, 10, 'l', { text: 'RIM SHOT’S LINE' }), tag('LINE 2', 0, 40, 'l', { text: 'CLAVES’ LINE' }), tag('S13', 28, 36, 'r', { text: 'SUPPLY 13' }), tag('S13', 55, 37, 'u', { text: 'SUPPLY 13' }), tag('MEET', 95, 2, 'u', { text: 'FROM THE COW BELL' }), tag('RIM', 121, 12, 'r', { text: 'TO THEIR KNOB' })],
  });

/* ---- 5. noise ---- */
export const noise = all({
  parts: [
    r('R197', 0, 2, 100, 'v', 'With C114 it keeps hum off the noise’s supply.'), c('C114', -4, 7, 10e-6, 'v', 'Keeps hum off the noise’s supply.'), r('R186', 4, 7, 100e3, 'v', 'With C108 it keeps the last of the hum out.'), c('C108', 4, 13, 1e-6, 'v', 'Keeps the last of the hum out.'), r('R187', 8, 11, 1e6, 'h', 'Pushes a few µA backwards through Q14’s junction.'),
    { id: 'Q14', t: 'Q', x: 10, y: 7, open: [1], dead: true, says: 'A transistor used the wrong way round: its base is at ground and its emitter on the supply’s side, so the junction between them breaks down, and that current comes in random bursts. All of the machine’s noise is this junction. Korg’s sheet calls it “Noise Selected”.', note: 'The page doesn’t calculate the breakdown. It puts random numbers here, the same ones each time, loud enough for 0.6 V of white noise.' },
    c('C109', 17, 11, 1e-6, 'h', 'Lets the noise through and holds back the junction’s steady voltage.'), r('R188', 22, 11, 3.3e3, 'h', 'With R191 and VR9 the gain.', { note: '3.9 kΩ is struck out on the sheet.' }), amp('IC2a', 29, 12, 'Amplifies the noise some 160 times with VR9 in its middle.', { gbw: 3e6 }),
    r('R191', 27, 4, 33e3, 'h', 'The least of the gain.', { note: '100 kΩ is struck out on the sheet.' }), trim('VR9', 33, 4, 1e6, 'h', 0.5, 'Trimmer for the noise’s level.', { note: '2.2 MΩ is struck out on the sheet, and no level is given. Set so that the snare drum is as noisy as the recorded one.' }), r('R189', 29, 17, 10e3, 'h', 'With R190 it holds the output at half the supply.'), r('R190', 26, 19, 10e3, 'v', 'With R189 it holds the output at half the supply.'),
    r('R192', 43, 12, 100e3, 'h', 'With R193, C119 and C113 a low-pass at about 280 Hz.'), r('R193', 51, 12, 100e3, 'h', 'Part of the low-pass.'), c('C119', 55, 14, 0.0047e-6, 'v', 'Part of the low-pass.', { note: 'The sheet uses this number twice: also for the capacitor of the fifth oscillator.' }), c('C113', 54, 5, 0.0068e-6, 'h', 'From the output back to the middle: it sharpens the low-pass.'),
    amp('IC2b', 62, 13, 'Repeats what the low-pass gives it, 1.45 times as large.', { ...up, gbw: 3e6 }), r('R195', 62, 19, 100e3, 'h', 'With R194 the gain.'), r('R194', 57, 23, 220e3, 'v', 'With R195 the gain.'), c('C111', 57, 28, 1e-6, 'v', 'Keeps the gain at one for steady voltage.'),
  ],
  wires: ['0,4 0,5', '0,5 4,5', '0,5 -4,5', '4,9 4,11', '4,11 6,11', '10,11 15,11', '11,9 11,11', '8,7 7,7 7,8', '19,11 20,11', '24,11 26,11', '25,11 25,4', '29,4 31,4', '35,4 37,4 37,12', '32,12 41,12', '26,13 26,17 27,17', '45,12 49,12', '47,12 47,5 52,5', '53,12 59,12', '56,5 68,5 68,13', '65,13 72,13', '68,13 68,19 64,19', '59,14 57,14 57,21', '57,19 60,19', '57,25 57,26'],
  supplies: [at('+15', 0, 0), gnd(-4, 9), gnd(4, 15), gnd(7, 8), at('+15', 31, 17), gnd(26, 21), gnd(55, 16), gnd(57, 30)], tags: [tag('HISS', 13, 11, 'u', { text: '' }), tag('WN', 39, 12, 'd', { text: 'WHITE NOISE' }), tag('PN', 72, 13, 'r', { text: 'PINK NOISE' })],
});

/* ---- 6. the ring: eight oscillators ---- */
/** [capacitor, resistor, trimmer and its ohms, divider's three, pull-up, capacitor at the output, printed Hz] */
const EIGHT = [
  ['C115', 0.022e-6, 'R201', 100e3, 'VR11', 50e3, ['R198', 'R199', 'R202'], ['R200', 10e3], ['C200', 0.0047e-6], 272],
  ['C116', 0.0018e-6, 'R206', 39e3, 'VR12', 20e3, ['R203', 'R204', 'R207'], ['R205', 4.7e3], null, 8529],
  ['C117', 0.0091e-6, 'R211', 100e3, 'VR13', 50e3, ['R208', 'R209', 'R212'], ['R210', 10e3], ['C201', 0.0047e-6], 633],
  ['C118', 0.0015e-6, 'R216', 39e3, 'VR14', 20e3, ['R213', 'R214', 'R217'], ['R215', 4.7e3], null, 9073],
  ['C119r', 0.0039e-6, 'R221', 100e3, 'VR15', 50e3, ['R218', 'R219', 'R222'], ['R220', 10e3], ['C202', 0.0022e-6], 1458],
  ['C120', 0.001e-6, 'R226', 39e3, 'VR16', 20e3, ['R223', 'R224', 'R227'], ['R225', 4.7e3], null, 13500],
  ['C121', 0.0075e-6, 'R231', 100e3, 'VR17', 50e3, ['R228', 'R229', 'R232'], ['R230', 10e3], ['C203', 0.0047e-6], 731],
  ['C122', 0.0015e-6, 'R236', 100e3, 'VR18', 50e3, ['R233', 'R234', 'R237'], ['R235', 10e3], null, 3946],
];
/** Seconds that an oscillator's output is high and low. t: the ohms to its capacitor C; Rp the pull-up, beside which the 100 kΩ divider and t are a load; slow: what hangs at the output, whose filling holds up the rise: a volt missing at the start counts 1.5 times, as the capacitor starts at a third of the supply. */
const times = (C, t, Rp, slow = 0) => {
  const [vt, rt, rf, ron] = [2.5, 50e3, 100e3, 50], half = (v, r) => { // the output's volts by the capacitor's, x: a + b x; the + input's: c + d x
    const k = 1 / (1 / rt + 1 / rf), g = 1 / r + 1 / rf + 1 / t - k / rf ** 2, a = (v / r + k * vt / rt / rf) / g, b = 1 / t / g; return { a, b, turn: (k * (vt / rt + a / rf)) / (1 - k * b / rf) };
  }, up = half(5, Rp), down = half(0, ron), span = ({ a, b }, from, to) => { const end = a / (1 - b); return t * C / (1 - b) * Math.log((end - from) / (end - to)); };
  return [span(up, down.turn, up.turn) + 1.5 * slow / (1 / Rp + 1 / rf + 1 / t), span(down, up.turn, down.turn)];
};
/** The ohms to the capacitor that give `hz`. */
const ohms = (C, Rp, hz, slow) => { let a = 1e3, b = 1e7; for (let i = 0; i < 60; i++) { const m = (a + b) / 2, [u, d] = times(C, m, Rp, slow); if (1 / (u + d) > hz) a = m; else b = m; } return a; };
const GATE = { high: 5, mid: 2.5, xor: true };
const oscillator = ([C, cv, R, rv, VR, vv, [Ra, Rb, Rf], [Rp, rp], out, hz], X, Y, more = {}) => ({
  parts: [
    { ...c(C, X + 3, Y + 1, cv, 'v', 'Filled and emptied by turns: with the resistors above it sets the pitch.'), ...(C === 'C119r' ? { name: 'C119' } : {}), ...more }, trim(VR, X + 5, Y - 5, vv, 'h', (ohms(cv, rp, hz, out?.[1]) - rv) / vv, `Trimmer for this oscillator’s pitch. The sheet prints ${hz} Hz beside it.`), r(R, X + 10, Y - 5, rv, 'h', 'Fills and empties the capacitor.'),
    comp(`K${C}`, X + 10, Y, 'A comparator that turns over whenever the capacitor has passed the level at its + input.', { name: /C11[569]|C120/.test(C) ? 'IC12' : 'IC13' }), r(Rf, X + 11, Y + 5, 100e3, 'h', 'Moves the level at the + input: 1.7 V while the output is low, 3.3 V while it is high.'), r(Ra, X + 2, Y + 8, 100e3, 'h', 'With the next one and the one from the output it sets the level at the + input.'), r(Rb, X + 7, Y + 10, 100e3, 'v', 'With the one before and the one from the output it sets the level at the + input.'),
    r(Rp, X + 18, Y - 3, rp, 'v', 'Pulls the output up: a comparator only pulls down.'), ...(out ? [c(out[0], X + 21, Y + 3, out[1], 'v', 'Slows the output’s rise.')] : []),
  ],
  wires: [`${X + 7},${Y - 1} ${X + 3},${Y - 1} ${X + 3},${Y - 5}`, `${X + 7},${Y - 5} ${X + 8},${Y - 5}`, `${X + 12},${Y - 5} ${X + 15},${Y - 5} ${X + 15},${Y}`, `${X + 15},${Y} ${X + 15},${Y + 5} ${X + 13},${Y + 5}`, `${X + 7},${Y + 1} ${X + 7},${Y + 8}`, `${X + 7},${Y + 5} ${X + 9},${Y + 5}`, `${X + 4},${Y + 8} ${X + 7},${Y + 8}`, `${X + 13},${Y} ${X + 24},${Y}`, `${X + 18},${Y - 1} ${X + 18},${Y}`, ...(out ? [`${X + 21},${Y} ${X + 21},${Y + 1}`] : [])],
  supplies: [gnd(X + 3, Y + 3), at('+5', X, Y + 8), gnd(X + 7, Y + 12), at('+5', X + 18, Y - 5), ...(out ? [gnd(X + 21, Y + 5)] : [])],
});
/** The gate between two oscillators: one at Y, the other at Y+20. */
const gate = (id, X, Y) => ({ parts: [{ id, name: 'IC11', t: 'N', x: X + 30, y: Y + 10, ...GATE, says: 'An exclusive-or gate: high while just one of its two squares is. That multiplies them, as a ring modulator does, so the sum and the difference of the pitches come out and the pitches themselves don’t.' }], wires: [`${X + 24},${Y} ${X + 25},${Y} ${X + 25},${Y + 9} ${X + 27},${Y + 9}`, `${X + 24},${Y + 20} ${X + 25},${Y + 20} ${X + 25},${Y + 11} ${X + 27},${Y + 11}`] });
export const ring = all(...EIGHT.map((e, i) => oscillator(e, i > 3 ? 52 : 0, 20 * (i % 4), e[0] === 'C116' ? { note: 'Printed “.0081”. With that the trimmer would reach at most 2.2 kHz; .0018 gives the 8529 Hz that is printed beside it.' } : {})), gate('X1', 0, 0), gate('X2', 0, 40), gate('X3', 52, 0), gate('X4', 52, 40), {
  parts: [
    r('R238', 37, 10, 47e3, 'h', 'Adds the first pair.'), r('R239', 37, 50, 47e3, 'h', 'Adds the second pair.'), r('R240', 89, 10, 47e3, 'h', 'Adds the third pair.'), q('Q15', 100, 10, 'An emitter follower, for strength.'), r('R241', 101, 16, 2.2e3, 'v', 'The follower’s load.'),
    r('R242', 90, 50, 680e3, 'h', 'A little of the product of the two.'), r('R243', 90, 68, 220e3, 'h', 'The seventh oscillator, straight.'), r('R244', 90, 73, 100e3, 'h', 'The eighth oscillator, straight.'),
  ],
  wires: ['33,10 35,10', '33,50 35,50', '39,50 42,50 42,10', '39,10 42,10 42,-10 94,-10 94,10', '85,10 87,10', '91,10 98,10', '101,8 101,7', '101,12 101,14', '101,13 104,13', '85,50 88,50', '92,50 96,50 96,73 92,73', '92,68 96,68', '96,60 100,60', '77,50 86,50 86,49'].filter(w => w !== '77,50 86,50 86,49'),
  supplies: [at('+15', 101, 7), gnd(101, 18)], tags: [tag('RING 1', 104, 13), tag('RING 2', 100, 60), tag('SEVEN', 88, 68, 'l', { text: 'SEVEN' }), tag('SEVEN', 76, 40, 'u', { text: 'SEVEN' }), tag('EIGHT', 88, 73, 'l', { text: 'EIGHT' }), tag('EIGHT', 76, 60, 'd', { text: 'EIGHT' })],
});
ring.eight = EIGHT; ring.times = times;

/* ---- 7. cow bell ---- */
export const bell = all(clean(0, 20, 'IC10a', ['C92', 0.022e-6], ['R153', 100e3], ['R154', 'R155'], 'R156'),
  stack(28, 21, { D: 'D30', C: ['C93', 0.01e-6], R1: ['R157', 1e6], R2: ['R158', 2.2e6], C2: ['C94', 0.01e-6], Rb: ['R159', 3.3e6], low: 'Q12', high: 'Q11', Rp: 'R160', Cin: ['C95', 1e-6], RL: 'R161' }), {
    parts: [c('C91', 2, 22, 0.01e-6, 'v', 'Takes spikes off the line.'), c('C96', 59, 26, 0.01e-6, 'h', 'Holds back the envelope’s own thump.'), r('R162', 65, 26, 20e3, 'h', 'With R163 it takes the bell down to a twentieth.'), r('R163', 69, 28, 1e3, 'v', 'With R162 it takes the bell down to a twentieth.'), r('R164', 73, 26, 470e3, 'h', 'Into the amplifier that it shares with rim shot and claves.')],
    wires: ['22,21 28,21', '36,10 40,10', '54,26 57,26', '61,26 63,26', '67,26 71,26', '75,26 78,26'], supplies: [gnd(2, 24), gnd(69, 30)], tags: [tag('LINE', 0, 20, 'l'), tag('RING 2', 36, 10, 'l'), tag('MEET', 78, 26, 'r', { text: 'TO THE AMPLIFIER' })],
  });

/* ---- 8. cymbal ---- */
export const cymbal = all(clean(0, 20, 'IC10b', ['C23', 0.022e-6], ['R34', 100e3], ['R35', 'R36'], 'R37'),
  stack(28, 21, { D: 'D6', C: ['C24', 0.015e-6], R1: ['R38', 1e6], R2: ['R41', 2.2e6], C2: ['C25', 0.0039e-6], Rb: ['R42', 10e6], low: 'Q3', high: 'Q2', Rp: 'R43', Cin: ['C26', 0.001e-6], RL: 'R45', limit: ['D7', ['R39', 470e3], ['R40', 1e6]] }, { Cin: 'So small that only the tones’ edges get through: that takes the lows out before the transistor.' }),
  stack(28, 61, { D: 'D8', C: ['C30', 0.039e-6], R1: ['R48', 1e6], R2: ['R49', 2.2e6], C2: ['C31', 0.0039e-6], Rb: ['R50', 10e6], low: 'Q5', high: 'Q4', Rp: 'R51', Cin: ['C36', 0.01e-6], RL: 'R53' }, { C: 'The low part’s envelope: larger, so it lasts longer.', Cin: 'Ten times as large as the high part’s, so the lows get through.' }),
  middle(66, 66, ['R54', 10e3], ['R55', 10e3], [at('+15', 66, 62)]), bridged(75, 67, 'IC9c', ['R56', 100e3], ['C33', 0.047e-6], ['C34', 0.047e-6], ['R57', 4.7e3], { op: 'A T that rings only shortly, so it works as a filter: it brings out what is near 160 Hz.' }, 2), {
    parts: [r('R44', 38, 10, 33e3, 'h', 'From the ring.'), r('R52', 38, 50, 33e3, 'h', 'From the ring.'), c('C22', 2, 22, 0.01e-6, 'v', 'Takes spikes off the line.'), c('C27', 59, 26, 0.001e-6, 'h', 'Holds back the lows.'), r('R46', 63, 28, 10e3, 'v', 'With C27 a high-pass.'), c('C28', 67, 26, 470e-12, 'h', 'With R47 and the knob a second high-pass.'), c('C29', 71, 28, 0.0022e-6, 'v', 'Takes the high part down to a fifth.'), r('R47', 76, 26, 1e3, 'h', 'To the CYMBAL knob.'),
      r('R246', 60, 66, 470e3, 'h', 'Into the filter.'), c('C35', 84, 67, 0.018e-6, 'h', 'With R58 it holds back the lows.'), r('R58', 88, 69, 4.7e3, 'v', 'With C35 a high-pass.'), r('R59', 92, 67, 15e3, 'h', 'Adds the low part.')],
    wires: ['22,21 28,21', '26,21 26,61 28,61', '54,26 57,26', '61,26 65,26', '69,26 74,26', '78,26 98,26', '54,66 58,66', '62,66 72,66', '80,67 82,67', '86,67 90,67', '94,67 95,67 95,26'], supplies: [gnd(2, 24), gnd(63, 30), gnd(71, 30), gnd(75, 81), gnd(88, 71)], tags: [tag('LINE', 0, 20, 'l'), tag('RING 1', 36, 10, 'l'), tag('RING 1', 36, 50, 'l'), tag('CYMBAL', 98, 26, 'r', { text: 'TO ITS KNOB' })],
  });

/* ---- 9. hi-hats ---- */
export const hats = all(clean(0, 20, 'IC10c', ['C37', 0.022e-6], ['R60', 100e3], ['R61', 'R62'], 'R63'),
  stack(32, 21, { D: 'D12', C: ['C38', 0.015e-6], R2: ['R66', 3.3e6], C2: ['C39', 100e-12], Rb: ['R67', 3.3e6], low: 'Q7', high: 'Q6', Rp: 'R68', Cin: ['C40', 0.001e-6], RL: 'R70', limit: ['D13', ['R64', 220e3], ['R65', 1e6]] }, { C: 'The closed hi-hat’s envelope: the pulse fills it at once, and then it empties.', Cin: 'So small that only the tones’ edges get through: that takes the lows out before the transistor.' }), {
    parts: [
      r('R69', 41, 10, 33e3, 'h', 'From the ring.'), c('C41', 63, 26, 0.001e-6, 'h', 'Holds back the lows.'), r('R71', 69, 26, 220e3, 'h', 'Into the last filter.'), r('R72', 73, 28, 1e3, 'v', 'With C42, C43 and R73 it sets the filter’s pitch, about 7 kHz.'), c('C43', 77, 26, 470e-12, 'h', 'One of the filter’s two capacitors.'), c('C42', 77, 19, 470e-12, 'h', 'One of the filter’s two capacitors.'),
      r('R73', 81, 22, 2.2e6, 'v', 'From collector to base: it sets how sharp the filter is, and the transistor’s rest.'), q('Q8', 86, 26, 'With two resistors and two capacitors round it, a filter that brings out the top, and an amplifier.', { beta: 400 }), r('R74', 87, 15, 4.7e3, 'v', 'The transistor’s load.'), c('C44', 92, 19, 0.015e-6, 'h', 'To the HI-HAT knob; it holds back what is steady.'),
      d('D9', 4, 52, 'h', 'The closed hi-hat’s line pulls down through it.', back), r('R75', 8, 49, 100e3, 'v', 'Brings this side back to 5 V.'), c('C45', 8, 55, 0.01e-6, 'v', 'Slows the way back, so only the fall counts.'), c('C46', 12, 52, 470e-12, 'h', 'Passes the fall on to the − input: the latch turns over and the open hi-hat stops.'),
      d('D10', 4, 58, 'h', 'When the machine stops, RESET pulls down through it.', { ...back, note: 'The sheet doesn’t say how high RESET is while the machine runs. We take 15 V.' }), r('R75b', 10, 58, 10e3, 'h', 'From RESET to the latch.', { name: 'R75', note: 'The sheet has two resistors R75.' }),
      d('D11', 4, 72, 'h', 'The open hi-hat’s line pulls down through it.', back), r('R78', 8, 69, 100e3, 'v', 'Brings this side back to 5 V.'), c('C47', 8, 75, 0.056e-6, 'v', 'Slows the way back, so only the fall counts.'), c('C48', 12, 72, 0.0047e-6, 'h', 'Passes the fall on to the + input: the latch turns over and the open hi-hat starts.'),
      r('R76', 19, 53, 100e3, 'v', 'With R77 the level at the − input, 6.8 V.'), r('R77', 19, 68, 82e3, 'v', 'With R76 the level at the − input, 6.8 V.'), r('R79', 24, 53, 100e3, 'v', 'With R80 and R81 the level at the + input.'), r('R80', 24, 70, 100e3, 'v', 'With R79 and R81 the level at the + input.'),
      comp('IC10d', 31, 60, 'The latch: a comparator whose own output holds it where it is, until a line’s fall pushes it over. Low means that the open hi-hat is on.', { name: 'IC10' }), r('R81', 31, 66, 150e3, 'h', 'From the output back to the + input: it makes the comparator a latch.'), r('R82', 36, 55, 10e3, 'v', 'Holds the output up while the latch is off.'),
      c('C49', 40, 60, 0.22e-6, 'h', 'The open hi-hat’s envelope: the latch pulls its right end down, and it comes back through R83.'), r('R83', 44, 55, 560e3, 'v', 'Empties C49 while the latch stays over, so that an open hi-hat fades out by itself.'), d('D14', 47, 60, 'h', 'Lets the open hi-hat’s envelope pull, and not push.', back), r('R84', 52, 48, 4.7e6, 'v', 'From the open hi-hat’s envelope to the lower transistor’s base.'),
    ],
    wires: ['22,21 32,21', '43,10 44,10', '58,26 61,26', '65,26 67,26', '71,26 75,26', '73,26 73,19 75,19', '79,26 84,26', '81,26 81,24', '81,20 81,19', '79,19 90,19', '87,19 87,24', '87,17 87,19', '87,28 87,29', '94,19 97,19',
      '0,20 0,52 2,52', '6,52 10,52', '8,51 8,52', '8,52 8,53', '14,52 16,52 16,58', '0,58 2,58', '6,58 8,58', '12,58 16,58 16,59 28,59', '19,55 19,59', '19,59 19,66', '0,72 2,72', '6,72 10,72', '8,71 8,72', '8,72 8,73', '14,72 16,72 16,64 24,64', '24,55 24,68', '24,61 28,61', '24,66 29,66', '33,66 36,66 36,60', '34,60 38,60', '36,57 36,60', '42,60 45,60', '44,57 44,60', '49,60 52,60 52,50', '52,46 52,21'],
    supplies: [gnd(73, 30), gnd(87, 29), at('+15', 87, 13), at('+5', 8, 47), gnd(8, 57), at('+5', 8, 67), gnd(8, 77), at('+15', 19, 51), gnd(19, 70), at('+15', 24, 51), gnd(24, 72), at('+15', 36, 53), at('+15', 44, 53)],
    tags: [tag('LINE', 0, 20, 'l', { text: 'CLOSED LINE' }), tag('LINE 2', 0, 72, 'l', { text: 'OPEN LINE' }), tag('RESET', 0, 58, 'l'), tag('RING 1', 39, 10, 'l'), tag('HAT', 97, 19, 'r', { text: 'TO ITS KNOB' })],
  });

/* ---- 10. the mixer ---- */
/** [tag, knob, pot, its resistor into the sum and ohms] */
const CHANNELS = [['BASS', 'BASS DRUM', 'VR1', 'R172', 56e3], ['SNARE', 'SNARE DRUM', 'VR2', 'R173', 33e3], ['CYMBAL', 'CYMBAL', 'VR3', 'R174', 2.2e3], ['HAT', 'HI-HAT', 'VR4', 'R175', 22e3], ['TOM', 'TOM, CONGA', 'VR5', 'R176', 39e3], ['RIM', 'RIM, CLAVES, BELL', 'VR6', 'R177', 22e3]];
export const mixer = all(...CHANNELS.map(([t, knob, VR, R, v], i) => ({
  parts: [{ id: VR, t: 'P', x: 6, y: 9 * i, v: 10e3, taper: 'B', knob, at: 1, says: `${knob}: how loud ${i === 5 ? 'these three are' : i > 2 ? 'these are' : 'it is'}.`, ...(i === 5 ? { name: 'no number', note: 'The sheet gives this pot no number.' } : {}) }, r(R, 14, 9 * i, v, 'h', 'Into the common wire. The smaller, the louder.')],
  wires: [`0,${9 * i - 2} 6,${9 * i - 2}`, `8,${9 * i} 12,${9 * i}`, `16,${9 * i} 20,${9 * i}`], supplies: [gnd(6, 9 * i + 2)], tags: [tag(t, 0, 9 * i - 2, 'l', { text: { BASS: 'BASS DRUM', SNARE: 'SNARE DRUM', CYMBAL: 'CYMBAL', HAT: 'HI-HATS', TOM: 'TOMS, CONGAS', RIM: 'RIM, CLAVES, BELL' }[t] })],
})), adder(30, 20, 'IC8', ['R180', 33e3], ['R178', 'R179']), {
  parts: [
    c('C102', 25, 20, 1e-6, 'h', 'Holds back what is steady. All six channels meet before it, so each knob also changes a little how much bass the others keep.'), { id: 'IC7a', t: 'S', x: 40, y: 13, turn: 'v', ...mx, says: 'Closed while the machine stands still: it shorts the amplifier’s gain away, and with it every drum that still rings.', note: 'Transistors in a 4007, which Korg draws as a box with pin numbers. By the numbers it is probably a switch and the inverter that drives it.' },
    { id: 'IC7b', t: 'I', x: 45, y: 13, ...mx, high: 15, up: 7.5, down: 7.5, says: 'The switch’s inverter: a low control closes the switch.' }, c('C104', 50, 16, 0.082e-6, 'v', 'Keeps the switch open for a while after a stop.'), d('D31', 56, 13, 'h', 'Fills C104 at once at a start, so that the first beat is heard.', back), r('R182', 56, 9, 2.2e6, 'h', 'Empties C104 after a stop.'), r('R183', 62, 13, 10e3, 'h', 'From RESET.'),
    c('C103', 45, 27, 10e-6, 'h', 'Holds back what is steady.'), r('R181', 51, 27, 1e3, 'h', 'Protects the amplifier.'), { id: 'VR0', name: 'VOLUME', t: 'P', x: 57, y: 29, v: 10e3, taper: 'B', knob: 'VOLUME', at: 1, says: 'VOLUME.' }, r('R115', 64, 33, 100e3, 'v', 'With R113 it takes a tenth for the LOW output.'), r('R113', 64, 39, 10e3, 'v', 'With R115 it takes a tenth for the LOW output.'),
  ],
  wires: ['20,0 20,45', '20,20 23,20', '27,20 30,20', '30,16 30,8 40,8 40,11', '40,15 40,16 37,16', '42,13 43,13', '47,13 54,13', '50,13 50,14', '53,13 53,9 54,9', '58,9 59,9 59,13', '58,13 60,13', '64,13 67,13', '37,21 40,21 40,27 43,27', '47,27 49,27', '53,27 57,27', '59,29 68,29', '64,29 64,31', '64,35 64,37', '64,36 68,36'],
  supplies: [gnd(50, 18), gnd(57, 31), gnd(64, 41)], tags: [tag('RESET', 67, 13), tag('HIGH', 68, 29, 'r', { text: 'HIGH OUT' }), tag('LOW', 68, 36, 'r', { text: 'LOW OUT' })],
});
mixer.channels = CHANNELS;
