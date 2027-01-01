//! The hand clap: four comparators make a saw of an envelope, three teeth and a long tail, and it sets how much of the noise an amplifier passes; beside it a slower envelope lets
//! a darker part of the noise through, for the room.
//!
//! The comparators only ever pull a node to -15 V or let it go, and between those moments every capacitor goes up or down by itself, so they are plain sums here. What is heard is solved.

use super::drawn::{Drawn, into_level, within};
use synth_dsp::parts::Parts;

mod sound_code;

/// Where the trimmer leaves the second base of the pair that sets the amplifier, below ground. The notes have it turned until the last clap is 2 V from top to bottom with LEVEL in the middle.
const TRIM: f64 = 0.468;
/// Where a comparator pulls to: 0.1 V above its supply, behind some 60 ohms, against the resistor to ground on its output.
fn pulled(load: f64) -> f64 { -14.9 * load / (load + 60.0) }
/// A transistor's base above -15 V.
const BASE: f64 = -14.4;
const VT: f64 = 0.02585;
/// Where the second and the third comparator turn: a third of -15 V.
const TURNS: f64 = -5.0;
/// How far C64's end goes up with the second comparator's output when that lets go.
const LETS_GO: f64 = 14.8;
/// What Q40's base gets while the fourth comparator has let go, through R222 and R221, and what R221 takes from it otherwise, in amperes.
const GETS: f64 = 0.55e-3;
const LOSES: f64 = 0.025e-3;
/// What the pair's first base sees: R224 and R238 side by side, in ohms.
const SEES: f64 = 14.5e3;
/// Q40's gain: a middling one of its type, where the solved transistors have 210.
const GAIN: f64 = 300.0;

pub fn list() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr83/clap.txt"))
}
fn sound(sr: f64) -> Drawn<0> {
    let (list, mut b) = (list(), list().board());
    let inputs = [(list.edge("NOISE"), 7.5), ("passed", 0.0), ("room", 0.0)];
    for (n, _) in inputs { b.source(n); }
    list.ideal(&mut b, "IC26b");
    // IC30's current into R237 is the same as this many volts behind it
    let r237 = list.take("R237");
    b.r("passed", r237.other("gnd"), r237.number());
    within(&mut b, &["b37"]);
    into_level(&list, &mut b, "IC28a", "VR20");
    let out = list.edge("OUT");
    list.place(&mut b, &[
        ("IC26a R206 R212 R496", "the accent comes at the height that they make of it: `kit::lifted`"),
        ("R229 C62 R227 R228 R220 C65 R225 C63 R222 R221 R223 C64 R226", "the teeth and the tail of the saw are sums: `Clap::next`"),
        ("R215 R216 Q35 R210 R211 Q36 R213 R218 IC29a IC29b IC29c IC29d D54 Q40 D55", "no sum has a number from them: the trigger counts as on above 1.5 V, and what comparators, diodes and Q40 do is typed (`pulled`, `GAIN`, drops of 0.45 and 0.6 V)"),
        ("R219 R217 R214 R230 R494 TM", "what they set is typed, as `TURNS` and `TRIM`, and a test holds it against them"),
        ("R235 R224 R238 Q38a Q38b IC30", "the amplifier goes by its law: `Clap::next`"),
        ("R236", "the amplifier takes no current there"),
        ("C59 R233 C61", "the room's envelope is a sum: `Clap::next`"),
        ("D52 D53", "no sum has a number from them: their drops are typed, 0.6 and 0.55 V"),
    ]);
    Drawn::new(b, sound_code::WRITTEN, &inputs, &[out, "in"], [], sr)
}

/// What the sums take from the parts, in seconds, volts and ohms.
#[derive(Clone, Copy)]
struct Law {
    /// C62 with R229, and where the first comparator pulls it.
    window: f64,
    opens: f64,
    /// C64 with what it empties through.
    last: f64,
    /// C65 filling through R220, and its farads.
    rises: f64,
    saw: f64,
    /// What the fourth comparator compares with while the window is open, and its output's volts up and down.
    against: f64,
    high: f64,
    down: f64,
    /// C63 with R225.
    tooth: f64,
    /// R226, R223, R224 with R238, and the share of the saw that these two leave; R235 and R237.
    r226: f64,
    r223: f64,
    tail: f64,
    leaves: f64,
    r235: f64,
    r237: f64,
    gain: f64,
    /// C59 and C61 with R233, and that over R234.
    before: f64,
    room: f64,
    hands: f64,
    takes: f64,
}
impl Law {
    fn of(list: &Parts) -> Self {
        let of = |name: &str| list.part(name).number();
        let tail = of("R224") + of("R238");
        Self {
            window: of("R229") * of("C62"), opens: pulled(of("R229")), last: (of("R226") + of("R227")) * of("C64"), rises: of("R220") * of("C65"), saw: of("C65"),
            against: pulled(of("R227") + of("R228")) * of("R228") / (of("R227") + of("R228")), high: BASE / of("R221") / (1.0 / of("R222") + 1.0 / of("R221")), down: pulled(of("R222")),
            tooth: of("R225") * of("C63"), r226: of("R226"), r223: of("R223"), tail, leaves: of("R238") / tail, r235: of("R235"), r237: of("R237"), gain: list.part("Q38a").of_type("gain"),
            before: of("C59"), room: of("C61"), hands: of("R233"), takes: of("R234"),
        }
    }
}

/// The capacitors' volts.
#[derive(Clone, Copy, Debug)]
struct Charges {
    /// C62, which counts the time in which the teeth come.
    window: f64,
    /// C65, the saw.
    saw: f64,
    /// C63, across the comparator that ends a tooth.
    tooth: f64,
    /// C64, whose far end hits the last tooth when the window closes.
    last: f64,
    /// C59 and C61.
    before: f64,
    room: f64,
    /// What the pair passed on last, in amperes, for its base's current.
    passes: f64,
    /// The window is open.
    open: bool,
    /// The fourth comparator has let go.
    up: bool,
    /// Volts at the amplifier's input in the last sample.
    input: f64,
}

impl Charges {
    /// Long after the last clap: the fourth comparator holds its end of C63 down, and C64 has given its charge to Q40's base.
    fn rest(law: &Law) -> Self { Self { window: 0.0, saw: 0.0, tooth: -law.down, last: BASE, before: 0.0, room: 0.0, passes: 0.0, open: false, up: false, input: 0.0 } }
}

#[derive(Clone)]
pub struct Clap {
    sound: Drawn<0>,
    at: Charges,
    law: Law,
    dt: f64,
}
impl Clap {
    pub fn new(sr: f64) -> Self {
        let law = Law::of(&list());
        Self { sound: sound(sr), at: Charges::rest(&law), law, dt: 1.0 / sr }
    }
    /// Volts at the output with LEVEL open. `accent`: at the emitters that the envelopes' height comes from.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, noise: f64) -> f64 {
        let dt = self.dt;
        let (c, law) = (&mut self.at, &self.law);
        // Q35 and Q36: the first comparator empties C62 while the trigger lasts, R229 fills it
        let struck = trigger > 1.5;
        if struck { c.window = law.opens } else { c.window -= c.window * dt / law.window }
        // the second, against R219, R217 and R214
        let was = std::mem::replace(&mut c.open, c.window < TURNS);
        if was && !c.open { c.last += LETS_GO }
        if c.open && !was { c.last = -15.5 }
        c.last += (BASE - c.last) * dt / law.last;
        // the third lets C65 rise through R220 and D54 while the window is open; R224 and R238 always do
        if c.open { c.saw += (-0.45 - c.saw).max(0.0) * dt / law.rises }
        // the fourth, against R227 and R228. Released it goes to where R222 and R221 hold it, and C63 takes its other input along
        let against = if c.open { law.against } else { 0.0 };
        let out = |up: bool| if up { law.high } else { law.down };
        // its other input goes along with it, so where it is decides when it turns
        c.up = c.tooth + out(c.up) > against;
        c.tooth += (c.saw - c.tooth - out(c.up)) * dt / law.tooth;
        // Q40 empties C65 through R223: its base's current from R221 and from R226
        let base = if c.up { GETS } else { ((c.last - BASE) / law.r226).max(0.0) - LOSES };
        let falls = ((c.saw + 14.95) / law.r223).min(GAIN * base).max(0.0);
        let foot = c.saw - law.r223 * falls;
        c.saw -= (falls + c.saw / law.tail) * dt / law.saw;
        // Q38: R235 divides between the two as their bases say
        let whole = (accent + TRIM.max(0.4) - 0.62).max(0.0) / law.r235;
        for _ in 0..3 {
            let x = (foot * law.leaves + c.passes / law.gain * SEES + TRIM) / VT;
            c.passes += 0.5 * (whole / (1.0 + x.min(60.0).exp()) - c.passes);
        }
        // D52 charges C59, R233 hands it to C61, D53 stops that below ground and R234 takes from it
        if struck { c.before += (accent - 0.6 - c.before).max(0.0) * (dt / 100e-6).min(1.0) }
        let on = (c.before - c.room) / law.hands;
        c.before -= on * dt / law.before;
        c.room += (on - (c.room - 0.55).max(0.0) / law.takes) * dt / law.room;
        let passed = -c.passes * (c.input / (2.0 * VT)).tanh() * law.r237;
        let [y, input] = self.sound.next([noise, passed, c.room]);
        self.at.input = input;
        y
    }
    pub fn settle(&mut self) {
        self.sound.settle();
        self.at = Charges::rest(&self.law);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.sound.steps.missed }
}

#[cfg(test)]
mod tests;
