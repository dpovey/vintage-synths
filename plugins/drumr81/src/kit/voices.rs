//! The voices as Roland drew them: bass drum, snare drum, the two toms with what they share, cymbal and hi-hats, and the trigger that strikes them all.

use super::{code, drawn::*};
use synth_dsp::{board::Board, parts::{LeftOut, Parts}, solver::In};

/// A data line's volts while a step has its drum.
pub const DATA: f64 = 5.0;
/// What the noise's amplifier has at its output at rest, half the supply: the toms' low-pass stands on it.
pub const NOISE_RESTS: f64 = 7.5;

/// Nets that come in from elsewhere, with what they have at rest.
fn given(list: &Parts, b: &mut Board, edges: &[(&str, f64)]) -> Vec<(In, f64)> { edges.iter().map(|(e, rest)| (In::Volts(b.source(list.edge(e))), *rest)).collect() }

/// The common trigger's volts: inputs PI2 and AC, and ACCENT.
pub fn trigger(sr: f64) -> Drawn<1> {
    let list = listed("trigger");
    let mut b = list.board();
    let inputs = given(&list, &mut b, &[("PI2", 0.0), ("AC", 0.0)]);
    let (accent, ohms) = list.track(&mut b, "VR2", "B falls");
    assert!(ohms == ACCENT);
    b.leak("vr2", "gnd", 1e9);
    b.c.goes(accent, [track(ohms, 0.0), track(ohms, 1.0)]);
    list.place(&mut b, &[]);
    Drawn::new(b, code::trigger::WRITTEN, &inputs, &["trigger"], [(accent, track(ohms, 0.5))], sr)
}
pub const ACCENT: f64 = 10e3;

pub fn bass(sr: f64) -> Drawn<2> {
    let list = listed("bass");
    let mut b = list.board();
    let inputs = given(&list, &mut b, &[("BD", 0.0), ("TRIG", 0.0)]);
    for ic in ["IC5a", "IC5b"] { amplifier(&list, &mut b, ic) }
    let level = knob(&list, &mut b, "VR3");
    sends(&list, &mut b, "R57");
    list.place(&mut b, &[]);
    Drawn::new(b, code::bass::WRITTEN, &inputs, &["wiper"], level, sr)
}
pub fn snare(sr: f64) -> Drawn<2> {
    let list = listed("snare");
    let mut b = list.board();
    let inputs = given(&list, &mut b, &[("SD", 0.0), ("TRIG", 0.0), ("WN", 0.0)]);
    amplifier(&list, &mut b, "IC10a");
    let chopper = [chopped(&list, &mut b, "D27")];
    list.real_follower(&mut b, "Q32");
    let level = knob(&list, &mut b, "VR4");
    sends(&list, &mut b, "R102");
    list.place(&mut b, &[]);
    shorted(&mut b, chopper);
    Drawn::new(b, code::snare::WRITTEN, &inputs, &["wiper"], level, sr)
}
/// What makes both toms sharp at first, and the room's noise. What C303 runs down through is the toms', so it is here too, as far as their transistors' bases.
pub fn swell(sr: f64) -> Drawn<0> {
    let list = listed("swell");
    let mut b = list.board();
    let inputs = given(&list, &mut b, &[("LT-STRUCK", 0.0), ("HT-STRUCK", 0.0), ("WN", NOISE_RESTS)]);
    let toms = listed("toms");
    for (q, from, across, base) in [("Q307", "R317", "R319", "low-base"), ("Q308", "R331", "R332", "high-base")] {
        b.r(list.edge("SWELL"), base, toms.part(from).number());
        b.r(base, "gnd", toms.part(across).number());
        let (q, n) = (toms.part(q), b.at(base));
        b.c.diode(n, synth_dsp::circuit::GROUND, q.of_type("is"), synth_dsp::board::VT);
    }
    b.r(list.edge("ROOM"), "gnd", toms.part("R349").number());
    list.real_follower(&mut b, "Q309");
    // Q306 fills C303 within a sample
    let filled = b.at(list.edge("SWELL"));
    b.c.emptied(filled, synth_dsp::circuit::GROUND);
    list.place(&mut b, &[]);
    Drawn::new(b, code::swell::WRITTEN, &inputs, &["swell", "room"], [], sr)
}
/// Both toms up to their op-amps, which ring, and what these lead to: both sounds and the room's noise meet at the knob. Apart, either circuit has fewer unknowns.
const RING: &str = "R322 C306 R303 R306 Q303 R307 R308 Q304 C329 R312 R311 C301 R320 R329 IC9a R324 R325 C304 C305 R323 R318 R317 R319 \
    Q307 R301 R302 Q301 R304 R305 Q302 C330 R309 R310 C307 R328 R330 IC9b R335 R336 C310 C311 R334 R333 R331 R332 Q308";
const MEET: &str = "R326 C308 R327 C309 R349 VR5 R108";
pub fn toms(sr: f64) -> Drawn<0> {
    let [list, _] = listed("toms").cut([RING, MEET], &[]);
    let mut b = list.board();
    let inputs = given(&list, &mut b, &[("LT", 0.0), ("HT", 0.0), ("TRIG", 0.0), ("SWELL", 0.0)]);
    for ic in ["IC9a", "IC9b"] { amplifier(&list, &mut b, ic) }
    list.place(&mut b, &[]);
    Drawn::new(b, code::toms::WRITTEN, &inputs, &["low-ring", "high-ring", "low-struck", "high-struck"], [], sr)
}
/// Inputs: what each tom has beside its volts at rest, which the capacitors here keep back, and the room.
pub fn level(sr: f64) -> Drawn<2> {
    let [_, list] = listed("toms").cut([RING, MEET], &[]);
    let mut b = list.board();
    let inputs = ["low-ring", "high-ring", list.edge("ROOM")].map(|n| (In::Volts(b.source(n)), 0.0));
    let level = knob(&list, &mut b, "VR5");
    sends(&list, &mut b, "R108");
    list.place(&mut b, &[]);
    Drawn::new(b, code::level::WRITTEN, &inputs, &["wiper"], level, sr)
}
pub fn cymbal(sr: f64) -> Drawn<2> {
    let list = listed("cymbal");
    let mut b = list.board();
    let inputs = given(&list, &mut b, &[("CY", 0.0), ("TRIG", 0.0), ("HIGH", 0.0), ("LOW", 0.0)]);
    // while neither diode conducts nothing else holds it
    b.leak("fills", "gnd", 1e9);
    let choppers = ["D35", "D34"].map(|d| chopped(&list, &mut b, d));
    for q in ["Q35", "Q40"] { list.real_follower(&mut b, q); }
    amplifier(&list, &mut b, "IC12b");
    let level = knob(&list, &mut b, "VR6");
    sends(&list, &mut b, "R109");
    list.place(&mut b, &[]);
    shorted(&mut b, choppers);
    Drawn::new(b, code::cymbal::WRITTEN, &inputs, &["wiper"], level, sr)
}
pub const CLOCK: LeftOut = ("D1 R6", "a tick of the clock is far shorter than a sample: `Ticks` has the charge that they pass");
pub fn hats(sr: f64) -> Drawn<2> {
    let list = listed("hats");
    let mut b = list.board();
    let mut inputs = given(&list, &mut b, &[("OH", 0.0), ("CH", 0.0), ("TRIG", 0.0), ("HIGH", 0.0)]);
    inputs.push((In::Amps(b.at("ticks")), 0.0));
    // what a closed stroke in another copy adds through its own R135
    inputs.push((In::Amps(b.at("b25")), 0.0));
    for d in ["D33", "D32"] { let [_, _] = chopped(&list, &mut b, d); }
    let chopper = [b.at("chopped"), synth_dsp::circuit::GROUND];
    list.real_follower(&mut b, "Q36");
    amplifier(&list, &mut b, "IC12a");
    let level = knob(&list, &mut b, "VR7");
    sends(&list, &mut b, "R149");
    list.place(&mut b, &[CLOCK]);
    for n in [chopper[0], b.at("ticks")] { b.c.emptied(n, synth_dsp::circuit::GROUND) }
    Drawn::new(b, code::hats::WRITTEN, &inputs, &["wiper", "ticks", "choke"], level, sr)
}
