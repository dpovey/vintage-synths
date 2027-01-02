//! Bass and treble, up or down, with gentle slopes, and a level to make up for them.
use super::*;

pub const INFO: Info = Info {
    id: "eq",
    name: "EQ",
    knobs: &[
        Knob { id: "bass", name: "Bass", min: -12.0, max: 12.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
        Knob { id: "treble", name: "Treble", min: -12.0, max: 12.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
        Knob { id: "level", name: "Level", min: -12.0, max: 6.0, default: 0.0, power: 1.0, unit: Unit::Decibels },
    ],
    make: |sr| Box::new(Eq { low: [0.0; 2], high: [0.0; 2], gain: None, bass: pole(BASS_HZ, sr), treble: pole(TREBLE_HZ, sr), k: pole(16.0, sr) }),
};
/// Where the slopes begin: half the change in dB, roughly, is reached here.
pub const BASS_HZ: f32 = 250.0;
pub const TREBLE_HZ: f32 = 3000.0;

struct Eq {
    /// Per side: the sound below each corner.
    low: [f32; 2],
    high: [f32; 2],
    gain: Option<[f32; 3]>,
    bass: f32,
    treble: f32,
    k: f32,
}
impl Effect for Eq {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let goal = [0, 1, 2].map(|i| 10f32.powf(v[i] / 20.0));
        let gain = self.gain.get_or_insert(goal);
        for (l, r) in left.iter_mut().zip(right) {
            for (g, to) in gain.iter_mut().zip(goal) { *g += (to - *g) * self.k }
            for (i, x) in [l, r].into_iter().enumerate() {
                self.low[i] += (*x - self.low[i]) * self.bass;
                self.high[i] += (*x - self.high[i]) * self.treble;
                *x = gain[2] * (*x + (gain[0] - 1.0) * self.low[i] + (gain[1] - 1.0) * (*x - self.high[i]));
            }
        }
    }
    /// It replaces the dry sound.
    fn levels(&self, _: &[f32]) -> [f32; 2] {
        [0.0, 1.0]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        0.0
    }
    /// What is turned while nothing plays is there when the next note comes.
    fn wake(&mut self) { self.gain = None }
    fn clear(&mut self) {
        (self.low, self.high, self.gain) = ([0.0; 2], [0.0; 2], None);
    }
}
