//! An overdriven amplifier: the more it is driven, the squarer and the steadier the sound gets. It clips one side a little sooner than the
//! other, for even harmonics too. The clipping is averaged between samples, exactly, instead of taken at each: that keeps the
//! harmonics that would fold back down some 20 dB lower, for the price of half a sample's delay.
use super::*;

pub const INFO: Info = Info {
    id: "drive",
    name: "Drive",
    knobs: &[
        Knob { id: "amount", name: "Drive", min: 0.0, max: 1.0, default: 0.4, power: 1.0, unit: Unit::Share },
        Knob { id: "tone", name: "Tone", min: 0.0, max: 1.0, default: 0.6, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 1.0, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Drive { side: [Side::new(); 2], set: None, k: pole(16.0, sr), coupling: pole(12.0, sr), sr }),
};

/// The gain with the knob all the way up: 40 dB.
const MOST: f32 = 100.0;
/// The level, as a peak, that comes out as loud as it went in at any setting: about that of a synth.
const EVEN: f32 = 0.25;
/// Where on its curve it rests.
const LEAN: f64 = 0.25;

#[derive(Clone, Copy)]
struct Side {
    /// The last input to the curve, and the area under the curve up to there.
    x: f64,
    area: f64,
    /// Slow average, which a capacitor keeps back; then the tone's low-pass, twice.
    dc: f32,
    low: [f32; 2],
}
impl Side {
    /// At rest, where silence stays silent.
    fn new() -> Self {
        Self { x: LEAN, area: area(LEAN), dc: 0.0, low: [0.0; 2] }
    }
}
struct Drive {
    side: [Side; 2],
    /// Gain and tone as smoothed.
    set: Option<[f32; 2]>,
    k: f32,
    coupling: f32,
    sr: f32,
}

/// The area under tanh from 0 to x.
#[inline]
fn area(x: f64) -> f64 {
    let a = x.abs();
    a + (-2.0 * a).exp().ln_1p() - std::f64::consts::LN_2
}

impl Effect for Drive {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let goal = [MOST.powf(v[0]), pole(700.0 * 16f32.powf(v[1]), self.sr)];
        let set = self.set.get_or_insert(goal);
        for (l, r) in left.iter_mut().zip(right) {
            for (s, to) in set.iter_mut().zip(goal) { *s += (to - *s) * self.k }
            let [gain, tone] = *set;
            let level = EVEN / (gain * EVEN).tanh();
            for (io, s) in [l, r].into_iter().zip(&mut self.side) {
                let x = (gain * *io) as f64 + LEAN;
                let to = area(x);
                let step = x - s.x;
                let y = if step.abs() < 1e-4 { (0.5 * (x + s.x)).tanh() } else { (to - s.area) / step };
                (s.x, s.area) = (x, to);
                let y = level * (y - LEAN.tanh()) as f32;
                s.dc += (y - s.dc) * self.coupling;
                s.low[0] += (y - s.dc - s.low[0]) * tone;
                s.low[1] += (s.low[0] - s.low[1]) * tone;
                *io = s.low[1];
            }
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[2], 1.0)
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    /// What is turned while nothing plays is there when the next note comes.
    fn wake(&mut self) { self.set = None }
    fn clear(&mut self) {
        (self.side, self.set) = ([Side::new(); 2], None);
    }
}
