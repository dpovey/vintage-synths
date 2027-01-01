//! The two voices that scrape: the quijada's two transistors that switch each other some 25 times a second, always, and the guiro's pair, which empties a capacitor into a coil for as long as
//! its stroke lasts.

use super::{code, drawn::*};
use synth_dsp::solver::In;

pub(super) fn quijada(sr: f64) -> Drawn<1> {
    let [list, _, sound] = super::gates::quijada();
    let mut b = list.board();
    let (pitch, ohms) = trimmer(&list, &mut b, "VRQUI", "B falls");
    assert!(ohms == PITCH);
    let kick = list.numbered(&mut b, "CQUI1", "quijada-left");
    // what hangs on the right collector, as far as that minds: the circuit that has it (`noises`) gets its volts
    b.r("quijada-right", "gnd", sound.part("RQUI5").number() + sound.part("VRQT").number());
    list.place(&mut b, &[]);
    let mut d = Drawn::new(b, code::quijada::WRITTEN, &[], &["quijada-right"], [(pitch, track(PITCH, 0.5))], sr);
    // both its transistors could stay on for ever. A real one starts as its supply comes up: here one of them is shut by hand
    d.steps.charge(kick, 0, 12.0);
    d
}
/// What its right collector has on average, which the capacitor behind it holds: for as long as the quijada rests here, and it stands still.
pub const EDGES: f64 = 0.317;
/// Of both trimmers.
const PITCH: f64 = 500e3;
/// So long until each of its swings is like the one before.
const STARTED_S: f64 = 0.12;
#[derive(Clone)]
pub struct Quijada(Switches<1>);
impl Quijada {
    pub fn new(sr: f64) -> Self {
        let mut s = Switches::new(quijada, sr);
        for _ in 0..(STARTED_S * sr) as usize { let _: [f64; 1] = s.next([], [track(PITCH, 0.5)]); }
        s.begins_here();
        Self(s)
    }
    /// Volts at its right collector. `pitch`: where its trimmer stands.
    #[inline]
    pub fn next(&mut self, pitch: f64) -> f64 { let [y] = self.0.next([], [track(PITCH, 1.0 - pitch)]); y }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.missed() }
}

pub(super) fn guiro(sr: f64) -> Drawn<2> { wired(sr).0 }
/// And which capacitors are at the ramp, from there to the coil, at the coil, and at the second transistor's base.
fn wired(sr: f64) -> (Drawn<2>, [usize; 4]) {
    let list = listed("guiro");
    let mut b = list.board();
    let pulse = In::Volts(b.source(list.edge("B")));
    let (pitch, ohms) = trimmer(&list, &mut b, "VRGUI", "B falls");
    assert!(ohms == PITCH);
    coil(&list, &mut b, "LGUI1", "CGUI2 CGUI3", sr);
    let [ramp, across, tank] = [("CGUI1", "ramp"), ("CGUI2", "ramp"), ("CGUI3", "tank")].map(|(c, plus)| list.numbered(&mut b, c, plus));
    // between the two transistors there is nothing but what they have inside: the charge of two that are on
    b.leak("fires", "gnd", 1e9);
    let inside = b.stray("fires", "gnd", 100e-12);
    let a = listed("amplifier");
    let (pot, on) = (a.part("VRVG").number(), a.part("RVG1").number());
    let load = knobs_load(&mut b, list.edge("GUI-OUT"), pot, on);
    list.place(&mut b, &[("DGD2", "the other output of this pair, which is up too while it scrapes"), ("DGD3 DGD4 RGD2 DGD6", "the second pair of outputs: either pair does the same")]);
    let d = Drawn::new(b, code::guiro::WRITTEN, &[(pulse, STRIKES)], &["guiro-out", "ramp", "pin", "tank"], [(pitch, track(PITCH, 0.5)), (load, knob(pot, on, 0.5)[0])], sr);
    (d, [ramp, across, tank, inside])
}
/// Volts from the pin to the ramp at which the two transistors switch each other on. The first one's amperes, times the second one's gain, over the ohms at the pin, move that as much as the
/// ramp does when they are VT / (gain x ohms): a few hundredths of a microampere.
fn edge() -> f64 {
    let list = listed("guiro");
    let pin = 1.0 / (1.0 / list.part("RGD4").number() + 1.0 / list.part("RGD5").number());
    let amperes = synth_dsp::board::VT / (list.part("QGUI2").of_type("gain") * pin);
    synth_dsp::board::VT * (amperes / list.part("QGUI1").of_type("is")).ln()
}
/// Volts that the two hold the ramp at once they are on, and those at the second one's base. They get there within nanoseconds, in which a whole ampere flows: far too short for any step, so
/// `Guiro` puts the charges where that leaves them, and the transistors go on from there.
const HELD: [f64; 2] = [0.7, 0.68];
#[derive(Clone)]
pub struct Guiro { pair: Switches<2>, at: [usize; 4], edge: f64, /** The coil's share of the ramp's fall. */ share: f64, /** Volts at the ramp and at the coil. */ was: [f64; 2], fired: bool }
impl Guiro {
    pub fn new(sr: f64) -> Self {
        let list = listed("guiro");
        let [across, tank] = ["CGUI2", "CGUI3"].map(|c| list.part(c).number());
        Self { pair: Switches::new(guiro, sr), at: wired(sr).1, edge: edge(), share: across / (across + tank), was: [0.0; 2], fired: false }
    }
    /// Puts the charges where the two leave them as they switch on.
    fn fire(&mut self) {
        self.fired = true;
        let ([ramp, tank], [held, base]) = (self.was, HELD);
        let falls = tank - (ramp - held) * self.share;
        for (c, volts) in self.at.into_iter().zip([held, held - falls, falls, base]) { self.pair.charge(c, volts) }
    }
    /// Volts that it gives its knob, whose siemens are `into`.
    #[inline]
    pub fn next(&mut self, scrapes: bool, pitch: f64, into: f64) -> f64 {
        let (pulse, knobs, lost) = ([if scrapes { RESTS } else { STRIKES }], [track(PITCH, 1.0 - pitch), into], self.pair.lost());
        let [mut y, mut ramp, mut pin, mut tank] = self.pair.next(pulse, knobs);
        if self.pair.lost() != lost && !self.fired {
            // they switched on within this sample, as they do when the pin falls far below the ramp: a stroke's start
            self.fire();
            self.pair.found(lost);
            [y, ramp, pin, tank] = self.pair.next(pulse, knobs);
        }
        self.was = [ramp, tank];
        if ramp < pin { self.fired = false }
        if ramp > pin + self.edge && !self.fired { self.fire() }
        y
    }
    pub fn settle(&mut self) {
        self.pair.settle();
        (self.was, self.fired) = ([0.0; 2], false);
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.pair.missed() }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The pair fires, lets go and charges again at every rate a host may have, at any speed: the solver always has an answer, and the scrapes come as often.
    #[test]
    fn the_guiro_fires_at_any_rate() {
        for pitch in [0.0, 0.3, 0.5, 0.8, 1.0] {
            let all = [16e3, 22.05e3, 32e3, 44.1e3, 64e3, 88.2e3, 96e3, 176.4e3, 192e3, 352.8e3, 384e3, 768e3].map(|sr: f64| {
                let mut g = Guiro::new(sr);
                let (mut was, mut fires) = (false, 0);
                for _ in 0..(0.3 * sr) as usize {
                    g.next(true, pitch, knob(50e3, 68e3, 1.0)[0]);
                    if g.fired && !was { fires += 1 }
                    was = g.fired;
                }
                assert_eq!(g.missed(), 0, "{pitch} at {sr} Hz");
                fires
            });
            println!("GUIRO at speed {pitch}: {all:?} scrapes in 0.3 s");
            assert!(all.iter().max().unwrap() - all.iter().min().unwrap() <= 1 + all[6] / 20 && all[6] > 5);
        }
    }
}
