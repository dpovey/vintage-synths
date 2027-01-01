//! The parts of the filter that moves by itself, as `hold` plays them: the sound path in the solver, and what turns volts into the current that tunes it.
//! `notes/filter-ma74.md` says where each value is from.
use crate::circuit::{Circuit, GROUND};
use crate::clocked::{self, Clock, Held};
use crate::follower::{self, Diode, Follower};
use crate::solver::{In, Out, Which};
use crate::steps::Steps;

#[path = "hold_written.rs"]
mod written;

/// Of the filter, behind 470 ohms; and of everything else.
const SUPPLY_V: f64 = 8.0;
const BATTERY_V: f32 = 9.0;
const VT: f64 = 0.02585;

const TUNED: [f64; 2] = [1e-9, 27e-9];
/// What divides the sound before each chip.
const DIVIDE: (f64, f64) = (100e3, 3.3e3);
/// 2N4303, amperes with gate and source together and the volts that shut it: in the middle of what its data sheet allows.
const FET: (f64, f64) = (7e-3, 3.0);
/// How far a CA3080's output goes up and down on this supply, by its data sheet's distance from the rails, and what part of its current its inputs take.
const REACH: (f64, f64) = (7.0, 7.5);
const TAKES: f64 = 1.0 / 250.0;
/// The most that a chip gets: both supplies across the 22 k before its bias pin, and up to twice that, by which `tune` stretches it.
const MOST_A: f64 = 2.0 * (BATTERY_V as f64 + SUPPLY_V) / 22e3;

/// The range pot, and what its wiper drives the envelope follower's op-amp through.
const RANGE: f64 = 100e3;
const INTO: f64 = 22e3;
/// Either end of the pot, in ohms, for a knob from 0 to 1.
fn ends(range: f64) -> [f64; 2] {
    [1.0 - range, range].map(|x| (RANGE * x).max(1.0))
}

/// The chips, first and second; the range pot, live end to wiper and wiper to ground
fn sound_path() -> (Circuit, [In; 4], [Out; 2], [Which; 2], [Which; 2]) {
    let mut c = Circuit::default();
    let (input, plus, minus, follower) = (c.source(), c.source(), c.source(), c.source());

    // the follower at the input
    let [jack, base, emitter, sound] = std::array::from_fn(|_| c.node());
    c.capacitor(input, jack, 47e-9);
    c.resistor(jack, GROUND, 100e3);
    c.resistor(jack, base, 10e3);
    c.npn_follower(base, plus, emitter, 1e-14, 200.0);
    c.resistor(emitter, minus, 22e3);
    c.capacitor(emitter, sound, 150e-9);
    // the range pot. The follower's op-amp holds the other end of 22 k at ground while it can, so that turned up, the pot takes much of the bass; `Mover` has the rest
    let wiper = c.node();
    let pot = [c.swept(sound, wiper, 0.5 * RANGE), c.swept(wiper, GROUND, 0.5 * RANGE)];
    c.resistor(wiper, follower, INTO);

    // two chips that each charge a capacitor, in a ring: the first takes the sound, the second turns the first's round
    let [first, one, band, second, two] = std::array::from_fn(|_| c.node());
    c.resistor(sound, first, DIVIDE.0);
    c.resistor(first, GROUND, DIVIDE.1);
    c.resistor(band, first, 1e6);
    let still = c.node();
    c.resistor(still, GROUND, DIVIDE.1);
    let chips = [(two, first, one), (still, second, two)]
        .map(|(plus, minus, out)| c.pair(plus, minus, &[(GROUND, out, 1.0), (plus, GROUND, TAKES), (GROUND, minus, TAKES)], 3e-6, 2.0 * VT));
    // it shuts all the way
    for which in chips { c.goes(which, [1e-15, MOST_A]) }
    c.capacitor(one, GROUND, TUNED[0]);
    c.capacitor(two, GROUND, TUNED[1]);
    c.limited_between(one, -REACH.1, REACH.0, (plus, SUPPLY_V), 1e-4);
    c.n_channel(one, plus, band, FET.0, FET.1);
    c.resistor(band, minus, 12e3);
    c.resistor(band, second, DIVIDE.0);
    c.resistor(second, GROUND, DIVIDE.1);

    let [last, out] = std::array::from_fn(|_| c.node());
    c.resistor(band, last, 3.3e3);
    c.capacitor(last, out, 150e-9);
    c.resistor(out, GROUND, 100e3);
    (c, [In::Volts(input), In::Volts(plus), In::Volts(minus), In::Volts(follower)], [Out::Volts(out, GROUND), Out::Volts(wiper, GROUND)], chips, pot)
}
const GIVEN: [f64; 4] = [0.0, SUPPLY_V, -SUPPLY_V, 0.0];

/// Where the filter's peak is with so many amperes in each chip.
pub(super) fn peak_hz(amperes: f64) -> f64 {
    let back = DIVIDE.1 / (DIVIDE.0 + DIVIDE.1);
    amperes / (2.0 * VT) * (back / (TUNED[0] * TUNED[1])).sqrt() / std::f64::consts::TAU
}

/// Left and right through one such circuit each, tuned by the same current.
pub(super) struct Path {
    pub(super) steps: Steps<2>,
    chips: [Which; 2],
    pot: [Which; 2],
    per_hertz: f64,
}
impl Path {
    pub(super) fn new(sample_rate: f64) -> Self {
        let (c, inputs, outputs, chips, pot) = sound_path();
        // neither the chips' currents nor the pot move none of the volts at rest
        let steps = Steps::at_rest(Some(written::WRITTEN), &c, &inputs, &outputs, sample_rate, &GIVEN).expect("every node has a way through fixed parts");
        Self { steps, chips, pot, per_hertz: std::f64::consts::PI / sample_rate }
    }
    /// How far RANGE is up, from 0 to 1.
    #[inline]
    pub(super) fn range(&mut self, range: f64) {
        for (which, x) in self.pot.into_iter().zip(ends(range)) { for l in 0..2 { self.steps.size(which, l, 1.0 / x) } }
    }
    /// Amperes in each chip. Steps of this length would leave the peak a little low, so they get as much more as that takes.
    #[inline]
    pub(super) fn tune(&mut self, amperes: f64) {
        let turn = (peak_hz(amperes) * self.per_hertz).min(1.2);
        // tan(x) / x, to 0.1 % up to 0.8
        let q = turn * turn;
        let more = 1.0 + q * (1.0 / 3.0 + q * (2.0 / 15.0 + q * (17.0 / 315.0 + q * 0.035)));
        for which in self.chips { for l in 0..2 { self.steps.size(which, l, amperes * more) } }
    }
    /// Volts at the jack, left and right, and at the follower's op-amp; what comes out, and what is at the range pot's wiper.
    #[inline]
    pub(super) fn process(&mut self, volts: [f64; 2], follower: [f64; 2]) -> [[f64; 2]; 2] {
        for (l, x) in volts.into_iter().enumerate() { self.steps.input(0, l, x); self.steps.input(3, l, follower[l]) }
        self.steps.process();
        [self.steps.output(0), self.steps.output(1)]
    }
    pub(super) fn clear(&mut self) {
        self.steps.reset();
    }
    #[cfg(test)]
    pub(super) fn netlist(amperes: f64, range: f64) -> String {
        let (mut c, inputs, outputs, chips, pot) = sound_path();
        for (which, x) in pot.into_iter().zip(ends(range)) { c.resize(which, 1.0 / x) }
        for which in chips { c.resize(which, amperes) }
        c.netlist(&inputs, &outputs, &GIVEN)
    }
    #[cfg(test)]
    pub(super) fn troubles(&self) -> [usize; 2] {
        [self.steps.strayed, self.steps.missed]
    }
}

/// 1N914, as in the other pedals.
const DIODE: Diode = Diode(2.52e-9, 1.752 * 0.02585);
/// A 741 on these batteries.
const RAIL_V: f32 = 8.0;
const FOLLOWER: follower::Parts =
    follower::Parts { back: 1e6, into: 3.3e3, farads: 4.7e-6, leak: 100e3, rail: RAIL_V, output: 75.0, diode: DIODE, hertz: 1e6, slew: 0.5e6 };
const CLOCK: clocked::Parts = clocked::Parts { farads: 150e-9, quick: 3.3e3, diode: DIODE, rail: RAIL_V, turns: 47.0 / 69.0 };
/// The speed pot, and what is always in series.
const SPEED: (f32, f32) = (2e6, 330e3);
const TRIM: (f32, f32) = (10e3, 100e3);
/// The switch when it is on, from the transistor above: the slope of its curve at no volts across it.
const ON_OHMS: f32 = (FET.1 / (2.0 * FET.0)) as f32;
const HELD: f32 = 47e-9;
/// The transistor that takes the volts and gives the current, a 2N3906: what it leaks, what part of its current comes out at the collector, and its Early voltage.
const EMITTER: (f32, f32, f32) = (1.41e-15, 180.0 / 181.0, 18.7);

/// What each chip gets when nothing has played for long.
pub(super) const REST: f32 = 3.1318e-6;
const EMPTY_V: f32 = 0.4438;

/// What moves the filter.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum By {
    Playing,
    Chance,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Knobs {
    pub by: By,
    pub speed: f32,
    /// The two trimmers inside: how much noise there is, and where the middle is.
    pub noise: f32,
    pub offset: f32,
}

/// The envelope follower, the clock, the switch and what holds, and the transistor that turns either's volts into current for the chips.
#[derive(Clone)]
pub(super) struct Mover {
    follower: Follower,
    pub(super) clock: Clock,
    held: Held,
    seconds: f32,
    /// Of that transistor: its emitter's volts, and its collector's, which a capacitor smooths.
    emitter: f32,
    collector: f32,
    /// Of the transistor after what is held.
    source: f32,
    /// What each chip got.
    amperes: f32,
}
impl Mover {
    pub(super) fn new(sample_rate: f32) -> Self {
        let mut m = Self {
            follower: Follower::new(FOLLOWER), clock: Clock::new(CLOCK), held: Held::default(), seconds: 1.0 / sample_rate,
            emitter: 0.0, collector: 0.0, source: 0.0, amperes: REST,
        };
        m.clear();
        m
    }
    /// What it comes to when nothing has played for long, in volts: 1 M gives the transistor a little, and what follows the envelope takes some of that.
    pub(super) fn clear(&mut self) {
        self.follower.clear(EMPTY_V);
        self.clock.clear();
        self.held.clear();
        (self.emitter, self.collector, self.source, self.amperes) = (0.5512, -7.3243, 2.2, REST);
    }
    /// One step. `wiper`: volts at the range pot's. `noise`: volts out of the noise's amplifier. `told`: whether the clock goes now, if something else runs it.
    /// Gives amperes for each chip.
    #[inline]
    pub(super) fn next(&mut self, k: &Knobs, wiper: f32, noise: f32, told: Option<bool>) -> f32 {
        // the wiper as a source of its own, for whatever hangs on it
        let ohms = |of: f32, at: f32| of * at * (1.0 - at);
        let up = self.clock.next(SPEED.1 + SPEED.0 * (1.0 - k.speed), told, self.seconds) * self.seconds;
        let held = self.held.next(noise * k.noise, up, HELD * (ON_OHMS + ohms(TRIM.0, k.noise)));
        // volts that drive the emitter, and by how many ohms; and the trimmer's
        let drive = match k.by {
            By::Playing => [(self.follower.volts(), 22e3), (0.0, 1e12)],
            By::Chance => {
                // the follower: its own current is what both resistors take
                for _ in 0..2 {
                    let open = (held - self.source + FET.1 as f32).max(0.0);
                    let b = (FET.0 / (FET.1 * FET.1)) as f32;
                    let over = b * open * open - (self.source + BATTERY_V) / 22e3 - (self.source - self.emitter) / 22e3;
                    self.source += over / (2.0 * b * open + 2.0 / 22e3);
                }
                [(self.source, 22e3), (BATTERY_V * (2.0 * k.offset - 1.0), 100e3 + ohms(TRIM.1, k.offset))]
            }
        };
        // the more volts across it, the more of the current it lets through
        let leaks = EMITTER.0 * (1.0 - self.collector / EMITTER.2);
        for _ in 0..2 {
            let e = self.emitter;
            let goes = leaks * (e / VT as f32).min(35.0).exp();
            let comes = (BATTERY_V - e) / 1e6 + drive.iter().map(|(v, r)| (v - e) / r).sum::<f32>();
            let slope = goes / VT as f32 + 1.0 / 1e6 + drive.iter().map(|(_, r)| 1.0 / r).sum::<f32>();
            // no further at once than an exponential lets a straight line be trusted
            self.emitter = e + ((comes - goes) / slope).clamp(-0.5, 0.03);
        }
        let current = leaks * (self.emitter / VT as f32).min(35.0).exp() * EMITTER.1;
        let load = if k.by == By::Playing { (self.follower.volts() - self.emitter) / 22e3 } else { 0.0 };
        self.follower.next(wiper, INTO as f32, load, self.seconds);

        // each chip's bias pin is a transistor's base and collector, one step above the negative supply
        let pin = VT as f32 * (self.amperes.max(1e-9) / 2e-16).ln() - SUPPLY_V as f32;
        self.amperes = ((self.collector - pin) / 22e3).max(0.0);
        self.collector += self.seconds / 150e-9 * (current - self.collector / 2.7e6 - 2.0 * self.amperes);
        // it can't lift its collector over its emitter
        self.collector = self.collector.min(self.emitter);
        self.amperes
    }
    /// Whether the envelope's capacitor is as empty as it gets. In S/H nothing gives it anything.
    pub(super) fn rests(&self, by: By) -> bool {
        (self.follower.volts() - if by == By::Playing { EMPTY_V } else { 0.0 }).abs() < 1e-3
    }
    /// Volts at the follower's op-amp with so many at the wiper: none, but for when it is out of supply. The sound hears that, so it is asked at every step of the circuit.
    #[inline]
    pub(super) fn ground(&self, wiper: f64) -> f64 {
        wiper - INTO * self.follower.takes(wiper as f32, INTO as f32) as f64
    }
}
#[cfg(test)]
impl Mover {
    /// Of the envelope, of what is held, and of what the follower after that gives.
    pub(super) fn volts(&self) -> [f32; 3] {
        [self.follower.volts(), self.held.clone().next(0.0, 0.0, 1.0), self.source]
    }
}
