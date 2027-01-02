//! A compressor with a studio unit of 1976 as its model: it takes the level of both sides together as a true mean square, and turns the sound
//! down by a share of what is over the threshold, in dB, with a sharp knee. One average does all the timing: a big step crosses the
//! threshold sooner than a small one, so the attack is faster the louder the sound, and the average falls by the same number of dB
//! each second, which is the release. The original's data sheet gives 120 dB/s, and that alone sets its attack times too.
use super::*;

pub const INFO: Info = Info {
    id: "comp",
    name: "Compressor",
    knobs: &[
        Knob { id: "threshold", name: "Threshold", min: -40.0, max: 0.0, default: -20.0, power: 1.0, unit: Unit::Decibels },
        Knob { id: "ratio", name: "Ratio", min: 0.0, max: 1.0, default: 0.75, power: 1.0, unit: Unit::Ratio },
        Knob { id: "level", name: "Level", min: -20.0, max: 20.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
    ],
    make: |sr| Box::new(Compressor { square: 0.0, cut: 0.0, set: None, average: 1.0 - (-1.0 / (AVERAGE_S * sr)).exp(), k: pole(16.0, sr) }),
};
/// How fast it lets go, and the time constant of the average that does so: a mean square falls by a factor of e, 4.34 dB, in each.
pub const RELEASE_DB_S: f32 = 120.0;
const AVERAGE_S: f32 = 10.0 * std::f32::consts::LOG10_E / RELEASE_DB_S;

struct Compressor {
    /// The mean square of both sides, added up: a sine at full scale on both is 1, which is 0 dB on the threshold's knob.
    square: f32,
    /// By how many dB it turns the sound down now.
    cut: f32,
    /// The knobs as they glide.
    set: Option<[f32; 3]>,
    average: f32,
    k: f32,
}
impl Effect for Compressor {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let set = self.set.get_or_insert([v[0], v[1], v[2]]);
        for (l, r) in left.iter_mut().zip(right) {
            for (s, to) in set.iter_mut().zip(v) { *s += (to - *s) * self.k }
            let [threshold, ratio, level] = *set;
            self.square += (*l * *l + *r * *r - self.square) * self.average;
            self.cut = ratio * (10.0 * self.square.max(1e-20).log10() - threshold).max(0.0);
            let gain = ((level - self.cut) * (std::f32::consts::LN_10 / 20.0)).exp();
            // the same for both, so the picture stays where it is
            *l *= gain;
            *r *= gain;
        }
    }
    /// It replaces the dry sound.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        // until the average has let go of the loudest sound
        1.0
    }
    /// What is turned while nothing plays is there when the next note comes.
    fn wake(&mut self) { self.set = None }
    fn clear(&mut self) {
        (self.square, self.cut, self.set) = (0.0, 0.0, None);
    }
    fn reduction(&self) -> f32 {
        self.cut
    }
}
