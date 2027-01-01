// The TB-303's sound circuits, redrawn from page 5 of Roland's service notes of 19 February 1982 (first edition), with the numbers printed there.
// `says` is what the page tells about a part; `note` is where ours differs from the print, or how a value was decided.
import { sheet } from '../engine/sheet.js';

const r = (id, x, y, v, turn, says, more) => ({ id, t: 'R', x, y, v, turn, says, ...more });
const c = (id, x, y, v, turn, says, more) => ({ id, t: 'C', x, y, v, turn, says, ...more });
const d = (id, x, y, turn, says, more) => ({ id, t: 'D', x, y, turn, says, ...more });
const q = (id, x, y, says, more) => ({ id, t: 'Q', x, y, says, ...more });
const pot = (id, x, y, v, taper, knob, says, more) => ({ id, t: 'P', x, y, v, taper, knob, at: 0.5, says, ...more });
const up = (net, x, y) => ({ net, x, y }), gnd = (x, y) => ({ net: 'gnd', x, y }), tag = (name, x, y, side = 'r', more) => ({ tag: name, x, y, side, ...more });
const pnp = { pnp: true }, mx = { mx: true };

/* ---- 1. pitch: from six bits to a voltage, and the slide ---- */
const ladder = 'One of seventeen resistors of 200 kΩ, matched to 0.1 %, that weigh the bits: each step down the ladder counts half as much.';
const bits = [['R90', 'R88', 'R89'], ['R87', 'R85', 'R86'], ['R79', 'R83', 'R84'], ['R80', 'R76', 'R77'], ['R81', 'R74', 'R75'], ['R82']];
export const pitch = sheet({
  parts: [
    ...bits.flatMap(([a, b, e], i) => [r(a, 6, 4 + 4 * i, 200e3, 'h', ladder), ...(b ? [r(b, 11, 6 + 4 * i, 200e3, 'v', ladder), r(e, 16, 6 + 4 * i, 200e3, 'v', ladder)] : [])]),
    r('R78', 11, 26, 200e3, 'v', 'Ends the ladder at the 5.333 V supply instead of at ground, which adds one semitone to every note.'),
    { id: 'IC11b', t: 'A', x: 33, y: 3, says: 'Repeats the voltage without loading the resistors. It feeds the oscillator and the CV OUT socket.' },
    r('R107', 33, -1, 2.2e3, 'h', 'Feedback of the follower.'),
    { id: 'IC12a', name: 'IC12 (pins 8, 9)', t: 'S', x: 26, y: 8, says: 'Closed only during a slide. It hangs C35 on the converter, whose own 100 kΩ then has to charge it: the glide.' },
    { id: 'IC12b', name: 'IC12 (pins 10, 11)', t: 'S', x: 34, y: 8, says: 'Closed when nothing slides. It keeps C35 at the pitch being played, so a slide always starts from the note before.' },
    c('C35', 30, 10, 0.22e-6, 'v', 'The slide. With the converter’s 100 kΩ it has a time constant of 22 ms, whatever the interval. Make it bigger and slides get lazier.'),
    q('Q30', 25, 14, 'Turns Q29’s signal upside down, so that one switch opens as the other closes.', mx),
    r('R93', 20, 9, 100e3, 'v', 'Pulls the slide switch on when Q30 lets go.'),
    r('R91', 31, 14, 1e6, 'h', 'Base resistor of Q30.'),
    q('Q29', 33, 20, 'Switched by the slide line from the processor’s latch.'),
    r('R92', 38, 12, 100e3, 'v', 'Pulls the other switch on when Q29 lets go.'),
    r('R59', 27, 20, 100e3, 'h', 'Base resistor of Q29.'),
  ],
  wires: ['8,4 28,4 28,4 30,4', ...[8, 12, 16, 20, 24].map(y => `8,${y} 16,${y}`), '24,4 24,8', '30,2 30,-1 31,-1', '35,-1 36,-1 36,3', '36,3 42,3', '36,3 36,8', '28,8 32,8',
    '26,10 24,10 24,12', '20,11 24,11', '27,14 29,14', '33,14 34,14', '34,10 34,18', '34,14 38,14', '29,20 31,20'],
  supplies: [up('+5.3', 11, 28), gnd(30, 12), gnd(24, 16), gnd(34, 22), up('+12', 20, 7), up('+12', 38, 10)],
  tags: [...bits.map((_, i) => tag(`bit${5 - i}`, 4, 4 + 4 * i, 'l', { text: i ? (i === 5 ? 'bit 1 (semitone)' : `bit ${6 - i}`) : 'bit 6' })), tag('CV', 42, 3, 'r', { text: 'CV to the oscillator' }), tag('SLIDE', 25, 20, 'l', { text: 'slide' })],
});

/* ---- 2. the oscillator and the transistor that makes a square of its saw ---- */
export const oscillator = sheet({
  parts: [
    r('TM5', 15, 4, 4.7e3, 'v', 'Trimmer: exactly one octave for each volt.', { at: 0.735, trim: true }),
    r('R106', 15, 8, 27e3, 'v', 'With R100 it divides the pitch voltage by about 50: a volt for an octave becomes the 18 mV that double a transistor’s current.'),
    r('R100', 15, 12, 560, 'v', 'A posistor: its resistance rises with temperature, and makes up for the 18 mV rising too.'),
    q('Q26a', 3, 10, 'Half of a matched pair in one case. It carries a fixed current, and so sets the voltage at the emitters for the other half.'),
    q('Q26b', 9, 10, 'The other half. Its current doubles for each 18 mV at its base: this turns volts into hertz.', mx),
    r('R103', 4, 4, 220e3, 'v', 'About half of the fixed current.'),
    r('R102', 0, 7, 100e3, 'h', 'The other half of the fixed current, set by the trimmer.'),
    { ...pot('TM4', -4, 7, 47e3, 'B', null, 'Trimmer: 110 Hz for the key A.', { at: 0.476, trim: true }), note: 'Its value is torn on the scan. It is 47 kΩ by elimination: of the trimmers in the parts list, only that fits what can be read.' },
    { id: 'IC11a', t: 'A', x: 3, y: 18, says: 'Pulls the emitters down until Q26a carries exactly the fixed current.' },
    c('C34', 9, 16, 1e-9, 'v', 'Keeps the amplifier from ringing.'),
    r('R104', 12, 16, 2.2e3, 'v', 'Limits what the amplifier can draw.'),
    c('C33', 28, 6, 0.01e-6, 'v', 'The heart of the oscillator. Q26b empties it at a steady rate; at the bottom it is filled again in microseconds. Smaller: higher.'),
    q('Q25', 29, -4, 'Conducts when C33 has fallen 0.6 V below its base, and starts the reset.', { ...mx, cj: 8e-12 }),
    q('Q27', 34, -10, 'Switched on by Q25, it lifts Q25’s base, which switches it on harder: the reset takes itself over until C33 is full.', { ...pnp, cj: 8e-12, store: 1e-10, leak: 3e8, note: 'What leaks through it between resets (we took 20 nA) and the charge it stores (100 pF) aren’t in the service notes. The reset needs both; the pitch moves by less than 0.4 % with them.' }),
    d('D25', 35, -6, 'v', 'In the way of the reset’s current.'),
    q('Q24', 34, 0, 'Works as a diode. With R101 it holds Q25’s base about 0.6 V above the 5.333 V supply, so the reset begins when C33 is down to about 5.3 V.', { cj: 8e-12 }),
    r('R101', 35, 4, 10e3, 'v', 'Q24’s load. With it, it sets where the reset begins.'),
    { id: 'Q28', t: 'J', x: 34, y: 4 + 5, idss: 1.0e-3, vp: -1.3, says: 'A field-effect transistor that repeats the saw. It takes no current from C33, which would put low notes out of tune.', note: 'Its curve isn’t in the service notes; 1.0 mA and −1.3 V are middling values for a 2SK30A-O.' },
    r('R105', 35, 13, 10e3, 'v', 'Load of the follower.'),
    r('R35', 43, 10, 100e3, 'h', 'Biases Q8 from the saw itself.'),
    c('C10', 42, 14, 0.01e-6, 'h', 'Passes the saw’s jump and leaks away between jumps, so the square’s edges and top are never quite straight.'),
    r('R34', 46, 14, 10e3, 'h', 'In series with C10.'),
    q('Q8', 51, 12, 'Overdriven by the saw: fully on for the lower part of its fall, off for the rest. One transistor is the whole square-wave circuit.', pnp),
    r('R45', 52, 6, 22e3, 'v', 'Supplies Q8.'),
    c('C11', 56, 11, 1e-6, 'v', 'Holds Q8’s emitter at the middle of the saw. Without it there would be hardly any gain.'),
    r('R36', 52, 17, 10e3, 'v', 'Q8’s load. The square stands on this one.'),
    r('R118', 19, 10, 100e3, 'h', 'Lets TUNING push the pitch a little.'),
    pot('VR2', 23, 10, 50e3, 'B', 'TUNING', 'TUNING.', { mx: true, note: 'The print has only a short bar at its upper end. We took 5.333 V: see “Where the sources disagree”.' }),
  ],
  wires: ['15,2 18,2', '4,6 4,8', '2,7 4,7', '4,7 6,7 6,14', '9,14 -2,14 -2,17 0,17', '9,18 6,18', '9,18 12,18', '4,12 12,12 12,14', '11,10 17,10', '8,8 8,0 28,0 28,4', '28,-2 28,0', '28,2 30,2 30,9 32,9',
    '28,-6 28,-10 32,-10', '35,-4 31,-4', '35,-4 35,-2', '32,0 32,-4', '35,11 40,11', '40,11 40,10 41,10', '40,11 40,14', '45,10 48,10 48,14', '48,12 49,12', '52,8 52,10', '52,9 56,9', '52,14 52,15', '52,15 58,15', '40,14 40,18 42,18'],
  supplies: [up('+5.3', 15, 14), up('+5.3', 1, 10), up('+12', 4, 2), up('+12', -4, 5), up('+5.3', -4, 9), up('+5.3', 0, 19), up('+12', 35, -12), up('+5.3', 35, 6), up('+12', 35, 7), gnd(28, 8), gnd(35, 15), up('+12', 52, 4), gnd(56, 13), up('+5.3', 52, 19), up('+5.3', 23, 8), gnd(23, 12)],
  tags: [tag('CV', 18, 2, 'r', { text: 'CV' }), tag('SAW', 42, 18, 'r', { text: 'saw' }), tag('SQUARE', 58, 15, 'r', { text: 'square' })],
});

/* ---- 3. the filter ---- */
const rung = 'A transistor with its base tied to its collector, so it is a diode. Its resistance falls as the ladder’s current rises.';
const across = 'Between the two sides. With the diodes’ resistance it takes off some treble, and each rung takes off more.';
export const filter = sheet({
  parts: [
    r('R62', -2, 30, 220e3, 'h', 'With R70 it cuts the oscillator’s 6 V down to a hundredth. More would overdrive the ladder: try 47 kΩ.'),
    c('C17', 3, 30, 1e-6, 'h', 'Holds back what is steady.'),
    r('R70', 6, 33, 2.2e3, 'v', 'The lower half of the input divider.'),
    q('Q12a', 9, 30, 'One of the pair at the foot of the ladder. The sound enters here and shares the current out between the two sides.'),
    q('Q12b', 19, 30, 'The other of the pair. The filter’s own output comes back here, as resonance.', mx),
    r('R69', 14, 34, 2.2e3, 'v', 'On the way to Q11, which draws the ladder’s current.'),
    c('C18', 14, 27, 0.018e-6, 'h', 'The lowest rung, with about half the others’ value. Stinchcombe calculates that this shifts the filter’s pitch and hardly changes its shape.'),
    q('Q13', 11, 24, rung, mx), q('Q15', 17, 24, rung), c('C19', 14, 20, 0.033e-6, 'h', across),
    q('Q14', 11, 17, rung, mx), q('Q17', 17, 17, rung), c('C24', 14, 13, 0.033e-6, 'h', across),
    q('Q16', 11, 10, rung, mx), q('Q23', 17, 10, rung), c('C26', 14, 6, 0.033e-6, 'h', across),
    q('Q22a', 11, 3, 'The top of the ladder: the last pair of “diodes”, held at a fixed voltage.', mx), q('Q22b', 17, 3, 'The top of the ladder: the last pair of “diodes”, held at a fixed voltage.'),
    r('R115', 4, -5, 10e3, 'v', 'Bias of the top pair.'), c('C30', 4, -1, 10e-6, 'v', 'Keeps that bias still.'),
    c('C27', 21, 6, 0.1e-6, 'h', 'From the ladder to the amplifier. With C25 it thins the bass, and the resonance at low cutoffs.'), c('C25', 35, 2, 0.1e-6, 'v', 'From the ladder to the amplifier, the other side. With C27 it thins the bass, and the resonance at low cutoffs.'),
    r('R113', 23, 9, 100e3, 'v', 'Bias of Q21, and a load on the ladder.'), r('R114', 35, 7, 100e3, 'v', 'Bias of Q21, and a load on the ladder.'),
    q('Q21a', 25, 4, 'Amplifies the few millivolts between the ladder’s two sides, about a hundred times.'), q('Q21b', 31, 4, 'The other half of the amplifier. The output is taken here.', mx),
    r('R111', 26, -4, 22e3, 'v', 'Q21’s load, other side.', { note: 'Printed as 2.2 kΩ, like R110.' }),
    r('R110', 30, -4, 22e3, 'v', 'Q21’s load: it sets how much the filter amplifies, and so how close it can come to ringing by itself. Try 24 kΩ with RESONANCE full up.', { note: 'Printed as 2.2 kΩ. With that there would be next to no resonance: see “Where the sources disagree”.' }),
    q('Q20', 27, 16, 'A steady current for the pair.'), r('R108', 28, 20, 2.2e3, 'v', 'Sets that current, 0.5 mA.'),
    r('R116', 39, 12, 10e3, 'h', 'Bias, from the 5.333 V supply.'), c('C29', 35, 14, 1e-6, 'v', 'Keeps the bias still.'), r('R112', 23, 14, 10e3, 'v', 'Bias of Q20.'), r('R109', 23, 18, 10e3, 'v', 'Bias of Q20.'),
    q('Q19', 41, -1, 'A follower, so that what comes next doesn’t load the amplifier.'), r('R96', 42, 4, 10e3, 'v', 'Load of the follower.'),
    r('R95', 45, -9, 100, 'h', 'Keeps the supply clean for the filter.'), c('C28', 38, -7, 47e-6, 'v', 'Keeps the supply clean for the filter.'),
    c('C14', 46, 1, 1e-6, 'h', 'Holds back what is steady.'),
    pot('VR4a', 48, 5, 50e3, 'B', 'RESONANCE', 'RESONANCE, first half of a double knob: how much of the output goes back to the foot of the ladder. The other half is in the accent circuit.'),
    c('C15', 47, 16, 1e-6, 'h', 'In the way back. Holds back what is steady, and a little of the lowest sounds.'), r('R67', 44, 20, 2.2e3, 'v', 'In the way back.'),
    q('Q18', 41, 24, 'A follower in the way back.', mx), r('R99', 47, 24, 100e3, 'h', 'Bias of Q18.'), r('R66', 53, 22, 100e3, 'v', 'Bias of Q18.'), c('C22', 53, 26, 1e-6, 'v', 'Keeps that bias still.'),
    r('R94', 40, 29, 10e3, 'v', 'Load of the follower.'), c('C23', 36, 26, 1e-6, 'h', 'In the way back.'),
    r('R97', 31, 26, 10e3, 'h', 'With R98 it sets how much comes back at most.'), r('R98', 24, 33, 2.2e3, 'v', 'With R97 it sets how much comes back at most.'),
    r('R68', 1, 40, 2.2e3, 'h', 'Bias of the input pair, from the 5.333 V supply.'), c('C16', 10, 42, 10e-6, 'v', 'Keeps that bias still.'),
  ],
  wires: ['0,30 1,30', '5,30 7,30', '6,30 6,31', '6,35 6,40', '3,40 24,40 24,35', '10,32 18,32', '10,28 10,26', '18,28 18,26', '10,27 12,27', '16,27 18,27',
    '13,24 13,22 10,22', '15,24 15,22 18,22', '10,22 10,19', '18,22 18,19', '10,20 12,20', '16,20 18,20',
    '13,17 13,15 10,15', '15,17 15,15 18,15', '10,15 10,12', '18,15 18,12', '10,13 12,13', '16,13 18,13',
    '13,10 13,8 10,8', '15,10 15,8 18,8', '10,8 10,5', '18,8 18,5', '10,6 12,6', '16,6 18,6', '18,6 19,6',
    '13,3 15,3', '14,3 14,-3 4,-3', '4,-7 4,-9 43,-9', '10,1 10,-9', '18,1 18,-9', '10,7 7,7 7,-7 35,-7 35,0',
    '23,4 23,7', '35,4 33,4', '35,4 35,5', '26,2 26,-2', '30,2 30,-2', '26,-6 26,-9', '30,-6 30,-9', '26,6 30,6', '28,6 28,14', '23,11 23,12', '23,12 37,12', '35,9 35,12', '23,16 25,16',
    '30,-1 39,-1', '42,-3 42,-9', '42,1 42,2', '42,1 44,1', '48,1 52,1', '48,1 48,3', '50,5 52,5', '50,5 50,16 49,16', '45,16 44,16 44,18', '44,22 44,24', '43,24 45,24', '49,24 53,24',
    '40,26 40,27', '38,26 40,26', '33,26 34,26', '29,26 24,26', '24,26 24,31', '24,30 21,30'],
  supplies: [gnd(4, 1), gnd(28, 22), up('+5.3', 41, 12), gnd(35, 16), gnd(23, 20), gnd(42, 6), up('+12', 47, -9), gnd(38, -5), gnd(48, 7), up('+12', 40, 22), up('+5.3', 53, 20), gnd(53, 28), gnd(40, 31), up('+5.3', -1, 40), gnd(10, 44)],
  tags: [tag('WAVE', -4, 30, 'l', { text: 'saw or square' }), tag('TAIL', 14, 36, 'd', { text: 'ladder’s current' }), tag('OUT', 52, 1, 'r', { text: 'to the VCA' }), tag('RES', 52, 5, 'r', { text: 'to the VCA' })],
});

/* ---- 4. gate, envelope, accent, and what sets the cutoff ---- */
export const control = sheet({
  parts: [
    r('R146', 3, 20, 22e3, 'h', 'Base resistor.'), r('R144', 5, 23, 10e3, 'v', 'Keeps Q37 off when the line is low.'), q('Q37', 8, 20, 'Turns the processor’s 5 V gate into one of 12 V.'),
    r('R143', 9, 10, 10e3, 'v', 'With C72 it holds the gate back a few milliseconds.'), r('R142', 9, 4, 10e3, 'v', 'Turns Q36 off again.'),
    c('C72', 6, 4, 10e-6, 'v', 'Charges before Q36 can switch, so the volume opens some milliseconds after the envelopes have started.'),
    r('R147', 14, 3, 22, 'v', 'Limits the current into the GATE socket.'), q('Q36', 13, 7, 'The gate.', pnp), r('R145', 14, 12, 10e3, 'v', 'Load of the gate.'),
    c('C54', 13, 17, 0.047e-6, 'h', 'Passes only the gate’s edge: a short trigger at the start of each note.'), r('R148', 18, 17, 10e3, 'h', 'With C54, the length of the trigger.'), r('R149', 21, 14, 10e3, 'v', 'Turns Q38 off again.'),
    q('Q38', 23, 17, 'The trigger.', pnp), r('R150', 24, 11, 22, 'v', 'With C55, a small store for the trigger’s current.'), c('C55', 28, 15, 47e-6, 'v', 'Fills C62 at each trigger without pulling the supply down.'), r('R151', 24, 23, 22e3, 'v', 'Load of the trigger.'),
    d('D37', 30, 20, 'h', 'Lets the trigger fill C62 and stops it running back.'), r('R152', 34, 20, 100, 'h', 'How fast C62 fills.'),
    c('C62', 37, 22, 1.2e-6, 'v', 'The filter’s envelope: filled by the trigger, emptied through R138 and DECAY. Larger: longer.', { note: 'Printed as 1 µF. With that the shortest decay takes 168 ms to a tenth, where the same service notes ask for 200, and on a recorded unit it is longer still. 1.2 µF gives 200.' }),
    r('R138', 37, 17, 68e3, 'v', 'The shortest decay, and the only one an accented note gets.'),
    r('VR6', 37, 12, 1e6, 'v', 'DECAY.', { at: 0.4, taper: 'A', knob: 'DECAY' }),
    { id: 'IC12c', name: 'IC12 (pins 3, 4)', t: 'S', x: 33, y: 12, turn: 'v', says: 'Accent, first effect: shorts DECAY out, so the envelope gets its shortest decay whatever the knob says.' },
    d('D28', 42, 10, 'h', 'Three diodes and R117 end the decay a little above ground.'), d('D27', 46, 10, 'h', 'Three diodes and R117 end the decay a little above ground.'), d('D26', 50, 12, 'v', 'Three diodes and R117 end the decay a little above ground.'), r('R117', 50, 7, 22e3, 'v', 'Keeps D26 conducting.'),
    q('Q41', 42, 20, 'Followers: C62 is read without being emptied.'), q('Q40', 47, 22, 'Followers: C62 is read without being emptied.'),
    { id: 'Q39', t: 'J', x: 47, y: 28, idss: 2e-3, vp: -1.6, says: 'A field-effect transistor as a steady load.', note: 'Its curve isn’t in the service notes; 2.0 mA and −1.6 V are middling values for a 2SK30A-Y.' },
    pot('VR5', 58, 16, 50e3, 'A', 'ENV MOD', 'ENV MOD: between the envelope and the reference. It ends on R61, not on the reference itself, so a sixth of the envelope always gets through.'), r('R61', 58, 21, 10e3, 'v', 'Why ENV MOD never turns the envelope quite off.'),
    r('R63', 64, 16, 220e3, 'h', 'The envelope’s share at the filter.'),
    { id: 'IC12d', name: 'IC12 (pins 1, 2)', t: 'S', x: 57, y: 30, says: 'Accent: lets the envelope through to the ACCENT knob.' },
    pot('VR7', 62, 32, 50e3, 'B', 'ACCENT', 'ACCENT.'), d('D24', 68, 32, 'h', 'Lets accents charge C13 but not empty it.'), r('R46', 73, 32, 47e3, 'h', 'How fast an accent charges C13.'),
    pot('VR4b', 78, 30, 50e3, 'B', 'RESONANCE', 'RESONANCE, second half. Turned down, the filter gets the accent directly; turned up, it gets what C13 has made of it: later, rounder, and higher with each accent.', { mx: true, note: 'Printed as 50 kΩ, and the parts list has “50kB x 2” for the double knob. Whittle writes 100 kΩ.' }),
    c('C13', 87, 30, 1e-6, 'v', 'Remembers the last accents. It empties so slowly that a run of accents climbs.'), r('R72', 76, 20, 100e3, 'v', 'The accent’s share at the filter.'),
    r('R71', 69, 19, 2.2e3, 'v', 'Both envelopes add up here, as some tens of millivolts.'),
    pot('VR3', 72, 4, 50e3, 'A', 'CUT OFF FREQ', 'CUT OFF FREQ: a current into Q10.'), r('R47', 72, 9, 10e3, 'v', 'The lowest cutoff.'), r('TM3', 77, 4, 470e3, 'h', 'Trimmer: 500 Hz with CUT OFF FREQ in the middle.', { at: 0.2, trim: true }), r('R73', 82, 4, 100e3, 'h', 'Turns the knob’s voltage into a current.'),
    q('Q10', 81, 16, 'The knob’s current sets its voltage; the envelopes are added at its base.', pnp), q('Q11', 87, 14, 'Draws the ladder’s current. It multiplies: 18 mV more from the envelopes doubles the knob’s current, and with it the cutoff.'),
    q('Q9', 93, 27, 'Holds the reference, about 3.3 V.', { pnp: true, mx: true }), r('R65', 98, 25, 10e3, 'v', 'Half of the 5.333 V supply.'), r('R64', 98, 29, 10e3, 'v', 'Half of the 5.333 V supply.'),
  ],
  wires: ['5,20 6,20', '5,20 5,21', '9,18 9,12', '9,6 9,8', '6,2 9,2', '6,6 9,6', '9,7 11,7', '14,9 14,10', '14,9 18,9', '9,17 11,17', '15,17 16,17', '20,17 21,17', '21,16 21,17', '24,13 24,15', '24,13 28,13', '24,19 24,21', '24,20 28,20', '26,20 26,24',
    '36,20 40,20', '37,19 37,20', '37,14 37,15', '33,14 37,14', '33,10 40,10', '48,10 50,10', '50,9 50,10', '43,22 45,22', '43,18 43,16 48,16 48,20', '48,24 48,26', '45,28 45,30 48,30',
    '48,25 53,25 53,14 58,14', '53,25 53,30 55,30', '58,18 58,19', '58,23 58,25', '72,6 72,7', '60,16 62,16', '66,16 79,16', '59,30 62,30', '64,32 66,32', '64,32 64,36', '70,32 71,32', '75,32 78,32', '78,28 87,28', '76,30 76,22', '76,18 76,16', '69,16 69,17', '69,21 69,25',
    '58,25 92,25', '82,18 82,25', '88,16 88,25', '74,4 75,4', '79,4 80,4', '84,4 84,14', '82,14 85,14', '72,11 72,25', '88,12 88,9', '95,27 98,27'],
  supplies: [gnd(5, 25), gnd(9, 22), up('+12', 9, 2), up('+12', 14, 1), gnd(14, 14), up('+12', 21, 12), up('+12', 24, 9), gnd(28, 17), gnd(24, 25), gnd(37, 24), gnd(50, 14), up('+5.3', 50, 5), up('+12', 48, 16), gnd(48, 30), gnd(62, 34), gnd(87, 32), up('+12', 72, 2), gnd(92, 29), up('+5.3', 98, 23), gnd(98, 31)],
  tags: [tag('KEY', 1, 20, 'l', { text: 'gate' }), tag('GATE', 18, 9, 'r', { text: 'gate, 12 V' }), tag('TRIG', 26, 24, 'r', { text: 'trigger' }), tag('ACCENT', 31, 12, 'l', { text: 'accent' }), tag('ACCENT', 57, 32, 'l', { text: 'accent' }), tag('PUSH', 64, 36, 'd', { text: 'accent to the VCA' }), tag('TAIL', 88, 9, 'u', { text: 'ladder’s current' }), tag('ENV', 53, 20, 'l', { text: 'envelope' })],
});

/* ---- 5. the amplifier, its own envelope, and the output ---- */
export const amplifier = sheet({
  parts: [
    d('D36', 3, 10, 'h', 'Lets the trigger in.'), r('R134', 7, 10, 22e3, 'h', 'Base resistor.'), c('C41', 11, 12, 0.1e-6, 'v', 'Stretches the trigger.'),
    q('Q32', 15, 10, 'Empties C42 at the start of each note.'), r('R130', 16, 15, 100, 'v', 'Limits the current.'), r('R132', 19, 8, 100, 'h', 'Limits the current.'),
    r('R123', 23, 5, 1.5e6, 'v', 'Fills C42 slowly: the long decay of every note, which no knob changes.'), c('C42', 23, 10, 1e-6, 'v', 'The volume’s envelope, upside down: empty is loudest, and it fills as the note fades.'),
    d('D35', 20, 0, 'h', 'Lets the gate in.'), r('R133', 25, 0, 2.2e3, 'h', 'From the gate.'), r('R131', 29, 3, 220e3, 'v', 'Turns the gate’s 12 V, less what C42 has gained, into a current: 48 µA at most.'), q('Q31', 28, 8, 'Passes the current on while the gate is open.', pnp),
    r('R119', 48, -2, 47e3, 'h', 'Accent, second effect: the envelope is added to the volume.'), c('C36', 45, 0, 0.033e-6, 'v', 'Takes the click off the accent.'), r('R120', 42, -2, 22e3, 'h', 'Accent to the volume.'), d('D27b', 37, -2, 'h', 'Lets the accent add current but not take any.', { back: true, name: 'D27', note: 'The schematic has two diodes called D27. On the board layout this is D27, and the one by DECAY seems to be D29.' }),
    { id: 'IC15', t: 'G', x: 34, y: 14, up: true, says: 'Half of a BA662A, Roland’s own amplifier whose gain is a current: that of its control pin, at the top.', note: 'Calculated as an ideal pair; its inside isn’t in the service notes. We take the control pin for two junctions in a row: notes then start as on a recording of a TB-303, and with one far too suddenly.' },
    r('R125', 28, 19, 2.2e3, 'v', 'The unused input’s way to the bias.'), r('R124', 31, 19, 2.2e3, 'v', 'With R121 and R122 it makes the sound small enough for the BA662A.'), r('R126', 24, 21, 2.2e3, 'h', 'Bias.'), c('C37', 31, 23, 10e-6, 'v', 'Keeps the bias still.'),
    r('R121', 38, 18, 220e3, 'h', 'The filter’s output.'), c('C21', 43, 18, 0.01e-6, 'h', 'The filter’s output. It takes off some bass.'),
    r('R122', 38, 21, 100e3, 'h', 'What the RESONANCE knob sends back is added to the output too, so the sound doesn’t get weak as resonance goes up.'), c('C22b', 43, 21, 0.01e-6, 'h', 'From the RESONANCE knob.', { name: 'C22', note: 'The schematic has two capacitors called C22. On the board layout this one seems to be C20.' }),
    r('R127', 43, 12, 47e3, 'v', 'Load of the amplifier.'), r('R129', 43, 8, 22e3, 'v', 'Load of the amplifier.'), r('R128', 48, 10, 220e3, 'v', 'Load of the amplifier.'), r('R162', 53, 6, 2.2e3, 'h', 'Bias.'), c('C40', 50, 8, 10e-6, 'v', 'Keeps the bias still.'),
    { id: 'IC15b', name: 'IC15 (buffer)', t: 'B', x: 53, y: 14, says: 'The BA662A’s own buffer.' }, c('C38', 59, 14, 1e-6, 'h', 'Holds back what is steady.'), pot('VR8', 63, 16, 50e3, 'A', 'VOLUME', 'VOLUME, which is also the power switch.'),
    r('R155', 69, 16, 47e3, 'h', 'Into the mixer. MIX IN has a 100 kΩ of its own beside it.'), c('C59', 74, 16, 1e-6, 'h', 'Holds back what is steady.', { back: true }),
    q('Q34', 80, 12, 'With Q33 a two-transistor amplifier that adds the bass line to whatever is plugged into MIX IN.', mx), r('R157', 87, 13, 10e3, 'h', 'Bias.'), c('C52', 84, 15, 10e-6, 'v', 'Keeps the bias still.'),
    r('R154', 79, 5, 100e3, 'v', 'Load of Q34.'), r('R158', 83, 8, 10e3, 'h', 'Base resistor.'), q('Q33', 88, 8, 'Output transistor.', pnp), r('R160', 94, 23, 10e3, 'v', 'Load of the output.'), r('R153', 87, 19, 100e3, 'h', 'Feedback: the gain is this over R155, about two.'),
    r('R136', 93, 1, 100, 'h', 'Keeps the supply clean.'), c('C53', 75, 3, 47e-6, 'v', 'Keeps the supply clean.'),
    c('C56', 98, 19, 1e-6, 'h', 'Holds back what is steady.'), r('R161', 103, 19, 1e3, 'h', 'Protects the output.'), r('R165', 106, 21, 100e3, 'v', 'Keeps the socket at 0 V.'),
  ],
  wires: ['9,10 13,10', '16,12 16,13', '16,8 17,8', '21,8 26,8', '23,7 23,8', '22,0 23,0', '27,0 29,0 29,1', '29,5 29,6', '29,10 34,10', '34,12 34,-2 35,-2', '39,-2 40,-2', '44,-2 46,-2', '50,-2 53,-2',
    '31,13 28,13 28,17', '31,15 31,17', '31,16 35,16 35,21 36,21', '35,18 36,18', '40,18 41,18', '40,21 41,21', '45,18 48,18', '45,21 48,21', '26,21 31,21', '37,14 51,14', '48,12 48,14', '43,6 51,6', '48,6 48,8',
    '55,14 57,14', '61,14 63,14', '65,16 67,16', '71,16 72,16', '76,16 79,16', '79,14 79,19 85,19', '82,12 84,12 84,13 85,13', '79,7 79,10', '79,8 81,8', '85,8 86,8', '79,3 79,1', '75,1 91,1', '89,1 89,6', '89,10 94,10 94,19', '94,19 94,21', '89,19 94,19', '94,19 96,19', '100,19 101,19', '105,19 109,19', '16,0 18,0'],
  supplies: [gnd(11, 14), gnd(16, 17), up('+12', 23, 3), gnd(23, 12), gnd(45, 2), up('+5.3', 22, 21), gnd(31, 25), up('+5.3', 55, 6), gnd(50, 10), gnd(63, 18), up('+5.3', 89, 13), gnd(84, 17), up('+12', 95, 1), gnd(75, 5), gnd(94, 25), gnd(106, 23)],
  tags: [tag('TRIG', 1, 10, 'l', { text: 'trigger' }), tag('GATE', 16, 0, 'l', { text: 'gate, 12 V' }), tag('PUSH', 53, -2, 'r', { text: 'accent' }), tag('OUT', 48, 18, 'r', { text: 'filter' }), tag('RES', 48, 21, 'r', { text: 'RESONANCE’s wiper' }), tag('LINE', 109, 19, 'r', { text: 'OUTPUT' })],
});
