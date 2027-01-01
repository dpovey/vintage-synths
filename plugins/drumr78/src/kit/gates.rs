//! What opens the voices that are noise or tones. A pulse shuts a transistor until the pulse has run down; while it is shut a capacitor charges, which then runs down through a large resistor
//! into the base of the transistor that amplifies (`tones`).

use super::{code, drawn::*};
use synth_dsp::{board::Board, solver::In};

/// A second way for the pulse, which makes it run down sooner: a resistor to another gate's transistor, or to a drum's body, with what goes up to the supply and down to ground there.
struct Beside { into: f64, up: f64, down: f64 }
struct Gate { into: f64, load: f64, beside: Beside, holds: [(f64, f64); 2] }
const OPEN: f64 = 1e9;
const NOTHING: Beside = Beside { into: OPEN, up: OPEN, down: OPEN };
/// Metallic beat's own transistor, which hangs on hi-hat's and cymbal's pulses by D513 and D509 (R566, R567), and seen from there, the hi-hat's.
const TO_METAL: Beside = Beside { into: 470e3, up: 820e3, down: OPEN };
const TO_HAT: Beside = Beside { into: 330e3, up: 820e3, down: OPEN };
const TO_BODY: Beside = Beside { into: 220e3 + 13e3, up: OPEN, down: 1.0 };
/// A capacitor that isn't there.
const NONE: (f64, f64) = (1e-12, OPEN);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Hat, Cymbal, Maracas, Snare, Bell, Metal }
fn values(k: Kind) -> Gate {
    match k {
        Kind::Hat => Gate { into: 330e3, load: 10e3, beside: TO_METAL, holds: [(18e-9, 1.5e6), NONE] },
        Kind::Cymbal => Gate { into: 270e3, load: 8.2e3, beside: TO_METAL, holds: [(8.2e-9, 470e3), (120e-9, 4.7e6)] },
        Kind::Maracas => Gate { into: 560e3, load: 10e3, beside: NOTHING, holds: [(8.2e-9, 1e6), NONE] },
        Kind::Snare => Gate { into: 470e3, load: 10e3, beside: TO_BODY, holds: [(18e-9, 1.5e6), NONE] },
        Kind::Bell => Gate { into: 560e3, load: 10e3, beside: NOTHING, holds: [(22e-9, 1.5e6), NONE] },
        Kind::Metal => Gate { into: 470e3, load: 10e3, beside: TO_HAT, holds: [(22e-9, 4.7e6), NONE] },
    }
}
/// The transistor and what it lets charge. `goes`: where the charge runs to.
fn holds(b: &mut Board, load: f64, [(c1, r1), (c2, r2)]: [(f64, f64); 2]) -> In {
    let goes = b.source("goes");
    b.r("+15", "b", 820e3);
    b.r("+15", "kk", load);
    npn(b, "kk", "b", "gnd", SWITCHES);
    b.d("kk", "h1");
    b.c("h1", "gnd", c1);
    b.r("h1", "goes", r1);
    b.d("kk", "h2");
    b.c("h2", "gnd", c2);
    b.r("h2", "goes", r2);
    In::Volts(goes)
}
pub(super) fn gate(sr: f64, kind: Kind) -> Drawn<0> {
    let g = values(kind);
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let pin = In::Volts(b.source("pin"));
    b.c("pin", "k", 27e-9);
    b.r("k", "gnd", 270e3);
    b.d("a", "k");
    b.r("a", "b", g.into);
    b.d("a2", "k");
    b.r("a2", "b2", g.beside.into);
    b.r("b2", "+15", g.beside.up);
    b.r("b2", "gnd", g.beside.down);
    b.d("b2", "gnd");
    let goes = holds(&mut b, g.load, g.holds);
    Drawn::new(b, code::gate::WRITTEN, 1, &[(pin, SUPPLY), (goes, 0.0)], &["h1", "h2"], [], sr)
}
/// The tambourine's has two pulses, for loud and soft.
pub(super) fn jingles(sr: f64) -> Drawn<0> {
    let mut b = Board::new(&[("+15", SUPPLY)]);
    let [loud, soft] = ["pin20", "pin19"].map(|n| In::Volts(b.source(n)));
    // C534, R556, D521, R557; C535, R555, D522, R558
    for (pin, k, a, into) in [("pin20", "k1", "a1", 270e3), ("pin19", "k2", "a2", 820e3)] {
        b.c(pin, k, 27e-9);
        b.r(k, "gnd", 270e3);
        b.d(a, k);
        b.r(a, "b", into);
    }
    let goes = holds(&mut b, 10e3, [(56e-9, 2.2e6), NONE]);
    Drawn::new(b, code::jingles::WRITTEN, 1, &[(loud, SUPPLY), (soft, SUPPLY), (goes, 0.0)], &["h1", "h2"], [], sr)
}

/// A gate with its capacitors' volts, and what they send: amperes for each volt above where they go.
#[derive(Clone)]
pub struct Opens(Paced<0, 2>);
impl Opens {
    pub fn new(sr: f64, kind: Kind) -> Self { Self(Paced::new(|sr| gate(sr, kind), sr)) }
    pub fn strike(&mut self) { self.0.strike() }
    /// `goes`: volts at the base that the charge runs to.
    #[inline]
    pub fn next(&mut self, pin: f64, goes: f64) -> [f64; 2] { self.0.next([pin, goes], []) }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.missed() }
}
#[derive(Clone)]
pub struct Jingles(Paced<0, 2>);
impl Jingles {
    pub fn new(sr: f64) -> Self { Self(Paced::new(jingles, sr)) }
    pub fn strike(&mut self) { self.0.strike() }
    #[inline]
    pub fn next(&mut self, [loud, soft]: [f64; 2], goes: f64) -> f64 { self.0.next([loud, soft, goes], [])[0] }
    pub fn settle(&mut self) { self.0.settle() }
    #[cfg(test)]
    pub fn missed(&self) -> usize { self.0.missed() }
}
