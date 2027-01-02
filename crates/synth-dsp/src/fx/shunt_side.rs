//! The side chain of `shunt` behind its amplifier: two diodes that conduct from the threshold on, ATTACK, the capacitor that holds the gain cell's gate, and RELEASE. Solved by hand, for both sides at
//! once, because the stereo coupling joins them. What came before is remembered in four places: what the gate's capacitor holds, the two capacitors in front of the diodes, and the threshold's.
use super::super::table::{Meet, Table};
use crate::board::halves;
use super::circuit::{self, FOLLOWER_OHMS, Ladder, PRESSED, pieces};

/// How long a ratio button takes, in seconds.
const BUTTON_S: f64 = 0.004;
/// What the two capacitors into the diodes, and the joined sides, follow when something is switched.
const JOIN_HZ: f64 = 200.0;

#[derive(Clone, Copy)]
struct Values { coupling: f64, pull: f64, series: f64, small: f64, attack: f64, hold: f64, release: f64, least: f64, threshold: f64, gate: f64 }
impl Values {
    fn read() -> Self {
        let [_, ladder, rectifier] = pieces();
        let of = |name: &str| rectifier.part(name).number();
        assert!(of("C19") == of("C20") && of("R52") == of("R53"));
        Self {
            coupling: of("C19"), pull: of("R52"), series: of("R54"), small: of("C27"), attack: of("R55"), hold: of("C22"), release: of("R56"), least: of("R57"), threshold: ladder.part("C21").number(),
            gate: circuit::cell_list().part("R7").number(),
        }
    }
}
/// What a side remembers.
#[derive(Clone, Copy)]
struct Held { coupled: [f64; 2], small: f64, threshold: f64, bias: f64 }

/// Siemens of ATTACK's track on both sides of its wiper, and of all that RELEASE has.
#[derive(Clone, Copy)]
pub(super) struct Times { before: f64, after: f64, release: f64 }

#[derive(Clone)]
pub(super) struct Side {
    v: Values,
    per: f64,
    meet: Meet,
    amplifiers: Vec<[Table; 2]>,
    ladders: [Ladder; 5],
    /// The buttons that are in, those that were, and how far the change has gone.
    buttons: [usize; 2],
    gone: f64,
    /// What RATIO says now.
    next: usize,
    join: f64,
    held: [Held; 2],
    /// Volts for the gain cell.
    pub(super) volts: [f64; 2],
}
impl Side {
    pub(super) fn new(rate: f64) -> Self {
        let [.., list] = pieces();
        let diode = list.part("CR2");
        let mut it = Self {
            v: Values::read(), per: rate, meet: Meet::new((diode.of_type("is"), diode.of_type("slope") * crate::board::VT)),
            amplifiers: PRESSED.iter().map(|p| circuit::amplifier(p)).collect(), ladders: PRESSED.map(Ladder::of), buttons: [0; 2], gone: 1.0, next: 0, join: 1.0 - (-std::f64::consts::TAU * JOIN_HZ / rate).exp(),
            held: [Held { coupled: [0.0; 2], small: 0.0, threshold: 0.0, bias: 0.0 }; 2], volts: [0.0; 2],
        };
        it.rest(0, it.times(0.5, 0.5));
        it
    }
    /// As it stands when nothing has come in for long: what leaks back through the two diodes goes through RELEASE, which keeps the gate's capacitor a little below the bias.
    pub(super) fn rest(&mut self, ratio: usize, t: Times) {
        let (v, ladder) = (self.v, self.ladders[ratio]);
        (self.buttons, self.next, self.gone) = ([ratio; 2], ratio, 1.0);
        let [mut threshold, mut bias] = ladder.rest();
        let small = 1.0 / (1.0 / v.series + t.before);
        let way = FOLLOWER_OHMS + small + 1.0 / t.after + 1.0 / t.release;
        let (mut amps, mut each) = (0.0, [0.0; 2]);
        // each round changes a thousandth of what the one before did
        for _ in 0..8 {
            // a capacitor lets nothing through: a diode's current comes from the threshold
            let (all, _, shares) = self.meet.at(each.map(|a: f64| threshold - v.pull * a), 1.0 / way, bias / way);
            (amps, each) = (all, shares.map(|s| s * all));
            threshold = (amps - ladder.amps[0] - ladder.amps[2] * amps) / ladder.amps[1];
            bias = ladder.bias[0] + ladder.bias[1] * threshold + ladder.bias[2] * amps;
        }
        let volts = bias + amps / t.release;
        let coupled = [0, 1].map(|k| self.amplifiers[ratio][k].at(0.0) - threshold + v.pull * each[k]);
        (self.held, self.volts) = ([Held { coupled, small: amps * small, threshold, bias }; 2], [volts; 2]);
    }
    /// From where the knobs stand, 0 the fastest and 1 the slowest.
    pub(super) fn times(&self, attack: f64, release: f64) -> Times {
        let v = &self.v;
        let [before, after] = halves(v.attack, attack);
        // the far end of RELEASE's track is beside a resistor
        let [near, far] = halves(v.release, 1.0 - release);
        Times { before, after, release: 1.0 / (1.0 / near + 1.0 / (far + 1.0 / v.least)) }
    }
    /// Presses what RATIO says, once the buttons before have come to rest.
    pub(super) fn press(&mut self, ratio: usize) { self.next = ratio }
    /// From the preamplifiers, and the gain cells' gates.
    #[inline]
    pub(super) fn step(&mut self, x: [f64; 2], gates: [f64; 2], t: Times, linked: bool) {
        let v = self.v;
        if self.gone >= 1.0 && self.next != self.buttons[1] { (self.buttons, self.gone) = ([self.buttons[1], self.next], 0.0) }
        let [from, to] = self.buttons;
        let moves = self.gone < 1.0;
        let ladder = if moves { self.gone += 1.0 / (BUTTON_S * self.per); self.ladders[from].towards(&self.ladders[to], self.gone.min(1.0)) } else { self.ladders[to] };
        // before the diodes
        let sides: [[f64; 2]; 2] = [0, 1].map(|l| [0, 1].map(|k| {
            let y = self.amplifiers[to][k].at(x[l]);
            let y = if moves { let was = self.amplifiers[from][k].at(x[l]); was + (y - was) * self.gone.min(1.0) } else { y };
            y - self.held[l].coupled[k]
        }));
        // from behind the diodes to the gate's capacitor, one resistor with what the small capacitor holds
        let own = v.hold * self.per;
        let small = v.small * self.per;
        let into = 1.0 / v.series + t.before + small;
        let through = 1.0 / (1.0 / into + 1.0 / t.after);
        let all = own + t.release + 1.0 / v.gate;
        let siemens = through * all / (all + through);
        // the follower's ohms are in this way too
        let less = 1.0 / (1.0 + FOLLOWER_OHMS * siemens);
        let offset = self.held.map(|h| small * h.small / into);
        let bare = [0, 1].map(|l| (own * self.volts[l] + t.release * self.held[l].bias + gates[l] / v.gate) / all);
        let rest = [0, 1].map(|l| siemens * less * (offset[l] + bare[l]));
        let amps: [[f64; 2]; 2] = if linked {
            let (amps, _, s) = self.meet.at([sides[0][0], sides[0][1], sides[1][0], sides[1][1]], 2.0 * siemens * less, rest[0] + rest[1]);
            [[s[0] * amps, s[1] * amps], [s[2] * amps, s[3] * amps]]
        } else {
            [0, 1].map(|l| { let (amps, _, s) = self.meet.at(sides[l], siemens * less, rest[l]); s.map(|s| s * amps) })
        };
        let mean = 0.5 * amps.iter().flatten().sum::<f64>();
        for l in 0..2 {
            let held = &mut self.held[l];
            // joined, each side's capacitor takes half of what comes through both sides' diodes
            let sum = if linked { mean } else { amps[l][0] + amps[l][1] };
            held.small = (sum + small * held.small) / into;
            self.volts[l] = bare[l] + sum / all;
            let mut pulled = 0.0;
            for k in 0..2 {
                let pull = (sides[l][k] - held.threshold) / v.pull;
                held.coupled[k] += (amps[l][k] + pull) / (v.coupling * self.per);
                pulled += pull;
            }
            let back = (self.volts[l] - held.bias) * t.release;
            held.threshold += (pulled + ladder.amps[0] + ladder.amps[1] * held.threshold + ladder.amps[2] * back) / (v.threshold * self.per);
            held.bias = ladder.bias[0] + ladder.bias[1] * held.threshold + ladder.bias[2] * back;
        }
        if linked {
            let between = 0.5 * self.join * (self.volts[1] - self.volts[0]);
            (self.volts[0], self.volts[1]) = (self.volts[0] + between, self.volts[1] - between);
        }
    }
}
