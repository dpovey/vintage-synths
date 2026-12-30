//! The snare drum: two tones and chopped noise. The tones have the parts that the service notes print under "portion changed" (C58, C61, R191, R200).
//!
//! `SnareCircuit` is its drawing, block by block, and the sound is calculated from the same blocks.

use super::{Dial, DIODE, Knob, Level, Trigger, charge};
use synth_dsp::{
    chop::Chop,
    circuit::{Circuit, GROUND, Node},
    schematic::{self, About, Block, Charge, Chopper, Origin, Part, Pot, Schematic, Source, capacitor, resistor},
    solver::{In, Module, Out},
};

/// A part whose value is the service notes'; others say so with `origin`.
const fn noted(name: &'static str, says: &'static str) -> About {
    schematic::about(name, says).origin(Origin::ServiceNotes)
}

/// What is lost on the way to the wires' envelope besides one junction, in volts. Chosen for how loud the wires are with SNAPPY at a quarter; at the
/// top it hardly matters.
const LOST: f32 = 0.28;
/// How much of the pulse SNAPPY keeps at 0, against its own share.
const FOOT: f32 = 0.1;
/// Between the diode and C51, in ohms.
const CHARGE: f32 = 330.0;
/// Across LEVEL, in farads.
const TREBLE: f64 = 220e-12;

/// A shell: an op-amp that rings when it is struck, by a bridged T in its feedback, and the divider that makes the stroke small.
struct Shell {
    title: &'static str,
    /// What lets the stroke through, and the resistor to ground after it.
    input: Block,
    down: Part,
    /// Across the T, its two capacitors and its leg.
    across: Part,
    t: [Part; 2],
    leg: Part,
    amplifier: About,
    /// The names of its input, the middle of its T and its output.
    taps: [(&'static str, &'static str); 3],
    couple: Part,
}
impl Schematic for Shell {
    fn block(&self) -> Block {
        let [input, middle, output] = self.taps.map(|(id, name)| Block::Tap(id, name));
        let t = Block::Row(vec![self.t[0].into(), middle, self.leg.to_ground(), self.t[1].into()]);
        Block::Titled(self.title, Box::new(Block::Row(vec![
            self.input.clone(), input, self.down.to_ground(),
            Block::Amplifier(Box::new(Block::Beside(vec![self.across.into(), t])), self.amplifier),
            output, self.couple.into(),
        ])))
    }
}

fn low() -> Shell {
    Shell {
        title: "Low shell",
        input: Block::Beside(vec![
            capacitor(0.0068e-6, noted("Low shell: edge", "Lets the pulse’s edges past the resistor, so the shell is struck by a sharp click at the start and another at the end.")).into(),
            resistor(100e3, noted("Low shell: input", "With the 680 Ω to ground it cuts the pulse to under a hundredth, so the shell gets a gentle push while the pulse lasts.")).into(),
        ]),
        down: resistor(680.0, noted("Low shell: input to ground", "The lower half of the divider that makes the pulse small.")),
        across: resistor(820e3, noted("Low shell: across the T", "Sets how long the shell rings, and its pitch with it. More ohms: longer and lower.")),
        t: [
            capacitor(0.056e-6, noted("Low shell: first capacitor", "One of the two that set the pitch, and how long the shell rings. Smaller: higher and shorter.").number("C58").origin(Origin::Later)),
            capacitor(0.027e-6, noted("Low shell: second capacitor", "The other of the two. Smaller: higher and shorter.")),
        ],
        leg: resistor(680.0, noted("Low shell: leg", "The T’s leg to ground. More ohms: lower, but it rings as long.")),
        amplifier: noted("Low shell: amplifier", "An op-amp with a bridged T in its feedback. Struck once, it rings at about 174 Hz and dies away: the drum’s lower tone."),
        taps: [("low in", "Low shell’s input"), ("low t", "Low shell, middle of the T"), ("low", "Low shell")],
        couple: capacitor(0.047e-6, noted("Low shell to TONE", "Holds back what is steady, and some of the lowest sound.")),
    }
}
fn high() -> Shell {
    Shell {
        title: "High shell",
        input: resistor(10e3, noted("High shell: input", "With the 220 Ω to ground it cuts the pulse to about a fiftieth. No capacitor here, unlike the low shell.").number("R191").origin(Origin::Later)).into(),
        down: resistor(220.0, noted("High shell: input to ground", "The lower half of the divider that makes the pulse small.")),
        across: resistor(1e6, noted("High shell: across the T", "Sets how long the shell rings, and its pitch with it. More ohms: longer and lower.")),
        t: [
            capacitor(0.0068e-6, noted("High shell: first capacitor", "One of the two that set the pitch, and how long the shell rings. Smaller: higher and shorter.")),
            capacitor(0.015e-6, noted("High shell: second capacitor", "The other of the two. Smaller: higher and shorter.").number("C61").origin(Origin::Later)),
        ],
        leg: resistor(2.2e3, noted("High shell: leg", "The T’s leg to ground. More ohms: lower, but it rings as long.")),
        amplifier: noted("High shell: amplifier", "The same circuit with other parts. It rings at about 336 Hz: the drum’s upper tone."),
        taps: [("high in", "High shell’s input"), ("high t", "High shell, middle of the T"), ("high", "High shell")],
        couple: capacitor(0.047e-6, noted("High shell to TONE", "Holds back what is steady, and some of the lowest sound.")),
    }
}
/// Both shells and TONE, from the pulse to the output amplifier's input.
fn shells(tone: f64) -> Block {
    Block::Row(vec![
        Block::Balance(Box::new([low().block(), high().block()]), Pot {
            label: "TONE", ohms: 100e3, at: tone,
            about: noted("TONE", "Balances the shells: at 0 mostly the low one, at the top mostly the high one. A little of the other always comes through the knob’s track, and at the top the low shell is what is left in the end, because it rings three times as long. Turn it above."),
        }),
        Block::Tap("tone", "TONE’s wiper"),
        resistor(100e3, noted("Shells to the output amplifier", "The shells’ share of the sum, as a current.")).into(),
    ])
}

const CHOPPER: Chopper = Chopper {
    diode: noted("The chopper’s diode", "The less is left on C51, the more slowly it empties through this, which gives the wires their long quiet tail.").number("D54"),
    transistor: noted("The chopper", "Pulls the envelope down to almost nothing whenever the noise at its base allows. So the noise decides the timbre and the envelope how loud.").number("Q48"),
    noise: noted("White noise", "A transistor’s junction, amplified to 130 mV. It never stops, so no two strikes are the same."),
    bias: resistor(2.2e6, noted("Bias", "Holds the transistor on from the +15 V supply, so it conducts until the noise turns it off.")),
    couple: capacitor(0.022e-6, noted("Noise to the base", "Lets the noise through and holds back what is steady.")),
    emitter: resistor(Chop::EMITTER, noted("Emitter resistor", "Softens how sharply the transistor turns on. The plug-in has the same value in every sound that is chopped.").origin(Origin::Unrecorded)),
};
/// The wires: C51's envelope, chopped by noise, then a high-pass.
fn wires() -> Block {
    let high_pass = "Two capacitors and a follower keep only the top of the noise, so the envelope itself isn’t heard as a thump.";
    let smooth = "With the capacitor after it, it takes the click off the start.";
    Block::Titled("Wires: an envelope, chopped by noise", Box::new(Block::Row(vec![
        Block::Charge(Charge {
            pot: Pot {
                label: "SNAPPY", ohms: 100e3, at: 0.5,
                about: noted("SNAPPY", "How much of the pulse charges the wires’ envelope, and so how loud the wires are and how long they last. On a plain strike no wires are heard below about 20 %: the charging diode and the chopper’s each keep the first part of the voltage. Turn it above."),
            },
            foot: FOOT as f64,
            foot_about: noted("Under SNAPPY", "A tenth of SNAPPY’s ohms, so an eleventh of the pulse is left when SNAPPY is at 0. The plug-in has only this share, not the ohms.").origin(Origin::Simplified),
            drop: (DIODE + LOST) as f64,
            diode: noted("Charging diode", "Lets the pulse charge C51, and stops it running back. 0.6 V are lost here, and 0.28 V more that we chose, for how loud the wires are with SNAPPY at a quarter.").origin(Origin::Ours),
            through: resistor(CHARGE as f64, noted("Charging resistor", "How fast C51 fills during the 1 ms pulse.")),
        }),
        Block::Tap("envelope", "Wires’ envelope, C51"),
        capacitor(0.6e-6, noted("The wires’ envelope", "Holds the charge that the noise is chopped from: it empties and the wires fade. 0.47 µF is printed; with that they were gone too soon beside a recorded unit, and a quarter more is within an old electrolytic’s tolerance (F-618).").number("C51").origin(Origin::Ours)).to_ground(),
        resistor(1.4e6, noted("Leak", "Not a part in the original: what leaks out of C51. It hardly matters until the diode is almost shut, and then ends the tail as in a recorded unit (F-618).").origin(Origin::Ours)).to_ground(),
        resistor(15e3, noted("Envelope smoothing", smooth)).into(),
        Block::Tap("smoothed", "Smoothed envelope"),
        capacitor(0.1e-6, noted("Envelope smoothing", "With the 15 kΩ before it, it takes the click off the start.")).to_ground(),
        resistor(15e3, noted("Supply of the chopper", "The transistor’s only supply. When it conducts, all of the envelope is lost across this and the resistor before it.")).into(),
        Block::Tap("chopped", "Chopped noise"),
        capacitor(0.0037e-6, noted("Chopped noise: treble", "Rounds the chopped edges a little.")).to_ground(),
        Block::Chopper(CHOPPER),
        capacitor(0.0018e-6, noted("High-pass: first capacitor", high_pass)).into(),
        Block::Beside(vec![
            resistor(22e3, noted("High-pass: back from the follower", "Makes the corner sharper than two capacitors alone would.")).into(),
            Block::Row(vec![
                capacitor(0.0018e-6, noted("High-pass: second capacitor", high_pass)).into(),
                Block::Tap("follower", "Follower’s input"),
                resistor(47e3, noted("High-pass: to ground", "Sets the corner, with the two capacitors and the 22 kΩ.")).to_ground(),
                Block::Follower(noted("Follower", "A transistor that repeats its input without loading it. The plug-in takes it as perfect.").origin(Origin::Simplified)),
            ]),
        ]),
        Block::Tap("passed", "High-passed noise"),
        capacitor(0.01e-6, noted("Wires to the output amplifier", "With the 27 kΩ it takes off some more bass.")).into(),
        resistor(27e3, noted("Wires to the output amplifier", "The wires’ share of the sum, as a current. Fewer ohms than the shells’ 100 kΩ, so the wires count for more.")).into(),
    ])))
}

/// All of it, as the service notes have it.
pub struct SnareCircuit;
impl Schematic for SnareCircuit {
    fn block(&self) -> Block {
        Block::Row(vec![
            Block::Tap("trigger", "Trigger"),
            Block::Source(Source {
                label: "TRIGGER", plain: 4.4, most: 14.4,
                about: noted("Trigger", "A 1 ms pulse. Its height is how hard the drum is struck: 4.4 V for a plain step, up to 14.4 V with a full accent. It strikes both shells and charges the wires’ envelope."),
            }),
            Block::Sum(Box::new([shells(0.5), wires()]), Box::new(Block::Row(vec![
                Block::Tap("sum", "Sum of shells and wires"),
                Block::Level(schematic::Level {
                    amplifier: noted("Output amplifier", "Adds the shells and the wires, and turns them upside down. The plug-in stops it at 13.5 V either way, near its 15 V supplies.").origin(Origin::Simplified),
                    pot: Pot { label: "LEVEL", ohms: Level::TRACK, at: 1.0, about: noted("LEVEL", "The output amplifier’s feedback: the more ohms, the louder. An audio taper, so half way up is 15 % of it. Turn it above.") },
                    beside: resistor(Level::BESIDE, noted("Beside LEVEL", "Limits how loud LEVEL can go.")),
                    treble: capacitor(TREBLE, noted("Beside LEVEL: treble", "Takes off a little treble when LEVEL is up.")),
                }),
                Block::Tap("output", "Output"),
                Block::Output(noted("Output", "What the drum gives, in volts. The plug-in then mixes it with the others.")),
            ]))),
        ])
    }
}

/// The input of the output amplifier, which stays at 0 V, and a node that has what flows in there, in volts for 100k and upside down.
fn summed(c: &mut Circuit) -> (Node, Node) {
    let (sum, volts) = (c.node(), c.node());
    c.resistor(sum, volts, 100e3);
    c.amplifier(GROUND, sum, volts);
    (sum, volts)
}

/// The wires with their chopper: the noise, its supply and what charges C51 go in, C51's voltage and the wires come out.
fn wired(sr: f32) -> Module<8, 3, 3, 0, 2> {
    let mut c = Circuit::default();
    let (sum, volts) = summed(&mut c);
    wires().wire(&mut c, GROUND, sum);
    let (e, x, before) = (c.tapped("envelope"), c.tapped("chopped"), c.capacitors());
    let [noise, supply] = CHOPPER.chop().wire(&mut c, x);
    let m = Module::new(&c, [noise, supply, In::Amps(e)], [], [Out::Volts(e, GROUND), Out::Volts(volts, GROUND)], sr as f64);
    CHOPPER.chop().charged(m, before, sr)
}

#[derive(Clone)]
pub struct Snare {
    pub(super) pulse: Trigger,
    drums: Dial<1, 1>,
    wires: Module<8, 3, 3, 0, 2>,
    /// Volts across C51.
    held: f64,
    level: Level,
}
impl Snare {
    pub fn new(sr: f32) -> Self {
        let drums = Dial::new(|tone| {
            let mut c = Circuit::default();
            let t = c.source();
            let (sum, volts) = summed(&mut c);
            shells(tone).wire(&mut c, t, sum);
            c.build([t], [volts], sr as f64)
        });
        Self { pulse: Trigger::default(), drums, wires: wired(sr), held: 0.0, level: Level::new(TREBLE as f32) }
    }
    /// Back to how `rest` is, without allocating.
    pub fn settle(&mut self, rest: &Self) {
        let Self { pulse, drums, wires, held, level } = self;
        pulse.clone_from(&rest.pulse);
        drums.clone_from(&rest.drums);
        wires.clone_from(&rest.wires);
        *held = rest.held;
        level.clone_from(&rest.level);
    }
    /// Samples that found no answer, and were silent.
    #[cfg(test)]
    pub fn missed(&self) -> usize {
        self.wires.missed
    }
    pub fn next(&mut self, noise: f32, tone: Knob, snappy: Knob, level: Knob, sr: f32) -> f32 {
        let pulse = self.pulse.next();
        let [drums] = self.drums.turn(tone.at).process([pulse]);
        let up = charge(pulse * (FOOT + snappy.at) / (FOOT + 1.0) - DIODE - LOST, self.held as f32, CHARGE);
        let wires;
        [self.held, wires] = self.wires.process([noise as f64, Chop::SUPPLY, up as f64]);
        self.level.next(-wires as f32 - drums, level, sr)
    }
}

#[cfg(test)]
mod tests;
