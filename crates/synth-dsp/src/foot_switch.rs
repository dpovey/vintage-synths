//! The foot switch of Boss's pedals of about 1980: a flip-flop charges a capacitor slowly, and that opens or shuts a field-effect transistor in the effect's way.
use crate::parts::Parts;

/// What the transistor conducts when it is shut. Only its gate's leak goes through the diode before it, which takes no volts worth counting.
pub const SHUT: f64 = 1e-10;
/// What it conducts with its gate at its source.
pub fn open(list: &Parts, transistor: &str) -> f64 {
    let q = list.part(transistor);
    2.0 * q.of_type("amperes") / q.of_type("shut")
}
#[derive(Clone, Copy)]
pub struct Foot {
    /// Volts of the capacitor; those that it goes to, off and on, and how many seconds that takes.
    volts: f64,
    ends: [f64; 2],
    seconds: [f64; 2],
    half: f64,
    shut: f64,
    open: f64,
}
impl Foot {
    /// From a pedal's list: the resistors from the flip-flop's transistor to the supply and across to the other one's base, the slow one and its capacitor, and the field-effect transistor, whose
    /// source rests at half the supply. `stand`: volts that both of the flip-flop's emitters stand on.
    pub fn of(list: &Parts, [up, across, slow, farads, transistor]: [&str; 5], stand: f64) -> Self {
        let [up, across, slow, farads] = [up, across, slow, farads].map(|n| list.part(n).number());
        let supply = list.supplies()[0].1;
        // on, its side of the flip-flop is up behind the one, and the other goes from there to the other side's base
        let beside = 1.0 / (1.0 / up + 1.0 / across);
        let volts = (supply / up + (0.65 + stand) / across) * beside;
        Self { volts, ends: [0.05 + stand, volts], seconds: [slow * farads, (slow + beside) * farads], half: 0.5 * supply, shut: list.part(transistor).of_type("shut"), open: open(list, transistor) }
    }
    pub fn set(&mut self, on: bool) { self.volts = self.ends[on as usize] }
    /// Siemens so many seconds later.
    pub fn next(&mut self, on: bool, seconds: f64) -> f64 {
        let i = on as usize;
        self.volts += (self.ends[i] - self.volts) * (1.0 - (-seconds / self.seconds[i]).exp());
        self.siemens()
    }
    pub fn siemens(&self) -> f64 {
        let below = (self.half - self.volts).max(0.0);
        self.open * (1.0 - below / self.shut).max(0.0) + SHUT
    }
    /// Whether nothing moves any more.
    pub fn stands(&self, on: bool) -> bool { (self.volts - self.ends[on as usize]).abs() < 1e-3 }
}
