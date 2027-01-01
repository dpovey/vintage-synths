//! The way from a note to the oscillator: a resistor for each bit, and a capacitor that hangs on them while a note slides.

use synth_dsp::parts::Parts;

/// Seconds in which a slide gets to 1/e of its way, however far it goes: C35 charged through the converter's resistors.
pub fn slide_s() -> f64 {
    let [list] = Parts::read(include_str!("../../../../circuits/bassr81/pitch.txt")).cut(["R90 R88 R89 R87 R85 R86 R79 R83 R84 R80 R76 R77 R81 R74 R75 R82 R78 C35"], &[
        ("IC11b R107", "the follower repeats the voltage"),
        ("IC12a IC12b", "the switches' 100 ohms are a thousandth of the converter's"),
        ("Q30 R93 R91 Q29 R92 R59", "they work the switches, which are `Voice`'s `slide`"),
    ]);
    let ohms = |name| list.part(name).number();
    let beside = |a: f64, b: f64| 1.0 / (1.0 / a + 1.0 / b);
    // what the converter is at its output, from its far end up: the bits and the supply hold their ends
    let steps = [("R74", "R75", "R81"), ("R76", "R77", "R80"), ("R83", "R84", "R79"), ("R85", "R86", "R87"), ("R88", "R89", "R90")];
    let converter = steps.iter().fold(beside(ohms("R78"), ohms("R82")), |far, (a, b, bit)| beside(far + beside(ohms(a), ohms(b)), ohms(bit)));
    converter * ohms("C35")
}
