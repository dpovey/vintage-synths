//! The types that a diode, a transistor or a chip can be. A saved change keeps the name, so a project gets a better model when there is one.
//!
//! Those of a unit's own circuit have the values that its design note gives. The others are typical ones, good enough to hear which way a change goes; none was fitted to a
//! measured part.

macro_rules! types { ($(#[$about:meta])* $name:ident { $($(#[$says:meta])* $field:ident: $of:ty),* $(,)? }, $all:ident = $($values:tt)*) => {
    $(#[$about])*
    #[derive(Debug)]
    pub struct $name { pub name: &'static str, $($(#[$says])* pub $field: $of),* }
    impl PartialEq for $name { fn eq(&self, other: &Self) -> bool { self.name == other.name } }
    impl $name {
        pub fn called(name: &str) -> Option<&'static Self> { $all.iter().find(|t| t.name.eq_ignore_ascii_case(name)) }
    }
    pub static $all: &[$name] = &$($values)*;
} }

types!(Diode {
    /// Its saturation current.
    amperes: f64,
    /// For each factor e.
    volts: f64,
}, DIODES = [
    Diode { name: "1N914", amperes: 2.52e-9, volts: 1.752 * 0.02585 },
    // about 0.25 V with a tenth of a milliampere and 0.45 with 2
    Diode { name: "1N34A", amperes: 2.4e-6, volts: 0.0668 },
    // about 1.6 V with a tenth of a milliampere and 1.75 with 2
    Diode { name: "red-LED", amperes: 4e-18, volts: 2.0 * 0.02585 },
]);

types!(Transistor {
    amperes: f64,
    gain: f64,
    reverse: f64,
}, TRANSISTORS = [
    Transistor { name: "silicon", amperes: 1e-14, gain: 200.0, reverse: 2.0 },
    Transistor { name: "silicon-high-gain", amperes: 1e-14, gain: 500.0, reverse: 2.0 },
    // conducts at a fifth of a volt, and amplifies less
    Transistor { name: "germanium", amperes: 1e-6, gain: 80.0, reverse: 10.0 },
]);

types!(
/// A field-effect transistor with an n-channel.
Channel {
    /// With gate and source together.
    amperes: f64,
    /// How far below the source its gate shuts it.
    shut: f64,
}, CHANNELS = [
    Channel { name: "2N5458", amperes: 4e-3, shut: 2.0 },
    Channel { name: "J201", amperes: 0.6e-3, shut: 0.8 },
    Channel { name: "2N3819", amperes: 10e-3, shut: 3.0 },
]);

types!(
/// An op-amp that isn't ideal: a pair of transistors charges a capacitor, and what follows runs out of supply and current.
Chip {
    /// Where it amplifies once.
    hertz: f64,
    /// Volts a second, up and down.
    slew: [f64; 2],
    /// How near its output comes to ground and to the supply, before the resistor behind it.
    stops: [f64; 2],
    /// Ohms at its output, and the most that it gives or takes.
    output: f64,
    most: f64,
    /// Ohms between its inputs, and how much it amplifies a steady voltage.
    input: f64,
    gain: f64,
    /// The saturation current of the two transistors that keep its inputs together, if it has them.
    guard: Option<f64>,
}, CHIPS = [
    Chip { name: "LM308", hertz: 400e3, slew: [0.18e6, 0.25e6], stops: [1.3, 0.65], output: 90.0, most: 5.6e-3, input: 40e6, gain: 3e5, guard: Some(5e-16) },
    // the speeds are their data sheets'; the rest is the LM308's
    Chip { name: "OP07", hertz: 600e3, slew: [0.3e6, 0.3e6], stops: [1.3, 0.65], output: 90.0, most: 5.6e-3, input: 40e6, gain: 4e5, guard: Some(5e-16) },
    Chip { name: "TL071", hertz: 3e6, slew: [13e6, 13e6], stops: [1.5, 1.5], output: 90.0, most: 5.6e-3, input: 1e9, gain: 2e5, guard: None },
]);
/// What each chip's pair charges.
pub(super) const FARADS: f64 = 30e-12;
