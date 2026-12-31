//! The schematic page of the filter: its parts from `synth_dsp::jet_filter`, what they do, and what the knobs set. The page draws and calculates them.
//! `cargo run -p octar81 --example schematic` writes it.

use crate::laws::{RESONANCE, cutoff_hz, high_hz, through};
use synth_dsp::jet_filter::{FOLLOWERS, NODES, PAIRS, PARTS, siemens};

/// What a part is called and what it does. Every number here is calculated in `tests.rs`.
const SAYS: [(&str, &str, &str); 27] = [
    ("C45A", "The high-pass’s capacitor", "Lets fast changes by and holds slow ones back. Twice the value halves the pitch below which the high-pass cuts."),
    ("R141A", "Round the high-pass", "Leads the output back to the chip, so that everything well above the corner comes through at one level. Twice the value halves the corner."),
    ("R142A", "Foot of the high-pass", "With R141A it takes the voltage down to a 320th, where the chip’s pair of transistors is nearly straight. Twice the value doubles the corner."),
    ("R145A", "Into the low-pass", "With R146A it sets the level: 68 k over 150 k, 6.9 dB down. Twice the value takes off another 6 dB."),
    ("R139A", "Foot of stage 1", FOOT), ("C47A", "Capacitor of stage 1", STAGE), ("R146A", "Round stage 1", ROUND), ("R147A", "From stage 1 to 2", NEXT),
    ("R148A", "Foot of stage 2", FOOT), ("C48A", "Capacitor of stage 2", STAGE), ("R149A", "Round stage 2", ROUND), ("R150A", "From stage 2 to 3", NEXT),
    ("R155A", "Foot of stage 3", FOOT), ("C50A", "Capacitor of stage 3", STAGE), ("R154A", "Round stage 3", ROUND), ("R153A", "From stage 3 to 4", NEXT),
    ("R152A", "Foot of stage 4", FOOT), ("C49A", "Capacitor of stage 4", STAGE), ("R151A", "Round stage 4", ROUND),
    ("C46A", "Into the resonance’s share of the input", "Keeps steady voltages out. It cuts below 10 Hz."),
    ("R137A", "The resonance’s share of the input", "Some of the input goes round with the resonance, which gives back a little of the bass that resonance takes. At RESONANCE 10 the bass is 10 dB down; without this resistor it would be 13."),
    ("R138A", "Foot of the share", "With R137A it sets how large the share is. Twice the value gives back more: 8 dB of bass lost at RESONANCE 10, not 10."),
    ("R136A", "From the share to the chip", "Half the value gives back more bass: 8 dB lost at RESONANCE 10, not 10."),
    ("R134A", "Foot of the chip’s + input", "With R136A it takes the share down to a 68th, where the chip is nearly straight. Twice the value gives back more bass."),
    ("C44A", "Into the way back", "Keeps steady voltages out of the loop. It cuts below 3.3 Hz."),
    ("R135A", "The way back", "Leads the output after all four stages back to the first. Half the value doubles what goes round, and at RESONANCE 10 the filter then rings by itself."),
    ("R133A", "Foot of the chip’s − input", "With R135A it takes the output down to a 68th. Twice the value doubles what goes round, and at RESONANCE 10 the filter then rings by itself."),
];
const FOOT: &str = "Takes what arrives down to a 123rd, where the chip’s pair of transistors is nearly straight: that is why this filter hardly bends the sound. Half the value halves this stage’s corner.";
const STAGE: &str = "The chip charges it, and its voltage is what the stage gives. Twice the value halves this stage’s corner. At RESONANCE 10 the filter then rings 3 semitones lower, and more weakly, as its stages are no longer equal.";
const ROUND: &str = "Leads the stage’s output back to its input. Twice the value makes the stage 6 dB louder and halves its corner.";
const NEXT: &str = "Leads one stage into the next. Twice the value takes 6 dB off.";
/// The pairs, in the order of `PAIRS`, then the followers.
const CHIPS: [(&str, &str, &str); 11] = [
    ("IC27A, 1", "Pair of stage 1", IR3109), ("IC27A, 2", "Pair of stage 2", IR3109), ("IC27A, 3", "Pair of stage 3", IR3109), ("IC27A, 4", "Pair of stage 4", IR3109),
    ("IC25A", "The resonance’s amplifier", "A BA662. RESONANCE sets its current, and with it how much goes round: 3.74 times at 10. The filter would ring by itself from 4, so here a knock rings and dies away."),
    ("IC26A", "The high-pass’s amplifier", "A BA662, whose current HPF sets. Twice the current doubles the corner."),
    ("TR19A", "Follower", "Repeats the voltage without loading the capacitor. We take it as perfect."),
    ("IC27A, 1", "Follower of stage 1", INSIDE), ("IC27A, 2", "Follower of stage 2", INSIDE), ("IC27A, 3", "Follower of stage 3", INSIDE), ("IC27A, 4", "Follower of stage 4", INSIDE),
];
const IR3109: &str = "One of four in an IR3109, which one current sets together: CUTOFF, the envelope, the LFO and the key add up in it. Twice the current doubles the corner. The chip’s inside isn’t drawn: we take a plain pair of transistors.";
const INSIDE: &str = "Repeats the capacitor’s voltage without loading it. It is inside the chip, and we take it as perfect.";

fn place(node: &str) -> usize {
    NODES.iter().position(|n| *n == node).expect("a node of the drawing")
}
fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(","))
}

/// The circuit as the page reads it. The knobs are lists of what they set at 0, 0.1 and so on to 10.
fn data() -> String {
    let parts = PARTS.iter().map(|p| {
        let (_, name, says) = SAYS.iter().find(|s| s.0 == p.number).expect("something to say");
        format!("\n{{\"no\":\"{}\",\"farads\":{},\"value\":{:e},\"ends\":{:?},\"name\":\"{name}\",\"says\":\"{says}\"}}", p.number, p.capacitor, p.value, p.ends.map(place))
    });
    let chips = CHIPS.iter().map(|(no, name, says)| format!("\n{{\"no\":\"{no}\",\"name\":\"{name}\",\"says\":\"{says}\"}}"));
    let knob = |f: &dyn Fn(f32) -> (f64, f64)| list((0..=100).map(|i| { let (shown, siemens) = f(i as f32 / 100.0); format!("[{shown:.4e},{siemens:.5e}]") }));
    let cutoff = knob(&|v| { let hz = cutoff_hz(v) as f64; (hz, siemens(hz, 0.0, 0.0)[0]) });
    let resonance = knob(&|v| { let back = (RESONANCE * through(v)) as f64; (back, siemens(0.0, back, 0.0)[1]) });
    let high = knob(&|v| { let hz = high_hz(v) as f64; (hz, siemens(0.0, 0.0, hz)[2]) });
    format!("{{\"nodes\":{NODES:?},\n\"parts\":{},\n\"chips\":{},\n\"followers\":{:?},\n\"pairs\":{:?},\n\"cutoff\":{cutoff},\n\"resonance\":{resonance},\n\"high\":{high}}}",
        list(parts), list(chips), FOLLOWERS.map(|f| f.map(place)), PAIRS.map(|p| p.map(place)))
}

/// The page, in one file.
pub fn page() -> String {
    include_str!("drawing/page.html").replace("{{data}}", &data())
}

#[cfg(test)]
mod tests;
