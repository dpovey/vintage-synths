//! The bass drum: a triangle oscillator that a trigger starts afresh and an envelope bends down, rounded by two diodes, and beside it a click of the trigger and some noise.
//!
//! Three pieces that only look at each other's voltages: `control` makes the envelopes, `Triangle` the oscillator, and `sound` all that is heard. What the
//! envelopes' transistors take is in both: `control` has their bases at a junction to ground, where the amplifier's input holds their emitters.

use super::drawn::{Control, Drawn, SWING, Triangle, held, into_level, takes, track, within};
use synth_dsp::{circuit::GROUND, parts::Parts};

mod control_code;
mod sound_code;

const E3: usize = 0;
const HOLD: usize = 1;
const PULSE: usize = 2;
const E1: usize = 3;
const E2: usize = 4;

pub fn list() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr83/bass.txt"))
}
// What each circuit leaves to the others. R54, R42 and R495 with the transistors that they lead to are in both.
const ACCENT: (&str, &str) = ("IC11b R38 R37", "the accent comes at the height that they make of it: `kit::lifted`");
const WAVE: (&str, &str) = ("R27 R28 R59 C14 R51", "the oscillator goes by its law: `Bass::next`");
const IDEAL: (&str, &str) = ("R25 IC12a R29 R31 R30 R23 R24 Q10 IC12b IC13a IC13b", "the oscillator's law has no number of theirs: op-amps are ideal, Q10 is a switch with two resistors, R29 to R31 are alike, and no current flows in R25");

/// Pitch envelope, reset pulse, trigger pulse, and the envelopes of the body and of the click.
fn control(sr: f64) -> Drawn<2> {
    let (list, mut b) = (list(), list().board());
    let (trig, height) = (list.edge("TRIG"), list.part("Q4").ends[2]);
    for n in [trig, height, "square"] { b.source(n); }
    let ((tune, all_tune), (decay, all_decay)) = (list.track(&mut b, "VR2", "A"), list.track(&mut b, "VR5", "A"));
    // into an amplifier's input, which stays at ground
    let r26 = list.take("R26");
    b.r(r26.other("m12a"), "gnd", r26.number());
    for q in ["Q11", "Q12", "Q6"] { takes(&list, &mut b, q) }
    within(&mut b, &["hold", "b11", "low", "c4", "c3", "c5", "b12"]);
    list.place(&mut b, &[
        ACCENT, WAVE, IDEAL,
        ("R52 D10 D11 R53 R43 R5 R6 Q8 C5 R14 C2 R7 R15 R16 C4 C3 Q9 R8 C11 R44 R10 R9 C15 R46 C13 R45 R56 VR3 R55 IC11a VR4", "what is heard: `sound`"),
    ]);
    // Q7 also holds the Schmitt trigger high, as it is at rest
    Drawn::new(b, control_code::WRITTEN, &[(trig, 0.0), (height, 5.0), ("square", SWING)], &["env3", "hold", "pulse", "env1", "env2"], [(tune, track(all_tune, 0.15)), (decay, track(all_decay, 0.15))], sr)
}

/// From the triangle, the envelopes, the trigger's pulse and the noise to the drum.
fn sound(sr: f64) -> Drawn<1> {
    let (list, mut b) = (list(), list().board());
    let inputs = [("triangle", 0.0), ("env1", 0.0), ("env2", 0.0), ("pulse", 0.0), (list.edge("NOISE"), 7.5)];
    for (n, _) in inputs { b.source(n); }
    for q in ["Q8", "Q9"] { list.real_follower(&mut b, q); }
    let (attack, all_attack) = list.track(&mut b, "VR3", "B falls");
    into_level(&list, &mut b, "IC11a", "VR4");
    within(&mut b, &["b12", "b6"]);
    let e8 = b.at("e8");
    b.c.emptied(e8, GROUND);
    let out = list.edge("OUT");
    list.place(&mut b, &[
        ACCENT, WAVE, IDEAL,
        ("R1 R2 Q1 D4 R3 R4 R11 C6 Q2 R19 C1 R12 R13 Q7 R47 Q11 R48 D12 R49 R50 D7 R21 C9 R57 VR2 R26 D6 R20 C7 R18 R17 Q3 R32 R33 Q4 R35 D8 R36 R22 D9 C8 VR5 R58 D5 R34 R39 Q5 R41 C12", "the envelopes: `control`"),
    ]);
    Drawn::new(b, sound_code::WRITTEN, &inputs, &[out], [(attack, track(all_attack, 0.5))], sr)
}

/// What the oscillator's law takes from its parts.
#[derive(Clone, Copy)]
struct Law {
    /// What IC12a makes of the envelope's volts, and its volts without one: R26 and R27 on R28.
    bend: f64,
    still: f64,
    /// Seconds in which the integrator goes as far as its input is high: R59 and C14.
    seconds: f64,
    /// Where the Schmitt trigger turns, on both sides of ground: R49 and R50.
    turns: f64,
    /// Where R51 with Q11 holds the integrator, in shares of what IC12a gives; and how much of the way its capacitor goes there in a sample.
    rest: f64,
    held: f64,
    /// The tracks of TUNE and DECAY.
    tune: f64,
    decay: f64,
}

#[derive(Clone)]
pub struct Bass {
    control: Control<2, 5>,
    wave: Triangle,
    sound: Drawn<1>,
    each: f64,
    law: Law,
}
/// The knobs as shares of their tracks, tapers done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knobs { pub tune: f32, pub attack: f32, pub decay: f32 }

impl Bass {
    pub fn new(sr: f64) -> Self {
        let list = list();
        let of = |name: &str| list.part(name).number();
        let law = Law {
            bend: of("R28") / of("R26"), still: of("R28") / of("R27") * 15.0, seconds: of("R59") * of("C14"), turns: SWING * of("R50") / (of("R49") + of("R50")),
            rest: of("R51") / of("R59"), held: held(of("R51"), of("C14"), sr), tune: of("VR2"), decay: of("VR5"),
        };
        Self { control: Control::new(control, sr), wave: Triangle::default(), sound: sound(sr), each: 1.0 / sr, law }
    }
    /// Volts at the output with LEVEL open. `trigger` in volts, and `accent` at the emitters of the transistors that charge the envelopes.
    #[inline]
    pub fn next(&mut self, trigger: f64, accent: f64, noise: f64, k: Knobs) -> f64 {
        let law = &self.law;
        let c: [f64; 5] = self.control.next([trigger, accent], [track(law.tune, k.tune), track(law.decay, k.decay)]);
        // IC12b turns that over as the Schmitt trigger says, for the integrator
        let bend = law.bend * c[E3] + law.still;
        let slope = bend / law.seconds * self.each;
        let tri = if c[HOLD] > 1.0 {
            self.wave.down = false;
            self.wave.held(bend * law.rest, law.held)
        } else { self.wave.next(slope, slope, -law.turns, law.turns) };
        let [y] = self.sound.next([tri, c[E1], c[E2], c[PULSE], noise]);
        y
    }
    pub fn settle(&mut self) {
        self.control.settle();
        self.sound.settle();
        self.wave = Triangle::default();
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.control.missed() + self.sound.steps.missed }
}

#[cfg(test)]
mod tests;
