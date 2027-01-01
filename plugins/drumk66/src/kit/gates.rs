//! What opens the voices that are noise. A stroke shuts a transistor until the stroke's own charge has run down; while it is shut a capacitor charges, which then runs down through a large
//! resistor into the base of the transistor that amplifies (`noises`).

use super::{code, drawn::*};
use synth_dsp::{parts::Parts, solver::In, steps::Written};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gate { Cymbal1, Cymbal2, Hat, Snare1, Snare2, Tambourine, Quijada }
impl Gate { pub const ALL: [Self; GATES] = [Self::Cymbal1, Self::Cymbal2, Self::Hat, Self::Snare1, Self::Snare2, Self::Tambourine, Self::Quijada]; }
pub const GATES: usize = 7;

/// A voice's list in two: what opens it, and what amplifies, which has the resistor between them as a current. The quijada's has its two transistors that switch each other as a third.
pub(super) fn halves(which: Gate) -> [Parts; 2] {
    let of = |l: Parts, gate, sound| l.cut([gate, sound], &[]);
    match which {
        Gate::Cymbal1 => of(listed("cymbal-1"), "RCY11 CCY11 RCY12 RCY13 RCY14 QCY11 DCY11 CCY12 RCY15 CCY13 RCY16", "CCY14 QCY12 RCY17 VRCY1 CCY15 RCY18"),
        Gate::Cymbal2 => of(listed("cymbal-2"), "RCY21 CCY21 RCY22 RCY23 RCY24 QCY21 DCY21 CCY22 RCY25", "CCY23 QCY22 RCY26 VRCY2 CCY24 RCY27"),
        Gate::Hat => of(listed("hi-hat"), "RHH1 CHH1 RHH2 RHH3 RHH4 QHH1 DHH1 VRHH CHH2 RHH5 CHH3 RHH6", "RHH7 CHH4 QHH2 RHH8 CHH5 LHH1 RLHH1 CHH6 RHH9"),
        Gate::Snare1 => of(listed("snare-1"), "RSD11 CSD11 RSD12 RSD13 RSD14 QSD11 DSD11 VRSD1 CSD12 RSD15 CSD13 RSD16", "CSD14 QSD12 CSD15 LSD1a RCSD1a LSD1b RCSD1b RLSD1 CSD16 RSD17"),
        Gate::Snare2 => of(listed("snare-2"), "RSD21 CSD21 RSD22 RSD23 RSD24 QSD21 DSD21 VRSD2 CSD22 RSD25 CSD23 RSD26", "CSD24 QSD22 CSD25 LSD2a RCSD2a LSD2b RCSD2b RLSD2 CSD26 RSD27"),
        Gate::Tambourine => of(listed("tambourine"), "RTAM1 CTAM1 RTAM2 RTAM3 RTAM4 QTAM1 DTAM1 VRTAM CTAM2 RTAM5", "CTAM3 QTAM2 RTAM6 CTAM4 LTAM1 RLTAM1 CTAM5 CTAM6 CTAM7 QTAM3 RTAM7 CTAM8"),
        Gate::Quijada => {
            let [_, gate, sound] = quijada();
            [gate, sound]
        }
    }
}
pub(super) fn quijada() -> [Parts; 3] {
    listed("quijada").cut(["RQUI1 QQUI1 RQUI2 CQUI1 VRQUI RQUI3 QQUI2 RQUI4 CQUI2", "RQUI6 CQUI4 RQUI7 RQUI8 RQUI9 QQUI3 DQUI1 CQUI5 RQUI10", "RQUI5 VRQT CQUI3 QQUI4 RQUI11 CQUI6 LQUI1 RLQUI1 CQUI7 CQUI8"], &[])
}
/// The last resistor, its net at the capacitor, the base's net, and the trimmer.
const ENDS_IN: [(&str, &str, &str, Option<&str>); GATES] = [
    ("RCY16", "cymbal-1-held", "cymbal-1-base", None), ("RCY25", "cymbal-2-hold", "cymbal-2-base", None), ("RHH6", "hat-held", "hat-base", Some("VRHH")), ("RSD16", "snare-1-held", "snare-1-base", Some("VRSD1")),
    ("RSD26", "snare-2-held", "snare-2-base", Some("VRSD2")), ("RTAM5", "tambourine-hold", "tambourine-base", Some("VRTAM")), ("RQUI10", "quijada-hold", "quijada-base", None),
];
/// Its base's net.
pub fn base(which: Gate) -> &'static str { ENDS_IN[which as usize].2 }

pub(super) fn gate(sr: f64, which: Gate) -> Drawn<0> { drawn(sr, which, |_, _| [], if which == Gate::Cymbal1 { code::gate_cymbal::WRITTEN } else { code::gate::WRITTEN }) }
pub(super) fn trimmed(sr: f64, which: Gate) -> Drawn<1> {
    let written = match which { Gate::Hat => code::gate_hat::WRITTEN, Gate::Tambourine => code::gate_tambourine::WRITTEN, _ => code::gate_snare::WRITTEN };
    drawn(sr, which, |l, b| { let (t, ohms) = trimmer(l, b, ENDS_IN[which as usize].3.expect("it has one"), "B"); [(t, track(ohms, 0.5))] }, written)
}
fn drawn<const K: usize>(sr: f64, which: Gate, knobs: impl FnOnce(&Parts, &mut synth_dsp::board::Board) -> [(synth_dsp::solver::Which, f64); K], written: Written<1>) -> Drawn<K> {
    let [gate, _] = halves(which);
    let list = gate.with(listed("trigger"));
    let mut b = list.board();
    let (_, held, base, _) = ENDS_IN[which as usize];
    let inputs = [(In::Volts(b.source(list.edge("FF"))), RESTS), (In::Volts(b.source(base)), 0.0)];
    let knobs = knobs(&list, &mut b);
    list.place(&mut b, &[]);
    Drawn::new(b, written, &inputs, &[held], knobs, sr)
}
/// What the trimmers in front of the capacitors have from end to end.
const TRIMMER: f64 = 50e3;

#[derive(Clone)]
enum Way { Plain(Paced<0, 1>), Trimmed(Paced<1, 1>) }
/// One of them: amperes into the base that it opens.
#[derive(Clone)]
pub struct Opens { way: Way, by: f64, /** Volts of its charge. */ pub held: f64 }
impl Opens {
    pub fn new(sr: f64, which: Gate) -> Self {
        let (last, _, _, trimmer) = ENDS_IN[which as usize];
        let [gate, _] = halves(which);
        let way = match trimmer {
            None => Way::Plain(Paced::new(|sr| self::gate(sr, which), sr)),
            Some(t) => {
                assert!(gate.part(t).number() == TRIMMER);
                Way::Trimmed(Paced::new(|sr| trimmed(sr, which), sr))
            }
        };
        Self { way, by: 1.0 / gate.part(last).number(), held: 0.0 }
    }
    pub fn strike(&mut self) { match &mut self.way { Way::Plain(g) => g.strike(), Way::Trimmed(g) => g.strike() } }
    /// `pin`: its flip-flop's volts; `base`: volts where its charge runs to; `trimmer`: how far up that is, if it has one.
    #[inline]
    pub fn next(&mut self, pin: f64, base: f64, trimmer: f64) -> f64 {
        [self.held] = match &mut self.way { Way::Plain(g) => g.next([pin, base], []), Way::Trimmed(g) => g.next([pin, base], [track(TRIMMER, trimmer)]) };
        (self.held - base) * self.by
    }
    pub fn settle(&mut self) {
        match &mut self.way { Way::Plain(g) => g.settle(), Way::Trimmed(g) => g.settle() }
        self.held = 0.0;
    }
    #[cfg(test)]
    pub fn missed(&self) -> usize { match &self.way { Way::Plain(g) => g.missed(), Way::Trimmed(g) => g.missed() } }
}
