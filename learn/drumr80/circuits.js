// The TR-808's sound circuits, redrawn from pages 8, 9 and 13 of Roland's service notes (15 June 1981, third printing of June 1986), with the numbers printed there but where a note says otherwise.
// The parts, their values and what they join are those of circuits/drumr80, for each circuit that has its list there; learn/checks/parts.mjs holds this file to them.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
// The voicing board and the jack board number their parts anew: theirs begin with v and j here, which the page doesn't show.
import { sheet } from '../engine/sheet.js';

const named = id => /^[vj]/.test(id) ? { name: id.slice(1).replace(/^(IC\d+)[a-z]$/, '$1') } : {};
const r = (id, x, y, v, turn, says, more) => ({ id, t: 'R', x, y, v, turn, says, ...named(id), ...more });
const c = (id, x, y, v, turn, says, more) => ({ id, t: 'C', x, y, v, turn, says, ...named(id), ...more });
const d = (id, x, y, turn, says, more) => ({ id, t: 'D', x, y, turn, says, ...named(id), ...more });
const q = (id, x, y, says, more) => ({ id, t: 'Q', x, y, says, ...named(id), ...more });
const amp = (id, x, y, says, more) => ({ id, t: 'A', x, y, says, rails: true, gbw: 3e6, ...named(id), ...more });
const pot = (id, x, y, v, taper, knob, says, more) => ({ id, t: 'P', x, y, v, taper, knob, at: 0.5, says, ...named(id), ...more });
const dial = (id, x, y, v, taper, knob, turn, says, more) => r(id, x, y, v, turn, says, { taper, knob, at: 0.5, ...more });
const contact = (id, x, y, turn, sw, when, says, more) => ({ id, t: 'W', x, y, turn, sw, when, says, ...more });
const at = (net, x, y) => ({ net, x, y }), gnd = (x, y) => at('gnd', x, y), tag = (name, x, y, side = 'r', more) => ({ tag: name, x, y, side, ...more });
const pnp = { pnp: true }, mx = { mx: true }, up = { up: true }, back = { back: true };
/** Puts blocks and loose parts together. */
const all = (...bits) => sheet({ parts: bits.flatMap(b => b.parts ?? []), wires: bits.flatMap(b => b.wires ?? []), supplies: bits.flatMap(b => b.supplies ?? []), tags: bits.flatMap(b => b.tags ?? []) });

/* ---- the blocks that come back ---- */
/** An op-amp with a bridged T in its feedback; what strikes it comes in at X-3, Y-1. The T's middle is at X, Y+8 and its output at X+5, Y. */
const bridged = (X, Y, op, [Rid, Rv], [Aid, Av, a], [Bid, Bv, b], says = {}, struck = true) => ({
  parts: [
    amp(op, X, Y, says.op ?? 'With the T in its feedback this op-amp is on the edge of whistling. A blow at its + input makes it ring at one pitch and die away.', up),
    r(Rid, X, Y + 4, Rv, 'h', says.R ?? 'Across the T. The larger, the longer it rings, and the lower.', { under: true }),
    c(Aid, X - 3, Y + 8, Av, 'h', says.A ?? 'One of the T’s two capacitors. The smaller, the higher the pitch and the shorter the ring.', { under: true, ...a }),
    c(Bid, X + 3, Y + 8, Bv, 'h', says.B ?? 'The T’s other capacitor. It does the same.', { under: true, ...b }),
  ],
  wires: [`${X - 3},${Y + 1} ${X - 5},${Y + 1} ${X - 5},${Y + 8}`, `${X - 5},${Y + 4} ${X - 2},${Y + 4}`, `${X + 2},${Y + 4} ${X + 5},${Y + 4}`, `${X + 3},${Y} ${X + 5},${Y} ${X + 5},${Y + 8}`, `${X - 1},${Y + 8} ${X + 1},${Y + 8}`,
    ...(struck ? [] : [`${X - 3},${Y - 1} ${X - 3},${Y - 4} ${X - 7},${Y - 4}`])],
  supplies: struck ? [] : [gnd(X - 7, Y - 4)],
});
/** The amplifier with LEVEL in its feedback. Its input is at X, Y and its socket at X+16, Y+1. */
const level = (X, Y, op, [Rf, Cf, VR, Cv, Rp, Ro], knob, out, small = 220e-12, last = false) => ({   // last: the pot comes after its capacitor
  parts: [
    amp(op, X + 3, Y + 1, 'Adds up the currents that arrive at its − input and turns them into the voltage at the socket.'),
    r(Rf, X + 3, Y - 4, 470e3, 'h', 'Keeps the amplifier steady when LEVEL is at its top.'),
    c(Cf, X + 3, Y - 8, small, 'h', 'Takes off a little treble at high settings of LEVEL.'),
    dial(VR, X + (last ? 6 : 1), Y - 12, 100e3, 'A', knob, 'h', 'LEVEL: the amplifier’s gain, not a divider after it. At 0 its output is shorted to its input, so nothing is left, not even noise.', { label: 'LEVEL' }),
    c(Cv, X + (last ? 1 : 6), Y - 12, 33e-6, 'h', 'Keeps steady voltage off the pot, so that it doesn’t crackle.'),
    r(Rp, X, Y + 6, 47e3, 'v', 'Gives the + input the same resistance as the − input, against offsets.'),
    r(Ro, X + 12, Y + 1, 1e3, 'h', 'Protects the amplifier from a shorted socket. It is the multi outs’ 1 kΩ impedance.'),
  ],
  wires: [`${X},${Y} ${X - 1},${Y} ${X - 1},${Y - 12}`, `${X - 1},${Y - 4} ${X + 1},${Y - 4}`, `${X - 1},${Y - 8} ${X + 1},${Y - 8}`, `${X + 5},${Y - 4} ${X + 8},${Y - 4}`, `${X + 5},${Y - 8} ${X + 8},${Y - 8}`, `${X + 3},${Y - 12} ${X + 4},${Y - 12}`,
    `${X + 8},${Y - 12} ${X + 8},${Y + 1}`, `${X + 6},${Y + 1} ${X + 10},${Y + 1}`, `${X},${Y + 2} ${X},${Y + 4}`, `${X + 14},${Y + 1} ${X + 16},${Y + 1}`],
  supplies: [gnd(X, Y + 8)], tags: [tag(out, X + 16, Y + 1)],
});
/** The chopped envelope: Q pulls the line at X, Y down through D as the sound at its base says. The sound comes in at X-14, Y+10. */
const chopped = (X, Y, Did, Qid, [Re, rv], Cc, Cw, bias, [Cn, cnv], sound, says = {}) => ({
  parts: [
    d(Did, X, Y + 4, 'v', says.D ?? 'Lets the transistor pull the envelope down but never push it up. The last 0.6 V of the envelope can’t pass, so quiet tails end early.'),
    q(Qid, X - 1, Y + 10, says.Q ?? 'The chopper. When the sound at its base rises, it pulls the envelope down; when it falls, it lets go. What is left is the sound, as large as the envelope is at that moment.'),
    r(Re, X, Y + 15, rv, 'v', 'Softens how suddenly the transistor turns on.'),
    ...(Cc ? [c(Cc[0], X + 5, Y + 10, Cc[1], 'v', 'Rounds the chopped edges.')] : []), ...(Cw ? [c(Cw[0], X - 5, Y + 4, Cw[1], 'v', 'Rounds the chopped edges.')] : []),
    ...bias.map(([id, v], i) => r(id, X - 9, Y + 14 + 5 * i, v, 'v', 'With the other resistors here it feeds the base just enough current that the transistor is on by itself, until the sound turns it off.')),
    c(Cn, X - 12, Y + 10, cnv, 'h', 'Lets the sound through to the base and holds back what is steady.'),
  ],
  wires: [`${X},${Y} ${X},${Y + 2}`, `${X},${Y + 6} ${X},${Y + 8}`, `${X},${Y + 12} ${X},${Y + 13}`, `${X - 3},${Y + 10} ${X - 10},${Y + 10}`, `${X - 9},${Y + 10} ${X - 9},${Y + 12}`,
    ...(Cc ? [`${X},${Y + 7} ${X + 5},${Y + 7} ${X + 5},${Y + 8}`] : []), ...(Cw ? [`${X - 5},${Y} ${X},${Y}`, `${X - 5},${Y} ${X - 5},${Y + 2}`] : []), ...(bias.length > 1 ? [`${X - 9},${Y + 16} ${X - 9},${Y + 17}`] : [])],
  supplies: [gnd(X, Y + 17), ...(Cc ? [gnd(X + 5, Y + 12)] : []), ...(Cw ? [gnd(X - 5, Y + 6)] : []), at('+15', X - 9, Y + 16 + 5 * (bias.length - 1))], tags: [tag(sound, X - 14, Y + 10, 'l')],
});
/** Two capacitors, two resistors and an emitter follower: a high-pass. In at X, Y; out at X+20, Y+3. */
const highpass = (X, Y, [C1, C2, cv], [Rm, rm], [Rb, rb], Qid, Re, why = 'Lets only the top through, so the envelope itself isn’t heard as a thump.') => ({
  parts: [
    c(C1, X + 2, Y, cv, 'h', why), c(C2, X + 8, Y, cv, 'h', why),
    r(Rm, X + 10, Y - 6, rm, 'h', 'From the follower back to the middle of the two capacitors, which makes the filter’s corner sharp.'),
    r(Rb, X + 11, Y + 4, rb, 'v', 'Holds the base at ground, and with the capacitors sets the corner.'),
    q(Qid, X + 15, Y, 'An emitter follower: repeats the voltage at its base, with strength.'),
    r(Re, X + 16, Y + 7, 22e3, 'v', 'The follower’s load.'),
  ],
  wires: [`${X + 4},${Y} ${X + 6},${Y}`, `${X + 10},${Y} ${X + 13},${Y}`, `${X + 11},${Y} ${X + 11},${Y + 2}`, `${X + 16},${Y - 2} ${X + 16},${Y - 3}`, `${X + 16},${Y + 2} ${X + 16},${Y + 5}`, `${X + 16},${Y + 3} ${X + 20},${Y + 3} ${X + 20},${Y - 6} ${X + 12},${Y - 6}`, `${X + 8},${Y - 6} ${X + 5},${Y - 6} ${X + 5},${Y}`],
  supplies: [gnd(X + 11, Y + 6), at('+15', X + 16, Y - 3), at('-15', X + 16, Y + 9)],
});
/** An op-amp that turns its input upside down, drawn facing left: in at X+5, Y-13, out at X-4, Y. */
const inverter = (X, Y, op, Rin, Rf, v = 33e3) => ({
  parts: [amp(op, X, Y, 'Turns the ringing upside down, to send it back to the T.', mx), r(Rf, X, Y - 5, v, 'h', 'As large as the inverter’s input resistor, so the gain is one.'), r(Rin, X + 5, Y - 11, v, 'v', 'Into the inverter.')],
  wires: [`${X - 3},${Y} ${X - 4},${Y} ${X - 4},${Y - 5} ${X - 2},${Y - 5}`, `${X + 2},${Y - 5} ${X + 5},${Y - 5}`, `${X + 3},${Y - 1} ${X + 5},${Y - 1} ${X + 5},${Y - 9}`, `${X + 3},${Y + 1} ${X + 3},${Y + 2}`], supplies: [gnd(X + 3, Y + 2)],
});

/* ---- 1. the trigger: one pulse for everything, as high as the accent says ---- */
export const trigger = all({
  parts: [
    pot('VR3', 4, 6, 10e3, 'B', 'ACCENT', 'ACCENT: how much higher an accented pulse is.'),
    r('R114', 10, 6, 4.7e3, 'h', 'From ACCENT to the pulse’s height.'),
    q('Q34', 13, 9, 'On for steps without an accent: it holds the pulse’s height at 5 V, whatever the knob says. An accent turns it off.'),
    r('R122', 4, 14, 33e3, 'v', 'Turns Q34 on.'), r('R123', 11, 16, 15e3, 'h', 'Through it Q33 turns Q34 off.'),
    q('Q33', 15, 20, 'On for an accented step.'), r('R119', 8, 20, 22e3, 'h', 'From the accent bit.'), r('R118', 11, 24, 10e3, 'v', 'Keeps Q33 off without an accent.'),
    r('R120', 19, 6, 4.7e3, 'h', 'Lets Q31 pull the pulse down without shorting ACCENT.'),
    q('Q31', 23, 10, 'Keeps the line at 0 V. For about a millisecond a step it lets go: that is the pulse.'), r('R117', 19, 13, 47e3, 'h', 'From the clock logic.'),
    q('Q32', 29, 6, 'An emitter follower that gives the pulse the strength to drive every voice at once.'),
    r('R121', 30, -1, 100, 'v', 'With C25 it keeps the pulse’s surge off the supply.'), c('C25', 35, 4, 47e-6, 'v', 'The charge for the pulse.'),
    r('R113', 34, 13, 4.7e3, 'v', 'Brings the line back to 0 V when the pulse ends.'),
    q('Q40', 45, 14, 'The bass drum’s gate: passes the pulse on if the step has a bass drum. Each voice has one.', pnp), r('R155', 41, 12, 4.7e3, 'v', 'Keeps the gate shut.'),
    r('R154', 41, 17, 10e3, 'v', 'Opens the gate when Q39 conducts.', { note: 'The first five lots, up to serial number 010600, have 22 kΩ.' }),
    q('Q39', 40, 22, 'On while the bass drum’s data bit is.'), r('R152', 33, 22, 22e3, 'h', 'From the bass drum’s data bit.'), r('R153', 37, 25, 10e3, 'v', 'Keeps Q39 off without data.'),
    r('vR19', 55, 10, 100e3, 'h', 'A little of the pulse, straight.'), r('vR18', 55, 15, 3.3e3, 'h', 'More of it, but only as high as D1 allows.'), d('vD1', 59, 18, 'v', 'Holds this path at about 0.7 V whatever the accent, so the second pulse has a floor under it.'),
    r('vR20', 63, 13, 15e3, 'v', 'Adds the floor.'), r('vR21', 64, 7, 3.3e3, 'v', 'With the resistors before it, how much of the pulse is left.'),
    amp('vIC2a', 71, 11, 'Amplifies the sum 31 times. Its pulse strikes the four metal voices: 7 V for a plain step, as high as the op-amp goes for an accent.', up),
    r('vR22', 68, 20, 3.3e3, 'v', 'With R23 the gain.'), r('vR23', 71, 16, 100e3, 'h', 'With R22 the gain.'),
  ],
  wires: ['6,6 8,6', '12,6 17,6', '14,6 14,7', '14,11 14,12', '11,9 8,9 8,16', '4,16 9,16', '13,16 16,16 16,18', '10,20 13,20', '11,20 11,22', '21,6 27,6', '24,6 24,8', '21,10 21,13', '30,1 30,4', '30,2 35,2', '30,8 30,10 53,10', '34,10 34,11',
    '46,10 46,12', '41,14 43,14', '41,14 41,15', '41,19 41,20', '35,22 38,22', '37,22 37,23', '46,16 46,18 48,18', '50,10 50,15 53,15', '57,10 68,10', '63,10 63,11', '64,9 64,10', '64,5 61,5', '57,15 63,15', '59,15 59,16', '68,12 68,18', '68,16 69,16', '73,16 75,16 75,11', '74,11 77,11'],
  supplies: [at('+15', 4, 4), at('+5', 4, 8), at('+5', 14, 12), at('+15', 4, 12), gnd(16, 22), gnd(11, 26), gnd(24, 12), at('+15', 30, -3), gnd(35, 6), gnd(34, 15), gnd(41, 24), gnd(37, 27), gnd(59, 20), gnd(61, 5), gnd(68, 22)],
  tags: [tag('AC', 6, 20, 'l', { text: 'ACCENT BIT' }), tag('CLOCK', 17, 13, 'd'), tag('BD DATA', 31, 22, 'l'), tag('TRIG', 38, 10, 'u'), tag('T', 48, 18, 'r', { text: 'TO THE DRUM' }), tag('TRIG 2', 77, 11)],
});

/* ---- 2. bass drum ---- */
export const bass = all(
  bridged(24, 11, 'IC12a', ['R167', 1e6], ['C41', 0.015e-6], ['C42', 0.015e-6]),
  {
    parts: [
      c('C40', 8, 10, 0.015e-6, 'h', 'Turns the pulse into two sharp edges, one up and one down.'), r('R163', 8, 5, 100e3, 'h', 'Lets a little of the pulse itself through.'),
      r('R162', 13, 13, 4.7e3, 'v', 'With C40 it makes the edges short.'), d('D53', 17, 13, 'v', 'Takes the edge that goes down, so the drum is struck once.', back),
      r('R157', -24, 30, 8.2e3, 'h', 'From the pulse to Q41.'), r('R158', -20, 33, 2.7e3, 'v', 'Keeps Q41 off between pulses.'),
      q('Q41', -16, 30, 'Empties C38 during the pulse.'), r('R156', -15, 21, 1e6, 'v', 'Fills C38 slowly after the pulse. With C38 it sets how long the pitch stays up.'), c('C38', -10, 28, 0.1e-6, 'v', 'Times the first half cycle.'),
      q('Q42', -5, 25, 'Off until C38 has reached 0.6 V, some milliseconds after the pulse. Until then its collector is high.'), r('R160', -4, 18, 22e3, 'v', 'Q42’s load.'),
      r('R159', 8, 30, 100e3, 'h', 'Holds Q43 on while Q42 is off.'), q('Q43', 23, 30, 'Shorts R165 for the first milliseconds, so the drum starts more than an octave higher. Later, while the swing is large, it conducts a little by itself.'),
      c('C39', 4, 22, 0.033e-6, 'h', 'When Q42 turns on, it passes the fall of its collector on: a second blow, just as the pitch drops.'), d('D52', 9, 25, 'v', 'Stops C39’s rising edge, so only the fall strikes.'), r('R161', 17, 22, 1e6, 'h', 'The second blow, into the T.'),
      r('R166', 24, 24, 6.8e3, 'v', 'The T’s leg while Q43 is on.'), r('R165', 29, 30, 47e3, 'v', 'The rest of the T’s leg. With it the drum is at its lasting pitch.'),
      r('R170', 31, 22, 465e3, 'h', 'From the decay amplifier back into the T: it makes up for what the T loses.', { note: 'Printed as 470 kΩ. One percent of it changes the longest ring by about a third, and with 465 kΩ, well within a 5 % resistor’s tolerance, that ring is close to a recorded machine’s.' }),
      amp('IC12b', 43, 22, 'The decay amplifier. The more of the ringing it sends back, the longer the drum lasts.', mx), r('R164', 52, 15, 47e3, 'v', 'Into the decay amplifier.'),
      r('R169', 43, 17, 47e3, 'h', 'With DECAY it sets the decay amplifier’s gain, at most one.'), dial('VR6', 45, 13, 500e3, 'B', 'BASS DECAY', 'h', 'DECAY.', { label: 'DECAY' }), c('C43', 40, 13, 33e-6, 'h', 'Keeps steady voltage off the pot.'), r('R168', 46, 26, 22e3, 'v', 'Against offsets.'),
      r('R171', 58, 11, 220, 'h', 'The least the tone filter keeps.'), dial('VR5', 65, 11, 10e3, 'C', 'BASS TONE', 'h', 'TONE: with C45 a low-pass for the click of the attack.', { down: true, label: 'TONE' }), r('R172', 65, 16, 10e3, 'h', 'Beside TONE.'), c('C45', 71, 14, 0.1e-6, 'v', 'The tone filter’s capacitor.'),
      c('C47', 75, 11, 0.47e-6, 'h', 'Holds back what is steady.'), pot('VR4', 80, 13, 100e3, 'A', 'BASS LEVEL', 'LEVEL.', { label: 'LEVEL', note: 'The schematic has no value here; the parts list has 100 kΩ (A) for “level”.' }),
      c('C49', 85, 13, 0.47e-6, 'h', 'Holds back what is steady.'), r('R177', 91, 13, 82e3, 'h', 'With R176 it takes the level down to what the other voices have.'), r('R176', 94, 17, 100e3, 'v', 'With R177 a divider.'),
      q('Q44', 98, 13, 'An emitter follower, for a low output impedance.'), r('R173', 99, 20, 6.8e3, 'v', 'The follower’s load.'), c('C48', 104, 20, 220e-12, 'v', 'Against oscillation.'), c('C50', 108, 16, 1e-6, 'h', 'Holds back what is steady.'), r('R174', 111, 20, 100e3, 'v', 'Holds the socket at ground.'), r('R175', 115, 16, 1e3, 'h', 'The socket’s impedance.'),
    ],
    wires: ['-30,10 6,10', '4,10 4,5 6,5', '10,5 13,5 13,10', '13,10 13,11', '10,10 21,10', '17,10 17,11', '-28,10 -28,30 -26,30', '-22,30 -18,30', '-20,30 -20,31', '-15,23 -15,28', '-15,25 -7,25', '-10,25 -10,26', '-4,20 -4,23', '-4,22 2,22', '0,22 0,30 6,30', '10,30 21,30', '6,22 15,22', '9,22 9,23', '19,22 29,22', '24,19 24,22',
      '24,26 24,28', '24,27 29,27 29,28', '33,22 40,22', '38,22 38,13', '38,17 41,17', '42,13 43,13', '47,13 48,13 48,21', '45,17 48,17', '46,21 52,21 52,17', '29,11 56,11', '52,11 52,13', '46,23 46,24', '60,11 63,11', '62,11 62,16 63,16', '67,11 73,11', '67,16 68,16 68,11', '71,11 71,12', '77,11 80,11', '82,13 83,13', '87,13 89,13', '93,13 96,13', '94,13 94,15', '99,11 99,10', '99,15 99,18', '99,16 106,16', '104,16 104,18', '110,16 113,16', '111,16 111,18', '117,16 119,16'],
    supplies: [gnd(13, 15), gnd(17, 15), gnd(-20, 35), gnd(-15, 32), at('+15', -15, 19), gnd(-10, 30), gnd(-4, 27), at('+15', -4, 16), gnd(9, 27), gnd(24, 32), gnd(29, 32), gnd(46, 28), gnd(71, 16), gnd(80, 15), gnd(94, 19), at('+15', 99, 10), at('-15', 99, 22), gnd(104, 22), gnd(111, 22)],
    tags: [tag('T', -30, 10, 'l', { text: 'PULSE' }), tag('BD OUT', 119, 16)],
  });

/* ---- 3. snare drum ---- */
export const snare = all(
  bridged(24, 11, 'IC14a', ['R197', 820e3], ['C58', 0.056e-6, { note: 'Drawn as .027 µF; a note beside the drawing changes it to .056.' }], ['C59', 0.027e-6]),
  bridged(24, 34, 'IC14b', ['R198', 1e6], ['C60', 0.0068e-6], ['C61', 0.015e-6, { note: 'Drawn as .0068 µF; a note beside the drawing changes it to .015.' }]),
  {
    parts: [
      r('R189', 8, 5, 100e3, 'h', 'Lets a little of the pulse itself through.'), c('C57', 8, 10, 0.0068e-6, 'h', 'Lets the pulse’s edges through: a click at each end.'), r('R190', 13, 13, 680, 'v', 'With R189 a divider that leaves less than a hundredth of the pulse.'), r('R196', 24, 23, 680, 'v', 'The T’s leg. Larger is lower.'),
      r('R191', 8, 33, 10e3, 'h', 'With R192 a divider. No capacitor here: this shell gets the whole pulse.', { note: 'Drawn as 8.2 kΩ; a note beside the drawing changes it to 10 kΩ.' }), r('R192', 13, 36, 220, 'v', 'With R191 a divider.'), r('R195', 24, 46, 2.2e3, 'v', 'The T’s leg. Larger is lower.'),
      c('C63', 34, 11, 0.047e-6, 'h', 'The low shell to TONE.'), c('C65', 34, 34, 0.047e-6, 'h', 'The high shell to TONE.', { note: 'The drawing has R200, 47 kΩ, before it; the same note changes that to 0 Ω, so it is left out.' }),
      pot('VR8', 42, 22, 100e3, 'B', 'SNARE TONE', 'TONE: from the low shell to the high one.', { down: true, label: 'TONE' }), r('R204', 50, 22, 100e3, 'h', 'The shells’ share in the sum.'),
      pot('VR9', 4, 60, 10e3, 'B', 'SNAPPY', 'SNAPPY: how much of the pulse charges the wires’ envelope.'), r('R199', 4, 66, 1e3, 'v', 'Leaves a little pulse at SNAPPY 0.'), r('R186', 10, 60, 33e3, 'h', 'Into Q47.'),
      q('Q47', 16, 60, 'Charges C51 up to SNAPPY’s voltage, less the 0.6 V it needs itself.'), r('R187', 17, 55, 330, 'v', 'Limits the charging current.'), c('C55', 23, 55, 47e-6, 'v', 'The charge for the envelope.'), r('R193', 17, 49, 100, 'v', 'Keeps the surge off the supply.'),
      c('C51', 21, 68, 0.6e-6, 'v', 'The envelope: filled by the pulse, emptied through R184, R185 and the chopper.', { note: 'Printed as .47 µF. With .6 the wires fade as on a recorded machine.' }), r('R184', 27, 64, 15e3, 'h', 'With C52 it takes the click off the start.'), c('C52', 32, 68, 0.1e-6, 'v', 'With R184 it takes the click off the start.'), r('R185', 37, 64, 15e3, 'h', 'What the chopper pulls against.'),
      c('C69', 82, 67, 0.01e-6, 'h', 'Holds back what is steady.'), r('R205', 88, 52, 27e3, 'v', 'The wires’ share in the sum.'),
    ],
    wires: ['0,10 6,10', '4,10 4,5 6,5', '10,5 13,5 13,10', '13,10 13,11', '10,10 21,10', '24,19 24,21', '2,10 2,33 6,33', '10,33 21,33', '13,33 13,34', '24,42 24,44', '29,11 32,11', '36,11 42,11 42,20', '29,34 32,34', '36,34 42,34 42,24', '44,22 48,22', '52,22 93,22', '2,33 2,58 4,58', '4,62 4,64', '6,60 8,60', '12,60 14,60', '17,57 17,58', '17,51 17,53', '17,52 23,52 23,53', '17,62 17,64 25,64', '21,64 21,66', '29,64 35,64', '32,64 32,66', '39,64 56,64', '76,67 80,67', '84,67 88,67 88,54', '88,50 88,22'],
    supplies: [gnd(13, 15), gnd(24, 25), gnd(13, 38), gnd(24, 48), gnd(4, 68), gnd(23, 57), at('+15', 17, 47), gnd(21, 70), gnd(32, 70)], tags: [tag('T', 0, 10, 'l', { text: 'PULSE' })],
  },
  chopped(52, 64, 'D54', 'Q48', ['R188', 100], ['C54', 0.0027e-6], ['C53', 0.001e-6], [['R194', 2.2e6]], ['C56', 0.022e-6], 'WN'),
  highpass(56, 64, ['C66', 'C67', 0.0018e-6], ['R201', 22e3], ['R202', 47e3], 'Q49', 'R203'),
  level(93, 22, 'IC13a', ['R210', 'C70', 'VR7', 'C68', 'R206', 'R207'], 'SNARE LEVEL', 'SD OUT'));

/* ---- 4. a tom that is also a conga: the low one ---- */
const germanium = { is: 1e-6, nn: 1.5 };
export const tom = all(
  bridged(36, 11, 'IC15b', ['R228', 820e3], ['C76', 0.056e-6], ['C78', 0.012e-6]), inverter(60, 28, 'IC15a', 'R229', 'R227'),
  {
    parts: [
      r('R215', 3, 13, 4.7e3, 'v', 'Empties the line after the pulse.'), c('C73', 8, 10, 0.0068e-6, 'h', 'Lets the pulse’s edges through.'), d('D56', 12, 13, 'v', 'Takes the edge that goes down.', back),
      r('R226', 17, 10, 22e3, 'h', 'With R225 a divider.'), r('R225', 21, 13, 4.7e3, 'v', 'With R226 a divider: how hard the drum is struck.'), r('R224', 26, 13, 1.5e3, 'v', 'Strikes the conga less hard, since a smaller T answers more.'), contact('CONGA', 26, 18, 'v', 'LOW', ['conga'], 'The panel’s switch, set to conga.', { name: 'Conga' }),
      c('C77', 39, 25, 0.047e-6, 'h', 'Makes a tom of the conga: beside C78 it brings the pitch down by an octave.'), contact('TOM', 45, 25, 'h', 'LOW', ['tom'], 'The panel’s switch, set to tom.', { name: 'Tom' }),
      r('R231', 36, 31, 1e3, 'v', 'The T’s leg, with TUNING below it.'), pot('VR11', 41, 36, 500, 'B', 'TUNING', 'TUNING: how much of the track is in the T’s leg.', { ...mx, down: true }),
      d('D80', 41, 30, 'v', 'With D81 it shorts part of the leg while the swing is large, so a hard hit starts sharp and falls. Germanium, because that conducts from 0.2 V.', { ...germanium, note: 'Marked * in the print: 1S188FM. We chose the curve; the print gives none.' }), d('D81', 45, 30, 'v', 'The same for the other half of the swing.', { ...back, ...germanium }),
      r('R230', 51, 28, 820e3, 'h', 'A little of the inverted ringing back into the T, so it lasts longer.'), r('R233', 76, 11, 100e3, 'h', 'The drum’s share in the sum, taken after the inverter.'), c('C81', 88, 11, 0.047e-6, 'h', 'Holds back what is steady.'),
      r('R219', 4, 50, 4.7e3, 'h', 'How fast the noise’s envelope fills.'), d('D55', 10, 50, 'h', 'Keeps the envelope when the pulse ends.'), c('C72', 14, 53, 0.039e-6, 'v', 'The envelope of the noise.'), r('R218', 19, 50, 2.2e6, 'h', 'Feeds the envelope to Q52’s base as a current.'),
      c('C71', 24, 54, 0.047e-6, 'v', 'Lets the noise through to the base.'), r('R216', 18, 58, 15e3, 'h', 'With R217 a divider for the noise.'), r('R217', 24, 62, 3.3e3, 'v', 'With R216 a divider for the noise.'),
      r('R220', 29, 50, 33e3, 'h', 'Into Q52.'), q('Q52', 35, 50, 'Amplifies the noise only as long as the envelope feeds its base.'), r('R221', 36, 44, 4.7e3, 'v', 'Q52’s load.'), c('C74', 41, 47, 0.047e-6, 'h', 'Holds back the envelope.'), r('R223', 45, 51, 22e3, 'v', 'With C74 a high-pass.'),
      r('R222', 50, 47, 22e3, 'h', 'With C75 a low-pass, so the noise is a rumble.'), c('C75', 55, 51, 0.018e-6, 'v', 'With R222 a low-pass.'), contact('TAIL', 60, 47, 'h', 'LOW', ['tom'], 'The panel’s switch: the conga has no noise.', { name: 'Tom', note: 'In the original the conga’s contact grounds R232 instead of leaving it open. There is no difference to hear.' }), r('R232', 66, 47, 100e3, 'h', 'The noise’s share in the sum.'),
    ],
    wires: ['0,10 6,10', '3,10 3,11', '10,10 15,10', '12,10 12,11', '19,10 33,10', '21,10 21,11', '26,10 26,11', '26,15 26,16', '36,19 36,29', '36,25 37,25', '41,25 43,25', '47,25 48,25 48,11', '41,11 65,11 65,15', '56,28 56,34 72,34 72,11 74,11', '36,28 49,28', '36,33 36,36 39,36', '41,32 41,34', '41,32 45,32', '53,28 56,28', '78,11 86,11', '90,11 96,11',
      '1,10 1,50 2,50', '6,50 8,50', '12,50 17,50', '14,50 14,51', '21,50 27,50', '24,50 24,52', '24,56 24,60', '20,58 24,58', '31,50 33,50', '36,46 36,48', '36,47 39,47', '43,47 48,47', '45,47 45,49', '52,47 58,47', '55,47 55,49', '62,47 64,47', '68,47 82,47 82,11'],
    supplies: [gnd(3, 15), gnd(12, 15), gnd(21, 15), gnd(26, 20), gnd(41, 38), gnd(14, 55), gnd(24, 64), gnd(36, 52), at('+15', 36, 42), gnd(45, 53), gnd(55, 53)], tags: [tag('T', 0, 10, 'l', { text: 'PULSE' }), tag('PN', 16, 58, 'l')],
  },
  level(96, 11, 'IC13b', ['R235', 'C83', 'VR10', 'C82', 'R234', 'R238'], 'TOM LEVEL', 'LT OUT', 0.001e-6));

/* ---- 5. rim shot and claves ---- */
const CLAVES = 'Printed as .0022 µF, with which the claves are at 2500 Hz, as Roland’s table says. Two of three recorded machines have them at 2413 and 2422, which .00227 gives.';
export const rim = all(
  bridged(36, 11, 'IC21a', ['R316', 1e6], ['C116', 0.0047e-6], ['C115', 0.0047e-6]), bridged(36, 36, 'IC20a', ['R308', 820e3], ['C119', 2.27e-9, { note: CLAVES }], ['C117', 2.27e-9, { note: CLAVES }]), inverter(60, 53, 'IC20b', 'R314', 'R309'),
  {
    parts: [
      r('R300', -2, 13, 22e3, 'v', 'Empties the line after the pulse.'), c('C111', 4, 10, 0.01e-6, 'h', 'The pulse’s edges.'), r('R307', 9, 13, 100e3, 'v', 'Empties C111.'), d('D62', 14, 10, 'h', 'Lets only the rising edge through.'), r('R301', 21, 10, 47e3, 'h', 'With R302 a divider.'), r('R302', 27, 13, 10e3, 'v', 'With R301 a divider.'), r('R315', 36, 23, 5.6e3, 'v', 'The leg of the low tone’s T.'),
      c('C114', 4, 35, 0.001e-6, 'h', 'The pulse’s edges.'), r('R306', 9, 38, 22e3, 'v', 'Empties C114.'), d('D64', 14, 35, 'h', 'Lets only the rising edge through.'), r('R310', 21, 35, 33e3, 'h', 'With R311 a divider.'), r('R311', 27, 38, 10e3, 'v', 'With R310 a divider.'),
      c('C118', 39, 49, 2.27e-9, 'h', 'In the rim shot it doubles C117, which brings the high tone from the claves’ pitch down to the rim shot’s.', { note: 'Printed as .0022 µF. With .00227 in all three the rim shot’s high tone is at 1722 Hz instead of 1773; one recorded machine has it at 1711.' }), contact('RS1', 45, 49, 'h', 'RIM', ['rim'], 'SW11, set to rim shot.', { name: 'SW11 rim' }), r('R312', 36, 56, 1e3, 'v', 'The leg of the high tone’s T.'),
      contact('CL1', 43, 53, 'h', 'RIM', ['claves'], 'SW11, set to claves.', { name: 'SW11 claves' }), r('R313', 50, 53, 500e3, 'h', 'In the claves it sends the inverted ringing back into the T, and the tone rings on.', { note: 'Printed as 390 kΩ, with which the tone would grow. See “Where the sources disagree”.' }),
      r('R318', 60, 11, 220e3, 'h', 'The low tone’s share: a tenth of the high one’s.'), r('R320', 70, 52, 22e3, 'v', 'The high tone’s share.'), r('R317', 74, 26, 10e3, 'v', 'With R318 and R320 a divider.'), c('C120', 80, 22, 10e-6, 'h', 'Lets the sound through to the base.'),
      r('R321', 84, 17, 2.2e6, 'v', 'Feeds the base, so the transistor is on by itself.'), q('Q62', 89, 22, 'The chopper: both tones at its base, the envelope at its collector. It has no resistor at its emitter, so it switches hard, and that is the rim shot’s crack.'),
      d('D61', 54, -2, 'h', 'Keeps the envelope when the pulse ends.'), r('R107', 60, -2, 1e3, 'h', 'How fast the envelope fills.'), c('C24', 64, 2, 0.47e-6, 'v', 'The envelope.'), r('R108', 69, -2, 10e3, 'h', 'Empties C24 through the chopper: a few milliseconds, and the rim shot is over.'), d('D63', 76, -2, 'h', 'The last 0.6 V of the envelope can’t pass.'),
      r('R324', 116, 1, 220e3, 'h', 'The rim shot’s share.', { note: 'Drawn without a value. We take 220 kΩ, as R319 beside it has. See “Where the sources disagree”.' }), contact('RS2', 123, 1, 'h', 'RIM', ['rim'], 'SW11, set to rim shot.', { name: 'SW11 rim' }), r('R319', 84, 60, 220e3, 'h', 'The claves’ share.'), contact('CL2', 116, 60, 'h', 'RIM', ['claves'], 'SW11, set to claves.', { name: 'SW11 claves' }),
      c('C125', 133, 1, 0.01e-6, 'h', 'Holds back what is steady.'), r('R326', 140, 1, 10e3, 'h', 'Into the amplifier.'),
      { id: 'Q74', t: 'J', x: 154, y: -20, turn: 'h', idss: 2e-3, vp: -1.6, says: 'Shorts LEVEL whenever the voice is at rest. The rim shot’s chopper would let the tones leak, and the claves’ tone would ring on.', note: '2SK30A in the Y grade. We chose the middle of what that grade may be.' },
      r('R327', 160, -14, 470e3, 'v', 'Turns Q74 on again after the sound.'), q('Q61', 138, -8, 'Turns Q74 off during the pulse.'), r('R305', 133, -14, 1e6, 'v', 'With C113 it times how long the voice stays open.'), c('C113', 128, -14, 0.047e-6, 'v', 'Holds Q74 off after the pulse.'), r('R304', 132, -4, 47e3, 'v', 'Keeps Q61 off.'), c('C112', 126, -8, 0.022e-6, 'h', 'Passes the pulse’s rise on.'),
    ],
    wires: ['-4,10 2,10', '-2,10 -2,11', '6,10 12,10', '9,10 9,11', '16,10 19,10', '23,10 33,10', '27,10 27,11', '36,19 36,21', '0,10 0,35 2,35', '6,35 12,35', '9,35 9,36', '16,35 19,35', '23,35 33,35', '27,35 27,36', '36,44 36,54', '36,49 37,49', '41,49 43,49', '47,49 48,49 48,36', '36,53 41,53', '45,53 48,53', '52,53 56,53', '41,36 65,36 65,40',
      '41,11 58,11', '62,11 70,11', '56,53 56,60 82,60', '70,60 70,54', '70,50 70,11', '70,22 78,22', '74,22 74,24', '82,22 87,22', '84,19 84,22', '90,20 90,-2', '50,-2 52,-2', '56,-2 58,-2', '62,-2 67,-2', '64,-2 64,0', '71,-2 74,-2', '78,-2 94,-2', '118,1 121,1', '125,1 131,1', '86,60 114,60', '118,60 128,60 128,1', '135,1 138,1', '142,1 148,1',
      '152,-21 152,-11', '156,-21 156,-11', '154,-18 154,-17 128,-17 128,-16', '133,-17 133,-16', '139,-17 139,-10', '154,-17 160,-17 160,-16', '160,-12 160,-11 156,-11', '139,-6 139,-5', '136,-8 128,-8', '132,-8 132,-6'],
    supplies: [gnd(-2, 15), gnd(9, 15), gnd(27, 15), gnd(36, 25), gnd(9, 40), gnd(27, 40), gnd(36, 58), gnd(74, 28), at('+15', 84, 15), gnd(90, 24), gnd(64, 4), gnd(133, -12), gnd(128, -12), at('-15', 139, -5), at('-15', 132, -2)], tags: [tag('T', -4, 10, 'l', { text: 'PULSE' }), tag('T', 50, -2, 'l', { text: 'PULSE' }), tag('T', 124, -8, 'l', { text: 'PULSE' })],
  },
  highpass(94, -2, ['C121', 'C122', 0.0047e-6], ['R322', 10e3], ['R325', 330e3], 'Q63', 'R323'),
  level(148, 1, 'IC19a', ['R330', 'C153', 'VR16', 'C126', 'R331', 'R295'], 'RIM LEVEL', 'RS OUT', 22e-12, true));

/* ---- 6. hand clap ---- */
export const clap = all(
  bridged(32, 11, 'IC21b', ['R334', 100e3], ['C128', 0.0047e-6], ['C129', 0.0047e-6], { op: 'The same circuit as the drums’, but with a small resistor across the T it hardly rings: it lets a band around 1 kHz through.', R: 'Small here, so the T doesn’t ring but only favours its pitch.' }, false),
  {
    parts: [
      r('R332', 16, 25, 27e3, 'h', 'The noise into the band-pass.', { note: 'The first five lots, up to serial number 010600, have 22 kΩ.' }), c('C127', 16, 30, 0.0018e-6, 'h', 'Lets more of the treble in.'), r('R333', 25, 28, 10e3, 'v', 'The T’s leg.'),
      c('C136', 42, 11, 0.022e-6, 'h', 'Holds back what is steady.'), r('R372', 48, 11, 39e3, 'h', 'With R382 a divider: the BA662 wants only millivolts.'), r('R382', 54, 15, 1e3, 'v', 'With R372 a divider.'), { id: 'IC22', t: 'G', x: 62, y: 12, up: true, ee: -15, says: 'A BA662: amplifies by as much as the current into its control pin says. It makes the hands.' }, r('R381', 58, 17, 1e3, 'v', 'The same resistance as at the other input.'),
      r('R374', 62, 5, 10e3, 'v', 'Q72’s current into the control pin.'), r('R383', 69, 15, 82e3, 'v', 'Turns the BA662’s current into a voltage.'), { id: 'IC22b', t: 'B', x: 73, y: 12, name: 'IC22', says: 'The follower in the same chip.' }, c('C150', 79, 12, 0.001e-6, 'h', 'A high-pass: the hands are bright.'), r('R378', 86, 12, 100e3, 'h', 'The hands’ share in the sum.'),
      q('Q71', 55, 0, 'Takes the pair’s current while the saw is above its own base.', pnp), q('Q72', 63, 0, 'Takes the pair’s current while the saw is below, and passes it on to the BA662.', { ...pnp, ...mx }), r('R366', 59, -6, 15e3, 'v', 'The current that Q71 and Q72 share.'), r('R371', 72, 4, 15e3, 'v', 'With R368 a divider.'), r('R368', 78, 0, 470e3, 'h', 'The saw, 30 times smaller, to Q72. It comes from below R367, which falls at once.'),
      d('D68', 33, 0, 'h', 'Keeps C143’s charge after the pulse.'), c('C143', 38, 4, 1e-6, 'v', 'Remembers how high the pulse was.'), r('R362', 44, 0, 330e3, 'h', 'Makes an accented clap louder.'), r('R364', 50, 4, 2.2e3, 'v', 'Q71’s base to ground.'), r('R370', 45, -7, 47e3, 'h', 'From the trimmer.'), { id: 'TM3', t: 'P', x: 38, y: -7, v: 10e3, taper: 'B', at: 0.33, trim: true, says: 'Clap trimmer: sets how far the saw opens the pair, and so how loud the hands are and how quiet it is between them.', note: 'Set as Roland’s adjustment has it: 6 V from top to bottom at the socket.' },
      q('Q69', 4, 0, 'An emitter follower for the pulse.'), d('D69', 24, 45, 'h', 'Keeps C139’s charge after the pulse.'), c('C139', 30, 49, 0.018e-6, 'v', 'The tail’s envelope, first half.'), r('R348', 35, 45, 1e6, 'h', 'Between the halves, so the tail swells behind the claps.'), c('C138', 41, 49, 0.047e-6, 'v', 'The tail’s envelope, second half.'), r('R349', 47, 45, 1e6, 'h', 'Feeds the envelope to Q70’s base.'),
      r('R342', 43, 33, 15e3, 'h', 'With R346 a divider.'), r('R346', 49, 37, 680, 'v', 'With R342 a divider: how loud the tail is.', { note: 'The first five lots, up to serial number 010600, have 1 kΩ. Page 15: the clap was too loud.' }), c('C137', 54, 33, 0.033e-6, 'h', 'Lets the noise through to the base.'), q('Q70', 64, 33, 'Amplifies the noise as long as the envelope feeds its base: the room behind the hands.'), r('R369', 65, 38, 330, 'v', 'Sets Q70’s gain.', { note: 'A note beside the drawing adds 10 kΩ from here to −15 V in later units. It is left out.' }), r('R363', 65, 27, 10e3, 'v', 'Q70’s load.'),
      c('C146', 70, 34, 0.018e-6, 'v', 'Makes the tail dull, as a room does.'), c('C152', 76, 30, 0.0047e-6, 'h', 'Holds back the envelope.'), r('R376', 83, 30, 47e3, 'h', 'The tail’s share in the sum.'),
      // timers
      r('R360', 4, 62, 27e3, 'h', 'From the pulse to the first comparator.'), r('R361', 9, 65, 22e3, 'v', 'Holds the comparator’s − input at −15 V at rest.'), { id: 'IC23a', t: 'K', x: 23, y: 63, name: 'IC23', says: 'Pulls C140 down to −15 V during the pulse.' }, r('R350', 30, 59, 1e6, 'v', 'Brings C140 back up after the pulse.'), c('C140', 30, 67, 0.027e-6, 'v', 'With R350 it times how long the hands repeat.', { note: 'Printed as .0027 µF, which gives 3 ms. The notes’ own text and diagram have 30 ms, which takes .027.' }),
      { id: 'IC23b', t: 'K', x: 40, y: 64, up: true, name: 'IC23', says: 'Its output is low while C140 is below −5 V: the 30 ms in which the hands repeat.' }, r('R355', 47, 69, 2.7e3, 'v', 'With R354 it sets where the saw turns round.'), r('R354', 47, 77, 5.6e3, 'v', 'With R355 it sets where the saw turns round.'),
      { id: 'IC23c', t: 'K', x: 60, y: 65, name: 'IC23', says: 'Lets the saw rise while the hands repeat.' }, r('R365', 67, 60, 82e3, 'v', 'Lets C144 climb: the slope of the saw, and so the time between hands.'), d('D71', 72, 65, 'h', 'Lets C144 climb through R365, and keeps IC23 from pulling it down.'), c('C144', 78, 69, 0.47e-6, 'v', 'The saw.'), r('R367', 85, 65, 330, 'h', 'How fast the saw falls.'), q('Q73', 95, 70, 'Pulls C144 down to −15 V: each time a hand claps.'),
      r('R356', 61, 76, 1e6, 'h', 'The saw to the last comparator.'), { id: 'IC23d', t: 'K', x: 74, y: 80, up: true, name: 'IC23', says: 'Turns Q73 on when the saw has reached its height.' }, c('C142', 75, 75, 220e-12, 'h', 'Holds the comparator’s decision long enough to bring C144 all the way down.'), r('R359', 82, 84, 10e3, 'v', 'The comparator only pulls down: this pulls up.'), r('R358', 87, 80, 68e3, 'h', 'Into Q73.'),
      c('C141', 57, 90, 0.001e-6, 'h', 'At the end of the 30 ms it gives one more edge: the last clap, which rings out.'), d('D70', 64, 94, 'v', 'Takes the edge that goes down.', back), r('R357', 72, 90, 68e3, 'h', 'Into Q73.'),
      r('R353', 8, 76, 4.7e3, 'v', 'One of three equal resistors that give −5 V and −10 V.'), r('R352', 8, 82, 4.7e3, 'v', 'One of three equal resistors that give −5 V and −10 V.'), r('R351', 8, 88, 4.7e3, 'v', 'One of three equal resistors that give −5 V and −10 V.'),
    ],
    wires: ['10,25 14,25', '12,25 12,30 14,30', '18,25 32,25 32,19', '18,30 20,30 20,25', '25,25 25,26', '37,11 40,11', '39,11 39,33 41,33', '44,11 46,11', '50,11 59,11', '54,11 54,13', '59,13 58,13 58,15', '65,12 71,12', '69,12 69,13', '75,12 77,12', '81,12 84,12', '88,12 98,12', '62,10 62,7', '62,3 62,2', '56,-2 62,-2', '59,-4 59,-2', '56,2 56,3', '65,0 76,0', '72,0 72,2', '80,0 82,0',
      '0,0 2,0', '5,-2 5,-3', '5,2 5,3 8,3', '29,0 31,0', '35,0 42,0', '38,0 38,2', '46,0 53,0', '50,0 50,2', '40,-7 43,-7', '47,-7 50,-7 50,0', '38,-9 34,-9', '20,45 22,45', '26,45 33,45', '30,45 30,47', '37,45 45,45', '41,45 41,47', '49,45 59,45 59,33', '45,33 52,33', '49,33 49,35', '56,33 62,33', '65,29 65,31', '65,30 74,30', '70,30 70,32', '65,35 65,36', '78,30 81,30', '85,30 92,30 92,12',
      '0,62 2,62', '6,62 20,62', '9,62 9,63', '18,64 20,64', '26,63 37,63', '30,61 30,63', '30,63 30,65', '30,57 27,57', '35,65 37,65', '43,64 57,64', '47,64 47,67', '47,71 47,75', '47,73 55,73 55,81 71,81', '55,66 57,66', '63,65 70,65', '67,65 67,62', '67,58 71,58', '74,65 83,65', '78,65 78,67', '80,65 80,62', '87,65 96,65 96,68', '96,65 98,65', '57,76 59,76', '63,76 68,76 68,79 71,79', '68,76 68,75 73,75', '77,75 80,75 80,80', '77,80 85,80', '82,80 82,82', '89,80 91,80 91,70 93,70',
      '52,64 52,90 55,90', '59,90 70,90', '64,90 64,92', '74,90 91,90 91,80', '8,74 4,74', '8,78 8,80', '8,79 10,79', '8,84 8,86', '8,85 10,85'],
    supplies: [gnd(25, 30), gnd(54, 17), gnd(58, 19), gnd(69, 17), at('-15', 56, 3), at('+15', 59, -8), gnd(72, 6), gnd(38, 6), gnd(50, 6), gnd(34, -9), at('-15', 38, -5), at('+15', 5, -3), gnd(30, 51), gnd(41, 51), gnd(49, 39), gnd(65, 40), at('+15', 65, 25), gnd(70, 36),
      at('-15', 9, 67), gnd(27, 57), gnd(30, 69), gnd(47, 79), gnd(71, 58), gnd(78, 71), at('-15', 96, 72), gnd(82, 86), at('-15', 64, 96), gnd(4, 74), at('-15', 8, 90)],
    tags: [tag('WN', 10, 25, 'l'), tag('T', 0, 0, 'l', { text: 'PULSE' }), tag('P2', 8, 3), tag('P2', 29, 0, 'l'), tag('P2', 20, 45, 'l'), tag('SAW 2', 82, 0), tag('SAW', 80, 62, 'r'), tag('SAW 2', 98, 65), tag('SAW', 57, 76, 'u'), tag('T', 0, 62, 'l', { text: 'PULSE' }), tag('−10 V', 10, 85), tag('−10 V', 18, 64, 'l'), tag('−5 V', 10, 79), tag('−5 V', 35, 65, 'd'), tag('−5 V', 55, 66, 'l')],
  },
  level(98, 12, 'IC19b', ['R375', 'C149', 'VR17', 'C145', 'R373', 'R296'], 'CLAP LEVEL', 'CP OUT'));

/* ---- 7. maracas ---- */
export const maracas = all(
  {
    parts: [
      d('D67', 4, 10, 'h', 'Keeps C135’s charge after the pulse.'), c('C135', 9, 13, 0.1e-6, 'v', 'Holds Q67 on for some 20 ms.'), r('R345', 14, 13, 150e3, 'v', 'Empties C135.'), r('R344', 20, 10, 220e3, 'h', 'Into Q67.'), q('Q67', 26, 10, 'Off at rest. While it conducts, the noise may swell.'), r('R343', 27, 3, 100e3, 'v', 'Pulls Q67’s collector up at rest.'),
      r('R341', 34, 7, 470e3, 'h', 'Lets C134 empty slowly: the swell.'), d('D66', 34, 2, 'h', 'Lets C134 fill quickly: the stop.'), c('C134', 40, 10, 0.033e-6, 'v', 'The envelope, upside down.'), q('Q66', 45, 7, 'Holds the noise down while C134 is full.', pnp), r('R337', 46, 1, 10e3, 'v', 'Q66 holds the noise down through this.'),
      r('R335', 15, -14, 6.8e3, 'h', 'The noise.'), c('C130', 21, -14, 0.047e-6, 'h', 'Lets the noise through to the base.'), r('R336', 26, -11, 1e6, 'v', 'Feeds the base, so the transistor is on by itself.'), q('Q65', 32, -14, 'The chopper, upside down: a PNP that pulls up to +15 V as the noise says.', pnp), d('D65', 33, -8, 'v', 'Lets Q65 pull up only.'),
      c('C131', 52, -3, 0.01e-6, 'h', 'Holds back the envelope.'), r('R338', 57, 1, 15e3, 'v', 'With C131 a high-pass.'), c('C151', 83, 0, 0.01e-6, 'h', 'Holds back what is steady.'), r('R377', 89, 0, 100e3, 'h', 'Into the amplifier that it shares with the clap.'),
    ],
    wires: ['0,10 2,10', '6,10 18,10', '9,10 9,11', '14,10 14,11', '22,10 24,10', '27,5 27,8', '27,7 32,7', '30,7 30,2 32,2', '36,2 38,2 38,7', '36,7 43,7', '40,7 40,8', '46,5 46,3', '46,-1 46,-3', '46,9 46,10', '11,-14 13,-14', '17,-14 19,-14', '23,-14 30,-14', '26,-14 26,-13', '33,-16 33,-17', '33,-12 33,-10', '33,-6 33,-3 50,-3', '54,-3 59,-3', '57,-3 57,-1', '79,0 81,0', '85,0 87,0', '91,0 97,0'],
    supplies: [gnd(9, 15), gnd(14, 15), gnd(27, 12), at('+15', 27, 1), gnd(40, 12), gnd(46, 10), gnd(26, -9), at('+15', 33, -17), gnd(57, 3)], tags: [tag('T', 0, 10, 'l', { text: 'PULSE' }), tag('WN', 11, -14, 'l')],
  },
  highpass(59, -3, ['C132', 'C133', 0.001e-6], ['R339', 3.3e3], ['R340', 68e3], 'Q68', 'R347'),
  level(97, 0, 'mIC19b', ['mR375', 'mC149', 'mVR17', 'mC145', 'mR373', 'mR296'], 'CLAP LEVEL', 'MA OUT'));
for (const p of maracas.parts) if (/^m[A-Z]/.test(p.id)) Object.assign(p, { name: p.id.slice(1).replace('19b', '19') });

/* ---- 8. noise ---- */
export const noise = all({
  parts: [
    r('R124', 4, 3, 100, 'v', 'Keeps hum off the noise’s supply.'), c('C29', -1, 10, 47e-6, 'v', 'Keeps hum off the noise’s supply.'), r('R128', 8, 14, 1e6, 'h', 'Pushes some 7 µA backwards through Q35’s junction.'), { id: 'Q35', t: 'Q', x: 12, y: 10, open: [1], dead: true, says: 'A 2SC828 used the wrong way round, picked by Roland for its noise: its base-emitter junction breaks down, and that current comes in random bursts. All of the machine’s noise is this junction.', note: 'The page doesn’t calculate the breakdown. It puts random numbers here, the same ones each time, as loud as TM4 needs for the 130 mV of the notes.' },
    c('C31', 18, 14, 1e-6, 'h', 'Lets the noise through and holds back the junction’s 8 V.'), r('R131', 23, 17, 100e3, 'v', 'Holds the + input at ground.', { note: 'Page 8 draws the noise twice: with 300 kΩ, and “6 lot ~” with 100 kΩ. We take the later drawing. Page 15 calls this resistor R311, and has 330 kΩ for the early one.' }), amp('IC24a', 34, 15, 'Amplifies the noise some hundred times.', up),
    r('R130', 34, 20, 1e6, 'h', 'With TM4 the gain.'), c('C202', 34, 24, 22e-12, 'h', 'Takes the noise down above 7 kHz.', { note: 'Added with the sixth lot, from serial number 010600 on. Earlier machines hiss brighter.' }), c('C200', 29, 30, 10e-6, 'v', 'Keeps the gain at one for steady voltage.', { note: 'It replaces R127, 4.7 kΩ, from the sixth lot on.' }), { ...r('TM4', 29, 36, 22e3, 'v', 'Noise trimmer: 130 mV at TP4.'), taper: 'B', at: 0.5, trim: true },
    r('R133', 49, 15, 22e3, 'h', 'With C32, R132 and C33 a low-pass at about 270 Hz.'), r('R132', 58, 15, 22e3, 'h', 'Part of the low-pass.'), c('C33', 63, 18, 0.018e-6, 'v', 'Part of the low-pass.'), c('C32', 61, 9, 0.039e-6, 'h', 'Part of the low-pass.'), amp('IC24b', 70, 16, 'A follower. The notes call what comes out pink noise; it is white noise without its treble.', up),
  ],
  wires: ['4,5 4,14 6,14', '4,7 -1,7 -1,8', '10,14 16,14', '13,12 13,14', '10,10 9,10 9,11', '20,14 31,14', '23,14 23,15', '31,16 29,16 29,28', '29,20 32,20', '29,24 32,24', '36,20 39,20', '36,24 39,24', '37,15 47,15', '39,15 39,24', '29,32 29,34', '51,15 56,15', '53,15 53,9 59,9', '60,15 67,15', '63,15 63,16', '63,9 75,9 75,16', '75,16 75,20 67,20 67,17', '73,16 77,16'],
  supplies: [at('+15', 4, 1), gnd(-1, 12), gnd(9, 11), gnd(23, 19), gnd(29, 38), gnd(63, 20)], tags: [tag('HISS', 14, 14, 'd'), tag('WN', 43, 15, 'u'), tag('PN', 77, 16)],
});

/* ---- 9. six oscillators and two bands ---- */
const SCHMITT = { high: 5, up: 2.7, down: 2.1 };
const osc = [['vC6', 0.022e-6, 'vR44', 150e3, 'vTM1'], ['vC5', 0.018e-6, 'vR45', 100e3, 'vTM2'], ['vC4', 0.018e-6, 'vR43', 220e3], ['vC3', 0.01e-6, 'vR42', 680e3], ['vC2', 0.01e-6, 'vR41', 560e3], ['vC1', 0.018e-6, 'vR40', 560e3]];
const mix = ['vR50', 'vR48', 'vR46', 'vR39', 'vR37', 'vR35'], older = { vC6: '0.01 µF', vR44: '390 kΩ', vR45: '330 kΩ' };
const changed = id => older[id] ? { note: `The first machines, before serial number 000300, have ${older[id]}. Page 15: with this one the trimmers reach further.` } : {};
export const metal = all(...osc.map(([C, cv, R, rv, TM], i) => {
  const y = 6 + 11 * i, o = `OSC ${i + 1}`;
  return {
    parts: [c(C, 4, y + 3, cv, 'v', 'Filled and emptied by turns: with the resistor above it sets the pitch.', changed(C)), { id: `vIC1${'abcdef'[i]}`, name: 'IC1', t: 'I', x: 12, y, ...SCHMITT, says: 'A Schmitt trigger that turns its own input round: when C is full it empties it, when it is empty it fills it. So it never stops.', note: 'HD14584. The print gives no thresholds. We chose 2.1 and 2.7 V, with which the four oscillators without a trimmer have the pitches that Werner, Abel and Smith published.' },
      r(R, TM ? 8 : 12, y - 4, rv, 'h', 'Fills and empties the capacitor.', changed(R)), ...(TM ? [{ ...r(TM, 16, y - 4, 220e3, 'h', 'Trimmer for the cow bell’s pitch.'), taper: 'B', at: [0.11, 0.199][i], trim: true }] : []), r(mix[i], 25, y, 120e3, 'h', 'This oscillator’s share in the sum. All six are equal.')],
    wires: [`6,${y} 10,${y}`, `4,${y + 1} 4,${y} 6,${y} 6,${y - 4}`, ...(TM ? [`10,${y - 4} 14,${y - 4}`, `18,${y - 4} 20,${y - 4} 20,${y}`] : [`6,${y - 4} 10,${y - 4}`, `14,${y - 4} 20,${y - 4} 20,${y}`]), `14,${y} 23,${y}`, ...(i < 5 ? [`27,${y} 30,${y} 30,${y + 11}`] : [`27,${y} 30,${y} 30,${y + 1}`])], supplies: [gnd(4, y + 5)], tags: [tag(o, 20, y, 'd')],
  };
}), bridged(54, 16, 'vIC3b', ['vR59', 82e3], ['vC15', 0.0033e-6], ['vC16', 0.0033e-6], { op: 'The same circuit as the drums’, with a small resistor across the T: a band-pass at about 7 kHz.', R: 'Small here, so the T favours its pitch without ringing.' }, false),
bridged(54, 44, 'vIC3a', ['vR57', 82e3], ['vC13', 0.0068e-6], ['vC14', 0.0068e-6], { op: 'The same circuit, at about 3.5 kHz.', R: 'Small here, so the T favours its pitch without ringing.' }, false), {
  parts: [r('vR53', 30, 64, 1e3, 'v', 'Makes the sum small.'), c('vC11', 36, 17, 0.001e-6, 'h', 'Holds back the oscillators’ lowest harmonics.'), r('vR55', 43, 17, 22e3, 'h', 'Into the high band.'), r('vR58', 54, 28, 560, 'v', 'The T’s leg.'), c('vC10', 36, 45, 0.0033e-6, 'h', 'Holds back the oscillators’ lowest harmonics.'), r('vR52', 43, 45, 33e3, 'h', 'Into the low band.'), r('vR56', 54, 56, 560, 'v', 'The T’s leg.')],
  wires: ['30,61 30,62', '30,17 34,17', '38,17 41,17', '45,17 49,17', '54,24 54,26', '30,45 34,45', '38,45 41,45', '45,45 49,45', '54,52 54,54', '59,16 62,16', '59,44 62,44'], supplies: [gnd(30, 66), gnd(54, 30), gnd(54, 58)], tags: [tag('HIGH', 62, 16), tag('LOW', 62, 44)],
});

/* ---- 10. cow bell ---- */
const half = (y, R, D, Q, Rb, Re, Cn, Rd, Ri, Rx, Cx, o) => ({
  parts: [r(R, 34, y, 100e3, 'h', 'Feeds the envelope to this chopper.'), d(D, 40, y + 4, 'v', 'Lets the transistor pull down only.'), q(Q, 41, y + 10, 'The chopper: one oscillator at its base, the envelope at its collector.', mx), r(Re, 40, y + 15, 100, 'v', 'Softens how suddenly the transistor turns on.'), r(Rb, 47, y + 14, 470e3, 'v', 'Feeds the base, so the transistor is on by itself.'), c(Cn, 52, y + 10, 10e-6, 'h', 'Lets the oscillator through to the base.'), r(Rd, 57, y + 14, 2.2e3, 'v', 'With the next resistor a divider.'), r(Ri, 62, y + 10, 33e3, 'h', 'From the oscillator.'),
    r(Rx, 47, y, 10e3, 'h', 'Into the band-pass.'), c(Cx, 53, y, 0.0022e-6, 'h', 'Into the band-pass.')],
  wires: [`30,${y} 32,${y}`, `36,${y} 45,${y}`, `40,${y} 40,${y + 2}`, `40,${y + 6} 40,${y + 8}`, `40,${y + 12} 40,${y + 13}`, `43,${y + 10} 50,${y + 10}`, `47,${y + 10} 47,${y + 12}`, `54,${y + 10} 60,${y + 10}`, `57,${y + 10} 57,${y + 12}`, `49,${y} 51,${y}`, `55,${y} 72,${y}`], supplies: [gnd(40, y + 17), at('+15', 47, y + 16), gnd(57, y + 16)], tags: [tag(o, 64, y + 10)],
});
export const bell = all(half(2, 'vR28', 'vD3', 'vQ15', 'vR30', 'vR31', 'vC32', 'vR63', 'vR62', 'vR26', 'vC30', 'OSC 1'), half(26, 'vR29', 'vD4', 'vQ14', 'vR32', 'vR33', 'vC33', 'vR65', 'vR64', 'vR27', 'vC31', 'OSC 2'),
  bridged(86, 5, 'vIC2b', ['vR25', 470e3], ['vC28', 0.01e-6], ['vC29', 0.0033e-6], { op: 'The same circuit as the drums’, between ringing and filtering: it favours the range just above the higher of the two oscillators.' }, false), {
    parts: [r('vR122', 4, 10, 1e3, 'h', 'How fast the envelope fills.'), d('vD2', 10, 10, 'h', 'Keeps the envelope when the pulse ends.'), c('vC9', 15, 13, 0.47e-6, 'v', 'The envelope: first it empties quickly into C34, …'), r('vR82', 20, 10, 33e3, 'h', 'From C9 to C34.'), c('vC34', 25, 13, 1e-6, 'v', '… then both together slowly. So the bell has a hard start and a long ring.'),
      r('vR24', 86, 20, 2.2e3, 'v', 'The T’s leg.'), c('vC75', 97, 5, 1e-6, 'h', 'Holds back what is steady.'), r('vR116', 103, 5, 8.2e3, 'h', 'Before LEVEL.'), pot('vVR5', 109, 7, 5e3, 'A', 'BELL LEVEL', 'LEVEL: a divider here, unlike most voices.', { label: 'LEVEL' }), c('vC76', 114, 7, 0.022e-6, 'h', 'With R117 a high-pass.'), r('vR117', 119, 11, 22e3, 'v', 'With C76 a high-pass.'),
      amp('vIC6a', 127, 8, 'A follower for the socket.', up), r('vR163', 136, 8, 1e3, 'h', 'Protects the follower from a shorted socket.')],
    wires: ['0,10 2,10', '6,10 8,10', '12,10 18,10', '15,10 15,11', '15,10 15,2 30,2 30,26', '22,10 25,10 25,11', '72,2 72,26', '72,16 86,16', '86,13 86,18', '91,5 95,5', '99,5 101,5', '105,5 109,5', '111,7 112,7', '116,7 124,7', '119,7 119,9', '124,9 124,13 132,13 132,8', '130,8 134,8', '138,8 140,8'], supplies: [gnd(15, 15), gnd(25, 15), gnd(86, 22), gnd(109, 9), gnd(119, 13)], tags: [tag('T', 0, 10, 'l', { text: 'PULSE' }), tag('CB OUT', 140, 8)],
  });

/* ---- 11. cymbal ---- */
const two = (a, b) => [[a, 1e6], [b, 1e6]];
const amplified = (y, C1, C2, Rb, Rm, op, Rf, rf, Rg, rg) => ({   // the high-passes after the two high bands: an op-amp with gain in the follower's place
  parts: [c(C1, 82, y, 0.001e-6, 'h', 'Lets only the top through.'), c(C2, 88, y, 0.001e-6, 'h', 'Lets only the top through.'), r(Rb, 93, y + 4, 18e3, 'v', 'Holds the + input at ground, and with the capacitors sets the corner.'), r(Rm, 96, y - 6, 18e3, 'h', 'From the output back to the middle of the two capacitors. As the amplifier has gain, the corner becomes a peak.'), amp(op, 101, y + 1, 'Amplifies its band, and through R in its feedback path to the capacitors makes the corner peak.', up), r(Rf, 101, y + 6, rf, 'h', 'With the next resistor the gain.'), r(Rg, 97, y + 11, rg, 'v', 'With the resistor above the gain.')],
  wires: [`84,${y} 86,${y}`, `85,${y} 85,${y - 6} 94,${y - 6}`, `98,${y - 6} 106,${y - 6} 106,${y + 1}`, `90,${y} 98,${y}`, `93,${y} 93,${y + 2}`, `98,${y + 2} 97,${y + 2} 97,${y + 9}`, `97,${y + 6} 99,${y + 6}`, `103,${y + 6} 106,${y + 6} 106,${y + 1}`, `104,${y + 1} 110,${y + 1}`], supplies: [gnd(93, y + 6), gnd(97, y + 13)],
});
export const cymbal = all(
  chopped(62, 10, 'vD5', 'vQ16', ['vR95', 100], ['vC36', 0.0015e-6], ['vC47', 0.0015e-6], two('vR97', 'vR96'), ['vC42', 0.022e-6], 'HIGH'), chopped(62, 44, 'vD11', 'vQ17', ['vR98', 100], ['vC43', 0.0015e-6], ['vC50', 0.0015e-6], two('vR99', 'vR100'), ['vC44', 0.022e-6], 'HIGH'), chopped(78, 82, 'vD12', 'vQ18', ['vR101', 100], null, null, two('vR103', 'vR102'), ['vC46', 0.022e-6], 'LOW'),
  highpass(82, 82, ['vC48', 'vC59', 0.0015e-6], ['vR124', 22e3], ['vR127', 82e3], 'vQ25', 'vR126'),
  amplified(10, 'vC53', 'vC54', 'vR109', 'vR108', 'vIC5a', 'vR110', 39e3, 'vR111', 22e3), amplified(44, 'vC51', 'vC52', 'vR113', 'vR107', 'vIC5b', 'vR114', 39e3, 'vR115', 39e3), {
    parts: [
      r('vR83', 3, 3, 22e3, 'v', 'Empties the line after the pulse.'), r('vR84', 8, 0, 10e3, 'h', 'Into Q19.'), q('vQ19', 14, 0, 'An emitter follower that fills three envelopes at once.'), r('vR85', 15, -5, 100, 'v', 'Limits the charging current.'), c('vC35', 21, -5, 47e-6, 'v', 'The charge for the envelopes.'), r('vR86', 15, -11, 100, 'v', 'Keeps the surge off the supply.'),
      d('vD6', 20, 10, 'h', 'Keeps this envelope when the pulse ends.'), c('vC38', 26, 13, 1e-6, 'v', 'The first envelope: the stick.'), r('vR87', 31, 13, 22e3, 'v', 'Into C37: the envelope falls quickly and then slowly.'), c('vC37', 31, 19, 2.2e-6, 'v', 'Slows the end of the envelope.'), r('vR94', 38, 10, 39e3, 'h', 'What the chopper pulls against.'), c('vC49', 71, 10, 0.0033e-6, 'h', 'With R106 a first high-pass.'), r('vR106', 76, 13, 6.8e3, 'v', 'With C49 a first high-pass.'),
      d('vD7', 20, 44, 'h', 'Keeps this envelope when the pulse ends.'), c('vC40', 26, 47, 1e-6, 'v', 'The second envelope.'), r('vR88', 31, 44, 33e3, 'h', 'Smooths the envelope’s start.'), c('vC39', 36, 47, 0.47e-6, 'v', 'Smooths the envelope’s start.'), r('vR90', 41, 44, 33e3, 'h', 'What the chopper pulls against.'), r('vR91', 48, 39, 33e3, 'v', 'Adds a quarter of the long envelope, so this band stays on under the ring.'),
      d('vD8', 20, 78, 'h', 'Keeps this envelope when the pulse ends.'), c('vC41', 26, 81, 1e-6, 'v', 'The long envelope.'), r('vR93', 32, 82, 470e3, 'v', 'The fastest DECAY can be.'), dial('vVR2', 32, 88, 2e6, 'B', 'CYMBAL DECAY', 'v', 'DECAY: how fast C41 empties. It sets the long envelope, and through R91 a little of the second band.', { label: 'DECAY' }), q('vQ20', 38, 78, 'Repeats the long envelope, so what follows doesn’t empty it.'), r('vR92', 39, 86, 33e3, 'v', 'With R89 a divider for the second band.'), r('vR89', 39, 93, 10e3, 'v', 'With R92 a divider for the second band.'),
      r('vR105', 47, 82, 33e3, 'h', 'With C45 it makes the ring swell in.'), c('vC45', 52, 86, 2.2e-6, 'v', 'With R105 it makes the ring swell in.'), r('vR104', 58, 82, 22e3, 'h', 'What the chopper pulls against.'),
      c('vC55', 112, 11, 0.01e-6, 'h', 'Holds back what is steady.'), r('vR112', 119, 11, 22e3, 'h', 'To TONE.'), c('vC56', 112, 45, 0.01e-6, 'h', 'Holds back what is steady.'), r('vR120', 119, 45, 10e3, 'h', 'To TONE.'), c('vC58', 106, 85, 0.01e-6, 'h', 'Holds back what is steady.'), r('vR123', 113, 85, 100e3, 'h', 'With C57 a low-pass.'), c('vC57', 118, 88, 0.0033e-6, 'v', 'With R123 a low-pass.'), r('vR121', 123, 85, 10e3, 'h', 'To TONE.'),
      pot('vVR4', 134, 26, 20e3, 'B', 'CYMBAL TONE', 'TONE: shorts the first band at one end and the other two at the other.', { down: true, label: 'TONE' }), r('vR125', 134, 36, 2.2e3, 'v', 'Keeps TONE from shorting the two lower bands entirely.'), r('vR119', 143, 11, 22e3, 'h', 'The first band’s share.'), r('vR129', 143, 45, 15e3, 'h', 'The share of the two lower bands.'), c('vC90', 154, 11, 0.01e-6, 'h', 'Holds back what is steady.'),
    ],
    wires: ['0,0 6,0', '3,0 3,1', '10,0 12,0', '15,-3 15,-2', '15,-9 15,-7', '15,-8 21,-8 21,-7', '15,2 15,78 18,78', '15,10 18,10', '15,44 18,44', '22,10 36,10', '26,10 26,11', '31,10 31,11', '31,15 31,17', '40,10 57,10', '62,10 69,10', '73,10 80,10', '76,10 76,11', '22,44 29,44', '26,44 26,45', '33,44 39,44', '36,44 36,45', '43,44 57,44', '48,41 48,44', '48,37 48,36', '62,44 80,44', '22,78 36,78', '26,78 26,79', '32,78 32,80', '32,84 32,86', '39,76 39,75', '39,80 39,84', '39,82 45,82', '39,88 39,91', '39,90 42,90', '49,82 56,82', '52,82 52,84', '60,82 82,82',
      '114,11 117,11', '121,11 141,11', '134,11 134,24', '134,28 134,34', '134,38 134,45', '134,45 134,85 125,85', '114,45 117,45', '121,45 141,45', '136,26 138,26', '102,85 104,85', '108,85 111,85', '115,85 121,85', '118,85 118,86', '145,11 152,11', '145,45 149,45 149,11', '156,11 162,11'],
    supplies: [gnd(3, 5), gnd(21, -3), at('+15', 15, -13), gnd(26, 15), gnd(31, 21), gnd(76, 15), gnd(26, 49), gnd(36, 49), gnd(26, 83), gnd(32, 90), at('+15', 39, 75), gnd(39, 95), gnd(52, 88), gnd(138, 26), gnd(118, 90)], tags: [tag('T', 0, 0, 'l', { text: 'PULSE' }), tag('SLOW', 42, 90), tag('SLOW', 48, 36, 'u')],
  },
  level(162, 11, 'vIC6b', ['vR128', 'vC77', 'vVR6', 'vC78', 'vR118', 'vR166'], 'CYMBAL LEVEL', 'CY OUT', 220e-12, true));

/* ---- 12. hi-hats ---- */
export const hats = all(
  chopped(84, 8, 'vD13', 'vQ27', ['vR145', 100], ['vC65', 0.0015e-6], ['vC64', 0.0015e-6], two('vR149', 'vR148'), ['vC67', 0.022e-6], 'HIGH'), chopped(84, 58, 'vD14', 'vQ30', ['vR152', 100], ['vC70', 0.0015e-6], ['vC69', 0.0015e-6], two('vR150', 'vR151'), ['vC71', 0.022e-6], 'HIGH'),
  highpass(88, 8, ['vC66', 'vC68', 0.0015e-6], ['vR147', 2.7e3], ['vR146', 68e3], 'vQ26', 'vR156'), highpass(88, 58, ['vC72', 'vC73', 0.001e-6], ['vR153', 2.7e3], ['vR155', 68e3], 'vQ31', 'vR154'), {
    parts: [
      r('vR135', 6, 0, 10e3, 'h', 'Into Q24.'), q('vQ24', 12, 0, 'Fills the open hi-hat’s envelope during the pulse.'), r('vR137', 13, -5, 470, 'v', 'Limits the charging current.'), c('vC61', 22, -5, 47e-6, 'v', 'The charge for both envelopes.'), r('vR136', 13, -11, 100, 'v', 'Keeps the surge off the supply.'),
      c('vC62', 20, 8, 0.47e-6, 'v', 'The open hi-hat’s envelope.'), r('vR139', 26, 8, 1e6, 'v', 'Empties C62 slowly: the ring.'), r('vR134', 36, 9, 100e3, 'v', 'Empties C62 ten times as fast when Q22 or Q23 conducts: the end.'),
      q('vQ22', 35, 32, 'Ends the open hi-hat when its time is over.'), q('vQ23', 42, 20, 'Ends the open hi-hat when the closed one is struck.', mx), r('vR173', 49, 20, 330e3, 'h', 'From the closed hi-hat’s envelope.'),
      r('vR131', 6, 36, 22e3, 'h', 'Into Q21.'), r('vR130', 10, 39, 10e3, 'v', 'Keeps Q21 off between pulses.'), q('vQ21', 14, 36, 'Empties C60 during the pulse: the clock starts.'), r('vR132', 15, 27, 100e3, 'v', 'The least DECAY can be.'), dial('vVR3', 15, 21, 2e6, 'B', 'OPEN DECAY', 'v', 'DECAY: how fast C60 fills. It sets when the open hi-hat stops, not how fast it fades.', { label: 'DECAY' }), c('vC60', 21, 36, 10e-6, 'v', 'The clock: at 0.6 V it turns Q22 on.'), r('vR133', 28, 32, 10e3, 'h', 'Into Q22.'),
      r('vR140', 47, 4, 33e3, 'h', 'Into Q29.'), q('vQ29', 55, 4, 'Repeats the envelope, so the chopper doesn’t empty it.'), r('vR143', 56, 12, 33e3, 'v', 'The follower’s load.'), r('vR144', 65, 8, 33e3, 'h', 'What the chopper pulls against.'), c('vC80', 114, 11, 470e-12, 'h', 'Holds back what is steady, and more.'), r('vR160', 121, 11, 39e3, 'h', 'Into the amplifier.'),
      r('vR13', 3, 61, 22e3, 'v', 'Empties the line after the pulse.'), r('vR141', 9, 58, 33e3, 'h', 'Into Q28.'), q('vQ28', 16, 58, 'Fills the closed hi-hat’s envelope during the pulse.'), r('vR138', 17, 52, 470, 'v', 'Limits the charging current.'), c('vC63', 22, 65, 0.47e-6, 'v', 'The closed hi-hat’s envelope. It has no follower: the chopper empties it, so it is short.'), r('vR142', 38, 62, 33e3, 'h', 'What the chopper pulls against.'), c('vC74', 114, 61, 470e-12, 'h', 'Holds back what is steady, and more.'), r('vR162', 121, 61, 33e3, 'h', 'Into the amplifier.'),
    ],
    wires: ['0,0 4,0', '8,0 10,0', '13,-3 13,-2', '13,-9 13,-7', '13,-8 25,-8', '22,-8 22,-7', '13,2 13,4 45,4', '20,4 20,6', '26,4 26,6', '36,4 36,7', '36,11 36,30', '36,15 41,15 41,18', '44,20 47,20', '51,20 53,20', '2,0 2,36 4,36', '8,36 12,36', '10,36 10,37', '15,23 15,25', '15,29 15,34', '15,32 26,32', '21,32 21,34', '30,32 33,32', '49,4 53,4', '56,2 56,1', '56,6 56,10', '56,8 63,8', '67,8 79,8', '84,8 88,8', '108,11 112,11', '116,11 119,11', '123,11 131,11',
      '0,58 7,58', '3,58 3,59', '11,58 14,58', '17,54 17,56', '17,50 17,49', '17,60 17,62 36,62', '22,62 22,63', '28,62 28,59', '40,62 44,62 44,58 79,58', '84,58 88,58', '108,61 112,61', '116,61 119,61', '123,61 131,61'],
    supplies: [at('+15', 13, -13), gnd(22, -3), gnd(20, 10), gnd(26, 10), gnd(41, 22), gnd(10, 41), gnd(15, 38), at('+15', 15, 19), gnd(21, 38), gnd(36, 34), at('+15', 56, 1), gnd(56, 14), gnd(3, 63), gnd(22, 67)], tags: [tag('OPEN', 0, 0, 'l'), tag('CLOSED', 0, 58, 'l'), tag('CHARGE', 25, -8), tag('CHARGE', 17, 49, 'u'), tag('CHOKE', 53, 20), tag('CHOKE', 28, 59, 'u')],
  },
  level(131, 11, 'vIC7a', ['vR159', 'vC79', 'vVR7', 'vC81', 'vR158', 'vR169'], 'OPEN LEVEL', 'OH OUT', 220e-12, true), level(131, 61, 'vIC7b', ['vR161', 'vC82', 'vVR8', 'vC83', 'vR157', 'vR172'], 'CLOSED LEVEL', 'CH OUT', 220e-12, true));

/* ---- 13. mixer ---- */
const inputs = [['BD OUT', 'jR5', 22e3], ['SD OUT', 'jR4', 33e3], ['LT OUT', 'jR2', 33e3], ['MT OUT', 'jR1', 33e3], ['HT OUT', 'jR3', 33e3], ['RS OUT', 'jR6', 33e3], ['CP OUT', 'jR7', 33e3], ['OH OUT', 'jR10', 56e3], ['CH OUT', 'jR11', 47e3], ['CB OUT', 'jR8', 47e3], ['CY OUT', 'jR9', 47e3]];
export const mixer = all(...inputs.map(([t, id, v], i) => ({
  parts: [r(id, 6, 4 * i, v, 'h', 'This voice’s share in the mix. It hangs on a switch in the voice’s own socket: a plug there takes the voice out of the mix.')], wires: [`2,${4 * i} 4,${4 * i}`, i < 10 ? `8,${4 * i} 11,${4 * i} 11,${4 * i + 4}` : `8,${4 * i} 11,${4 * i}`], tags: [tag(t, 2, 4 * i, 'l', { text: t.slice(0, 2) })],
})), {
  parts: [c('vC17', 16, 20, 1e-6, 'h', 'Holds back what is steady.'), { ...amp('vIC4a', 25, 21, 'Adds up the eleven currents.') }, r('vR75', 25, 15, 33e3, 'h', 'The gain: one for a voice of 33 kΩ.'), c('vC18', 25, 11, 220e-12, 'h', 'Against oscillation.'), c('vC19', 34, 21, 1e-6, 'h', 'Holds back what is steady.'), pot('vVR1', 40, 23, 50e3, 'A', 'MASTER VOLUME', 'MASTER VOLUME.'), c('vC23', 47, 23, 1e-6, 'h', 'Holds back what is steady.'), r('vR77', 54, 23, 22e3, 'h', 'With R76 the gain.'),
    amp('vIC4b', 62, 24, 'Amplifies the mix 1.4 times.'), r('vR76', 62, 18, 33e3, 'h', 'With R77 the gain.'), c('vC22', 62, 14, 220e-12, 'h', 'Against oscillation.'), c('vC21', 59, 9, 33e-6, 'h', 'Keeps steady voltage off R74.'), r('vR74', 65, 9, 330e3, 'h', 'Takes a little off the gain. When the power comes and goes a transistor, left out here, shorts it: then the mixer is silent.'), c('jC1', 73, 24, 10e-6, 'h', 'Holds back what is steady.'), r('jR14', 80, 24, 1e3, 'h', 'The HIGH socket’s impedance.'), r('jR13', 76, 28, 27e3, 'v', 'With R12 a divider: the LOW socket has a tenth.'), r('jR12', 76, 35, 3.3e3, 'v', 'With R13 a divider.')],
  wires: ['11,20 14,20', '18,20 22,20', '20,20 20,11 23,11', '20,15 23,15', '27,15 30,15', '27,11 30,11 30,21', '28,21 32,21', '22,22 22,24', '36,21 40,21', '42,23 45,23', '49,23 52,23', '56,23 59,23', '57,23 57,9', '57,14 60,14', '61,9 63,9', '57,18 60,18', '64,18 67,18', '64,14 67,14', '67,9 67,24', '65,24 71,24', '59,25 59,27', '75,24 78,24', '76,24 76,26', '76,30 76,33', '76,31 79,31', '82,24 84,24'],
  supplies: [gnd(22, 24), gnd(40, 25), gnd(59, 27), gnd(76, 37)], tags: [tag('MASTER HIGH', 84, 24), tag('MASTER LOW', 79, 31)],
});
