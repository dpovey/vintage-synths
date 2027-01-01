//! The original's sound circuits, part by part: volts, ohms, farads and seconds, with the parts numbered as in its service notes.
//! Where the values come from, and what is simplified, is in notes/findings.md (F-320 to F-326, F-612, F-620, F-621, F-747, F-748, F-890 to F-899).
//!
//! A bridged T around an op-amp rings when it is struck: the drums. A transistor chops an envelope with a sound: everything with noise
//! or metal in it. That transistor is solved with the
//! circuit around it: `Chop`, or in cow bell, cymbal and hi-hats a part of the whole circuit in `drawn`.
//!
//! The parts are those of the lists in `circuits/drumr80`, which are read when a kit is made. What is played by a formula takes its parts from there too. A time or a share that was
//! worked out from several parts and rounded is a number here, and `the_rounded_numbers_are_those_of_the_parts` holds it to them; where it was read off a calculation of the circuit, the finding is named.

use synth_dsp::{
    Noise,
    taper::audio_taper,
    chop::Chop,
    board::{Board, VT},
    circuit::{Filter, GROUND, Node},
    parts::{LeftOut, Parts},
    solver::{In, Module, Out, Side, Which},
};

use std::sync::LazyLock;

pub mod drawn;
pub mod snare;
use drawn::Drawn;
use snare::Snare;

/// A junction that conducts.
const DIODE: f32 = 0.6;
/// How far an op-amp's output goes, on supplies of 15 V.
const AMP: f32 = 13.5;
/// How long the original's trigger pulse is.
const PULSE_S: f32 = 0.001;
/// Positions of a knob that has a circuit for each. They are close enough that turning one makes no steps.
const STOPS: usize = 64;

// the lists that are read in this file
fn noise_parts() -> Parts { Parts::read(include_str!("../../../circuits/drumr80/noise.txt")) }
fn metal_parts() -> Parts { Parts::read(include_str!("../../../circuits/drumr80/metal.txt")) }
/// `which`: `low`, `mid` or `high`.
fn tom_parts(which: &str) -> Parts { Parts::version(include_str!("../../../circuits/drumr80/tom.txt"), which) }
fn rim_parts() -> Parts { Parts::read(include_str!("../../../circuits/drumr80/rim.txt")) }
fn clap_parts() -> Parts { Parts::read(include_str!("../../../circuits/drumr80/clap.txt")) }
fn maracas_parts() -> Parts { Parts::read(include_str!("../../../circuits/drumr80/maracas.txt")) }
/// What a part has, for a formula.
fn of(list: &Parts, name: &str) -> f32 { list.part(name).number() as f32 }
/// These parts without those that they begin with, which another program has too.
fn without(names: &'static str, first: &str) -> &'static str { names.strip_prefix(first).expect("what both have comes first") }

// why parts are left out of a circuit that is solved
const LEVEL: &str = "`Level` has LEVEL's amplifier, without offsets, what comes after it, or the large capacitor beside the pot";
const RESTS: &str = "it empties the line after the pulse, which here comes from a source";
const LOADS: &str = "it loads a follower, whose output is ideal";
const ELSEWHERE: &str = "another program has it";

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
#[derive(Clone, Default)]
struct Level {
    /// LEVEL's ohms, those of the resistor beside it, and the capacitor.
    track: f32,
    beside: f32,
    farads: f32,
    z: Pole,
}
impl Level {
    /// These three in a voice's list.
    fn of(list: &Parts, parts: [&str; 3]) -> Self {
        assert_eq!(list.part(parts[0]).taper(), "A");
        let [track, beside, farads] = parts.map(|n| of(list, n));
        Self { track, beside, farads, z: Pole::default() }
    }
    #[inline]
    fn next(&mut self, x: f32, knob: Knob, sr: f32) -> f32 {
        let r = self.track * knob.audio;
        let r = r * self.beside / (r + self.beside);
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
    Hiss { source, hold, white, tau, gain, level, pink, dc }
    Metal { phase, bands }
    Tom { pulse, edges, share, body, tuning, conga, room, fill, empty, high, low, noise, level, dc }
    Rim { pulse, edges, shares, fills, tones, claves, snap, held, level, gate }
    Clap { pulse, band, saw, share, hands, loud, room, tail, high, level }
    Maracas { pulse, on, open, out, level }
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

/// The input of the amplifier that LEVEL belongs to, which stays at ground, and what it gives, in volts for 100k. It is upside down.
fn summed(b: &mut Board, minus: &'static str) -> Node {
    let (minus, out) = (b.at(minus), b.c.node());
    b.c.resistor(minus, out, 100e3);
    b.c.amplifier(GROUND, minus, out);
    out
}
/// The same the right way up.
fn into_level(b: &mut Board, minus: &'static str) -> Node {
    let out = summed(b, minus);
    let (minus, up) = (b.c.node(), b.c.node());
    b.c.resistor(out, minus, 10e3);
    b.c.resistor(minus, up, 10e3);
    b.c.amplifier(GROUND, minus, up);
    up
}

/// Charges a capacitor in a circuit through a diode: the current that flows from `x` volts into one that is at `v`.
#[inline]
fn charge(x: f32, v: f32, ohms: f32) -> f32 {
    ((x - v) / ohms).max(0.0)
}

/// A voice whose whole circuit is one of `drawn`.
macro_rules! drawn_voice { ($(#[$about:meta])* $name:ident($knobs:literal) $make:expr, $level:expr) => {
    $(#[$about])*
    #[derive(Clone)]
    pub struct $name {
        pulse: Trigger,
        all: Drawn<$knobs>,
        level: Level,
        /// What else it tells: the closed hi-hat's envelope.
        e: f32,
    }
    impl $name {
        fn new(sr: f32) -> Self {
            Self { pulse: Trigger::default(), all: $make(sr), level: $level, e: 0.0 }
        }
        fn settle(&mut self, rest: &Self) {
            self.all.settle();
            self.pulse.clone_from(&rest.pulse);
            self.level.clone_from(&rest.level);
            self.e = 0.0;
        }
    }
} }
drawn_voice! {
    /// The bass drum: its pitch jumps up for the first 5 ms and is struck again as it falls back; while it is loud, a transistor that leaks keeps it a little sharp.
    Bass(4) drawn::bass, Level::default()
}
impl Bass {
    fn next(&mut self, tone: Knob, decay: Knob, level: Knob) -> f32 {
        self.all.bass(self.pulse.next(), tone, decay, level)
    }
}

/// A tom, or with other capacitors a conga. Two germanium diodes short part of its tuning resistor while it is loud, so it starts sharp.
#[derive(Clone)]
pub struct Tom {
    pulse: Trigger,
    edges: [Edges; 2],
    share: [f32; 2],
    /// The tom and the conga, each with its diodes.
    body: [Module<2, 4, 1, 0, 1>; 2],
    /// TUNING's track on either side of its wiper, and all its ohms.
    tuning: ([Which; 2], f64),
    conga: bool,
    /// C72: how loud the noise is that stands for the room; it is only behind the toms.
    room: f32,
    fill: f32,
    empty: f32,
    /// How long C74 and C75 take.
    high: f32,
    low: f32,
    noise: Pole,
    level: Level,
    dc: Pole,
}
/// Which of the three it is: what its list calls it.
type TomParts = &'static str;
const LOW: TomParts = "low";
const MID: TomParts = "mid";
const HIGH: TomParts = "high";

/// An op-amp with a bridged T in its feedback, TUNING in the T's leg, and the diodes: from the op-amp's + input to what comes back upside down.
fn body(which: TomParts, conga: bool, sr: f32) -> (Module<2, 4, 1, 0, 1>, ([Which; 2], f64)) {
    let [mut list] = tom_parts(which).cut(["IC15b R228 C76 C89 TOM2 C78 C77 TOM R229 R227 IC15a R230 R231 VR11 D80 D81"], &[
        ("R215", RESTS), ("C73 D56 R226 R225 R224 CONGA", "`Edges`, with a fixed voltage lost in D56"),
        ("R219 D55 C72 R218 C71 R216 R217 R220 Q52 R221 C74 R223 R222 C75 TAIL", "the noise is a formula in `Tom::next`"),
        ("R232 R233", "both are 100k, which is what `Level` counts in"), ("C81", "it would take up to 2 dB from a tom (F-1695)"),
        ("IC13b R235 C83 VR10 C82 R234 R238", LEVEL),
    ]);
    let second = !conga && list.part("C89").value != "none";
    if !conga { list.as_wire("TOM", "the panel's switch, set to tom") }
    if second { list.as_wire("TOM2", "the same switch") }
    let mut b = list.board();
    let [input, minus, ring] = list.part("IC15b").ends[..] else { panic!("an op-amp has three ends") };
    let mid = list.part("C76").other(minus);
    let source = b.source(input);
    for ic in ["IC15b", "IC15a"] { list.ideal(&mut b, ic) }
    // what the switch adds lies beside them
    list.as_one(&mut b, if second { "C76 C89" } else { "C76" }, [minus, mid], |f| f.iter().sum());
    list.as_one(&mut b, if conga { "C78" } else { "C78 C77" }, [mid, ring], |f| f.iter().sum());
    let tuning = list.divider(&mut b, "VR11", "B");
    let [_, wiper, end] = list.part("VR11").ends[..] else { panic!("TUNING has a wiper") };
    // moving and bending parts alone don't determine a node; this is nothing beside the track
    b.leak(end, wiper, 1e9);
    let back = b.volts(list.part("IC15a").ends[2]);
    list.place(&mut b, if conga { &[("C89 TOM2 C77 TOM", "the panel's switch, set to conga, leaves them open")] } else { &[] });
    (Module::new(&b.c, [In::Volts(source)], [], [back], sr as f64), tuning)
}

// The noise behind a tom, in ohms and shares worked out from its parts: R218 and R221; R220 with R216 beside R217; that divider's share; what C74 and C75 see; and what R223 leaves after R221, as well as R232 after R222.
const ROOM_FED: f32 = 2.2e6;
const ROOM_LOAD: f32 = 4.7e3;
const ROOM_BASE: f32 = 36e3;
const ROOM_SHARE: f32 = 0.18;
const ROOM_HIGH: f32 = 15.7e3;
const ROOM_LOW: f32 = 21e3;
const ROOM_KEPT: f32 = 0.82;

impl Tom {
    fn new(p: TomParts, sr: f32) -> Self {
        let list = tom_parts(p);
        let r = |name: &str| list.part(name).number();
        let [(tom, tuning), (conga, also)] = [false, true].map(|conga| body(p, conga, sr));
        assert_eq!(tuning, also);
        let down = r("R225");
        let ohms = [down, down * r("R224") / (down + r("R224"))];
        let held = of(&list, "C72");
        Self {
            pulse: Trigger::default(),
            edges: ohms.map(|down| Edges::new(of(&list, "C73"), 1e9, (r("R226") + down) as f32, true, sr)),
            share: ohms.map(|down| (down / (r("R226") + down)) as f32),
            body: [tom, conga], tuning, conga: false, room: 0.0,
            fill: 1.0 - (-1.0 / (of(&list, "R219") * held * sr)).exp(), empty: (-1.0 / (of(&list, "R218") * held * sr)).exp(),
            high: ROOM_HIGH * of(&list, "C74"), low: ROOM_LOW * of(&list, "C75"),
            noise: Pole::default(), level: Level::of(&list, ["VR10", "R235", "C83"]), dc: Pole::default(),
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
        let ([below, above], all) = self.tuning;
        f.size(above, 1.0 / (all * at + 1.0));
        f.size(below, 1.0 / (all * (1.0 - at) + 1.0));
        let body = f.process([input as f64])[0] as f32;

        // Q52 has no supply for its base but C72, so its gain ends when that is empty
        self.room += (pulse - DIODE - self.room).max(0.0) * self.fill;
        self.room *= self.empty;
        let mut room = 0.0;
        if !conga {
            // once C72 is under a junction's voltage, the noise has to lift the base by the rest
            let spare = self.room - DIODE;
            let base = (spare / if spare > 0.0 { ROOM_FED } else { ROOM_BASE } + pink * ROOM_SHARE / ROOM_BASE).max(0.0);
            let y = ROOM_LOAD * (300.0 * base).min(3e-3);
            let high = self.dc.high(y, self.high, sr) * ROOM_KEPT;
            room = self.noise.low(high, self.low, sr) * ROOM_KEPT;
        }
        self.level.next(body - room, level, sr)
    }
}

/// The rim shot, two tones that chop a very short envelope; and the claves, the higher of them by itself with more ring.
#[derive(Clone)]
pub struct Rim {
    pulse: Trigger,
    edges: [Edges; 2],
    /// What R301 and R302, and R310 and R311, leave of each: the lower one's ohms and both.
    shares: [[f32; 2]; 2],
    /// R107, through which the envelope is charged.
    fills: f32,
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
// What both programs of this drawing begin with, and what each has of it.
const SHARED: &str = "C125 R326";
const TONES: &str = "C125 R326 IC21a R316 C116 C115 R315 IC20a R308 C119 C117 C118 RS1 R312 R314 R309 IC20b CL1 R313 R318 R320 R317 R319 CL2";
const SNAP: &str = "C125 R326 C24 R108 D63 C120 R321 Q62 C121 C122 R322 R325 Q63 R324 RS2";
const NEITHER: [LeftOut; 5] = [
    ("R300", RESTS), ("C111 R307 D62 R301 R302 C114 R306 D64 R310 R311 D61 R107", "`Edges` and `charge` have them, with a fixed voltage lost in the diodes"), ("R323", LOADS),
    ("Q74 R327 Q61 R305 C113 R304 C112", "what shorts LEVEL is a formula in `Rim::next`"), ("IC19a R330 C153 VR16 C126 R331 R295", LEVEL),
];
/// What the tones' mix has in series as a source, in ohms: R317, R318 and R320 beside each other, which are 6.67k.
const MIX_OHMS: f64 = 6.5e3;
/// What C111 and C114 see after them, worked out from R307, R301 and R302, and from R306, R310 and R311.
const EDGE_OHMS: [f32; 2] = [36.3e3, 14.5e3];
/// C113 with R305 and R327 beside each other.
const GATE_S: f32 = 15e-3;

/// The two tones: strikes at the op-amps' + inputs go in, the rim shot's mix and the claves at LEVEL's amplifier come out.
fn tones(claves: bool, sr: f32) -> Filter<2, 2> {
    let [n0, n1, n2, n3, n4] = NEITHER;
    let [mut list] = rim_parts().cut([TONES], &[n0, n1, n2, n3, n4, (without(SNAP, SHARED), ELSEWHERE)]);
    list.as_wire(if claves { "CL1" } else { "RS1" }, "SW11, which is set to it");
    list.as_wire("CL2", "nobody listens there in the rim shot");
    let mut b = list.board();
    let inputs = ["IC21a", "IC20a"].map(|ic| b.source(list.part(ic).ends[0]));
    for ic in ["IC21a", "IC20a", "IC20b"] { list.slow(&mut b, ic); }
    let mix = b.at(list.part("R317").other("gnd"));
    let out = into_level(&mut b, list.part("R326").other("c125"));
    list.place(&mut b, if claves { &[("C118 RS1", "SW11 leaves them open")] } else { &[("CL1 R313", "SW11 leaves them open")] });
    b.c.build(inputs, [mix, out], sr as f64)
}
/// What chops the rim shot's envelope: the mix, the supply and what charges C24 go in, C24's voltage and the rim shot at LEVEL's amplifier come out.
fn snap(sr: f32) -> Module<6, 4, 3, 0, 2> {
    let [n0, n1, n2, n3, n4] = NEITHER;
    let [mut list] = rim_parts().cut([SNAP], &[n0, n1, n2, n3, n4, (without(TONES, SHARED), ELSEWHERE)]);
    list.as_wire("RS2", "SW11, set to rim shot");
    let mut b = list.board();
    let (supply, sound, e) = (b.at("+15"), b.source("sound"), list.part("C24").other("gnd"));
    // the chopper's diode is before its collector and what follows, which can swing above the envelope
    let (chopper, c120) = (list.part("Q62").ends[0], list.part("C120"));
    let (rests, farads) = (list.numbered(&mut b, "C120", chopper), c120.number());
    b.r("sound", c120.other(chopper), MIX_OHMS);
    Chop::take(&list, &mut b, "D63", "Q62");
    list.ideal_follower(&mut b, "Q63");
    // an accent drives Q63 up to the supply, where its base lets go of it
    let q63 = list.part("Q63");
    let base = b.at(q63.ends[0]);
    b.c.diode(base, supply, q63.of_type("is"), VT);
    let out = into_level(&mut b, list.part("R326").other("c125"));
    let (held, envelope) = (b.volts(e), b.at(e));
    list.place(&mut b, &[]);
    Chop::rested(Module::new(&b.c, [In::Volts(sound), In::Volts(supply), In::Amps(envelope)], [], [held, Out::Volts(out, GROUND)], sr as f64), farads, rests, sr)
}
impl Rim {
    fn new(sr: f32) -> Self {
        let list = rim_parts();
        let share = |above, below| [of(&list, below), of(&list, above) + of(&list, below)];
        Self {
            pulse: Trigger::default(),
            edges: [("C111", EDGE_OHMS[0]), ("C114", EDGE_OHMS[1])].map(|(c, ohms)| Edges::new(of(&list, c), 1e9, ohms, false, sr)),
            shares: [share("R301", "R302"), share("R310", "R311")], fills: of(&list, "R107"),
            tones: [false, true].map(|claves| tones(claves, sr)), claves: false, snap: snap(sr),
            held: 0.0, level: Level::of(&list, ["VR16", "R330", "C153"]), gate: 0.0,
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
        let [[a2, a12], [b2, b12]] = self.shares;
        let x = [(a.next(pulse) - DIODE).max(0.0) * a2 / a12, (b.next(pulse) - DIODE).max(0.0) * b2 / b12];
        let [mix, clave] = self.tones[k].process(x);
        let snap;
        [self.held, snap] = self.snap.process([mix as f64, Chop::SUPPLY, charge(pulse - DIODE, self.held as f32, self.fills) as f64]);
        self.gate = if pulse > 2.0 { -15.0 } else { self.gate * (1.0 - 1.0 / (GATE_S * sr)) };
        // from pinch-off on it conducts, up to some 2 mS
        let on = (1.0 + self.gate / PINCH).max(0.0);
        let r = self.level.track * level.audio;
        let short = Knob { at: 0.0, audio: r / (1.0 + r * 2e-3 * on * on) / self.level.track };
        self.level.next(if claves { clave } else { snap as f32 }, short, sr)
    }
}

/// The gate voltage that shuts a 2SK30A of the Y grade. Ours here is at the far end of the grade, where `circuits/types.txt` has the middle; nothing is heard of it (F-1697).
const PINCH: f32 = 2.5;

/// The hand clap: noise around 1 kHz, let through in three quick bursts and a longer one, and a duller tail for the room.
#[derive(Clone)]
pub struct Clap {
    pulse: Trigger,
    band: Filter<1, 1>,
    saw: Saw,
    /// Q71 and Q72: how much of their current passes on to the amplifier.
    share: Module<0, 2, 4, 0, 1>,
    hands: Hands,
    /// Across C143, which makes accents louder.
    loud: f32,
    room: Module<5, 2, 3, 0, 2>,
    /// Across C139, which holds the tail's envelope.
    tail: f64,
    high: [Pole; 2],
    level: Level,
}
/// The amplifier that makes the hands, from its parts.
#[derive(Clone, Copy)]
struct Hands {
    /// Ohms to its control pin, and after it: R374 and R383.
    control: f32,
    load: f32,
    /// What R372 and R382 leave of the noise, as the one over the other, and how long C136 takes with them.
    less: f32,
    before: f32,
    /// How long C150 takes with R378, and C143 with R362.
    after: f32,
    loud: f32,
    /// C139, which a pulse fills.
    tail: f64,
}
/// C144, which Q73 pulls down to the supply and which then climbs: each fall is a hand.
#[derive(Clone)]
struct Saw {
    volts: f32,
    /// Seconds left of the 30 ms in which it starts again whenever it has climbed far enough, and of Q73's being on.
    window: f32,
    on: f32,
    /// C144; the ohms that it climbs through at last, R368 and R371, and while the hands repeat, R365; and how long it takes to fall, through R367.
    farads: f32,
    slow: f32,
    quick: f32,
    fall: f32,
}
impl Saw {
    /// Q73 pulls down through R367; R368 and what follows it hang on the transistor's side, so that they are down at once.
    const LOW: f32 = -14.93;
    /// Where the comparator turns Q73 on, and how long C142 keeps it on after that; at the end of the 30 ms C141 does it once more, for less long.
    const TOP: f32 = -10.0;
    const HOLD: f32 = 0.35e-3;
    const LAST: f32 = 0.219e-3;
    /// How long C140 takes through R350 from -15 V to the comparators' -5.
    const WINDOW: f32 = 0.02967;
    fn new(list: &Parts) -> Self {
        let [farads, quick] = ["C144", "R365"].map(|n| of(list, n));
        Self { volts: 0.0, window: 0.0, on: 0.0, farads, slow: of(list, "R368") + of(list, "R371"), quick, fall: of(list, "R367") * farads }
    }
    fn hit(&mut self) {
        self.window = PULSE_S + Self::WINDOW;
    }
    /// Volts where R368 begins.
    #[inline]
    fn next(&mut self, sr: f32) -> f32 {
        let h = 1.0 / sr;
        let mut amps = -self.volts / self.slow;
        if self.window > 0.0 {
            self.window -= h;
            if self.volts > Self::TOP { self.on = Self::HOLD }
            if self.window <= 0.0 { self.on = Self::LAST }
            // through R365 and D71
            amps += (-0.5 - self.volts).max(0.0) / self.quick;
        }
        self.volts += amps * h / self.farads;
        if self.on > 0.0 {
            self.on -= h;
            self.volts += (Self::LOW - self.volts) * (1.0 - (-h / self.fall).exp());
            Self::LOW
        } else { self.volts }
    }
}
impl Clap {
    /// What is left across C139 and C138 long after a stroke: too little for Q70 to pass anything on. A clap on empty ones has no tail unless it is
    /// accented, but that is only the first after the machine was built.
    const LEFT: f64 = 0.32;
    fn new(sr: f32) -> Self {
        let (list, rate) = (clap_parts(), sr as f64);
        let [control, load, large, small] = ["R374", "R383", "R372", "R382"].map(|n| of(&list, n));
        let hands = Hands {
            control, load, less: (large + small) / small, before: of(&list, "C136") * (large + small), after: of(&list, "C150") * of(&list, "R378"),
            loud: of(&list, "R362") * of(&list, "C143"), tail: list.part("C139").number(),
        };
        let (saw, level) = (Saw::new(&list), Level::of(&list, ["VR17", "R375", "C149"]));
        let [band, pair, room] = list.cut([
            "R332 C127 R333 IC21b R334 C128 C129", "R366 Q71 Q72 R374 R368 R371 R364 R370 R362", "C139 R348 C138 R349 R342 R346 C137 Q70 R369 R363 C146 C152 R376",
        ], &[
            ("C136 R372 R382 IC22 R381 R383 IC22b C150 R378", "the amplifier that makes the hands is a formula, `Hands`"), ("Q69 D68 D69", "a fixed voltage is lost in each, in `Clap::next`"), ("C143", "`Hands` has how long it takes"),
            ("TM3", "it stands where ours has the notes' 6 V: `TRIMMER`"),
            ("R360 R361 IC23a R350 C140 IC23b R355 R354 IC23c R365 D71 C144 R367 Q73 R356 IC23d C142 R359 R358 C141 D70 R357 R353 R352 R351", "`Saw` has the times at which the article's circuit falls (F-747)"),
            ("IC19b R375 C149 VR17 C145 R373 R296", LEVEL),
        ]);

        let band = {
            let mut b = band.board();
            let (n, out) = (b.source(band.edge("WN")), b.at(band.part("IC21b").ends[2]));
            band.ideal(&mut b, "IC21b");
            band.place(&mut b, &[]);
            b.c.build([n], [out], rate)
        };

        let share = {
            let mut b = pair.board();
            let first = pair.part("Q71").ends[0];
            let [saw, loud, trimmer] = [pair.edge("SAW-2"), pair.part("R362").other(first), pair.part("R370").other(first)].map(|n| b.source(n));
            let plus = b.at("+15");
            // R370 and what TM3 adds
            let r370 = pair.take("R370");
            b.r(r370.other(first), first, r370.number() + TRIMMER.1);
            // its end at the amplifier's control pin is some volts further down, which such a transistor doesn't mind
            let second = pair.part("Q72").ends[1];
            b.r(second, "gnd", pair.take("R374").number());
            let y = b.volts(second);
            // a PNP transistor that never saturates; Q71's collector is at the supply
            for (name, to) in [("Q71", "gnd"), ("Q72", second)] {
                let q = pair.take(name);
                let [base, to, e] = [q.ends[0], to, q.ends[2]].map(|n| b.at(n));
                b.c.junction(e, base, &[(e, to, 1.0), (e, base, 1.0 / q.of_type("gain"))], q.of_type("is"), VT);
            }
            pair.place(&mut b, &[]);
            Module::new(&b.c, [saw, loud, plus, trimmer].map(In::Volts), [], [y], rate)
        };

        let mut b = room.board();
        let (x, plus) = (b.source(room.part("R342").other(room.part("R346").other("gnd"))), b.at("+15"));
        // what is on them long after a stroke
        let charged = [("C139", "c139", 1.0, Self::LEFT), ("C138", "c138", 2.0, Self::LEFT), ("C137", "b70", 2.0, Self::LEFT), ("C146", "c70", 2.0, 15.0), ("C152", "c70", 2.0, 15.0)]
            .map(|(name, net, steps, volts)| (room.numbered(&mut b, name, net), steps * room.part(name).number() * rate * volts));
        // D69 fills it within a few samples, and would keep what a step of the second order overshoots
        let first = b.at(room.part("C139").other("gnd"));
        b.c.emptied(first, GROUND);
        let out = summed(&mut b, room.part("R376").other("c152"));
        room.place(&mut b, &[]);
        let mut room = Module::new(&b.c, [In::Volts(x), In::Volts(plus), In::Amps(first)], [], [Out::Volts(first, GROUND), Out::Volts(out, GROUND)], rate);
        for (i, x) in charged { room.charge(i, x) }
        room.begins_here();
        Self { pulse: Trigger::default(), band, saw, share, hands, loud: 0.0, room, tail: Self::LEFT, high: Default::default(), level }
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
        self.loud += (pulse - 1.06 - self.loud).max(0.0) * (h / 0.02e-3).min(1.0) - self.loud * h / self.hands.loud;
        let [volts] = self.share.process([self.saw.next(sr) as f64, self.loud as f64, 15.0, TRIMMER.0]);
        // the BA662: its control pin's current, and the noise between its inputs
        let amps = volts as f32 / self.hands.control;
        let [a, b] = &mut self.high;
        let v = a.high(x, self.hands.before, sr) / self.hands.less;
        let y = self.hands.load * amps * (v / (2.0 * VT)).tanh();
        let clap = b.high(y.clamp(-13.0, 13.0), self.hands.after, sr);

        let fill = (pulse as f64 - 0.95 - self.tail).max(0.0) * self.hands.tail * (sr as f64).min(5e4);
        let room;
        [self.tail, room] = self.room.process([x as f64, 15.0, fill]);
        self.level.next(clap + room as f32, level, sr)
    }
}
/// The hand clap's trimmer, set as the notes say: for 6 V from peak to peak with the level turned up. Volts at its wiper, and its ohms as a source. It stands at 0.35 for that;
/// in the article's circuit, which has every transistor whole, at the list's 0.33.
const TRIMMER: (f64, f64) = (-9.75, 2.2e3);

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
// Worked out from the parts: C135 with R345 and R344 beside each other; C134 through R341, and through D66 and R343.
const HOLDS_S: f32 = 8.9e-3;
const SWELLS_S: f32 = 15.5e-3;
const STOPS_S: f32 = 3.3e-3;
impl Maracas {
    fn new(sr: f32) -> Self {
        let list = maracas_parts();
        let level = Level::of(&list, ["VR17", "R375", "C149"]);
        let [list] = list.cut(["R335 C130 R336 Q65 D65 R337 C131 R338 C132 C133 R339 R340 Q68 C151 R377"], &[
            ("D67 C135 R345 R344 Q67 R343 R341 D66 C134 Q66", "the swell is a formula in `Maracas::next`"), ("R347", LOADS), ("IC19b R375 C149 VR17 C145 R373 R296", LEVEL),
        ]);
        let mut b = list.board();
        let e = b.source(list.part("R337").other(list.part("D65").ends[1]));
        // upside down, as an NPN transistor: what is +15 V in the drawing is ground here, and ground is the supply. The drawing has no resistor at Q65's emitter; without it ours would be 1 to 2 dB louder (F-748, F-1697)
        let chopped = list.take("D65").ends[1];
        list.take("Q65");
        let [bias, farads, source] = ["R336", "C130", "R335"].map(|n| list.take(n).number());
        let chop = Chop { bias, farads, source, emitter: Chop::EMITTER };
        let x = b.at(chopped);
        let [sound, supply] = chop.wire(&mut b.c, x);
        b.stray(chopped, "gnd", 50e-12);
        list.ideal_follower(&mut b, "Q68");
        let out = into_level(&mut b, list.part("R377").other("c151"));
        list.place(&mut b, &[]);
        Self { pulse: Trigger::default(), on: 0.0, open: 0.0, out: chop.charged(Module::new(&b.c, [sound, supply, In::Volts(e)], [], [Out::Volts(out, GROUND)], sr as f64), 0, sr), level }
    }
    fn next(&mut self, noise: f32, level: Knob, sr: f32) -> f32 {
        let h = 1.0 / sr;
        let pulse = self.pulse.next();
        self.on = (self.on * (1.0 - h / HOLDS_S)).max(pulse - DIODE);
        if self.on > DIODE { self.open += (15.0 - self.open) * h / SWELLS_S } else { self.open -= self.open * h / STOPS_S }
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
    /// How long C202 takes with R130.
    tau: f32,
    /// What makes the white 130 mV, as its trimmer is set, and what it is now.
    gain: f32,
    level: f32,
    pink: Filter<1, 1>,
    dc: Pole,
}
impl Hiss {
    /// How long C71 in a tom takes with what follows it, R216 beside R217 and R220.
    const AFTER_S: f32 = 1.7e-3;
    fn new(sr: f32) -> Self {
        let list = noise_parts();
        let tau = of(&list, "R130") * of(&list, "C202");
        let [list] = list.cut(["R133 C32 R132 C33 IC24b"], &[("R124 C29 R128 Q35 C31 R131 IC24a R130 C202 C200 TM4", "the white noise is made of random numbers, as loud as TM4 sets it")]);
        let mut b = list.board();
        let (w, out) = (b.source(list.edge("WN")), b.at(list.edge("PN")));
        list.ideal(&mut b, "IC24b");
        list.place(&mut b, &[]);
        // three even draws have a mean square of 1; a pole keeps k / (2 - k) of it
        let hold = (sr / 96000.0).round().max(1.0);
        let k = 1.0 / (0.5 + tau * sr / hold);
        Self { source: Noise::new(0x80808), hold: (0, hold as u32), white: Pole::default(), tau, gain: 0.13 * ((2.0 - k) / k).sqrt(), level: 0.0, pink: b.c.build([w], [out], sr as f64), dc: Pole::default() }
    }
    #[inline]
    fn next(&mut self, sr: f32) -> (f32, f32) {
        if self.hold.0 == 0 {
            self.hold.0 = self.hold.1;
            let x = self.source.next() + self.source.next() + self.source.next();
            self.level = self.gain * self.white.low(x, self.tau, sr / self.hold.1 as f32);
        }
        self.hold.0 -= 1;
        let white = self.level;
        let [pink] = self.pink.process([white]);
        // C71 and what follows it
        (white, self.dc.high(pink, Self::AFTER_S, sr))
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
/// The last two are the cowbell's, which have trimmers; the rest follow from their parts (F-324). In the order of the list: 6, 4, 5, 3, 2 and 1.
pub const PITCHES: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 800.0, 540.0];
/// How much of a cycle they are high.
const DUTY: f32 = 0.4798;
/// What one of them adds to their sum, in volts: 5 V through 120k each into 1k.
const SUM: f32 = 0.0397;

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
        let [list] = metal_parts().cut(["IC3b R59 C15 C16 R58 C11 R55 IC3a R57 C13 C14 R56 C10 R52"], &[
            ("C6 IC1a R44 TM1 C5 IC1b R45 TM2 C4 IC1c R43 C3 IC1d R42 C2 IC1e R41 C1 IC1f R40", "`PITCHES` and `DUTY` are worked out from them"), ("R50 R48 R46 R39 R37 R35 R53", "`SUM` is worked out from them"),
        ]);
        let mut b = list.board();
        let (sum, bands) = (b.source(list.part("C11").other("c11")), ["HIGH", "LOW"].map(|e| b.at(list.edge(e))));
        // at 7 kHz it counts that an op-amp is only so fast
        for ic in ["IC3b", "IC3a"] { list.slow(&mut b, ic); }
        list.place(&mut b, &[]);
        Self { phase: [0.0, 0.31, 0.67, 0.12, 0.83, 0.45], bands: b.c.build([sum], bands, sr as f64) }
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
        let [high, low] = self.bands.process([SUM * (x.iter().sum::<f32>() - 6.0 * DUTY)]);
        Metals { bell: [x[4], x[5]], high, low }
    }
}

drawn_voice! {
    /// The cow bell: two of the six chop an envelope that falls fast and then slowly. LEVEL is a divider here.
    Bell(2) drawn::bell, Level::default()
}
impl Bell {
    fn next(&mut self, m: Metals, level: Knob) -> f32 {
        self.all.bell(self.pulse.next(), m.bell, level)
    }
}
drawn_voice! {
    /// The cymbal: three bands with an envelope each. DECAY is the low one's, and TONE leans from the low ones to the high one.
    Cymbal(3) drawn::cymbal, Level::of(&drawn::cymbal_parts(), ["VR6", "R128", "C77"])
}
impl Cymbal {
    fn next(&mut self, m: Metals, tone: Knob, decay: Knob, level: Knob, sr: f32) -> f32 {
        let y = self.all.cymbal(self.pulse.next(), m, tone, decay);
        self.level.next(-y, level, sr)
    }
}
drawn_voice! {
    /// The open hi-hat. Its envelope is kept until a timer that DECAY sets, or the closed one, empties it.
    OpenHat(1) drawn::open, Level::of(&drawn::hat_parts(), ["VR7", "R159", "C79"])
}
impl OpenHat {
    /// `choke`: the closed hi-hat's envelope.
    fn next(&mut self, m: Metals, choke: f32, decay: Knob, level: Knob, sr: f32) -> f32 {
        let y = self.all.open(self.pulse.next(), m, choke, decay);
        self.level.next(-y, level, sr)
    }
}
drawn_voice! {
    ClosedHat(0) drawn::closed, Level::of(&drawn::hat_parts(), ["VR8", "R161", "C82"])
}
impl ClosedHat {
    fn next(&mut self, m: Metals, level: Knob, sr: f32) -> f32 {
        let y;
        [y, self.e] = self.all.closed(self.pulse.next(), m);
        self.level.next(-y, level, sr)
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

/// How loud a channel is in the mix, from the resistors that lead there: volts there for a volt at its own output. Read with the first kit.
pub static MIX: LazyLock<[f32; CHANNELS]> = LazyLock::new(|| {
    let [list] = Parts::read(include_str!("../../../circuits/drumr80/mixer.txt")).cut(["R5 R4 R2 R1 R3 R6 R7 R8 R9 R10 R11 R75"], &[
        ("C17 IC4a C18 C19", "the amplifier is a sum in `Voice`, and no steady voltage gets there"), ("VR1 C23 R77 IC4b R76 C22 C21 R74", "VOLUME is a gain in `Voice`, up to what the plug-in gives"),
        ("C1 R14 R13 R12", "the sockets' impedances: nothing hangs on them"),
    ]);
    ["R5", "R4", "R2", "R1", "R3", "R6", "R7", "R8", "R9", "R10", "R11"].map(|r| of(&list, "R75") / of(&list, r))
});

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
        LazyLock::force(&MIX);
        let mut kit = Self {
            sr, noise: Hiss::new(sr), metal: Metal::new(sr), bass: Bass::new(sr), snare: Snare::new(sr),
            toms: [LOW, MID, HIGH].map(|p| Tom::new(p, sr)), rim: Rim::new(sr), clap: Clap::new(sr), maracas: Maracas::new(sr), bell: Bell::new(sr),
            cymbal: Cymbal::new(sr), open: OpenHat::new(sr), closed: ClosedHat::new(sr),
        };
        // the machine has been on for a while: the capacitors before the chopping transistors are charged. Every drum that is a circuit begins there, or a new one would differ from one
        // that was reset, which goes back to where its circuit began
        let sound = Sound::default();
        for _ in 0..(0.15 * sr) as usize { kit.next(&sound, &[true; CHANNELS]); }
        kit.bass.all.begins_here();
        kit.bell.all.begins_here();
        kit.cymbal.all.begins_here();
        kit.open.all.begins_here();
        kit.closed.all.begins_here();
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
            // a buffer on the way to the other board raises small pulses more than large ones: a line through what it makes of the smallest and the largest (F-1696)
            _ => {
                let volts = 0.672 * volts + 3.79;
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
            + self.bass.all.steps.missed + self.bell.all.steps.missed + self.cymbal.all.steps.missed + self.open.all.steps.missed + self.closed.all.steps.missed
    }
    /// One sample of each channel that is `awake`, in volts at its own output jack.
    #[inline]
    pub fn next(&mut self, s: &Sound, awake: &[bool; CHANNELS]) -> [f32; CHANNELS] {
        let sr = self.sr;
        let on = |c: Channel| awake[c as usize];
        let level = |c: Channel| s.level[c as usize];
        let mut y = [0.0; CHANNELS];
        let (white, pink) = if awake[1..7].contains(&true) { self.noise.next(sr) } else { (0.0, 0.0) };
        if on(Ch::Bass) { y[0] = self.bass.next(s.bass_tone, s.bass_decay, level(Ch::Bass)) }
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
        if awake[7] || awake[8] || awake[9] || awake[10] {
            let m = self.metal.next(sr);
            if on(Ch::Bell) { y[7] = self.bell.next(m, level(Ch::Bell)) }
            if on(Ch::Cymbal) { y[8] = self.cymbal.next(m, s.cymbal_tone, s.cymbal_decay, level(Ch::Cymbal), sr) }
            if on(Ch::ClosedHat) { y[10] = self.closed.next(m, level(Ch::ClosedHat), sr) }
            if on(Ch::OpenHat) { y[9] = self.open.next(m, if on(Ch::ClosedHat) { self.closed.e } else { 0.0 }, s.open_decay, level(Ch::OpenHat), sr) }
        }
        y
    }
}

#[cfg(test)]
mod tests;
