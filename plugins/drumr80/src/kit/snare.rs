//! The snare drum: two tones and chopped noise. The tones have the parts that the service notes print under "portion changed" (C58, C61, R191, R200).
//!
//! The sound is made from its list, `circuits/drumr80/snare.txt`. `SnareCircuit` is its drawing, block by block, with the list's values; the tests hold the one against the other.

use super::{Dial, DIODE, ELSEWHERE, Knob, LEVEL, LOADS, Level, Trigger, charge, of, summed};
use synth_dsp::{
    chop::Chop,
    circuit::{Circuit, Filter, GROUND, Node},
    parts::Parts,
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
/// What leaks out of C51, in ohms: no part of the original, but fitted to a recorded unit (F-620).
const LEAK: f64 = 1.4e6;

fn parts() -> Parts {
    Parts::read(include_str!("../../../../circuits/drumr80/snare.txt"))
}
/// How much of the pulse SNAPPY keeps at 0, against its own share.
fn foot(list: &Parts) -> f32 {
    of(list, "R199") / of(list, "VR9")
}
/// Between the diode and C51, in ohms.
fn through(list: &Parts) -> f32 {
    of(list, "R187")
}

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

fn low(list: &Parts) -> Shell {
    let v = |name: &str| list.part(name).number();
    Shell {
        title: "Low shell",
        input: Block::Beside(vec![
            capacitor(v("C57"), noted("Low shell: edge", "Lets the pulse’s edges past the resistor, so the shell is struck by a sharp click at the start and another at the end.")).into(),
            resistor(v("R189"), noted("Low shell: input", "With the 680 Ω to ground it cuts the pulse to under a hundredth, so the shell gets a gentle push while the pulse lasts.")).into(),
        ]),
        down: resistor(v("R190"), noted("Low shell: input to ground", "The lower half of the divider that makes the pulse small.")),
        across: resistor(v("R197"), noted("Low shell: across the T", "Sets how long the shell rings, and its pitch with it. More ohms: longer and lower.")),
        t: [
            capacitor(v("C58"), noted("Low shell: first capacitor", "One of the two that set the pitch, and how long the shell rings. Smaller: higher and shorter.").number("C58").origin(Origin::Later)),
            capacitor(v("C59"), noted("Low shell: second capacitor", "The other of the two. Smaller: higher and shorter.")),
        ],
        leg: resistor(v("R196"), noted("Low shell: leg", "The T’s leg to ground. More ohms: lower, but it rings as long.")),
        amplifier: noted("Low shell: amplifier", "An op-amp with a bridged T in its feedback. Struck once, it rings at about 174 Hz and dies away: the drum’s lower tone."),
        taps: [("low in", "Low shell’s input"), ("low t", "Low shell, middle of the T"), ("low", "Low shell")],
        couple: capacitor(v("C63"), noted("Low shell to TONE", "Holds back what is steady, and some of the lowest sound.")),
    }
}
fn high(list: &Parts) -> Shell {
    let v = |name: &str| list.part(name).number();
    Shell {
        title: "High shell",
        input: resistor(v("R191"), noted("High shell: input", "With the 220 Ω to ground it cuts the pulse to about a fiftieth. No capacitor here, unlike the low shell.").number("R191").origin(Origin::Later)).into(),
        down: resistor(v("R192"), noted("High shell: input to ground", "The lower half of the divider that makes the pulse small.")),
        across: resistor(v("R198"), noted("High shell: across the T", "Sets how long the shell rings, and its pitch with it. More ohms: longer and lower.")),
        t: [
            capacitor(v("C60"), noted("High shell: first capacitor", "One of the two that set the pitch, and how long the shell rings. Smaller: higher and shorter.")),
            capacitor(v("C61"), noted("High shell: second capacitor", "The other of the two. Smaller: higher and shorter.").number("C61").origin(Origin::Later)),
        ],
        leg: resistor(v("R195"), noted("High shell: leg", "The T’s leg to ground. More ohms: lower, but it rings as long.")),
        amplifier: noted("High shell: amplifier", "The same circuit with other parts. It rings at about 336 Hz: the drum’s upper tone."),
        taps: [("high in", "High shell’s input"), ("high t", "High shell, middle of the T"), ("high", "High shell")],
        couple: capacitor(v("C65"), noted("High shell to TONE", "Holds back what is steady, and some of the lowest sound.")),
    }
}
/// Both shells and TONE, from the pulse to the output amplifier's input.
fn shells(tone: f64) -> Block {
    let list = parts();
    let v = |name: &str| list.part(name).number();
    Block::Row(vec![
        Block::Balance(Box::new([low(&list).block(), high(&list).block()]), Pot {
            label: "TONE", ohms: v("VR8"), at: tone,
            about: noted("TONE", "Balances the shells: at 0 mostly the low one, at the top mostly the high one. A little of the other always comes through the knob’s track, and at the top the low shell is what is left in the end, because it rings three times as long. Turn it above."),
        }),
        Block::Tap("tone", "TONE’s wiper"),
        resistor(v("R204"), noted("Shells to the output amplifier", "The shells’ share of the sum, as a current.")).into(),
    ])
}

fn chopper(list: &Parts) -> Chopper {
    let v = |name: &str| list.part(name).number();
    Chopper {
        diode: noted("The chopper’s diode", "The less is left on C51, the more slowly it empties through this, which gives the wires their long quiet tail.").number("D54"),
        transistor: noted("The chopper", "Pulls the envelope down to almost nothing whenever the noise at its base allows. So the noise decides the timbre and the envelope how loud.").number("Q48"),
        noise: noted("White noise", "A transistor’s junction, amplified to 130 mV. It never stops, so no two strikes are the same."),
        bias: resistor(v("R194"), noted("Bias", "Holds the transistor on from the +15 V supply, so it conducts until the noise turns it off.")),
        couple: capacitor(v("C56"), noted("Noise to the base", "Lets the noise through and holds back what is steady.")),
        emitter: resistor(v("R188"), noted("Emitter resistor", "Softens how sharply the transistor turns on. The plug-in has the same value in every sound that is chopped.").origin(Origin::Unrecorded)),
    }
}
/// The wires: C51's envelope, chopped by noise, then a high-pass.
fn wires() -> Block {
    let list = parts();
    let v = |name: &str| list.part(name).number();
    let high_pass = "Two capacitors and a follower keep only the top of the noise, so the envelope itself isn’t heard as a thump.";
    let smooth = "With the capacitor after it, it takes the click off the start.";
    Block::Titled("Wires: an envelope, chopped by noise", Box::new(Block::Row(vec![
        Block::Charge(Charge {
            pot: Pot {
                label: "SNAPPY", ohms: v("VR9"), at: 0.5,
                about: noted("SNAPPY", "How much of the pulse charges the wires’ envelope, and so how loud the wires are and how long they last. On a plain strike no wires are heard below about 20 %: the charging diode and the chopper’s each keep the first part of the voltage. Turn it above."),
            },
            foot: foot(&list) as f64,
            foot_about: noted("Under SNAPPY", "A tenth of SNAPPY’s ohms, so an eleventh of the pulse is left when SNAPPY is at 0. The plug-in has only this share, not the ohms.").origin(Origin::Simplified),
            drop: (DIODE + LOST) as f64,
            diode: noted("Charging diode", "Lets the pulse charge C51, and stops it running back. 0.6 V are lost here, and 0.28 V more that we chose, for how loud the wires are with SNAPPY at a quarter.").origin(Origin::Ours),
            through: resistor(through(&list) as f64, noted("Charging resistor", "How fast C51 fills during the 1 ms pulse.")),
        }),
        Block::Tap("envelope", "Wires’ envelope, C51"),
        capacitor(v("C51"), noted("The wires’ envelope", "Holds the charge that the noise is chopped from: it empties and the wires fade. 0.47 µF is printed; with that they were gone too soon beside a recorded unit, and a quarter more is within an old electrolytic’s tolerance (F-620).").number("C51").origin(Origin::Ours)).to_ground(),
        resistor(LEAK, noted("Leak", "Not a part in the original: what leaks out of C51. It hardly matters until the diode is almost shut, and then ends the tail as in a recorded unit (F-620).").origin(Origin::Ours)).to_ground(),
        resistor(v("R184"), noted("Envelope smoothing", smooth)).into(),
        Block::Tap("smoothed", "Smoothed envelope"),
        capacitor(v("C52"), noted("Envelope smoothing", "With the 15 kΩ before it, it takes the click off the start.")).to_ground(),
        resistor(v("R185"), noted("Supply of the chopper", "The transistor’s only supply. When it conducts, all of the envelope is lost across this and the resistor before it.")).into(),
        Block::Tap("chopped", "Chopped noise"),
        capacitor(v("C53") + v("C54"), noted("Chopped noise: treble", "Rounds the chopped edges a little.")).to_ground(),
        Block::Chopper(chopper(&list)),
        capacitor(v("C66"), noted("High-pass: first capacitor", high_pass)).into(),
        Block::Beside(vec![
            resistor(v("R201"), noted("High-pass: back from the follower", "Makes the corner sharper than two capacitors alone would.")).into(),
            Block::Row(vec![
                capacitor(v("C67"), noted("High-pass: second capacitor", high_pass)).into(),
                Block::Tap("follower", "Follower’s input"),
                resistor(v("R202"), noted("High-pass: to ground", "Sets the corner, with the two capacitors and the 22 kΩ.")).to_ground(),
                Block::Follower(noted("Follower", "A transistor that repeats its input without loading it. The plug-in takes it as perfect.").origin(Origin::Simplified)),
            ]),
        ]),
        Block::Tap("passed", "High-passed noise"),
        capacitor(v("C69"), noted("Wires to the output amplifier", "With the 27 kΩ it takes off some more bass.")).into(),
        resistor(v("R205"), noted("Wires to the output amplifier", "The wires’ share of the sum, as a current. Fewer ohms than the shells’ 100 kΩ, so the wires count for more.")).into(),
    ])))
}

/// All of it, as the service notes have it.
pub struct SnareCircuit;
impl Schematic for SnareCircuit {
    fn block(&self) -> Block {
        let list = parts();
        let v = |name: &str| list.part(name).number();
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
                    pot: Pot { label: "LEVEL", ohms: v("VR7"), at: 1.0, about: noted("LEVEL", "The output amplifier’s feedback: the more ohms, the louder. An audio taper, so half way up is 15 % of it. Turn it above.") },
                    beside: resistor(v("R210"), noted("Beside LEVEL", "Limits how loud LEVEL can go.")),
                    treble: capacitor(v("C70"), noted("Beside LEVEL: treble", "Takes off a little treble when LEVEL is up.")),
                }),
                Block::Tap("output", "Output"),
                Block::Output(noted("Output", "What the drum gives, in volts. The plug-in then mixes it with the others.")),
            ]))),
        ])
    }
}

// what each of the two programs has of the list
const SHELLS: &str = "C57 R189 R190 IC14a R197 C58 C59 R196 C63 R191 R192 IC14b R198 C60 C61 R195 C65 VR8 R204";
const WIRES: &str = "C51 R184 C52 R185 D54 Q48 R188 C53 C54 R194 C56 C66 R201 C67 R202 Q49 C69 R205";
const CHARGES: (&str, &str) = ("VR9 R199 R186 Q47 R187 C55 R193", "`charge` has them, with a fixed voltage lost in Q47, and a supply that stays");
const REST: [(&str, &str); 2] = [("R203", LOADS), ("IC13a R210 C70 VR7 C68 R206 R207", LEVEL)];

/// Both shells with TONE at one place: the pulse goes in, and what they give at LEVEL's amplifier comes out, upside down.
fn drums(tone: f64, sr: f32) -> Filter<1, 1> {
    let [list] = parts().cut([SHELLS], &[CHARGES, REST[0], REST[1], (WIRES, ELSEWHERE)]);
    let mut b = list.board();
    let pulse = b.source(list.edge("T"));
    for ic in ["IC14a", "IC14b"] { list.ideal(&mut b, ic) }
    let pot = list.take("VR8");
    let &[high, wiper, low] = &pot.ends[..] else { panic!("TONE has a wiper") };
    // an ohm that is left at each end
    b.r(low, wiper, pot.number() * tone + 1.0);
    b.r(wiper, high, pot.number() * (1.0 - tone) + 1.0);
    let out = summed(&mut b, list.part("R204").other("tone"));
    list.place(&mut b, &[]);
    b.c.build([pulse], [out], sr as f64)
}
/// The wires with their chopper, and where something goes in and out: the noise, its supply, C51 and the chopped noise, and what they give.
struct Strings {
    c: Circuit,
    noise: Node,
    supply: Node,
    envelope: Node,
    chopped: Node,
    out: Node,
    /// The number and the farads of the capacitor before the chopper's base.
    rests: (usize, f64),
}
fn strings() -> Strings {
    let [list] = parts().cut([WIRES], &[CHARGES, REST[0], REST[1], (SHELLS, ELSEWHERE)]);
    let mut b = list.board();
    let (noise, supply) = (b.source(list.edge("WN")), b.at("+15"));
    let (earth, chopped) = ("gnd", list.part("D54").ends[0]);
    let envelope = list.part("C51").other(earth);
    let out = summed(&mut b, list.part("R205").other("c69"));
    b.r(envelope, earth, LEAK);
    let rests = (list.numbered(&mut b, "C56", list.part("Q48").ends[0]), list.part("C56").number());
    Chop::take(&list, &mut b, "D54", "Q48");
    // one on each side of D54 in the drawing
    list.as_one(&mut b, "C53 C54", [chopped, earth], |f| f[0] + f[1]);
    let (e, x) = (b.at(envelope), b.at(chopped));
    b.c.emptied(x, GROUND);
    list.ideal_follower(&mut b, "Q49");
    list.place(&mut b, &[]);
    Strings { c: b.c, noise, supply, envelope: e, chopped: x, out, rests }
}
/// The noise, its supply and what charges C51 go in, C51's voltage and the wires come out.
fn wired(sr: f32) -> Module<8, 3, 3, 0, 2> {
    let Strings { c, noise, supply, envelope, out, rests: (i, farads), .. } = strings();
    Chop::rested(Module::new(&c, [In::Volts(noise), In::Volts(supply), In::Amps(envelope)], [], [Out::Volts(envelope, GROUND), Out::Volts(out, GROUND)], sr as f64), farads, i, sr)
}

#[derive(Clone)]
pub struct Snare {
    pub(super) pulse: Trigger,
    drums: Dial<1, 1>,
    wires: Module<8, 3, 3, 0, 2>,
    /// Volts across C51.
    held: f64,
    /// SNAPPY's `foot`, and R187.
    foot: f32,
    through: f32,
    level: Level,
}
impl Snare {
    pub fn new(sr: f32) -> Self {
        let list = parts();
        Self {
            pulse: Trigger::default(), drums: Dial::new(|tone| drums(tone, sr)), wires: wired(sr), held: 0.0, foot: foot(&list), through: through(&list),
            level: Level::of(&list, ["VR7", "R210", "C70"]),
        }
    }
    /// Back to how `rest` is, without allocating.
    pub fn settle(&mut self, rest: &Self) {
        let Self { pulse, drums, wires, held, foot: _, through: _, level } = self;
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
        let up = charge(pulse * (self.foot + snappy.at) / (self.foot + 1.0) - DIODE - LOST, self.held as f32, self.through);
        let wires;
        [self.held, wires] = self.wires.process([noise as f64, Chop::SUPPLY, up as f64]);
        self.level.next(-wires as f32 - drums, level, sr)
    }
}

#[cfg(test)]
mod tests;
