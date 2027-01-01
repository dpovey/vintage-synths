//! The original's sound circuits, part by part: volts, ohms, farads and seconds. Voltages are from where a node rests.
//! notes/drumk79.md says what each is measured against and what the drawing leaves open.

mod metal;
mod parts;
mod slap_code;
mod wires_code;

use metal::{BELL, Base, HAT, LOW, Metal, Stack, Stretches, junction};
use parts::{AMP, Junction, Ring, SPEED, Tee, VT};
use synth_dsp::{
    Noise,
    circuit::{Circuit, Filter, GROUND, Node},
    solver::{In, Out},
    steps::Steps,
};

/// The ten drums, in the order of the panel's rows.
pub const DRUMS: usize = 10;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Drum { Bass, Snare, Low, High, Rim, Bell, Claves, Cymbal, Open, Closed }
impl Drum {
    pub const ALL: [Self; DRUMS] = [Drum::Bass, Drum::Snare, Drum::Low, Drum::High, Drum::Rim, Drum::Bell, Drum::Claves, Drum::Cymbal, Drum::Open, Drum::Closed];
    /// The balance knob that it shares with others.
    pub fn group(self) -> usize {
        match self {
            Drum::Bass => 0,
            Drum::Snare => 1,
            Drum::Low | Drum::High => 2,
            Drum::Rim | Drum::Bell | Drum::Claves => 3,
            Drum::Cymbal => 4,
            Drum::Open | Drum::Closed => 5,
        }
    }
}
/// The balance knobs: bass drum, snare drum, conga and tom, rim shot and its like, cymbal, hi-hat.
pub const GROUPS: usize = 6;
/// From each of them to the mixer, whose own resistor is 33k.
const LEGS: [f32; GROUPS] = [56e3, 33e3, 39e3, 22e3, 2.2e3, 22e3];
const MIXER: f32 = 33e3;

/// What the panel sets for the circuits. All are 0..1; a drum's TUNE and DECAY leave its circuit as it is at 0.5.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    /// How far each balance knob's track is behind it.
    pub balance: [f32; GROUPS],
    /// An octave to either side. The cymbal's is the hi-hats' as well, as they are cut from one ring.
    pub tune: [f32; DRUMS],
    /// A quarter to four times as long.
    pub decay: [f32; DRUMS],
    pub conga: [bool; 2],
}
impl Default for Sound {
    fn default() -> Self {
        Self { balance: [1.0; GROUPS], tune: [0.5; DRUMS], decay: [0.5; DRUMS], conga: [false; 2] }
    }
}
/// A quarter to four times, at both ends of a knob.
fn times(knob: f32) -> f32 {
    ((knob - 0.5) * 4.0).exp2()
}

/// A balance knob of 10k behind 1k: how much of a drum's volts it hands on, and how well the mixer's node is tied to ground through it.
fn knob(at: f32, leg: f32) -> (f32, f32) {
    let (over, under) = (1e3 + 10e3 * (1.0 - at), 10e3 * at);
    (under / (over + under), 1.0 / (leg + over * under / (over + under)))
}
/// Seconds for the mixer's capacitor, of 1 µF, to follow: every knob is part of it.
pub fn mixer_seconds(balance: &[f32; GROUPS]) -> f32 {
    let g: f32 = balance.iter().zip(LEGS).enumerate().map(|(i, (at, leg))| match i {
        // nothing but capacitors is above these two
        4 | 5 => 1.0 / (leg + 10e3 * at),
        _ => knob(*at, leg).1,
    }).sum();
    1e-6 / g
}

/// The line that strikes a drum: from 5 V to nearly 0, and back again through 22k.
#[derive(Clone, Default)]
struct Line {
    volts: f32,
    left: u32,
    back: f32,
    /// Samples it was to be down, and samples since it fell.
    down: u32,
    since: u32,
}
const FALL: f32 = -4.85;
impl Line {
    /// `farads`: what hangs on it.
    fn new(farads: f32, sr: f32) -> Self {
        Self { back: (-1.0 / (22e3 * farads * sr)).exp(), ..Self::default() }
    }
    fn settle(&mut self) {
        *self = Self { back: self.back, ..Self::default() };
    }
    /// Is where `other` is, but goes back at its own pace.
    fn follow(&mut self, other: &Self) {
        *self = Self { back: self.back, ..other.clone() };
    }
    fn hit(&mut self, secs: f32, sr: f32) {
        let down = (secs * sr) as u32;
        (self.volts, self.left, self.down, self.since) = (FALL, down, down, 0);
    }
    #[inline]
    fn next(&mut self) -> f32 {
        self.since = self.since.saturating_add(1);
        if self.left > 0 { self.left -= 1 } else { self.volts *= self.back }
        self.volts
    }
}
/// A capacitor on a line.
#[derive(Clone)]
struct Fall {
    /// Twice its farads by the sample rate, and the samples it takes for its volts to change by a factor e.
    rate: f32,
    slow: f32,
}
impl Fall {
    /// `farads` lead to what `down` ties to ground.
    fn new(farads: f32, down: f32, sr: f32) -> Self {
        Self { rate: 2.0 * farads * sr, slow: farads * (down + 22e3) * sr }
    }
    /// The original's steps leave the line up for as long as it was down. A key can come sooner; then the line is taken to have been down for the first half
    /// of the time and up for the second, so that it falls again. Gives what the capacitor is to be charged with then.
    fn charge(&self, line: &Line) -> Option<f32> {
        self.volts(line).map(|v| v * self.rate)
    }
    /// The same as volts across it.
    fn volts(&self, line: &Line) -> Option<f32> {
        (line.since < 2 * line.down).then(|| {
            let left = (-0.5 * line.since as f32 / self.slow).exp();
            FALL * (1.0 - left) * left
        })
    }
}
/// A capacitor and a diode that hand on a line's fall but not its rise, and what they charge.
#[derive(Clone)]
struct Strike {
    line: Line,
    fall: Fall,
    net: Filter<3, 3>,
    diode: Junction,
    ohms: f32,
}
impl Strike {
    /// `farads` lead to `a`, which `down` ties to ground; the diode comes from `b`. `after` draws what is at `b` and regate the node that is asked for.
    fn new(farads: f64, down: f64, sr: f32, after: impl Fn(&mut Circuit, Node) -> Node) -> Self {
        let mut c = Circuit::default();
        let (line, x, a, b) = (c.source(), c.node(), c.node(), c.node());
        c.resistor(line, x, 300.0);
        c.capacitor(x, a, farads);
        c.resistor(a, GROUND, down);
        let out = after(&mut c, b);
        let net = c.build([line, a, b], [a, b, out], sr as f64);
        let ohms = net.through(0, 1) + net.through(1, 2) - net.through(0, 2) - net.through(1, 1);
        Self { line: Line::new(farads as f32, sr), fall: Fall::new(farads as f32, down as f32, sr), net, diode: Junction::diode(), ohms }
    }
    fn settle(&mut self) {
        self.net.reset();
        self.line.settle();
    }
    fn hit(&mut self, secs: f32, sr: f32) {
        // the first of its capacitors is the line's
        if let Some(charge) = self.fall.charge(&self.line) { self.net.charge(0, charge) }
        self.line.hit(secs, sr);
    }
    /// Volts at `b` and at the node asked for. `load`: a current into `b`.
    #[inline]
    fn next(&mut self, load: f32) -> (f32, f32) {
        let mut x = [self.line.next(), 0.0, load];
        let [a, b, _] = self.net.outputs(x);
        let i = self.diode.through(b - a, self.ohms);
        (x[1], x[2]) = (i, load - i);
        let [_, b, out] = self.net.process(x);
        (b, out)
    }
}

/// A capacitor into a resistor to ground: what gets through.
#[derive(Clone)]
struct Through {
    k: f32,
    z: f32,
}
impl Through {
    fn new(secs: f32, sr: f32) -> Self {
        Self { k: 1.0 / (0.5 + secs * sr), z: 0.0 }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        self.z += (x - self.z) * self.k;
        x - self.z
    }
}
/// An output amplifier that goes no further than its supply lets it, from the middle of that.
fn amp(x: f32) -> f32 {
    x.clamp(AMP[0] - 7.5, AMP[1] - 7.5)
}

/// Diodes in both directions, in series with 1 µF and a resistor across a ringing filter: they shorten and sharpen it while it is loud.
#[derive(Clone)]
struct Loud {
    diode: Junction,
    /// In series, and across the diodes.
    ohms: f32,
    across: f32,
    v: f32,
}
impl Loud {
    fn new(ohms: f32, across: f32) -> Self {
        Self { diode: Junction::diode(), ohms, across, v: 0.0 }
    }
    #[inline]
    fn next(&mut self, v: f32, sr: f32) -> f32 {
        let v = v - self.v;
        let share = self.across / (self.across + self.ohms);
        let (volts, ohms) = (v * share, self.ohms * share);
        let left = volts - ohms * self.diode.either_way(volts, ohms);
        let i = (v - left) / self.ohms;
        self.v += i / (1e-6 * sr);
        i
    }
}

/// A `Ring` with the panel's two knobs. Both change its resistors, so that TUNE leaves the time it rings and DECAY the pitch.
#[derive(Clone)]
struct Tuned {
    ring: Ring,
    now: [f32; 2],
    /// What the other parts across it are to be divided by.
    long: f32,
}
impl Tuned {
    fn new(drawn: Tee, sr: f32) -> Self {
        Self { ring: Ring::new(drawn, sr), now: [0.5; 2], long: 1.0 }
    }
    #[inline]
    fn next(&mut self, plus: f32, up: f32, tune: f32, decay: f32) -> f32 {
        if (tune - self.now[0]).abs() + (decay - self.now[1]).abs() > 2e-4 { self.turn(tune, decay) }
        self.ring.next(plus, up / self.long)
    }
    #[inline(never)]
    fn turn(&mut self, tune: f32, decay: f32) {
        self.now = [tune, decay];
        self.long = times(decay);
        self.ring.tune(self.long as f64, times(tune).sqrt() as f64);
    }
}

#[derive(Clone)]
struct Bass {
    strike: Strike,
    ring: Tuned,
    out: Through,
}
impl Bass {
    fn new(sr: f32) -> Self {
        let strike = Strike::new(0.068e-6, 47e3, sr, |c, b| {
            let (x, plus) = (c.node(), c.node());
            c.resistor(b, GROUND, 47e3);
            c.capacitor(b, x, 1e-6);
            c.resistor(x, plus, 10e3);
            bias(c, plus);
            plus
        });
        Self { strike, ring: Tuned::new(Tee { r: 470e3, c: 0.1e-6, leg: 1.6e3, rest: 7.92 }, sr), out: Through::new(11e-3, sr) }
    }
    fn settle(&mut self) {
        self.strike.settle();
        self.ring.ring.settle();
        self.out.z = 0.0;
    }
    #[inline]
    fn next(&mut self, tune: f32, decay: f32) -> f32 {
        let (_, plus) = self.strike.next(0.0);
        self.out.next(self.ring.next(plus, 0.0, tune, decay))
    }
}
/// What holds the bass drum's or the snare drum's op-amp in the middle, and the other's beside it.
fn bias(c: &mut Circuit, plus: Node) {
    let v = c.node();
    c.resistor(plus, GROUND, 47e3);
    c.resistor(plus, v, 22e3);
    c.resistor(v, GROUND, 10e3);
    c.resistor(v, GROUND, 69e3);
    c.capacitor(v, GROUND, 47e-6);
}

/// A small silicon diode: its current at rest, and the volts by which that grows by a factor e.
const DIODE: [f64; 2] = [2.5e-9, 1.75 * 0.02585];
/// A small signal transistor: its saturation current and its gain.
const PNP: [f64; 2] = [1e-14, 400.0];

/// An output amplifier as slow as it is: its gain is 1 MHz / f. Behind a transistor that matters, as its input is no ground to noise then: with 470k and
/// 68 pF back from the output, it is some 2k with 75 mH across. `sum` is that input; gives the output. A follower and an integrator make the gain.
fn slow(c: &mut Circuit, sum: Node) -> Node {
    let (same, minus, volts) = (c.node(), c.node(), c.node());
    c.amplifier(sum, same, same);
    c.resistor(same, minus, 1e3);
    c.capacitor(minus, volts, 1.0 / (std::f64::consts::TAU * SPEED * 1e3));
    c.amplifier(GROUND, minus, volts);
    volts
}

/// The snare drum as one circuit, but for its ringing filter: the line that strikes that and the wires, the capacitor that it empties through a diode, and
/// the transistor whose base that and the filter pull down, so that noise gets through it. Both hang on the line's 300 ohms, so each slows the other.
#[derive(Clone)]
struct Wires {
    line: Line,
    falls: [Fall; 2],
    net: Steps<1>,
    /// Out of the capacitor into the base.
    load: f64,
}
impl Wires {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (line, noise, body) = (c.source(), c.source(), c.source());
        let (x, a, b, e, base) = (c.node(), c.node(), c.node(), c.node(), c.node());
        c.resistor(line, x, 300.0);
        // the first two are the line's, as `hit` has it
        c.capacitor(x, a, WIRES as f64);
        let (f, g, h, plus) = (c.node(), c.node(), c.node(), c.node());
        c.capacitor(x, f, WIRES as f64);
        c.resistor(a, GROUND, 33e3);
        c.diode(b, a, DIODE[0], DIODE[1]);
        c.resistor(b, e, 100.0);
        c.capacitor(e, GROUND, 0.047e-6);
        c.resistor(e, base, 1e6);
        c.resistor(body, base, 2.2e6);
        // to the filter
        c.resistor(f, GROUND, 47e3);
        c.diode(g, f, DIODE[0], DIODE[1]);
        c.resistor(g, GROUND, 47e3);
        c.capacitor(g, h, 0.033e-6);
        c.resistor(h, plus, 47e3);
        bias(&mut c, plus);
        // the noise
        let (n, hiss, out) = (c.node(), c.node(), c.node());
        c.capacitor(noise, n, 0.01e-6);
        c.resistor(n, hiss, 15e3);
        c.resistor(hiss, GROUND, 1e3);
        c.pnp(base, hiss, out, PNP[0], PNP[1], BACK);
        c.resistor(out, GROUND, 100e3);
        let sum = c.node();
        c.capacitor(out, sum, 0.022e-6);
        c.resistor(body, sum, 1.5e6);
        let volts = slow(&mut c, sum);
        c.resistor(sum, volts, 470e3);
        c.capacitor(sum, volts, 68e-12);
        let outs = [plus, volts, e, base].map(|n| Out::Volts(n, GROUND));
        let ins = [In::Volts(line), In::Volts(noise), In::Volts(body), In::Amps(e)];
        let net = Steps::by(wires_code::WRITTEN, &c, &ins, &outs, sr as f64).expect("every node has a way through fixed parts");
        Self { line: Line::new(2.0 * WIRES, sr), falls: [33e3, 47e3].map(|down| Fall::new(WIRES, down, sr)), net, load: 0.0 }
    }
    fn settle(&mut self) {
        self.line.settle();
        self.net.reset();
        self.load = 0.0;
    }
    fn hit(&mut self, secs: f32, sr: f32) {
        for (i, fall) in self.falls.iter().enumerate() {
            if let Some(volts) = fall.volts(&self.line) { self.net.charge(i, 0, volts as f64) }
        }
        self.line.hit(secs, sr);
    }
    /// Volts for the filter, and those of the output amplifier, which has the filter's `body` as well. `long`: how many times as long as drawn the
    /// capacitor takes to empty, so as much less flows from it.
    #[inline]
    fn next(&mut self, noise: f32, body: f32, long: f32) -> (f32, f32) {
        let back = self.load * (1.0 - 1.0 / long as f64);
        for (i, x) in [self.line.next() as f64, noise as f64, body as f64, back].into_iter().enumerate() { self.net.input(i, 0, x) }
        self.net.process();
        let [plus, out, e, base] = std::array::from_fn(|i| self.net.output(i)[0]);
        self.load = (e - base) / 1e6;
        (plus as f32, out as f32)
    }
}
/// The two capacitors on the line.
const WIRES: f32 = 0.068e-6;

/// The snare drum: a ringing filter, and wires of noise that an envelope and the filter itself let through.
#[derive(Clone)]
struct Snare {
    wires: Wires,
    ring: Tuned,
    loud: Loud,
    dc: Through,
    /// The filter's volts, now and a sample ago.
    body: [f32; 2],
    out: Through,
}
impl Snare {
    fn new(sr: f32) -> Self {
        Self {
            wires: Wires::new(sr), ring: Tuned::new(Tee { r: 1e6, c: 0.033e-6, leg: 470.0, rest: 7.92 }, sr), loud: Loud::new(2.2e6, 2.2e6), dc: Through::new(0.09, sr), body: [0.0; 2], out: Through::new(11e-3, sr),
        }
    }
    fn settle(&mut self) {
        self.wires.settle();
        self.ring.ring.settle();
        self.body = [0.0; 2];
        for z in [&mut self.loud.v, &mut self.dc.z, &mut self.out.z] { *z = 0.0 }
    }
    #[inline]
    fn next(&mut self, noise: f32, tune: f32, decay: f32, sr: f32) -> f32 {
        // DECAY has the wires' capacitor empty as much more slowly as the filter. What the filter gives now takes what strikes it now, so it goes on
        // as it went
        let (plus, y) = self.wires.next(noise, 2.0 * self.body[0] - self.body[1], self.ring.long);
        let up = self.loud.next(self.ring.ring.across(), sr);
        self.body = [self.dc.next(self.ring.next(plus, up, tune, decay)), self.body[0]];
        self.out.next(amp(y))
    }
}

/// The gain backwards of the transistors that are used as resistors: an ordinary one for the snare drum's, and for the congas' the one that agrees
/// with a recorded unit.
const BACK: f64 = 4.0;
const SLAP: f64 = 12.0;

/// What strikes a conga, and its slap, as one circuit like the snare drum's. Both hang on the line's 300 ohms, so the slap softens the stroke.
#[derive(Clone)]
struct Slap {
    line: Line,
    falls: [Fall; 2],
    net: Steps<1>,
}
impl Slap {
    /// `strike` draws what the line's diode pulls down and gives the filter's input.
    fn new(strike: impl Fn(&mut Circuit, Node) -> Node, sr: f32) -> Self {
        let mut c = Circuit::default();
        let (line, noise) = (c.source(), c.source());
        let (x, a, b, y, t, e, base) = (c.node(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
        c.resistor(line, x, 300.0);
        // the first two are the line's, as `hit` has it
        c.capacitor(x, a, STRIKE.0);
        c.resistor(x, y, 300.0);
        c.capacitor(y, t, 0.15e-6);
        c.resistor(a, GROUND, STRIKE.1);
        c.diode(b, a, DIODE[0], DIODE[1]);
        let plus = strike(&mut c, b);
        c.resistor(t, GROUND, 470e3);
        c.diode(e, t, DIODE[0], DIODE[1]);
        c.capacitor(e, GROUND, 0.22e-6);
        c.resistor(e, GROUND, 2.2e6);
        c.resistor(e, base, 1e6);
        let (hiss, out, sum) = (c.node(), c.node(), c.node());
        c.resistor(noise, hiss, 2.2e3 + VR10);
        c.resistor(hiss, GROUND, 1.5e3);
        c.pnp(base, hiss, out, PNP[0], PNP[1], SLAP);
        c.resistor(out, GROUND, 100e3);
        c.capacitor(out, sum, 1e-6);
        let volts = slow(&mut c, sum);
        c.resistor(sum, volts, 330e3);
        let falls = [Fall::new(STRIKE.0 as f32, STRIKE.1 as f32, sr), Fall::new(0.15e-6, 470e3, sr)];
        let outs = [b, plus, volts].map(|n| Out::Volts(n, GROUND));
        let net = Steps::by(slap_code::WRITTEN, &c, &[In::Volts(line), In::Volts(noise)], &outs, sr as f64).expect("every node has a way through fixed parts");
        Self { line: Line::new(STRIKE.0 as f32 + 0.15e-6, sr), falls, net }
    }
    fn settle(&mut self) {
        self.line.settle();
        self.net.reset();
    }
    fn hit(&mut self, secs: f32, sr: f32) {
        for (i, fall) in self.falls.iter().enumerate() {
            if let Some(volts) = fall.volts(&self.line) { self.net.charge(i, 0, volts as f64) }
        }
        self.line.hit(secs, sr);
    }
    /// Volts at the diode and for the filter, and those of the output amplifier.
    #[inline]
    fn next(&mut self, noise: f32) -> [f32; 3] {
        for (i, x) in [self.line.next() as f64, noise as f64].into_iter().enumerate() { self.net.input(i, 0, x) }
        self.net.process();
        std::array::from_fn(|i| self.net.output(i)[0] as f32)
    }
}
/// The toms' and congas' capacitor on the line, and what ties it to ground.
const STRIKE: (f64, f64) = (0.01e-6, 1e6);

/// A tom, which a switch makes a conga: that is shorter while it is loud, and has a slap of low noise.
#[derive(Clone)]
struct Tom {
    strike: Strike,
    slap: Slap,
    ring: Tuned,
    loud: [Loud; 2],
    /// The strike itself and the filter on their way to the output amplifier.
    click: (Through, f32),
    body: (Through, f32),
    out: Through,
    conga: bool,
}
impl Tom {
    fn new(high: bool, sr: f32) -> Self {
        let strike = |c: &mut Circuit, b: Node| {
            let (x, plus) = (c.node(), c.node());
            c.resistor(b, GROUND, 100e3);
            c.resistor(b, GROUND, if high { 680e3 } else { 330e3 });
            c.capacitor(b, x, 1e-6);
            c.resistor(x, plus, 47e3);
            bias_of(c, plus, 2.2e3, 14.7e3);
            plus
        };
        // the trimmers in the resistors to ground are where they agree with a recorded unit
        let (tee, conga, across) = if high { (Tee { r: 1.5e6, c: 0.056e-6, leg: 196.0, rest: 7.85 }, 1e6, 2.2e6) } else { (Tee { r: 1.5e6, c: 0.068e-6, leg: 240.0, rest: 7.85 }, 2.2e6, 1e12) };
        let into = |ohms: f32| (Through::new(ohms * 0.01e-6, sr), 330e3 / ohms);
        Self {
            strike: Strike::new(STRIKE.0, STRIKE.1, sr, strike), slap: Slap::new(strike, sr), ring: Tuned::new(tee, sr), loud: [Loud::new(3.2e6, across), Loud::new(conga, across)],
            click: into(if high { 680e3 } else { 330e3 }), body: into(if high { 1e6 } else { 430e3 }), out: Through::new(0.11, sr), conga: false,
        }
    }
    fn settle(&mut self) {
        self.strike.settle();
        self.slap.settle();
        self.ring.ring.settle();
        for l in &mut self.loud { l.v = 0.0 }
        for t in [&mut self.click.0, &mut self.body.0, &mut self.out] { t.z = 0.0 }
    }
    fn hit(&mut self, conga: bool, secs: f32, sr: f32) {
        if conga != self.conga {
            // the other one's circuit has stood still since it was last struck, but the line is the same
            if conga {
                self.slap.settle();
                self.slap.line.follow(&self.strike.line);
            } else {
                self.strike.settle();
                self.strike.line.follow(&self.slap.line);
            }
            self.conga = conga;
        }
        if conga { self.slap.hit(secs, sr) } else { self.strike.hit(secs, sr) }
    }
    #[inline]
    fn next(&mut self, rumble: f32, tune: f32, decay: f32, sr: f32) -> f32 {
        let [l, plus, slap] = if self.conga { self.slap.next(rumble) } else { let (l, plus) = self.strike.next(0.0); [l, plus, 0.0] };
        let across = self.ring.ring.across();
        let [tom, conga] = &mut self.loud;
        let up = if self.conga { let i = conga.next(across, sr); tom.v = conga.v; i } else { let i = tom.next(across, sr); conga.v = tom.v; i };
        let y = self.ring.next(plus, up, tune, decay);
        let x = self.click.1 * self.click.0.next(l) + self.body.1 * self.body.0.next(y);
        self.out.next(amp(slap - x))
    }
}
/// What holds an op-amp in the middle: 4.7k and 10k, behind a resistor and 10 µF that others share.
fn bias_of(c: &mut Circuit, plus: Node, feed: f64, others: f64) {
    let v = c.node();
    c.resistor(plus, GROUND, 10e3);
    c.resistor(plus, v, 4.7e3);
    c.resistor(v, GROUND, feed);
    c.resistor(v, GROUND, others);
    c.capacitor(v, GROUND, 10e-6);
}

/// Rim shot, claves and cow bell share an output amplifier: 470k, and 10 µF into the balance knob.
#[derive(Clone)]
struct Clicks(Through);
impl Clicks {
    fn new(sr: f32) -> Self {
        Self(Through::new(0.11, sr))
    }
    #[inline]
    fn next(&mut self, amps: f32) -> f32 {
        self.0.next(amp(-470e3 * amps))
    }
}
/// The strike that those two have.
fn click(series: f64, feed: f64, others: f64, sr: f32) -> Strike {
    Strike::new(0.022e-6, 47e3, sr, |c, b| {
        let (x, plus) = (c.node(), c.node());
        c.resistor(b, GROUND, 47e3);
        c.capacitor(b, x, 0.022e-6);
        c.resistor(x, plus, series);
        bias_of(c, plus, feed, others);
        plus
    })
}

/// Rim shot: a ringing filter that is driven as far as it goes, and diodes that leave little but its corners.
#[derive(Clone)]
struct Rim {
    strike: Strike,
    ring: Tuned,
    diode: Junction,
    /// Volts across the capacitors before and after the diodes.
    before: f32,
    after: f32,
    out: Clicks,
}
impl Rim {
    fn new(sr: f32) -> Self {
        Self {
            strike: click(1e3, 4.7e3, 1e12, sr), ring: Tuned::new(Tee { r: 470e3, c: 0.0068e-6, leg: 4.7e3, rest: 7.73 }, sr), diode: Junction::diode(),
            before: 0.0, after: 0.0, out: Clicks::new(sr),
        }
    }
    fn settle(&mut self) {
        self.strike.settle();
        self.ring.ring.settle();
        for z in [&mut self.before, &mut self.after, &mut self.out.0.z] { *z = 0.0 }
    }
    #[inline]
    fn next(&mut self, tune: f32, decay: f32, sr: f32) -> f32 {
        let (_, plus) = self.strike.next(0.0);
        let y = self.ring.next(plus, 0.0, tune, decay);
        // 0.0068 µF and 100k, the diodes to ground, then 0.001 µF into 100k and 10k
        const IN: f32 = 100e3;
        let (c1, c2) = (2.0 * 0.0068e-6 * sr, 2.0 * 0.001e-6 * sr);
        let (r1, r2) = (IN + 1.0 / c1, 100e3 * 10e3 / 110e3 + 1.0 / c2);
        let (from, to) = (y - self.before, self.after);
        let ohms = r1 * r2 / (r1 + r2);
        let open = (from * r2 + to * r1) / (r1 + r2);
        let e = open - ohms * self.diode.either_way(open, ohms);
        let (i1, i2) = ((from - e) / r1, (e - to) / r2);
        self.before += 2.0 * i1 / c1;
        self.after += 2.0 * i2 / c2;
        self.out.next(i2 * 100.0 / 110.0)
    }
}

/// Claves: two ringing filters, one after the other, and diodes that swallow the last of them.
#[derive(Clone)]
struct Claves {
    strike: Strike,
    first: Tuned,
    between: Filter<1, 1>,
    second: Tuned,
    diode: Junction,
    dc: Through,
    out: Clicks,
}
impl Claves {
    fn new(sr: f32) -> Self {
        let tee = Tee { r: 1e6, c: 0.0033e-6, leg: 390.0, rest: 7.85 };
        let mut c = Circuit::default();
        let (x, a, g) = (c.source(), c.node(), c.node());
        c.capacitor(x, a, 0.01e-6);
        c.resistor(a, g, 390e3);
        c.resistor(g, GROUND, 4.7e3);
        c.resistor(g, GROUND, 10e3);
        c.capacitor(g, GROUND, 0.01e-6);
        Self {
            strike: click(68e3, 2.2e3, 14.7e3, sr), first: Tuned::new(tee, sr), between: c.build([x], [g], sr as f64),
            // two filters are never quite alike; this is how far apart they seem to be in a recorded unit
            second: Tuned::new(Tee { c: 1.05 * tee.c, ..tee }, sr), diode: Junction::diode(), dc: Through::new(0.1, sr), out: Clicks::new(sr),
        }
    }
    fn settle(&mut self) {
        self.strike.settle();
        self.between.reset();
        for r in [&mut self.first, &mut self.second] { r.ring.settle() }
        for z in [&mut self.dc.z, &mut self.out.0.z] { *z = 0.0 }
    }
    #[inline]
    fn next(&mut self, tune: f32, decay: f32) -> f32 {
        let (_, plus) = self.strike.next(0.0);
        let [x] = self.between.process([self.first.next(plus, 0.0, tune, decay)]);
        let y = self.dc.next(self.second.next(x, 0.0, tune, decay));
        self.out.next(self.diode.either_way(y, 1e6))
    }
}

/// What opens a cymbal, a hi-hat or the cow bell: a capacitor that a comparator empties in no time and that fills again through the base of the
/// lower transistor. Volts are from the supply.
#[derive(Clone)]
struct Envelope {
    left: u32,
    e: f32,
    /// Across the capacitor nearer to the base.
    w: f32,
    /// From the supply to the base while the upper transistor is open.
    base: f32,
    drawn: EnvelopeParts,
    diode: Junction,
}
#[derive(Clone, Copy)]
struct EnvelopeParts {
    farads: f32,
    /// A divider that fills it quickly at first: its volts and ohms.
    quick: Option<(f32, f32)>,
    /// To the base, or to a capacitor with a resistor across before it.
    ohms: f32,
    near: Option<(f32, f32)>,
    /// From the base to the supply.
    shuts: f32,
}
impl Envelope {
    fn new(drawn: EnvelopeParts) -> Self {
        Self { left: 0, e: 0.0, w: 0.0, base: 0.5, drawn, diode: Junction::diode() }
    }
    fn hit(&mut self, sr: f32) {
        self.left = (0.0039 * sr) as u32;
    }
    fn settle(&mut self) {
        (self.left, self.e, self.w) = (0, 0.0, 0.0);
    }
    /// The lower transistor's base current while the upper one is open. `sunk`: how far that base is below where it is then; `long`: how many times as
    /// long all this takes.
    #[inline]
    fn next(&mut self, sunk: f32, long: f32, sr: f32) -> f32 {
        let p = &self.drawn;
        let on = ((self.w - self.base - self.e) / p.ohms).max(0.0);
        let i = (on - sunk / p.ohms).max(0.0);
        let h = 1.0 / (long * sr);
        if self.left > 0 {
            self.left -= 1;
            self.e = -14.34;
        } else {
            let quick = p.quick.map_or(0.0, |(v, r)| self.diode.through(v - self.e, r).max(0.0));
            self.e = (self.e + (i + quick) * h / p.farads).min(0.0);
        }
        if let Some((farads, ohms)) = p.near { self.w -= (i + self.w / ohms) * h / farads }
        let amps = (on - self.base / p.shuts).max(0.0);
        self.base = junction(amps);
        amps
    }
}

/// The amplifier after the hi-hats: one transistor, which rings around 7 kHz and bends what is loud.
#[derive(Clone)]
struct Sizzle {
    net: Filter<3, 2>,
    junction: Junction,
    ohms: f32,
    /// What came out of it in the last two samples.
    last: [f32; 2],
}
/// Where it rings. The trapezoidal rule would put that 7 % too low at 96 kHz, and take 2 dB off all above.
const RINGS_HZ: f32 = 12_000.0;
/// The transistor's current at rest and its gain.
const REST: f32 = 1.41e-3;
const GAIN: f32 = 400.0;
impl Sizzle {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (x, a, t, b, col, out) = (c.source(), c.node(), c.node(), c.node(), c.node(), c.node());
        c.capacitor(x, a, 0.001e-6);
        c.resistor(a, t, 220e3);
        c.resistor(t, GROUND, 1e3);
        c.capacitor(t, col, 470e-12);
        c.capacitor(t, b, 470e-12);
        c.resistor(b, col, 2.2e6);
        c.resistor(col, GROUND, 4.7e3);
        c.capacitor(col, out, 0.015e-6);
        c.resistor(out, GROUND, 10e3 * 22e3 / 32e3);
        // so the rule gets steps with which it is right there, as far as that is well below half the rate
        let turn = std::f32::consts::PI * RINGS_HZ.min(0.35 * sr);
        let net = c.build([x, col, b], [b, out], (turn / (turn / sr).tan()) as f64);
        let ohms = net.through(0, 1) + net.through(0, 2) / GAIN;
        Self { net, junction: Junction::new(VT, REST), ohms, last: [0.0; 2] }
    }
    fn settle(&mut self) {
        self.net.reset();
        self.last = [0.0; 2];
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        let [b, _] = self.net.outputs([x, 0.0, 0.0]);
        let i = self.junction.through(b, self.ohms);
        let y = self.net.process([x, -i, -i / GAIN])[1];
        // what the rule still takes off above that, given back: w^2/12 for a slope of 6 dB an octave. A sample late
        let [y1, y2] = self.last;
        self.last = [y, y1];
        y1 + (2.0 * y1 - y - y2) / 12.0
    }
}
#[derive(Clone)]
struct Closed {
    envelope: Envelope,
    stack: Stack,
    out: Sizzle,
}
/// What the hi-hats' lower transistor has at its base.
const HAT_BASE: Base = Base { ohms: 9.6e3, farads: 230e-12, fills: 155e-6, slow: 0.0 };
impl Closed {
    fn new(sr: f32) -> Self {
        let envelope = Envelope::new(EnvelopeParts { farads: 0.015e-6, quick: Some((15.0 / 1.22 - 15.0, 180.3e3)), ohms: 3.3e6, near: None, shuts: 3.3e6 });
        Self { envelope, stack: Stack::new(HAT_BASE), out: Sizzle::new(sr) }
    }
    #[inline]
    fn next(&mut self, gate: &Stretches, decay: f32, sr: f32) -> f32 {
        let amps = self.envelope.next(self.stack.sunk(gate.open), times(decay), sr);
        self.out.next(self.stack.next(gate, amps, 0.0, sr))
    }
}
/// The open hi-hat: a latch pulls at the same base until the closed one lets go of it.
#[derive(Clone)]
struct Open {
    /// Volts from the supply; from there to the base while the upper transistor is open; and across the diode before that.
    g: f32,
    base: f32,
    drop: f32,
    stack: Stack,
    out: Sizzle,
}
/// 0.22 µF in the drawing. A little more makes up for what this model leaves out of the latch and its diode.
const OPEN_FARADS: f32 = 0.235e-6;
impl Open {
    /// `base` and `drop` before the first stroke.
    const REST: (f32, f32) = (0.5, 0.2);
    fn new(sr: f32) -> Self {
        let (base, drop) = Self::REST;
        Self { g: 0.0, base, drop, stack: Stack::new(HAT_BASE), out: Sizzle::new(sr) }
    }
    #[inline]
    fn next(&mut self, gate: &Stretches, decay: f32, sr: f32) -> f32 {
        let on = ((-self.base - self.g - self.drop) / 4.7e6).max(0.0);
        let i = (on - self.stack.sunk(gate.open) / 4.7e6).max(0.0);
        self.g += (i - self.g / 560e3) / (OPEN_FARADS * times(decay) * sr);
        let amps = (on - self.base / 3.3e6).max(0.0);
        (self.base, self.drop) = (junction(amps), 1.75 * VT * (1.0 + i / 2.5e-9).ln());
        self.out.next(self.stack.next(gate, amps, 0.0, sr))
    }
}

/// The cymbal: the ring itself, and the same through a filter at 156 Hz with an envelope of its own.
#[derive(Clone)]
struct Cymbal {
    high: (Envelope, Stack),
    low: (Envelope, Stack),
    ring: Tuned,
    /// Its balance knob loads it, so there is one of these for every place of that; the capacitors' charge goes along.
    outs: Vec<Filter<2, 1>>,
    stop: usize,
}
const STOPS: usize = 64;
impl Cymbal {
    fn new(sr: f32) -> Self {
        let near = Some((0.0039e-6, 2.2e6));
        let quick = Some((15.0 / 1.47 - 15.0, 319.7e3));
        let outs = (0..=STOPS).map(|i| {
            let mut c = Circuit::default();
            let (x, y, a, b, d, out, wiper) = (c.source(), c.source(), c.node(), c.node(), c.node(), c.node(), c.node());
            c.capacitor(x, a, 0.001e-6);
            c.resistor(a, GROUND, 10e3);
            c.capacitor(a, b, 470e-12);
            c.capacitor(b, GROUND, 0.0022e-6);
            c.resistor(b, out, 1e3);
            c.capacitor(y, d, 0.018e-6);
            c.resistor(d, GROUND, 4.7e3);
            c.resistor(d, out, 23e3);
            let at = i as f64 / STOPS as f64;
            c.resistor(out, wiper, 10e3 * (1.0 - at) + 1.0);
            c.resistor(wiper, GROUND, 10e3 * at + 1.0);
            c.resistor(wiper, GROUND, LEGS[4] as f64);
            c.build([x, y], [wiper], sr as f64)
        }).collect();
        // drawn are 0.015 and 0.039 µF here, and 15k above; these three agree with a recorded unit
        Self {
            high: (Envelope::new(EnvelopeParts { farads: 0.0177e-6, quick, ohms: 1e6, near, shuts: 10e6 }), Stack::new(Base { ohms: 7.5e3, farads: 12.6e-12, fills: 12e-6, slow: 9e-6 })),
            low: (Envelope::new(EnvelopeParts { farads: 0.0585e-6, quick: None, ohms: 1e6, near, shuts: 10e6 }), Stack::new(Base { ohms: 10e3, farads: 14e-12, fills: 12e-6, slow: 9e-6 })),
            ring: Tuned::new(Tee { r: 100e3, c: 0.047e-6, leg: 4.7e3, rest: 7.5 }, sr), outs, stop: STOPS,
        }
    }
    fn hit(&mut self, sr: f32) {
        self.high.0.hit(sr);
        self.low.0.hit(sr);
    }
    fn settle(&mut self) {
        for (e, s) in [&mut self.high, &mut self.low] {
            e.settle();
            s.reset();
        }
        self.ring.ring.settle();
        self.outs[self.stop].reset();
    }
    /// What it sends into the mixer, as volts there.
    #[inline]
    fn next(&mut self, metal: &Metal, tune: f32, decay: f32, balance: f32, sr: f32) -> f32 {
        let long = times(decay);
        let stop = ((balance * STOPS as f32).round() as usize).min(STOPS);
        if let Ok([now, next]) = self.outs.get_disjoint_mut([self.stop, stop]) {
            next.take_over(now);
            self.stop = stop;
        }
        let [x, y] = [(&mut self.high, HAT), (&mut self.low, LOW)].map(|((envelope, stack), i)| {
            let gate = metal.stretches(i);
            let amps = envelope.next(stack.sunk(gate.open), long, sr);
            stack.next(gate, amps, 0.0, sr)
        });
        let y = self.ring.next(y * 5.0 / 475.0, 0.0, tune, 0.5);
        self.outs[stop].process([x, y])[0] * MIXER / LEGS[4]
    }
}

#[derive(Clone)]
struct Bell {
    envelope: Envelope,
    stack: Stack,
    /// Volts across the capacitor after it.
    held: f32,
    out: Clicks,
}
impl Bell {
    fn new(sr: f32) -> Self {
        let parts = EnvelopeParts { farads: 0.01e-6, quick: None, ohms: 1e6, near: Some((0.01e-6, 2.2e6)), shuts: 3.3e6 };
        Self { envelope: Envelope::new(parts), stack: Stack::new(Base { ohms: 6.8e3, farads: 15e-12, fills: 12e-6, slow: 5e-6 }), held: 0.0, out: Clicks::new(sr) }
    }
    fn settle(&mut self) {
        self.envelope.settle();
        self.stack.reset();
        (self.held, self.out.0.z) = (0.0, 0.0);
    }
    #[inline]
    fn next(&mut self, gate: &Stretches, decay: f32, sr: f32) -> f32 {
        let amps = self.envelope.next(self.stack.sunk(gate.open), times(decay), sr);
        // 0.01 µF, 20k and 1k hang on the collector, which its 10k alone holds while the upper transistor is shut
        let x = self.stack.next(gate, amps, self.held * 10.0 / 31.0, sr) - self.held * 21.0 / 31.0;
        self.held += x / (21e3 * 0.01e-6 * sr);
        self.out.next(x / 21.0 / 470e3)
    }
}

/// White noise from a transistor's junction, and the low noise a filter makes of it.
#[derive(Clone)]
struct Hiss {
    source: Noise,
    /// A draw is held for so many samples, as the transistors that turn the noise into sound bend what is far above hearing too.
    hold: (u32, u32),
    white: f32,
    gain: f32,
    low: Filter<1, 1>,
}
/// Volts that the noise is taken to have on average, up to 48 kHz, and how much of the 20k trimmer is between the low noise and the congas. The drawing gives
/// neither; with these the drums agree with a recorded unit.
const WHITE: f32 = 0.6;
const VR10: f64 = 12e3;
impl Hiss {
    const SEED: u32 = 0x79797;
    fn new(sr: f32) -> Self {
        // two resistors of 100k, 0.0047 µF to ground and 0.0068 µF back from the output, which is 1.45 times as large
        let mut c = Circuit::default();
        let (x, a, b, minus, out) = (c.source(), c.node(), c.node(), c.node(), c.node());
        c.resistor(x, a, 100e3);
        c.resistor(a, b, 100e3);
        c.capacitor(b, GROUND, 0.0047e-6);
        c.capacitor(a, out, 0.0068e-6);
        c.resistor(out, minus, 15e3);
        c.resistor(minus, GROUND, 33e3);
        c.amplifier(b, minus, out);
        // three even draws have a mean square of 1
        let hold = (sr / 96000.0).round().max(1.0);
        Self { source: Noise::new(Self::SEED), hold: (0, hold as u32), white: 0.0, gain: WHITE * (sr / hold / 96000.0).sqrt(), low: c.build([x], [out], sr as f64) }
    }
    fn settle(&mut self) {
        (self.source, self.hold.0, self.white) = (Noise::new(Self::SEED), 0, 0.0);
        self.low.reset();
    }
    #[inline]
    fn next(&mut self) -> (f32, f32) {
        if self.hold.0 == 0 {
            self.hold.0 = self.hold.1;
            self.white = self.gain * (self.source.next() + self.source.next() + self.source.next());
        }
        self.hold.0 -= 1;
        (self.white, self.low.process([self.white])[0])
    }
}

#[derive(Clone)]
pub struct Kit {
    sr: f32,
    noise: Hiss,
    metal: Metal,
    /// As it is once it has been on for a while.
    rested: Metal,
    bass: Bass,
    snare: Snare,
    toms: [Tom; 2],
    rim: Rim,
    bell: Bell,
    claves: Claves,
    cymbal: Cymbal,
    open: Open,
    closed: Closed,
}
impl Kit {
    /// `sr`: the rate it runs at, which is to be oversampled.
    pub fn new(sr: f32) -> Self {
        let mut metal = Metal::new();
        // they have been on for a while
        for _ in 0..(0.7 * sr) as usize { metal.next([1.0; 2], [true; 2], sr) }
        Self {
            sr, noise: Hiss::new(sr), rested: metal.clone(), metal, bass: Bass::new(sr), snare: Snare::new(sr), toms: [false, true].map(|high| Tom::new(high, sr)), rim: Rim::new(sr),
            bell: Bell::new(sr), claves: Claves::new(sr), cymbal: Cymbal::new(sr), open: Open::new(sr), closed: Closed::new(sr),
        }
    }
    /// Every drum back to rest, and the noise and the oscillators to where a new kit has them.
    pub fn settle(&mut self) {
        self.noise.settle();
        self.metal.clone_from(&self.rested);
        for d in Drum::ALL { self.rest(d) }
        (self.open.base, self.open.drop) = Open::REST;
    }
    pub fn rest(&mut self, d: Drum) {
        match d {
            Drum::Bass => self.bass.settle(),
            Drum::Snare => self.snare.settle(),
            Drum::Low => self.toms[0].settle(),
            Drum::High => self.toms[1].settle(),
            Drum::Rim => self.rim.settle(),
            Drum::Bell => self.bell.settle(),
            Drum::Claves => self.claves.settle(),
            Drum::Cymbal => self.cymbal.settle(),
            Drum::Open => {
                self.open.g = 0.0;
                self.open.stack.reset();
                self.open.out.settle();
            }
            Drum::Closed => {
                self.closed.envelope.settle();
                self.closed.stack.reset();
                self.closed.out.settle();
            }
        }
    }
    /// `secs`: how long the line that strikes it is down, which is half a step. The metal ones have a pulse of their own.
    pub fn hit(&mut self, d: Drum, secs: f32, sound: &Sound) {
        let sr = self.sr;
        match d {
            Drum::Bass => self.bass.strike.hit(secs, sr),
            Drum::Snare => self.snare.wires.hit(secs, sr),
            Drum::Low | Drum::High => {
                let i = (d == Drum::High) as usize;
                let tom = &mut self.toms[i];
                tom.hit(sound.conga[i], secs, sr);
            }
            Drum::Rim => self.rim.strike.hit(secs, sr),
            Drum::Claves => self.claves.strike.hit(secs, sr),
            Drum::Bell => self.bell.envelope.hit(sr),
            Drum::Cymbal => self.cymbal.hit(sr),
            Drum::Open => self.open.g = -14.8,
            Drum::Closed => {
                self.closed.envelope.hit(sr);
                self.choke();
            }
        }
    }
    /// The latch lets go of the open hi-hat.
    pub fn choke(&mut self) {
        self.open.g = 0.0;
    }
    /// One sample of each drum that is `awake`, in volts at the mixer's output, before its capacitor.
    #[inline]
    pub fn next(&mut self, s: &Sound, awake: &[bool; DRUMS]) -> [f32; DRUMS] {
        let sr = self.sr;
        let on = |d: Drum| awake[d as usize];
        let at = |d: Drum| (s.tune[d as usize], s.decay[d as usize]);
        let hand = |g: usize| { let (gain, siemens) = knob(s.balance[g], LEGS[g]); gain * siemens * MIXER };
        let mut y = [0.0; DRUMS];
        let (white, low) = if awake[1..4].contains(&true) { self.noise.next() } else { (0.0, 0.0) };
        if on(Drum::Bass) { let (t, d) = at(Drum::Bass); y[0] = hand(0) * self.bass.next(t, d) }
        if on(Drum::Snare) { let (t, d) = at(Drum::Snare); y[1] = hand(1) * self.snare.next(white, t, d, sr) }
        for (i, tom) in self.toms.iter_mut().enumerate() {
            if awake[2 + i] { y[2 + i] = hand(2) * tom.next(low, s.tune[2 + i], s.decay[2 + i], sr) }
        }
        if on(Drum::Rim) { let (t, d) = at(Drum::Rim); y[4] = hand(3) * self.rim.next(t, d, sr) }
        if on(Drum::Claves) { let (t, d) = at(Drum::Claves); y[6] = hand(3) * self.claves.next(t, d) }
        let ring = awake[7..].contains(&true);
        if ring || on(Drum::Bell) {
            let pitch = |d: Drum| times(s.tune[d as usize]).sqrt();
            self.metal.next([pitch(Drum::Cymbal), pitch(Drum::Bell)], [ring, on(Drum::Bell)], sr);
            if on(Drum::Bell) { y[5] = hand(3) * self.bell.next(self.metal.stretches(BELL), at(Drum::Bell).1, sr) }
            if on(Drum::Cymbal) { let (t, d) = at(Drum::Cymbal); y[7] = self.cymbal.next(&self.metal, t, d, s.balance[4], sr) }
            let gate = self.metal.stretches(HAT);
            // this knob has no 1k before it, and what is above it is in the filter
            let hats = s.balance[5] * MIXER / (LEGS[5] + 10e3 * s.balance[5] * (1.0 - s.balance[5]));
            if on(Drum::Open) { y[8] = hats * self.open.next(gate, at(Drum::Open).1, sr) }
            if on(Drum::Closed) { y[9] = hats * self.closed.next(gate, at(Drum::Closed).1, sr) }
        }
        y
    }
}

#[cfg(test)]
mod tests;
