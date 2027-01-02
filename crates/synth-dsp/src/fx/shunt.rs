//! A fast studio limiter of 1970, whose only part that turns the sound down is one field-effect transistor: it shunts the sound to ground behind a resistor. Four buttons pick the ratio, and all of them can
//! be in at once. After the circuit, solved part by part; `notes/comp-ur70.md` says where each value is from, and what is a guess.
//!
//! The side chain hears the sound behind the transistor, after it was turned down and made louder: a loop, which goes round once in a step.
use super::{table::Table, *};
use crate::{made::Made, oversample::Doubled, vu::Needle};
use circuit::Cell;
use side::Side;

#[path = "shunt_circuit.rs"]
mod circuit;
#[path = "shunt_side.rs"]
mod side;

const fn step(id: &'static str, name: &'static str, max: f32, default: f32) -> Knob { Knob { id, name, min: 0.0, max, default, power: 1.0, unit: Unit::Step } }
const fn share(id: &'static str, name: &'static str, default: f32) -> Knob { Knob { id, name, min: 0.0, max: 1.0, default, power: 1.0, unit: Unit::Share } }
pub const INFO: Info = Info {
    id: "shunt",
    name: "Limiting Amplifier",
    knobs: &[
        share("input", "Input", 0.5),
        share("output", "Output", 0.68),
        // the further on, the faster, as on the original. At its end it is off, and nothing is limited
        share("attack", "Attack", 0.5),
        share("release", "Release", 0.75),
        // 4:1, 8:1, 12:1, 20:1, all four buttons
        step("ratio", "Ratio", 4.0, 0.0),
        // how much it turns down, the output with 0 at +8 dBm, the output with 0 at +4
        step("meter", "Meter", 2.0, 0.0),
        step("link", "Link", 1.0, 1.0),
    ],
    make: |sr| { static MADE: Made<Shunt> = Made::new(); Box::new(MADE.at(sr, Shunt::new)) },
};
/// Until the slowest release has let go so far that nobody hears it.
pub const TAIL_S: f32 = 10.0;

/// The peak of a sine at digital full scale, as a studio's converters are often set: +4 dBu, the usual level, is at -18 dB.
const FULL_V: f64 = 13.8;
/// Nothing louder goes in.
const MOST: f32 = 10.0;
/// Volts behind INPUT that the input transformer passes on at most, +21 dBm: the preamplifier runs out of volts at a tenth of that, and no more than that keeps every sample solvable.
const INTO_V: f64 = 12.0;
/// How fast a knob follows, in hertz.
const HAND_HZ: f32 = 16.0;
/// Below this it lets nothing through, in hertz: what stands still, the original's transformers never pass on.
const STILL_HZ: f32 = 1.5;
/// How many steps the gate looks ahead: the side chain hears a step that is over, and would else turn a sudden sound down too far before the loop closes.
const AHEAD: f64 = 1.0;
/// Where ATTACK clicks off.
const OFF: f32 = 0.04;
/// Volts at which the needle is at 0 on its two other positions: through 3.6 and 3.9 k it is a VU meter's, and the third resistor is larger.
const ZERO_VU: [f64; 2] = [1.228 * (8.2 + 3.9) / (3.6 + 3.9), 1.228];

/// What INPUT and OUTPUT let through: their marks, evenly spread, are 48, 36, 30, 24, 18, 12, 6 and 0 dB, and before the first it is shut.
fn attenuator(x: f32) -> f64 {
    const MARKS: [f64; 8] = [48.0, 36.0, 30.0, 24.0, 18.0, 12.0, 6.0, 0.0];
    let at = x.clamp(0.0, 1.0) as f64 * 8.0;
    let gain = |db: f64| 10f64.powf(-db / 20.0);
    if at < 1.0 { return at * gain(MARKS[0]) }
    let i = (at as usize - 1).min(6);
    gain(MARKS[i] + (MARKS[i + 1] - MARKS[i]) * (at - 1.0 - i as f64))
}
/// What the line amplifier leaves of a sound at OUTPUT's wiper.
fn into_line(track: f64, at: f64) -> f64 { at * circuit::LINE_OHMS / (circuit::LINE_OHMS + track * at * (1.0 - at)) }

/// What the knobs set, on its way there: INPUT, OUTPUT, ATTACK and RELEASE from 0, the fastest, to 1, and whether the side chain gets a sound.
type Hands = [f64; 5];
fn hands(v: &[f32], track: f64) -> Hands {
    let share = |i: usize| v[i].clamp(0.0, 1.0);
    let attack = ((share(2) - OFF) / (1.0 - OFF)).max(0.0);
    [attenuator(share(0)), into_line(track, attenuator(share(1))), 1.0 - attack as f64, 1.0 - share(3) as f64, if share(2) < OFF { 0.0 } else { 1.0 }]
}

#[derive(Clone)]
struct Shunt {
    /// What stands still in each side's sound and behind the line amplifier, and how fast that follows.
    still: [f32; 2],
    after: [f64; 2],
    settle: [f64; 2],
    /// To twice the host's rate and back, unless that is high already.
    rate: Option<[Doubled; 2]>,
    cell: Cell,
    line: Table,
    side: Side,
    /// What the side chain held a step ago.
    before: [f64; 2],
    meter: Table,
    /// OUTPUT's ohms.
    track: f64,
    hands: Option<Hands>,
    /// A sound has come since it was made, cleared or woken. Until then it stands where the knobs would have brought it long ago, and isn't worked out: so what it plays
    /// doesn't hang on how long the silence was or how the host cuts it up.
    awake: bool,
    /// Where RATIO, ATTACK and RELEASE were when it was put there.
    stands: Option<(usize, [f64; 2])>,
    glide: f64,
    needle: Needle,
}
impl Shunt {
    fn new(sr: f32) -> Self {
        let twice = sr < 80e3;
        let rate = sr as f64 * if twice { 2.0 } else { 1.0 };
        let side = Side::new(rate);
        let mut it = Self {
            still: [0.0; 2], after: [0.0; 2], settle: [pole(STILL_HZ, sr) as f64, 1.0 - (-std::f64::consts::TAU * STILL_HZ as f64 / rate).exp()], rate: twice.then(Default::default),
            cell: Cell::new(rate, side.volts[0]), line: circuit::line(), before: side.volts, side, meter: circuit::meter(), track: circuit::line_list().part("R23").number(),
            hands: None, awake: false, stands: None, glide: pole(HAND_HZ, sr) as f64, needle: Needle::new(sr),
        };
        it.clear();
        it
    }
    /// Both sides' sound through the unit, for one step of the rate that it runs at, from and to digital full scale.
    #[inline]
    fn play(&mut self, x: [f32; 2], h: &Hands, t: side::Times, linked: bool) -> [f32; 2] {
        let now = self.side.volts;
        let held = [0, 1].map(|l| now[l] + (now[l] - self.before[l]) * AHEAD);
        self.before = now;
        let middle = self.cell.process(x.map(|x| (x as f64 * FULL_V * h[0]).clamp(-INTO_V, INTO_V)), held);
        self.side.step(middle.map(|v| v * h[4]), self.cell.gate(), t, linked);
        [0, 1].map(|l| {
            let y = self.line.at(middle[l] * h[1]);
            self.after[l] += (y - self.after[l]) * self.settle[1];
            ((y - self.after[l]) / FULL_V) as f32
        })
    }
}

impl Shunt {
    /// As when nothing has come in for long, but for the needle.
    fn still_again(&mut self) {
        if let Some(rate) = &mut self.rate { for r in rate { r.clear() } }
        (self.still, self.after) = ([0.0; 2], [0.0; 2]);
        (self.hands, self.awake, self.stands) = (None, false, None);
    }
}

impl Effect for Shunt {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let to = hands(v, self.track);
        let (ratio, shown, linked) = ((v[4].round().max(0.0) as usize).min(4), v[5].round(), v[6] > 0.5);
        let mut now = self.hands.unwrap_or(to);
        if !self.awake {
            now = to;
            let stands = (ratio, [to[2], to[3]]);
            if self.stands != Some(stands) {
                self.side.rest(ratio, self.side.times(to[2], to[3]));
                self.before = self.side.volts;
                self.cell.rest(self.before[0]);
                self.stands = Some(stands);
            }
        }
        self.side.press(ratio);
        let mut times = self.side.times(now[2], now[3]);
        for (l, r) in left.iter_mut().zip(right) {
            if now != to {
                for (hand, to) in now.iter_mut().zip(to) {
                    *hand += (to - *hand) * self.glide;
                    if (to - *hand).abs() <= 1e-4 * to.abs().max(1e-6) { *hand = to }
                }
                times = self.side.times(now[2], now[3]);
            }
            let mut x = [&*l, &*r].map(|x| x.clamp(-MOST, MOST));
            // what a slot calls silence wakes nothing: it runs or not by whole blocks
            self.awake |= x.iter().any(|x| x.abs() >= HUSH);
            if !self.awake {
                [*l, *r] = [0.0; 2];
                self.needle.step(if shown < 0.5 { self.meter.at(self.side.volts[0]) as f32 } else { 0.0 });
                continue;
            }
            for (x, still) in x.iter_mut().zip(&mut self.still) {
                *still += (*x - *still) * self.settle[0] as f32;
                *x -= *still;
            }
            let y = match self.rate.take() {
                Some(mut rate) => {
                    let [p, q] = std::array::from_fn(|l| rate[l].up(x[l]));
                    let first = self.play([p[0], q[0]], &now, times, linked);
                    let second = self.play([p[1], q[1]], &now, times, linked);
                    let y = std::array::from_fn(|l| rate[l].down([first[l], second[l]]));
                    self.rate = Some(rate);
                    y
                }
                None => self.play(x, &now, times, linked),
            };
            [*l, *r] = y;
            self.needle.step(if shown < 0.5 {
                // the side that is turned down more
                self.meter.at(self.side.volts[0].max(self.side.volts[1])) as f32
            } else {
                (y[0].abs().max(y[1].abs()) as f64 * FULL_V / ZERO_VU[(shown > 1.5) as usize]) as f32 * Needle::SINE
            });
        }
        self.hands = Some(now);
    }
    /// In the original the bias has long followed a button that was pressed in the silence.
    fn wake(&mut self) { self.still_again() }
    /// It replaces the dry sound.
    fn levels(&self, _: &[f32]) -> [f32; 2] { [0.0, 1.0] }
    fn gap_s(&self, _: &[f32]) -> f32 { TAIL_S }
    fn clear(&mut self) {
        self.still_again();
        self.needle.clear();
    }
    fn needle(&self) -> f32 { self.needle.shown() }
}
#[cfg(test)]
#[path = "shunt_tests.rs"]
mod tests;
