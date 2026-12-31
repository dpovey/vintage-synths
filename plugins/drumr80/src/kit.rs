//! The original's sound circuits, part by part: volts, ohms, farads and seconds, with the parts numbered as in its service notes.
//! Where the values come from, and what is simplified, is in notes/findings.md (F-320 to F-326, F-612 to F-614, F-620, F-621, F-623, F-747, F-748, F-750, F-751).
//!
//! A bridged T around an op-amp rings when it is struck: the drums. A transistor chops an envelope with a sound: everything with noise
//! or metal in it. That is `Chop`, which is solved with the circuit around it, or in the cowbell the formula `Swing`.

use synth_dsp::{
    Noise,
    taper::audio_taper,
    chop::Chop,
    circuit::{Circuit, Filter, GROUND, Node},
    solver::{In, Module, Out, Side},
    swing::Swing,
};

pub mod snare;
use snare::Snare;

/// A junction that conducts.
const DIODE: f32 = 0.6;
/// How far an op-amp's output goes, on supplies of 15 V.
const AMP: f32 = 13.5;
/// The hi-hats and the cymbal come out of these circuits louder than the service notes have them, by about this much.
const METAL_TRIM: f32 = 0.7;
/// How long the original's trigger pulse is.
const PULSE_S: f32 = 0.001;
/// C63, which holds the closed hi-hat's envelope and with it chokes the open one: an electrolytic of 0.47 µF, and those are seldom small. With this
/// value it lasts as long as in two recorded units and the service notes.
const C63: f32 = 0.55e-6;
/// Positions of a knob that has a circuit for each. They are close enough that turning one makes no steps.
const STOPS: usize = 64;

/// The pulse that strikes a voice; its height is how hard.
#[derive(Clone, Default)]
struct Trigger {
    volts: f32,
    left: u32,
}
impl Trigger {
    fn hit(&mut self, volts: f32, sr: f32) {
        (self.volts, self.left) = (volts, (PULSE_S * sr).round() as u32);
    }
    #[inline]
    fn next(&mut self) -> f32 {
        if self.left == 0 { return 0.0 }
        self.left -= 1;
        self.volts
    }
}

/// A capacitor, with a resistor across it, that passes a pulse's edges on to a resistor. A diode there may stop the falling one.
#[derive(Clone)]
struct Edges {
    /// How much of a steady voltage gets through.
    steady: f32,
    /// What is left of an edge after a sample, and its mean over the sample: some are shorter than one.
    left: f32,
    mean: f32,
    clamp: bool,
    charge: f32,
}
impl Edges {
    fn new(farads: f32, across: f32, ohms: f32, clamp: bool, sr: f32) -> Self {
        let tau = farads * ohms * across / (ohms + across);
        let left = (-1.0 / (sr * tau)).exp();
        Self { steady: ohms / (ohms + across), left, mean: (1.0 - left) * tau * sr, clamp, charge: 0.0 }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        if self.clamp { self.charge = self.charge.min(x + DIODE) }
        let steady = self.steady * x;
        let edge = x - self.charge - steady;
        self.charge = x - steady - edge * self.left;
        steady + edge * self.mean
    }
}

/// A resistor and a capacitor to ground.
#[derive(Clone, Default)]
struct Pole(f32);
impl Pole {
    #[inline]
    fn low(&mut self, x: f32, tau: f32, sr: f32) -> f32 {
        let k = 1.0 / (0.5 + tau * sr);
        self.0 += (x - self.0) * k;
        self.0
    }
    #[inline]
    fn high(&mut self, x: f32, tau: f32, sr: f32) -> f32 {
        x - self.low(x, tau, sr)
    }
}

/// The amplifier after most voices: LEVEL is its feedback resistor, with a small capacitor across that takes a little treble when it is
/// turned up. What comes in is in volts for 100k.
#[derive(Clone)]
struct Level {
    farads: f32,
    z: Pole,
}
impl Level {
    /// LEVEL's ohms, and those of the resistor beside it.
    const TRACK: f64 = 100e3;
    const BESIDE: f64 = 470e3;
    fn new(farads: f32) -> Self {
        Self { farads, z: Pole::default() }
    }
    #[inline]
    fn next(&mut self, x: f32, knob: Knob, sr: f32) -> f32 {
        let r = Self::TRACK as f32 * knob.audio;
        let r = r * Self::BESIDE as f32 / (r + Self::BESIDE as f32);
        self.z.low((-x * r / 100e3).clamp(-AMP, AMP), r * self.farads, sr)
    }
}

/// A knob's place, 0..1, and the share of its track that is then left behind if it is one with an audio taper.
#[derive(Clone, Copy, Default, Debug)]
pub struct Knob {
    pub at: f32,
    pub audio: f32,
}
impl Knob {
    pub fn new(at: f32) -> Self {
        Self { at, audio: audio_taper(at) }
    }
    /// One that is wired the other way round: most of its track is behind the first half.
    pub fn reversed(at: f32) -> Self {
        Self { at, audio: audio_taper(1.0 - at) }
    }
}

/// Brings a voice back to how `rest` is, without allocating.
macro_rules! settles {
    ($($voice:ident { $($field:ident),* })*) => { $(impl $voice {
        fn settle(&mut self, rest: &Self) {
            let Self { $($field),* } = self;
            $($field.clone_from(&rest.$field);)*
        }
    })* };
}
settles! {
    Hiss { source, hold, white, gain, level, pink, dc }
    Metal { phase, bands }
    Bass { pulse, edges, t, timer, again, slow, tone, dc }
    Tom { pulse, edges, share, body, conga, room, fill, empty, noise, level, dc, parts }
    Rim { pulse, edges, tones, claves, snap, held, level, gate }
    Clap { pulse, band, saw, share, loud, room, tail, high, level }
    Maracas { pulse, on, open, out, level }
    Bell { pulse, body, vca, dc }
    Cymbal { pulse, low, high, mid, dull, held, tone, level }
    OpenHat { pulse, e, timer, hold, out, level }
    ClosedHat { pulse, body, level, e }
}

/// The same circuit at every position of a knob.
struct Dial<const N: usize, const M: usize> {
    at: Vec<Filter<N, M>>,
    now: usize,
}
impl<const N: usize, const M: usize> Clone for Dial<N, M> {
    fn clone(&self) -> Self {
        Self { at: self.at.clone(), now: self.now }
    }
    fn clone_from(&mut self, other: &Self) {
        self.now = other.now;
        self.at[self.now].clone_from(&other.at[other.now]);
    }
}
impl<const N: usize, const M: usize> Dial<N, M> {
    fn new(build: impl Fn(f64) -> Filter<N, M>) -> Self {
        Self { at: (0..=STOPS).map(|i| build(i as f64 / STOPS as f64)).collect(), now: STOPS / 2 }
    }
    #[inline]
    fn turn(&mut self, knob: f32) -> &mut Filter<N, M> {
        let to = ((knob.clamp(0.0, 1.0) * STOPS as f32).round()) as usize;
        if to != self.now {
            if let Ok([from, next]) = self.at.get_disjoint_mut([self.now, to]) { next.take_over(from) }
            self.now = to;
        }
        &mut self.at[self.now]
    }
}

/// An op-amp whose feedback is a bridged T: `r` across, `a` from its minus input to the middle, `b` from there to the output, which is the
/// second node returned; the first is the middle.
fn bridged_t(c: &mut Circuit, plus: Node, r: f64, a: f64, b: f64) -> (Node, Node, Node) {
    let (minus, mid, out) = (c.node(), c.node(), c.node());
    c.amplifier(plus, minus, out);
    c.resistor(minus, out, r);
    c.capacitor(minus, mid, a);
    c.capacitor(mid, out, b);
    (mid, out, minus)
}
/// A high-pass of two capacitors and a transistor that follows them (Sallen and Key's). Returns its output.
fn follower_high_pass(c: &mut Circuit, x: Node, farads: f64, back: f64, down: f64) -> Node {
    followed_high_pass(c, x, farads, back, down).1
}
/// The same, with the transistor's base before its output.
fn followed_high_pass(c: &mut Circuit, x: Node, farads: f64, back: f64, down: f64) -> (Node, Node) {
    let (a, b, out) = (c.node(), c.node(), c.node());
    c.capacitor(x, a, farads);
    c.capacitor(a, b, farads);
    c.resistor(a, out, back);
    c.resistor(b, GROUND, down);
    c.amplifier(b, out, out);
    (b, out)
}
/// Through a capacitor and a resistor into a `Level`, in volts for 100k, right way up.
fn into_level(c: &mut Circuit, x: Node, farads: f64, ohms: f64) -> Node {
    let (a, minus, out, m2, o2) = (c.node(), c.node(), c.node(), c.node(), c.node());
    c.capacitor(x, a, farads);
    c.resistor(a, minus, ohms);
    c.resistor(minus, out, 100e3);
    c.amplifier(GROUND, minus, out);
    c.resistor(out, m2, 10e3);
    c.resistor(m2, o2, 10e3);
    c.amplifier(GROUND, m2, o2);
    o2
}

/// Charges a capacitor in a circuit through a diode: the current that flows from `x` volts into one that is at `v`.
#[inline]
fn charge(x: f32, v: f32, ohms: f32) -> f32 {
    ((x - v) / ohms).max(0.0)
}

/// The bass drum: its pitch jumps up for the first 5 ms and is struck again as it falls back; while it is loud, a transistor that leaks keeps
/// it a little sharp.
#[derive(Clone)]
pub struct Bass {
    pulse: Trigger,
    edges: Edges,
    /// Volts across C41 and C42.
    t: [f64; 2],
    /// Across C38, which times the jump, and C39, which strikes again.
    timer: f32,
    again: f32,
    /// Across C43, in the feedback that DECAY sets.
    slow: f64,
    tone: Pole,
    dc: [Pole; 2],
}
impl Bass {
    fn new(sr: f32) -> Self {
        Self { pulse: Trigger::default(), edges: Edges::new(0.015e-6, 100e3, 4.7e3, true, sr), t: [0.0; 2], timer: 15.0, again: 0.0, slow: 0.0, tone: Pole::default(), dc: Default::default() }
    }
    fn next(&mut self, tone: Knob, decay: Knob, level: Knob, sr: f32) -> f32 {
        const C: f64 = 0.015e-6;
        let pulse = self.pulse.next();
        let plus = self.edges.next(pulse) as f64;
        // Q41 empties C38 while the pulse is there; then it fills through 1M until Q42 conducts, at the voltage of a junction
        if pulse > 2.0 { self.timer = 0.0 } else { self.timer += (15.0 - self.timer) / (0.1 * sr) }
        let up = self.timer < DIODE;
        // C39 is held at a diode's voltage on its other side while Q42 is off; it falls by the supply when that conducts
        if up { self.again = 14.4 } else { self.again -= self.again / (0.033 * sr) }
        let again = if up { DIODE as f64 } else { -self.again as f64 };

        let vr = 500e3 * decay.at as f64 + 100.0;
        let across = 1.0 / (1.0 / 47e3 + 1.0 / vr);
        let flow = |[a, b]: [f64; 2], slow: f64| {
            let (mid, out) = (a + plus, a + b + plus);
            let back = (out / 47e3 + slow / vr) * across;
            let leg = if up { mid / 6.8e3 } else {
                const ALPHA: f64 = 14.315;
                let leak = -(-ALPHA * (mid + 0.556)).min(300.0).exp().ln_1p() * 1.4765e-5 / ALPHA;
                (mid + 47e3 * leak) / 53.8e3
            };
            let i = -(a + b) / 1e6;
            ([i / C, (i + leg + (mid + back) / 470e3 + (mid - again) / 1e6) / C], (back - slow) / (vr * 33e-6))
        };
        let h = 1.0 / sr as f64;
        let add = |[a, b]: [f64; 2], [x, y]: [f64; 2], k: f64| [a + x * k, b + y * k];
        let (k1, s1) = flow(self.t, self.slow);
        let (k2, _) = flow(add(self.t, k1, 0.5 * h), self.slow);
        let (k3, _) = flow(add(self.t, k2, 0.5 * h), self.slow);
        let (k4, _) = flow(add(self.t, k3, h), self.slow);
        for i in 0..2 { self.t[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) }
        self.slow += h * s1;
        // its op-amp goes no further than its supply lets it, however often it is struck
        let stop = AMP as f64 - plus;
        let far = self.t[0] + self.t[1];
        self.t[1] += far.clamp(-AMP as f64 - plus, stop) - far;

        let out = (self.t[0] + self.t[1] + plus) as f32;
        let r = 10e3 * tone.audio + 1.0;
        let y = self.tone.low(out, (220.0 + r * 10e3 / (r + 10e3)) * 0.1e-6, sr);
        let [a, b] = &mut self.dc;
        b.high(a.high(y, 0.047, sr) * level.audio * 100.0 / 182.0, 0.08, sr)
    }
}

/// A tom, or with other capacitors a conga. Two germanium diodes short part of its tuning resistor while it is loud, so it starts sharp.
#[derive(Clone)]
pub struct Tom {
    pulse: Trigger,
    edges: [Edges; 2],
    share: [f32; 2],
    /// The tom and the conga, each with its diodes; the first two moving parts are TUNING's track on either side of its wiper.
    body: [Module<2, 4, 1, 0, 1>; 2],
    conga: bool,
    /// C72: how loud the noise is that stands for the room; it is only behind the toms.
    room: f32,
    fill: f32,
    empty: f32,
    noise: Pole,
    level: Level,
    dc: Pole,
    parts: TomParts,
}
/// What differs between the three. Ohms, and microfarads.
#[derive(Clone, Copy)]
struct TomParts {
    /// C73; the resistors at the plus input, and the one the conga has besides.
    edge: f64,
    down: f64,
    conga_down: f64,
    /// The bridged T's capacitors in the conga, and what the tom adds.
    a: (f64, f64),
    b: (f64, f64),
    /// C72, C74, C75.
    room: f64,
    room_high: f64,
    room_low: f64,
}
const LOW: TomParts = TomParts { edge: 0.0068, down: 4.7e3, conga_down: 1.5e3, a: (0.056, 0.0), b: (0.012, 0.047), room: 0.039, room_high: 0.047, room_low: 0.018 };
const MID: TomParts = TomParts { edge: 0.0027, down: 6.8e3, conga_down: 2.2e3, a: (0.027, 0.0082), b: (0.012, 0.027), room: 0.033, room_high: 0.033, room_low: 0.015 };
const HIGH: TomParts = TomParts { edge: 0.0027, down: 5.6e3, conga_down: 1.5e3, a: (0.027, 0.0), b: (0.0056, 0.022), room: 0.033, room_high: 0.027, room_low: 0.01 };

/// A germanium diode: amperes, and volts for each factor e.
const GERMANIUM: (f64, f64) = (1e-6, 1.5 * 0.02585);

impl Tom {
    fn new(p: TomParts, sr: f32) -> Self {
        let body = [false, true].map(|conga| {
            let plus = |(a, b): (f64, f64)| (a + if conga { 0.0 } else { b }) * 1e-6;
            let mut c = Circuit::default();
            let input = c.source();
            let (mid, out, _) = bridged_t(&mut c, input, 820e3, plus(p.a), plus(p.b));
            let (minus, back, wiper, end) = (c.node(), c.node(), c.node(), c.node());
            c.resistor(out, minus, 33e3);
            c.resistor(minus, back, 33e3);
            c.amplifier(GROUND, minus, back);
            c.resistor(back, mid, 820e3);
            c.resistor(mid, wiper, 1e3);
            c.swept(end, wiper, 250.0);
            c.swept(wiper, GROUND, 250.0);
            // moving and bending parts alone don't determine a node; this is nothing beside the track
            c.resistor(end, wiper, 1e9);
            c.diode(mid, end, GERMANIUM.0, GERMANIUM.1);
            c.diode(end, mid, GERMANIUM.0, GERMANIUM.1);
            Module::new(&c, [In::Volts(input)], [], [Out::Volts(back, GROUND)], sr as f64)
        });
        let ohms = [p.down, p.down * p.conga_down / (p.down + p.conga_down)];
        Self {
            pulse: Trigger::default(),
            edges: ohms.map(|r| Edges::new((p.edge * 1e-6) as f32, 1e9, 22e3 + r as f32, true, sr)),
            share: ohms.map(|r| (r / (22e3 + r)) as f32),
            body, conga: false, room: 0.0,
            fill: 1.0 - (-1.0 / (4.7e3 * p.room as f32 * 1e-6 * sr)).exp(), empty: (-1.0 / (2.2e6 * p.room as f32 * 1e-6 * sr)).exp(),
            noise: Pole::default(), level: Level::new(0.001e-6), dc: Pole::default(), parts: p,
        }
    }
    fn next(&mut self, pink: f32, conga: bool, tuning: Knob, level: Knob, sr: f32) -> f32 {
        let k = conga as usize;
        if conga != self.conga {
            self.conga = conga;
            self.body[k].reset();
        }
        let pulse = self.pulse.next();
        let input = self.edges[k].next(pulse) * self.share[k];
        let f = &mut self.body[k];
        let at = tuning.at.clamp(0.0, 1.0) as f64;
        f.size(0, 1.0 / (500.0 * at + 1.0));
        f.size(1, 1.0 / (500.0 * (1.0 - at) + 1.0));
        let body = f.process([input as f64])[0] as f32;

        // Q52 has no supply for its base but C72, so its gain ends when that is empty
        self.room += (pulse - DIODE - self.room).max(0.0) * self.fill;
        self.room *= self.empty;
        let p = &self.parts;
        let mut room = 0.0;
        if !conga {
            // once C72 is under a junction's voltage, the noise has to lift the base by the rest
            let spare = self.room - DIODE;
            let base = (spare / if spare > 0.0 { 2.2e6 } else { 36e3 } + pink * 0.18 / 36e3).max(0.0);
            let y = 4.7e3 * (300.0 * base).min(3e-3);
            let high = self.dc.high(y, 15.7e3 * p.room_high as f32 * 1e-6, sr) * 0.82;
            room = self.noise.low(high, 21e3 * p.room_low as f32 * 1e-6, sr) * 0.82;
        }
        self.level.next(body - room, level, sr)
    }
}

/// The rim shot, two tones that chop a very short envelope; and the claves, the higher of them by itself with more ring.
#[derive(Clone)]
pub struct Rim {
    pulse: Trigger,
    edges: [Edges; 2],
    /// The rim shot's tones and the claves'.
    tones: [Filter<2, 2>; 2],
    claves: bool,
    snap: Module<6, 4, 3, 0, 2>,
    /// Volts across the envelope's capacitor.
    held: f64,
    level: Level,
    /// C113, at the gate of the transistor that shorts LEVEL except after a pulse. Without it the claves would ring on.
    gate: f32,
}
impl Rim {
    fn new(sr: f32) -> Self {
        let tones = [false, true].map(|claves| {
            let mut c = Circuit::default();
            let (pa, pb) = (c.source(), c.source());
            let (ma, a, _) = bridged_t(&mut c, pa, 1e6, 0.0047e-6, 0.0047e-6);
            c.resistor(ma, GROUND, 5.6e3);
            let (mb, b, _) = bridged_t(&mut c, pb, 820e3, 0.0022e-6, if claves { 0.0022e-6 } else { 0.0044e-6 });
            c.resistor(mb, GROUND, 1e3);
            let (minus, back, mix) = (c.node(), c.node(), c.node());
            c.resistor(b, minus, 33e3);
            c.resistor(minus, back, 33e3);
            c.amplifier(GROUND, minus, back);
            // 390k, and a little more for what the op-amp loses: exactly 390k would never stop ringing
            if claves { c.resistor(back, mb, 420e3) }
            c.resistor(a, mix, 220e3);
            c.resistor(back, mix, 22e3);
            c.resistor(mix, GROUND, 10e3);
            let out = into_level(&mut c, back, 0.01e-6, 230e3);
            c.build([pa, pb], [mix, out], sr as f64)
        });
        let mut c = Circuit::default();
        let (sound, supply, e, f, x, base, a) = (c.source(), c.source(), c.node(), c.node(), c.node(), c.node(), c.node());
        // the chopper of this one is wired otherwise: D63 is before its collector and what follows, which can swing above the envelope
        let chop = Chop { bias: 2.2e6, farads: 10e-6, source: 6.5e3, emitter: 0.0 };
        c.capacitor(base, a, chop.farads);
        c.resistor(a, sound, chop.source);
        c.resistor(supply, base, chop.bias);
        c.capacitor(x, base, Chop::WITHIN);
        c.emptied(x, base);
        let [amperes, gain, reverse] = Chop::TRANSISTOR;
        c.npn(base, x, GROUND, amperes, gain, reverse);
        c.capacitor(e, GROUND, 0.47e-6);
        c.resistor(e, f, 10e3);
        c.diode(f, x, Chop::DIODE[0], Chop::DIODE[1]);
        let (b, y) = followed_high_pass(&mut c, x, 0.0047e-6, 10e3, 330e3);
        // an accent drives Q63 up to the supply, where its base lets go of it
        c.diode(b, supply, amperes, 0.02585);
        // R324 is drawn without a value: this is what R319 beside it has, and with it the levels are near the notes' table
        let out = into_level(&mut c, y, 0.01e-6, 230e3);
        Self {
            pulse: Trigger::default(),
            edges: [Edges::new(0.01e-6, 1e9, 36.3e3, false, sr), Edges::new(0.001e-6, 1e9, 14.5e3, false, sr)],
            tones, claves: false, snap: chop.charged(Module::new(&c, [In::Volts(sound), In::Volts(supply), In::Amps(e)], [], [Out::Volts(e, GROUND), Out::Volts(out, GROUND)], sr as f64), 0, sr),
            held: 0.0, level: Level::new(22e-12), gate: 0.0,
        }
    }
    fn next(&mut self, claves: bool, level: Knob, sr: f32) -> f32 {
        let k = claves as usize;
        if claves != self.claves {
            self.claves = claves;
            self.tones[k].reset();
        }
        let pulse = self.pulse.next();
        let [a, b] = &mut self.edges;
        let x = [(a.next(pulse) - DIODE).max(0.0) * 10.0 / 57.0, (b.next(pulse) - DIODE).max(0.0) * 10.0 / 43.0];
        let [mix, clave] = self.tones[k].process(x);
        let snap;
        [self.held, snap] = self.snap.process([mix as f64, Chop::SUPPLY, charge(pulse - DIODE, self.held as f32, 1e3) as f64]);
        self.gate = if pulse > 2.0 { -15.0 } else { self.gate * (1.0 - 1.0 / (15e-3 * sr)) };
        // from pinch-off on it conducts, up to some 2 mS
        let on = (1.0 + self.gate / PINCH).max(0.0);
        let r = 100e3 * level.audio;
        let short = Knob { at: 0.0, audio: r / (1.0 + r * 2e-3 * on * on) / 100e3 };
        self.level.next(if claves { clave } else { snap as f32 }, short, sr)
    }
}

/// The gate voltage that shuts a 2SK30A of the Y grade.
const PINCH: f32 = 2.5;

/// The hand clap: noise around 1 kHz, let through in three quick bursts and a longer one, and a duller tail for the room.
#[derive(Clone)]
pub struct Clap {
    pulse: Trigger,
    band: Filter<1, 1>,
    saw: Saw,
    /// Q71 and Q72: how much of their current passes on to the amplifier.
    share: Module<0, 2, 4, 0, 1>,
    /// Across C143, which makes accents louder.
    loud: f32,
    room: Module<5, 2, 3, 0, 2>,
    /// Across C139, which holds the tail's envelope.
    tail: f64,
    high: [Pole; 2],
    level: Level,
}
/// C144, which Q73 pulls down to the supply and which then climbs: each fall is a hand.
#[derive(Clone)]
struct Saw {
    volts: f32,
    /// Seconds left of the 30 ms in which it starts again whenever it has climbed far enough, and of Q73's being on.
    window: f32,
    on: f32,
}
impl Saw {
    const FARADS: f32 = 0.47e-6;
    /// Q73 pulls down through R367; R368 and what follows it hang on the transistor's side, so that they are down at once.
    const LOW: f32 = -14.93;
    const FALL: f32 = 330.0 * Self::FARADS;
    /// Where the comparator turns Q73 on, and how long C142 keeps it on after that; at the end of the 30 ms C141 does it once more, for less long.
    const TOP: f32 = -10.0;
    const HOLD: f32 = 0.35e-3;
    const LAST: f32 = 0.219e-3;
    fn hit(&mut self) {
        self.window = PULSE_S + 0.02967;
    }
    /// Volts where R368 begins.
    #[inline]
    fn next(&mut self, sr: f32) -> f32 {
        let h = 1.0 / sr;
        let mut amps = -self.volts / (470e3 + 15e3);
        if self.window > 0.0 {
            self.window -= h;
            if self.volts > Self::TOP { self.on = Self::HOLD }
            if self.window <= 0.0 { self.on = Self::LAST }
            // through R365 and D71
            amps += (-0.5 - self.volts).max(0.0) / 82e3;
        }
        self.volts += amps * h / Self::FARADS;
        if self.on > 0.0 {
            self.on -= h;
            self.volts += (Self::LOW - self.volts) * (1.0 - (-h / Self::FALL).exp());
            Self::LOW
        } else { self.volts }
    }
}
impl Clap {
    /// A small transistor: its saturation current, and collector for base current.
    const TRANSISTOR: [f64; 2] = [1e-14, 210.0];
    /// What is left across C139 and C138 long after a stroke: too little for Q70 to pass anything on. A clap on empty ones has no tail unless it is
    /// accented, but that is only the first after the machine was built.
    const LEFT: f64 = 0.32;
    fn new(sr: f32) -> Self {
        let rate = sr as f64;
        let mut c = Circuit::default();
        let n = c.source();
        let (mid, out, _) = bridged_t(&mut c, GROUND, 100e3, 0.0047e-6, 0.0047e-6);
        c.resistor(n, mid, 27e3);
        c.capacitor(n, mid, 0.0018e-6);
        c.resistor(mid, GROUND, 10e3);
        let band = c.build([n], [out], rate);

        let share = {
            let mut c = Circuit::default();
            let [saw, loud, plus, trimmer] = [0; 4].map(|_| c.source());
            let (e, a, b, y) = (c.node(), c.node(), c.node(), c.node());
            c.resistor(plus, e, 15e3);
            c.resistor(a, GROUND, 2.2e3);
            c.resistor(loud, a, 330e3);
            // R370 and what TM3 adds
            c.resistor(trimmer, a, 47e3 + 2.2e3);
            c.resistor(saw, b, 470e3);
            c.resistor(b, GROUND, 15e3);
            // R374's end at the amplifier's control pin is some volts further down, which such a transistor doesn't mind
            c.resistor(y, GROUND, 10e3);
            let [amperes, gain] = Self::TRANSISTOR;
            const VT: f64 = 0.02585;
            c.junction(e, a, &[(e, GROUND, 1.0), (e, a, 1.0 / gain)], amperes, VT);
            c.junction(e, b, &[(e, y, 1.0), (e, b, 1.0 / gain)], amperes, VT);
            Module::new(&c, [saw, loud, plus, trimmer].map(In::Volts), [], [Out::Volts(y, GROUND)], rate)
        };

        let mut c = Circuit::default();
        let (x, plus) = (c.source(), c.source());
        let (first, second, a, base, coll, e, over, sum, out) = (c.node(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
        c.capacitor(first, GROUND, 0.018e-6);
        // D69 fills it within a few samples, and would keep what a step of the second order overshoots
        c.emptied(first, GROUND);
        c.capacitor(second, GROUND, 0.047e-6);
        c.resistor(first, second, 1e6);
        c.resistor(second, base, 1e6);
        c.resistor(x, a, 15e3);
        c.resistor(a, GROUND, 680.0);
        c.capacitor(base, a, 0.033e-6);
        c.resistor(plus, coll, 10e3);
        c.capacitor(coll, GROUND, 0.018e-6);
        c.resistor(e, GROUND, 330.0);
        c.capacitor(coll, over, 0.0047e-6);
        c.resistor(over, sum, 47e3);
        c.resistor(sum, out, 100e3);
        c.amplifier(GROUND, sum, out);
        let [amperes, gain] = Self::TRANSISTOR;
        c.npn(base, coll, e, amperes, gain, 4.0);
        let mut room = Module::new(&c, [In::Volts(x), In::Volts(plus), In::Amps(first)], [], [Out::Volts(first, GROUND), Out::Volts(out, GROUND)], rate);
        for (i, steps, farads, volts) in [(0, 1.0, 0.018e-6, Self::LEFT), (1, 2.0, 0.047e-6, Self::LEFT), (2, 2.0, 0.033e-6, Self::LEFT), (3, 2.0, 0.018e-6, 15.0), (4, 2.0, 0.0047e-6, 15.0)] {
            room.charge(i, steps * farads * rate * volts);
        }
        room.begins_here();
        Self { pulse: Trigger::default(), band, saw: Saw { volts: 0.0, window: 0.0, on: 0.0 }, share, loud: 0.0, room, tail: Self::LEFT, high: Default::default(), level: Level::new(220e-12) }
    }
    fn hit(&mut self, volts: f32, sr: f32) {
        self.pulse.hit(volts, sr);
        self.saw.hit();
    }
    fn next(&mut self, noise: f32, level: Knob, sr: f32) -> f32 {
        const VT: f32 = 0.02585;
        let h = 1.0 / sr;
        let pulse = self.pulse.next();
        let [x] = self.band.process([noise]);

        // Q69 and then a diode each on the way to C143 and C139
        self.loud += (pulse - 1.06 - self.loud).max(0.0) * (h / 0.02e-3).min(1.0) - self.loud * h / 0.33;
        let [volts] = self.share.process([self.saw.next(sr) as f64, self.loud as f64, 15.0, TRIMMER]);
        // the BA662: its control pin's current, and the noise between its inputs
        let amps = volts as f32 / 10e3;
        let [a, b] = &mut self.high;
        let v = a.high(x, 0.88e-3, sr) / 40.0;
        let y = 82e3 * amps * (v / (2.0 * VT)).tanh();
        let clap = b.high(y.clamp(-13.0, 13.0), 0.1e-3, sr);

        let fill = (pulse as f64 - 0.95 - self.tail).max(0.0) * 0.018e-6 * (sr as f64).min(5e4);
        let room;
        [self.tail, room] = self.room.process([x as f64, 15.0, fill]);
        self.level.next(clap + room as f32, level, sr)
    }
}
/// The hand clap's trimmer, set as the notes say: for 6 V from peak to peak with the level turned up. Volts at its wiper.
const TRIMMER: f64 = -9.75;

/// The maracas: chopped noise that swells for as long as C135 keeps Q67 on, and then stops.
#[derive(Clone)]
pub struct Maracas {
    pulse: Trigger,
    /// Across C135, and across C134 with the supply taken off: how far the noise may swing.
    on: f32,
    open: f32,
    out: Module<7, 3, 3, 0, 1>,
    level: Level,
}
impl Maracas {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (e, x, p) = (c.source(), c.node(), c.node());
        let chop = Chop { bias: 1e6, farads: 0.047e-6, source: 6.8e3, emitter: Chop::EMITTER };
        let [sound, supply] = chop.wire(&mut c, x);
        c.resistor(e, x, 10e3);
        c.capacitor(x, GROUND, 50e-12);
        c.capacitor(x, p, 0.01e-6);
        c.resistor(p, GROUND, 15e3);
        let y = follower_high_pass(&mut c, p, 0.001e-6, 3.3e3, 68e3);
        let out = into_level(&mut c, y, 0.01e-6, 100e3);
        Self { pulse: Trigger::default(), on: 0.0, open: 0.0, out: chop.charged(Module::new(&c, [sound, supply, In::Volts(e)], [], [Out::Volts(out, GROUND)], sr as f64), 0, sr), level: Level::new(220e-12) }
    }
    fn next(&mut self, noise: f32, level: Knob, sr: f32) -> f32 {
        let h = 1.0 / sr;
        let pulse = self.pulse.next();
        self.on = (self.on * (1.0 - h / 8.9e-3)).max(pulse - DIODE);
        if self.on > DIODE { self.open += (15.0 - self.open) * h / 15.5e-3 } else { self.open -= self.open * h / 3.3e-3 }
        let e = (self.open - DIODE).max(0.0);
        let [y] = self.out.process([-noise as f64, Chop::SUPPLY, e as f64]);
        self.level.next(-y as f32, level, sr)
    }
}

/// The noise of a transistor's junction. White has the roll-off of its amplifier, 1M beside 22p; what the notes call pink is white below 270 Hz.
#[derive(Clone)]
struct Hiss {
    source: Noise,
    /// A draw is held for so many samples: finer steps are to change what the circuits do with the noise, not the noise.
    hold: (u32, u32),
    white: Pole,
    /// What makes the white 130 mV, as its trimmer is set, and what it is now.
    gain: f32,
    level: f32,
    pink: Filter<1, 1>,
    dc: Pole,
}
impl Hiss {
    const TAU: f32 = 1e6 * 22e-12;
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (w, a, b, out) = (c.source(), c.node(), c.node(), c.node());
        c.resistor(w, a, 22e3);
        c.capacitor(a, out, 0.039e-6);
        c.resistor(a, b, 22e3);
        c.capacitor(b, GROUND, 0.018e-6);
        c.amplifier(b, out, out);
        // three even draws have a mean square of 1; a pole keeps k / (2 - k) of it
        let hold = (sr / 96000.0).round().max(1.0);
        let k = 1.0 / (0.5 + Self::TAU * sr / hold);
        Self { source: Noise::new(0x80808), hold: (0, hold as u32), white: Pole::default(), gain: 0.13 * ((2.0 - k) / k).sqrt(), level: 0.0, pink: c.build([w], [out], sr as f64), dc: Pole::default() }
    }
    #[inline]
    fn next(&mut self, sr: f32) -> (f32, f32) {
        if self.hold.0 == 0 {
            self.hold.0 = self.hold.1;
            let x = self.source.next() + self.source.next() + self.source.next();
            self.level = self.gain * self.white.low(x, Self::TAU, sr / self.hold.1 as f32);
        }
        self.hold.0 -= 1;
        let white = self.level;
        let [pink] = self.pink.process([white]);
        // C71 and what follows it
        (white, self.dc.high(pink, 1.7e-3, sr))
    }
}

/// Six square waves that never stop, and two bands of their sum: what the cymbal, the hi-hats and the cowbell are made of.
#[derive(Clone)]
pub struct Metal {
    phase: [f32; 6],
    bands: Filter<1, 2>,
}
/// What a sample of them is: the two for the cowbell, 0 to 1, and the high and the low band, in volts.
#[derive(Clone, Copy, Default)]
pub struct Metals {
    bell: [f32; 2],
    high: f32,
    low: f32,
}
/// The last two are the cowbell's, which have trimmers; the rest follow from their parts (F-324).
pub const PITCHES: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 800.0, 540.0];
/// How much of a cycle they are high.
const DUTY: f32 = 0.4798;

/// Rounds a jump of 1 that was `t` cycles ago, or is `-t` ahead, so that it folds back little.
#[inline]
fn round_edge(t: f32, dt: f32) -> f32 {
    let t = if t > 0.5 { t - 1.0 } else { t };
    if t.abs() >= dt { return 0.0 }
    let x = t / dt;
    if x >= 0.0 { -0.5 * (1.0 - x) * (1.0 - x) } else { 0.5 * (1.0 + x) * (1.0 + x) }
}

impl Metal {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let sum = c.source();
        let mut band = |farads: f64, ohms: f64, t: f64, leg: f64| {
            let (mid, out, minus) = bridged_t(&mut c, GROUND, 82e3, t, t);
            c.resistor(mid, GROUND, leg);
            let a = c.node();
            c.capacitor(sum, a, farads);
            c.resistor(a, minus, ohms);
            out
        };
        let (high, low) = (band(0.001e-6, 22e3, 0.0033e-6, 560.0), band(0.0033e-6, 33e3, 0.0068e-6, 560.0));
        Self { phase: [0.0, 0.31, 0.67, 0.12, 0.83, 0.45], bands: c.build([sum], [high, low], sr as f64) }
    }
    fn next(&mut self, sr: f32) -> Metals {
        let mut x = [0.0; 6];
        for ((x, phase), hz) in x.iter_mut().zip(&mut self.phase).zip(PITCHES) {
            let dt = hz / sr;
            *phase += dt;
            if *phase >= 1.0 { *phase -= 1.0 }
            let fall = *phase - DUTY;
            *x = (*phase < DUTY) as u8 as f32 + round_edge(*phase, dt) - round_edge(if fall < 0.0 { fall + 1.0 } else { fall }, dt);
        }
        // 5 V through 120k each into 1k
        let [high, low] = self.bands.process([0.0397 * (x.iter().sum::<f32>() - 6.0 * DUTY)]);
        Metals { bell: [x[4], x[5]], high, low }
    }
}

/// The cowbell: two of the six chop an envelope that falls fast and then slowly.
#[derive(Clone)]
pub struct Bell {
    pulse: Trigger,
    body: Filter<3, 4>,
    vca: [Swing; 2],
    dc: Pole,
}
/// The current that an oscillator lets through a transistor. It is on or off, so the edges are rounded here rather than at the base, where they
/// would come out steep again and fold back.
#[inline]
fn chopped(vca: &mut Swing, x: f32, open: f32, ohms: f32) -> f32 {
    let on = x > 0.0;
    -vca.next(0.3125 * (on as u8 as f32 - DUTY), open, ohms) * if on { x } else { 1.0 }
}
impl Bell {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (e, s) = (c.node(), c.node());
        c.capacitor(e, GROUND, 0.47e-6);
        c.resistor(e, s, 33e3);
        c.capacitor(s, GROUND, 1e-6);
        let (mid, out, _) = bridged_t(&mut c, GROUND, 470e3, 0.01e-6, 0.0033e-6);
        c.resistor(mid, GROUND, 2.2e3);
        let x = [0; 2].map(|_| {
            let (x, a) = (c.node(), c.node());
            c.resistor(e, x, 100e3);
            c.resistor(x, a, 10e3);
            c.capacitor(a, mid, 0.0022e-6);
            x
        });
        Self { pulse: Trigger::default(), body: c.build([e, x[0], x[1]], [e, x[0], x[1], out], sr as f64), vca: [0; 2].map(|_| Swing::new(470e3, 10e-6, 2.1e3, sr)), dc: Pole::default() }
    }
    fn next(&mut self, m: Metals, level: Knob, sr: f32) -> f32 {
        let pulse = self.pulse.next();
        let mut i = [0.0; 3];
        let [e, a, _, _] = self.body.outputs(i);
        i[0] = charge(pulse - DIODE, e, 1e3);
        i[1] = chopped(&mut self.vca[0], m.bell[0], a, self.body.through(1, 1));
        let [_, _, b, _] = self.body.outputs(i);
        i[2] = chopped(&mut self.vca[1], m.bell[1], b, self.body.through(2, 2));
        let [.., y] = self.body.outputs(i);
        self.body.advance(i);
        // LEVEL is a divider here
        self.dc.high(y * level.audio * 5.0 / 13.2, 0.55e-3, sr)
    }
}

/// What chops the metal, in the cymbal and both hi-hats.
const METAL: Chop = Chop { bias: 2e6, farads: 0.022e-6, source: 0.0, emitter: Chop::EMITTER };

/// The cymbal: three bands with an envelope each. DECAY is the low one's, and TONE leans from the low ones to the high one.
#[derive(Clone)]
pub struct Cymbal {
    pulse: Trigger,
    /// C41, which DECAY empties.
    low: f32,
    high: Module<8, 3, 4, 0, 2>,
    mid: Module<7, 3, 4, 0, 2>,
    dull: Module<6, 3, 3, 0, 1>,
    /// Volts across the first two's own envelopes.
    held: [f64; 2],
    tone: Dial<3, 1>,
    level: Level,
}
impl Cymbal {
    fn new(sr: f32) -> Self {
        // charge at e, a voltage from the low envelope at s, and the transistor at x
        let high = {
            let mut c = Circuit::default();
            let (s, e, x, slow) = (c.source(), c.node(), c.node(), c.node());
            let [sound, supply] = METAL.wire(&mut c, x);
            c.capacitor(e, GROUND, 1e-6);
            c.resistor(e, slow, 22e3);
            c.capacitor(slow, GROUND, 2.2e-6);
            c.resistor(e, x, 39e3);
            c.capacitor(x, GROUND, 0.003e-6);
            let (p, a, b, minus, out) = (c.node(), c.node(), c.node(), c.node(), c.node());
            c.capacitor(x, p, 0.0033e-6);
            c.resistor(p, GROUND, 6.8e3);
            c.capacitor(p, a, 0.001e-6);
            c.capacitor(a, b, 0.001e-6);
            c.resistor(b, GROUND, 18e3);
            c.resistor(a, out, 18e3);
            c.resistor(out, minus, 39e3);
            c.resistor(minus, GROUND, 22e3);
            c.amplifier(b, minus, out);
            METAL.charged(Module::new(&c, [sound, supply, In::Volts(s), In::Amps(e)], [], [Out::Volts(e, GROUND), Out::Volts(out, GROUND)], sr as f64), 0, sr)
        };
        let mid = {
            let mut c = Circuit::default();
            let (s, e, x, f, d) = (c.source(), c.node(), c.node(), c.node(), c.node());
            let [sound, supply] = METAL.wire(&mut c, x);
            c.capacitor(e, GROUND, 1e-6);
            c.resistor(e, f, 33e3);
            c.capacitor(f, GROUND, 0.47e-6);
            c.resistor(f, x, 33e3);
            c.resistor(s, d, 33e3);
            c.resistor(d, GROUND, 10e3);
            c.resistor(d, x, 33e3);
            c.capacitor(x, GROUND, 0.003e-6);
            let (a, b, minus, out) = (c.node(), c.node(), c.node(), c.node());
            c.capacitor(x, a, 0.001e-6);
            c.capacitor(a, b, 0.001e-6);
            c.resistor(b, GROUND, 18e3);
            c.resistor(a, out, 18e3);
            c.resistor(out, minus, 39e3);
            c.resistor(minus, GROUND, 39e3);
            c.amplifier(b, minus, out);
            METAL.charged(Module::new(&c, [sound, supply, In::Volts(s), In::Amps(e)], [], [Out::Volts(e, GROUND), Out::Volts(out, GROUND)], sr as f64), 0, sr)
        };
        let dull = {
            let mut c = Circuit::default();
            // nothing charges this one: its envelope is `low`
            let (s, x, f) = (c.source(), c.node(), c.node());
            let [sound, supply] = METAL.wire(&mut c, x);
            c.resistor(s, f, 33e3);
            c.capacitor(f, GROUND, 2.2e-6);
            c.resistor(f, x, 22e3);
            c.capacitor(x, GROUND, 50e-12);
            let y = follower_high_pass(&mut c, x, 0.0015e-6, 22e3, 82e3);
            METAL.charged(Module::new(&c, [sound, supply, In::Volts(s)], [], [Out::Volts(y, GROUND)], sr as f64), 0, sr)
        };
        let tone = Dial::new(|tone| {
            let mut c = Circuit::default();
            let (h, m, l) = (c.source(), c.source(), c.source());
            let (h1, m1, l1, l2, a, b, sum) = (c.node(), c.node(), c.node(), c.node(), c.node(), c.node(), c.node());
            c.capacitor(h, h1, 0.01e-6);
            c.resistor(h1, a, 22e3);
            c.resistor(a, GROUND, 20e3 * tone + 1.0);
            c.resistor(a, sum, 22e3);
            c.capacitor(m, m1, 0.01e-6);
            c.resistor(m1, b, 10e3);
            c.resistor(b, GROUND, 2.2e3 + 20e3 * (1.0 - tone));
            c.resistor(b, sum, 15e3);
            c.capacitor(l, l1, 0.01e-6);
            c.resistor(l1, l2, 100e3);
            c.capacitor(l2, GROUND, 0.0033e-6);
            c.resistor(l2, b, 10e3);
            let out = into_level(&mut c, sum, 0.01e-6, 1.0);
            c.build([h, m, l], [out], sr as f64)
        });
        Self { pulse: Trigger::default(), low: 0.0, high, mid, dull, held: [0.0; 2], tone, level: Level::new(220e-12) }
    }
    fn next(&mut self, m: Metals, tone: Knob, decay: Knob, level: Knob, sr: f32) -> f32 {
        // Q19 follows the pulse, and a diode leads to each envelope
        let top = self.pulse.next() - 2.0 * DIODE;
        self.low = if top > self.low { self.low + (top - self.low) / (0.1e-3 * sr) } else { self.low * (1.0 - 1.0 / ((470e3 + 2e6 * decay.at) * 1e-6 * sr)) };
        let slow = (self.low - DIODE).max(0.0);
        let (sound, slow) = (m.high as f64, slow as f64);
        let [e, f] = self.held.map(|e| charge(top, e as f32, 100.0) as f64);
        let (high, mid);
        [self.held[0], high] = self.high.process([sound, Chop::SUPPLY, slow, e]);
        [self.held[1], mid] = self.mid.process([sound, Chop::SUPPLY, slow, f]);
        let [low] = self.dull.process([m.low as f64, Chop::SUPPLY, slow]);
        let [y] = self.tone.turn(tone.at).process([high, mid, low].map(|y| y as f32));
        self.level.next(METAL_TRIM * y, level, sr)
    }
}

/// The open hi-hat. Its envelope is kept until a timer that DECAY sets, or the closed one, empties it.
#[derive(Clone)]
pub struct OpenHat {
    pulse: Trigger,
    /// C62, and C60, the timer.
    e: f32,
    timer: f32,
    /// What holds Q23's base through 330k while the closed hi-hat has been struck.
    hold: f32,
    out: Module<6, 3, 3, 0, 1>,
    level: Level,
}
impl OpenHat {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (e, x) = (c.source(), c.node());
        let [sound, supply] = METAL.wire(&mut c, x);
        c.resistor(e, x, 33e3);
        c.capacitor(x, GROUND, 0.003e-6);
        let y = follower_high_pass(&mut c, x, 0.0015e-6, 2.7e3, 68e3);
        let out = into_level(&mut c, y, 470e-12, 39e3);
        Self { pulse: Trigger::default(), e: 0.0, timer: 0.0, hold: 0.0, out: METAL.charged(Module::new(&c, [sound, supply, In::Volts(e)], [], [Out::Volts(out, GROUND)], sr as f64), 0, sr), level: Level::new(220e-12) }
    }
    /// Every sample, also while it rests: `choke` is the closed hi-hat's envelope.
    #[inline]
    fn choke(&mut self, choke: f32, sr: f32) {
        // C63 empties through 330k, and through 33k while the other transistor conducts: together 55k. Both end at a junction's voltage,
        // about 0.5 V at so small a current, and until almost there Q23 can still carry the little that is left in C62
        if choke > 0.65 { self.hold = choke } else if self.hold > 0.53 { self.hold -= (self.hold - 0.5) / (55e3 * C63 * sr) }
    }
    fn next(&mut self, m: Metals, decay: Knob, level: Knob, sr: f32) -> f32 {
        let h = 1.0 / sr;
        let pulse = self.pulse.next();
        self.timer = if pulse > 2.0 { 0.0 } else { (self.timer + (15.0 - self.timer) * h / ((100e3 + 2e6 * decay.at) * 10e-6)).min(1.0) };
        self.e += charge(pulse - DIODE, self.e, 470.0) * h / 0.47e-6;
        let shut = self.timer > DIODE || self.hold > 0.53;
        self.e -= self.e * (1.0 / 1e6 + if shut { 1.0 / 100e3 } else { 0.0 }) * h / 0.47e-6;
        let e = (self.e - DIODE).max(0.0);
        let [y] = self.out.process([m.high as f64, Chop::SUPPLY, e as f64]);
        self.level.next(METAL_TRIM * y as f32, level, sr)
    }
}

#[derive(Clone)]
pub struct ClosedHat {
    pulse: Trigger,
    body: Module<7, 3, 3, 0, 2>,
    level: Level,
    /// C63's voltage, which also chokes the open one.
    e: f32,
}
impl ClosedHat {
    fn new(sr: f32) -> Self {
        let mut c = Circuit::default();
        let (e, x) = (c.node(), c.node());
        let [sound, supply] = METAL.wire(&mut c, x);
        c.capacitor(e, GROUND, C63 as f64);
        c.resistor(e, GROUND, 330e3);
        c.resistor(e, x, 33e3);
        c.capacitor(x, GROUND, 0.003e-6);
        let y = follower_high_pass(&mut c, x, 0.001e-6, 2.7e3, 68e3);
        let out = into_level(&mut c, y, 470e-12, 33e3);
        Self { pulse: Trigger::default(), body: METAL.charged(Module::new(&c, [sound, supply, In::Amps(e)], [], [Out::Volts(e, GROUND), Out::Volts(out, GROUND)], sr as f64), 0, sr), level: Level::new(220e-12), e: 0.0 }
    }
    fn next(&mut self, m: Metals, level: Knob, sr: f32) -> f32 {
        let pulse = self.pulse.next();
        let [e, y] = self.body.process([m.high as f64, Chop::SUPPLY, charge(pulse - DIODE, self.e, 470.0) as f64]);
        self.e = e as f32;
        self.level.next(METAL_TRIM * y as f32, level, sr)
    }
}

/// The eleven channels, in the order of the panel. Each has one sound at a time; five have a switch between two.
pub const CHANNELS: usize = 11;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Channel { Bass, Snare, LowTom, MidTom, HighTom, Rim, Clap, Bell, Cymbal, OpenHat, ClosedHat }
pub use Channel as Ch;
impl Channel {
    pub const ALL: [Self; CHANNELS] = [Ch::Bass, Ch::Snare, Ch::LowTom, Ch::MidTom, Ch::HighTom, Ch::Rim, Ch::Clap, Ch::Bell, Ch::Cymbal, Ch::OpenHat, Ch::ClosedHat];
}

/// Where the sound knobs and switches are.
#[derive(Clone, Copy, Default, Debug)]
pub struct Sound {
    pub level: [Knob; CHANNELS],
    /// `reversed`.
    pub bass_tone: Knob,
    pub bass_decay: Knob,
    pub snare_tone: Knob,
    pub snappy: Knob,
    /// Low, mid and high.
    pub tuning: [Knob; 3],
    pub conga: [bool; 3],
    pub claves: bool,
    pub maracas: bool,
    pub cymbal_tone: Knob,
    pub cymbal_decay: Knob,
    pub open_decay: Knob,
}

#[derive(Clone)]
pub struct Kit {
    sr: f32,
    noise: Hiss,
    metal: Metal,
    pub bass: Bass,
    snare: Snare,
    toms: [Tom; 3],
    rim: Rim,
    clap: Clap,
    maracas: Maracas,
    bell: Bell,
    cymbal: Cymbal,
    open: OpenHat,
    closed: ClosedHat,
}

impl Kit {
    /// `sr`: the rate it runs at, which is to be oversampled.
    pub fn new(sr: f32) -> Self {
        let mut kit = Self {
            sr, noise: Hiss::new(sr), metal: Metal::new(sr), bass: Bass::new(sr), snare: Snare::new(sr),
            toms: [LOW, MID, HIGH].map(|p| Tom::new(p, sr)), rim: Rim::new(sr), clap: Clap::new(sr), maracas: Maracas::new(sr), bell: Bell::new(sr),
            cymbal: Cymbal::new(sr), open: OpenHat::new(sr), closed: ClosedHat::new(sr),
        };
        // the machine has been on for a while: the capacitors before the chopping transistors are charged
        let sound = Sound::default();
        for _ in 0..(0.15 * sr) as usize { kit.next(&sound, &[true; CHANNELS]); }
        kit
    }
    /// Everything back to how `rest`, a new one, is.
    pub fn settle(&mut self, rest: &Self) {
        self.noise.settle(&rest.noise);
        self.metal.settle(&rest.metal);
        self.bass.settle(&rest.bass);
        self.snare.settle(&rest.snare);
        for (tom, rest) in self.toms.iter_mut().zip(&rest.toms) { tom.settle(rest) }
        self.rim.settle(&rest.rim);
        self.clap.settle(&rest.clap);
        self.maracas.settle(&rest.maracas);
        self.bell.settle(&rest.bell);
        self.cymbal.settle(&rest.cymbal);
        self.open.settle(&rest.open);
        self.closed.settle(&rest.closed);
    }
    /// `volts`: the trigger's height, 4 for a plain step and up to 14 for an accent.
    pub fn hit(&mut self, c: Channel, volts: f32, sound: &Sound) {
        let sr = self.sr;
        match c {
            Ch::Bass => self.bass.pulse.hit(volts, sr),
            Ch::Snare => self.snare.pulse.hit(volts, sr),
            Ch::LowTom => self.toms[0].pulse.hit(volts, sr),
            Ch::MidTom => self.toms[1].pulse.hit(volts, sr),
            Ch::HighTom => self.toms[2].pulse.hit(volts, sr),
            Ch::Rim => self.rim.pulse.hit(volts, sr),
            Ch::Clap if sound.maracas => self.maracas.pulse.hit(volts, sr),
            Ch::Clap => self.clap.hit(volts, sr),
            // a buffer on the way to the other board raises small pulses more than large ones
            _ => {
                let volts = (0.824 * volts + 3.57).min(14.0);
                match c {
                    Ch::Bell => self.bell.pulse.hit(volts, sr),
                    Ch::Cymbal => self.cymbal.pulse.hit(volts, sr),
                    Ch::OpenHat => self.open.pulse.hit(volts, sr),
                    _ => self.closed.pulse.hit(volts, sr),
                }
            }
        }
    }
    /// Samples that found no answer, and were silent.
    #[cfg(test)]
    pub fn missed(&self) -> usize {
        self.toms.iter().flat_map(|t| &t.body).map(|b| b.missed).sum::<usize>() + self.snare.missed() + self.rim.snap.missed + self.clap.share.missed + self.clap.room.missed + self.maracas.out.missed
            + self.cymbal.high.missed + self.cymbal.mid.missed + self.cymbal.dull.missed + self.open.out.missed + self.closed.body.missed
    }
    /// One sample of each channel that is `awake`, in volts at its own output jack.
    #[inline]
    pub fn next(&mut self, s: &Sound, awake: &[bool; CHANNELS]) -> [f32; CHANNELS] {
        let sr = self.sr;
        let on = |c: Channel| awake[c as usize];
        let level = |c: Channel| s.level[c as usize];
        let mut y = [0.0; CHANNELS];
        let (white, pink) = if awake[1..7].contains(&true) { self.noise.next(sr) } else { (0.0, 0.0) };
        if on(Ch::Bass) { y[0] = self.bass.next(s.bass_tone, s.bass_decay, level(Ch::Bass), sr) }
        if on(Ch::Snare) { y[1] = self.snare.next(white, s.snare_tone, s.snappy, level(Ch::Snare), sr) }
        for (i, tom) in self.toms.iter_mut().enumerate() {
            if awake[2 + i] { y[2 + i] = tom.next(pink, s.conga[i], s.tuning[i], s.level[2 + i], sr) }
        }
        if on(Ch::Rim) { y[5] = self.rim.next(s.claves, level(Ch::Rim), sr) }
        if on(Ch::Clap) {
            let l = level(Ch::Clap);
            y[6] = if s.maracas {
                // unheard, the clap's capacitors run on as in the original, or its next stroke would start late
                if self.clap.saw.volts < -1.0 { self.clap.next(white, l, sr); }
                self.maracas.next(white, l, sr)
            } else { self.clap.next(white, l, sr) };
        }
        self.open.choke(if on(Ch::ClosedHat) { self.closed.e } else { 0.0 }, sr);
        if awake[7] || awake[8] || awake[9] || awake[10] {
            let m = self.metal.next(sr);
            if on(Ch::Bell) { y[7] = self.bell.next(m, level(Ch::Bell), sr) }
            if on(Ch::Cymbal) { y[8] = self.cymbal.next(m, s.cymbal_tone, s.cymbal_decay, level(Ch::Cymbal), sr) }
            if on(Ch::ClosedHat) { y[10] = self.closed.next(m, level(Ch::ClosedHat), sr) }
            if on(Ch::OpenHat) { y[9] = self.open.next(m, s.open_decay, level(Ch::OpenHat), sr) }
        }
        y
    }
}

#[cfg(test)]
mod tests;
