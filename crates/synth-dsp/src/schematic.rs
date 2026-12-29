//! A circuit as it is drawn: blocks in a row, beside each other or across an amplifier, down to single parts.
//!
//! One description serves twice. `Block::wire` puts its parts into a `Circuit`, which calculates the sound; the crate `synth-schematic` lays the
//! same blocks out as a drawing. So the drawing has the values that sound, and no part can be in one and not in the other.
//!
//! What a `Circuit` cannot calculate, because it is not linear or is not a part, is a block too: `Source`, `Charge`, `Chopper`, `Level` and
//! `Output`. `wire` leaves those out, and the voice calculates them: it finds the nodes it needs by their `Tap`.
//!
//! A module that is used more than once, or has a name of its own, implements `Schematic`.

use crate::{
    circuit::{Circuit, GROUND, Node},
    swing::Swing,
};

pub trait Schematic {
    fn block(&self) -> Block;
}

/// Where a value is from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Origin {
    /// Nobody has said, so the drawing says that.
    #[default]
    Unrecorded,
    ServiceNotes,
    /// The service notes' value for later machines.
    Later,
    /// Fitted to recordings, or added by us.
    Ours,
    /// The plug-in takes something simpler.
    Simplified,
}

/// What there is to say about a part.
#[derive(Clone, Copy, Debug, Default)]
pub struct About {
    pub name: &'static str,
    pub says: &'static str,
    /// Its number in the service notes, if we have it.
    pub number: &'static str,
    pub origin: Origin,
}
/// What it is called and what it does. Say where it is from with `origin`.
pub const fn about(name: &'static str, says: &'static str) -> About {
    About { name, says, number: "", origin: Origin::Unrecorded }
}
impl About {
    pub const fn number(mut self, number: &'static str) -> Self {
        self.number = number;
        self
    }
    pub const fn origin(mut self, origin: Origin) -> Self {
        self.origin = origin;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Resistor, Capacitor }

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: Kind,
    /// Ohms or farads.
    pub value: f64,
    pub about: About,
}
pub const fn resistor(ohms: f64, about: About) -> Part {
    Part { kind: Kind::Resistor, value: ohms, about }
}
pub const fn capacitor(farads: f64, about: About) -> Part {
    Part { kind: Kind::Capacitor, value: farads, about }
}
impl Part {
    /// From the line to ground.
    pub fn to_ground(self) -> Block {
        Block::Shunt(self)
    }
    fn wire(&self, c: &mut Circuit, a: Node, b: Node) {
        match self.kind {
            Kind::Resistor => c.resistor(a, b, self.value),
            Kind::Capacitor => c.capacitor(a, b, self.value),
        }
    }
}
impl From<Part> for Block {
    fn from(p: Part) -> Self {
        Block::Part(p)
    }
}

/// A knob on the panel.
#[derive(Clone, Copy, Debug)]
pub struct Pot {
    pub label: &'static str,
    pub ohms: f64,
    /// Where it stands, 0..1.
    pub at: f64,
    pub about: About,
}

/// How a pulse charges a capacitor: through a knob, which keeps a share of it at 0, a diode and a resistor.
#[derive(Clone, Copy, Debug)]
pub struct Charge {
    pub pot: Pot,
    /// The resistor under the knob, as a share of the knob's.
    pub foot: f64,
    pub foot_about: About,
    /// Volts lost in the diode.
    pub drop: f64,
    pub diode: About,
    pub through: Part,
}
/// A transistor with no supply but the envelope on its line, which it pulls down as the noise at its base says: a `Swing`.
#[derive(Clone, Copy, Debug)]
pub struct Chopper {
    pub diode: About,
    pub transistor: About,
    pub noise: About,
    pub bias: Part,
    pub couple: Part,
    pub emitter: Part,
}
impl Chopper {
    pub fn swing(&self, sample_rate: f32) -> Swing {
        Swing::new(self.bias.value as f32, self.couple.value as f32, 0.0, sample_rate)
    }
}
/// The amplifier at a voice's output. Its − input, which is where the line ends, stays at 0 V, and its knob is its feedback.
#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub amplifier: About,
    /// An audio taper.
    pub pot: Pot,
    pub beside: Part,
    pub treble: Part,
}
/// The pulse that strikes the voice, in volts.
#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub label: &'static str,
    pub plain: f64,
    pub most: f64,
    pub about: About,
}

/// What lies between two nodes; signals go from left to right.
#[derive(Clone, Debug)]
pub enum Block {
    Part(Part),
    /// Hangs from the line to ground.
    Shunt(Part),
    /// One after the other.
    Row(Vec<Block>),
    /// All between the same two nodes. The last is drawn on the line, the others above it.
    Beside(Vec<Block>),
    /// An op-amp that takes the line at its + input, with this between its − input and its output.
    Amplifier(Box<Block>, About),
    /// Repeats the line without loading it.
    Follower(About),
    /// Two ways from the same node to the two ends of a knob, whose wiper goes on.
    Balance(Box<[Block; 2]>, Pot),
    /// Two ways from the same node that meet again, and what follows them. (A third would have to cross one of them where they are drawn.)
    Sum(Box<[Block; 2]>, Box<Block>),
    /// Drawn with a heading.
    Titled(&'static str, Box<Block>),
    /// A name for the node here: what the voice asks for it by, and what the drawing calls it.
    Tap(&'static str, &'static str),
    Source(Source),
    Charge(Charge),
    Chopper(Chopper),
    Level(Level),
    Output(About),
}

impl Block {
    /// Both its ends are the same node.
    pub fn stays(&self) -> bool {
        match self {
            Self::Shunt(_) | Self::Tap(..) | Self::Source(_) | Self::Chopper(_) | Self::Output(_) => true,
            Self::Row(blocks) => blocks.iter().all(Self::stays),
            Self::Titled(_, b) => b.stays(),
            _ => false,
        }
    }
    /// Puts its parts into `c`, between these nodes. `Tap`s become `c.tap`s.
    pub fn wire(&self, c: &mut Circuit, from: Node, to: Node) {
        match self {
            Self::Part(p) => p.wire(c, from, to),
            Self::Shunt(p) => p.wire(c, from, GROUND),
            Self::Row(blocks) => {
                let last = blocks.iter().rposition(|b| !b.stays());
                let mut at = from;
                for (i, b) in blocks.iter().enumerate() {
                    let next = if b.stays() { at } else if Some(i) == last { to } else { c.node() };
                    b.wire(c, at, next);
                    at = next;
                }
            }
            Self::Beside(blocks) => blocks.iter().for_each(|b| b.wire(c, from, to)),
            Self::Amplifier(across, _) => {
                let minus = c.node();
                c.amplifier(from, minus, to);
                across.wire(c, minus, to);
            }
            Self::Follower(_) => c.amplifier(from, to, to),
            Self::Balance(ways, pot) => {
                let ends = [c.node(), c.node()];
                for (way, end) in ways.iter().zip(ends) { way.wire(c, from, end) }
                // an ohm that is left at each end
                c.resistor(ends[0], to, pot.ohms * pot.at + 1.0);
                c.resistor(to, ends[1], pot.ohms * (1.0 - pot.at) + 1.0);
            }
            Self::Sum(ways, then) => {
                let sum = c.node();
                ways.iter().for_each(|w| w.wire(c, from, sum));
                then.wire(c, sum, to);
            }
            Self::Titled(_, b) => b.wire(c, from, to),
            Self::Tap(id, _) => c.tap(id, from),
            Self::Source(_) | Self::Charge(_) | Self::Chopper(_) | Self::Level(_) | Self::Output(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_become_the_circuit_they_describe() {
        let what = about("", "");
        // a shell of a drum, once as blocks and once by hand
        let tee = Block::Row(vec![capacitor(15e-9, what).into(), resistor(20e3, what).to_ground(), capacitor(15e-9, what).into()]);
        let shell = Block::Row(vec![
            resistor(10e3, what).into(), resistor(220.0, what).to_ground(), Block::Tap("in", "input"),
            Block::Amplifier(Box::new(Block::Beside(vec![resistor(1e6, what).into(), tee])), what),
        ]);
        let mut c = Circuit::default();
        let (t, out) = (c.source(), c.node());
        shell.wire(&mut c, t, out);
        let mut blocks = c.build([t], [out, c.tapped("in")], 96000.0);

        let mut c = Circuit::default();
        let (t, plus, minus, mid, out) = (c.source(), c.node(), c.node(), c.node(), c.node());
        c.resistor(t, plus, 10e3);
        c.resistor(plus, GROUND, 220.0);
        c.amplifier(plus, minus, out);
        c.resistor(minus, out, 1e6);
        c.capacitor(minus, mid, 15e-9);
        c.resistor(mid, GROUND, 20e3);
        c.capacitor(mid, out, 15e-9);
        let mut hand = c.build([t], [out, plus], 96000.0);
        for i in 0..9600 {
            let x = [if i < 96 { 5.0 } else { 0.0 }];
            let (a, b) = (blocks.process(x), hand.process(x));
            assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5), "{i}: {a:?} {b:?}");
        }
    }
}
