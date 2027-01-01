//! The snare drum: two triangle oscillators that a trigger starts afresh and an envelope bends down, and noise in two bands.
//!
//! `control` makes the envelopes, `Triangle` the oscillators, `body` rounds them and `snares` has the noise. All that is heard ends at the input of one amplifier, which stays at
//! ground, so the two add up as numbers, and SNAPPY and LEVEL are numbers too. What the transistors' bases take is in `control` as well: a junction to ground for each.

use super::drawn::{Control, Drawn, SWING, Triangle, beside, held, into_level, takes, track, within};
use synth_dsp::{circuit::GROUND, parts::Parts};

mod body_code;
mod control_code;
mod snares_code;

/// What the inverters add to the resistor that they charge the integrators through: an estimate for three of a 4069's side by side.
const INVERTER: f64 = 500.0;
/// Volts at a transistor's base when it has come on.
const BASE: f64 = 0.6131;

pub fn list() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr83/snare.txt"))
}
// What each circuit leaves to the others. R297, R280, R290 and R293 with the transistors that they lead to are in `control` and again where they are heard.
const ACCENT: (&str, &str) = ("IC34b R240 R241 IC34a R255 R243", "the accent comes at the height that they make of it: `kit::lifted`, `Snare::next`");
const WAVES: (&str, &str) = ("R275 R262 R260 R261 C69 R263 R274 R271 R272 R264 C71 R268", "the oscillators go by their law: `Snare::next`");
const IDEAL: (&str, &str) = (
    "IC35a R250 IC35b R251 R252 R253 D57 D62 R269 IC37a R259 IC36d IC36e IC36f IC37b R258 Q44 D63 R273 IC38a R270 IC36a IC36b IC36c IC38b R267 Q45",
    "the oscillators' law has no number of theirs: op-amps are ideal, R251 and R252 alike, the inverters one resistor, transistors switches, and into op-amps and gates no current flows",
);
const SNARES: (&str, &str) = ("R286 R285 C85 R302 R301 R300 C84 IC40a C81 C80 R299 R298 C76 C75 R277 IC39a R276 R278 R279 IC39b VR9 C77 C78 R294", "the noise: `snares`");
const BODY: (&str, &str) = ("R283 D65 D66 R288 R289 R305 D69 D70 R304 R303", "the rounded triangles: `body`");

/// What VR6 is as a source, between R287 and R284: ohms above its wiper and below.
#[derive(Clone, Copy)]
struct Wiper { above: f64, below: f64, all: f64, to: f64 }
impl Wiper {
    fn of(list: &Parts) -> Self {
        let of = |name: &str| list.part(name).number();
        Self { above: of("R287"), below: of("R284"), all: of("VR6"), to: of("R249") }
    }
    /// Its volts on 15, and the siemens from there to the pitch's volts.
    fn at(&self, tune: f32) -> [f64; 2] {
        let (above, below) = (self.above + self.all * (1.0 - tune as f64), self.below + self.all * tune as f64);
        [15.0 * below / (above + below), 1.0 / (self.to + above * below / (above + below))]
    }
}
/// What the three transistors that hold the envelopes down are to the pulse's line, as resistors to ground.
fn line(list: &Parts) -> f64 {
    beside([["R265", "R266"], ["R281", "R282"], ["R292", "R296"]].map(|pair| pair.iter().map(|n| list.part(n).number()).sum()))
}

fn control(sr: f64) -> Drawn<2> {
    let (list, mut b) = (list(), list().board());
    let (trig, height) = (list.edge("TRIG"), list.part("Q41").ends[2]);
    for n in [trig, height, "wiper", "under"] { b.source(n); }
    // those transistors once more, as resistors: the circuit below has them too, so the line falls twice as fast as it should (F-1710)
    let (pulse, ohms) = (b.at("pulse"), line(&list));
    b.c.resistor(pulse, GROUND, ohms);
    let wiper = Wiper::of(&list).at(0.5);
    let r249 = list.take("R249");
    let (from, to) = (b.at(r249.other("pitch")), b.at("pitch"));
    let tune = b.c.swept(from, to, r249.number());
    let (tone, all_tone) = list.track(&mut b, "VR7", "B");
    for q in ["Q48", "Q47", "Q50", "Q51"] { takes(&list, &mut b, q) }
    within(&mut b, &["low", "c68", "d58", "c42", "charge", "b47", "b48", "b50", "b51"]);
    for n in ["b47", "late3", "late2"] { let n = b.at(n); b.c.emptied(n, GROUND) }
    list.place(&mut b, &[ACCENT, WAVES, IDEAL, SNARES, BODY, ("R287 VR6 R284", "one source with its ohms: `Wiper`"), ("IC40b VR8", "the amplifier's input stays at ground")]);
    Drawn::new(b, control_code::WRITTEN, &[(trig, 0.0), (height, 5.0), ("wiper", 1.8), ("under", -0.5)], &["pulse", "pitch", "env4", "env5", "late3", "late2"], [(tone, track(all_tone, 0.5)), (tune, wiper[1])], sr)
}
const ENVELOPES: (&str, &str) = (
    "R239 R242 Q39 R246 R244 R245 Q40 D56 R247 C66 R248 R287 VR6 R284 R249 R256 C68 D61 Q42 D60 C67 D59 VR7 R254 R257 D58 Q41 D64 C73 D68 C83 R291 C70 D67 C82 R295 C79 R266 R265 Q43 R281 R282 Q46 R292 R296 Q49",
    "the envelopes: `control`",
);

fn body(sr: f64) -> Drawn<0> {
    let (list, mut b) = (list(), list().board());
    let inputs = ["triangle1", "late3", "triangle2", "late2"].map(|n| (n, 0.0));
    for (n, _) in inputs { b.source(n); }
    within(&mut b, &["b50", "b51"]);
    into_level(&list, &mut b, "IC40b", "VR8");
    let out = list.edge("OUT");
    list.place(&mut b, &[ACCENT, WAVES, IDEAL, ENVELOPES, SNARES, ("R297 Q48 R280 Q47", SNARES.1)]);
    Drawn::new(b, body_code::WRITTEN, &inputs, &[out], [], sr)
}

/// Out of a second amplifier of its own, for the resistor that leads into the first.
fn snares(sr: f64) -> Drawn<0> {
    let (list, mut b) = (list(), list().board());
    let inputs = [(list.edge("NOISE"), 7.5), ("env4", 0.0), ("env5", 0.0)];
    for (n, _) in inputs { b.source(n); }
    for name in ["IC40a", "IC39a"] { list.ideal(&mut b, name) }
    within(&mut b, &["b48", "b47"]);
    into_level(&list, &mut b, "IC39b", "VR9");
    into_level(&list, &mut b, "IC40b", "VR8");
    let out = list.edge("OUT");
    list.place(&mut b, &[ACCENT, WAVES, IDEAL, ENVELOPES, BODY, ("R290 Q50 R293 Q51", BODY.1)]);
    Drawn::new(b, snares_code::WRITTEN, &inputs, &[out], [], sr)
}

/// What the oscillators' law takes from their parts. Both have the same, but for the integrators' capacitors.
#[derive(Clone, Copy)]
struct Law {
    wiper: Wiper,
    tone: f64,
    /// Siemens of the pulse's line to ground, in series with the one Schmitt trigger that is low, and with either of two.
    line: [f64; 2],
    /// R260 from a Schmitt trigger's output, and with R262 beside it.
    back: f64,
    grounded: f64,
    /// The upper threshold: nothing pulls then but R260 and R262.
    top: f64,
    /// Volts of the pulse's line above which Q43 is on, by R265 and R266.
    opens: f64,
    /// Where R263 with Q44 holds an integrator, in shares of its supply, upside down.
    rest: f64,
    /// What IC34a makes of the accent.
    under: f64,
}
impl Law {
    fn of(list: &Parts) -> Self {
        let of = |name: &str| list.part(name).number();
        let same = |a: &str, b: &str| { assert!(of(a) == of(b), "{a} and {b} differ, and both oscillators go by one law"); of(a) };
        let (series, line) = (same("R275", "R274"), line(list));
        let (back, ground) = (same("R260", "R272"), same("R262", "R271"));
        Self {
            top: SWING * ground / (back + ground), opens: BASE * (of("R266") + of("R265")) / of("R265"),
            wiper: Wiper::of(list), tone: of("VR7"), line: [1.0 / (series + line), 1.0 / (series + 2.0 * line)], back: 1.0 / back, grounded: 1.0 / back + 1.0 / ground,
            rest: same("R263", "R268") / (same("R261", "R264") + INVERTER), under: of("R243") / of("R255"),
        }
    }
    /// The lower threshold of a Schmitt trigger that is down, when so many are: through R274 or R275 and its diode it pulls at the line that the pulse was on, which three transistors' bases hold to ground.
    fn threshold(&self, down: f64) -> f64 {
        let line = self.line[(down > 1.0) as usize];
        -(SWING * self.back + 0.45 * line) / (self.grounded + line)
    }
}

/// The knobs as shares of their tracks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub tone: f32, pub snappy: f32 }

#[derive(Clone)]
pub struct Snare {
    control: Control<2, 6>,
    waves: [Triangle; 2],
    body: Drawn<0>,
    snares: Drawn<0>,
    /// What an oscillator's integrator goes in a sample for each volt, and the share of the way it goes while it is held.
    each: [f64; 2],
    held: [f64; 2],
    law: Law,
}
impl Snare {
    pub fn new(sr: f64) -> Self {
        let list = list();
        let of = |name: &str| list.part(name).number();
        // each integrator's resistor and capacitor, and what holds it
        let waves = [["R261", "C69", "R263"], ["R264", "C71", "R268"]].map(|w| w.map(of));
        Self {
            control: Control::new(control, sr), waves: Default::default(), body: body(sr), snares: snares(sr), law: Law::of(&list),
            each: waves.map(|[r, c, _]| 1.0 / ((r + INVERTER) * c * sr)), held: waves.map(|[_, c, r]| held(r, c, sr)),
        }
    }
    /// Volts at the output with LEVEL open. `accent`: at the emitters of the transistors that charge the envelopes.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, noise: f64, k: Knobs) -> f64 {
        let [volts, siemens] = self.law.wiper.at(k.tune);
        let [pulse, cv, env4, env5, f3, f2] = self.control.next([trigger, accent, volts, -self.law.under * accent], [track(self.law.tone, k.tone), siemens]);
        let struck = pulse > 1.0;
        let down = self.waves.map(|w| w.down as u8 as f64);
        let low = self.law.threshold(down[0] + down[1]);
        let tri: [f64; 2] = std::array::from_fn(|i| {
            let step = cv * self.each[i];
            if struck {
                self.waves[i].down = false;
                self.waves[i].held(cv * self.law.rest, self.held[i])
            } else { self.waves[i].next(step, step, low, self.law.top) }
        });
        let [body] = self.body.next([tri[0], f3, tri[1], f2]);
        let [snares] = self.snares.next([noise, env4, if pulse > self.law.opens { 0.0 } else { env5 }]);
        // the second amplifier turned it over
        body + k.snappy as f64 * snares
    }
    pub fn settle(&mut self) {
        self.control.settle();
        self.body.settle();
        self.snares.settle();
        self.waves = Default::default();
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.control.missed() + self.body.steps.missed + self.snares.steps.missed }
}

#[cfg(test)]
mod tests;
