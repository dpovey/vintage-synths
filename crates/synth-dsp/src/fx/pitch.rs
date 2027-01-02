//! Two pitch shifters, one for each side, in a loop with a delay: `crate::shifter` with its clean sound. A few cents apart they make a sound wide;
//! with repeats it shimmers, climbs and sinks.
use super::*;
use crate::shifter::{LONGEST_S, Settings, Shifter, Side};

const CENTS: Knob = Knob { id: "left", name: "Left", min: -1200.0, max: 1200.0, default: -9.0, power: 3.0, unit: Unit::Cents };
pub const INFO: Info = Info {
    id: "pitch",
    name: "Pitch",
    knobs: &[
        CENTS,
        Knob { id: "right", name: "Right", default: 9.0, ..CENTS },
        Knob { id: "delay", name: "Delay", min: 0.0, max: 0.12, default: 0.01, power: 2.0, unit: Unit::Seconds },
        Knob { id: "repeats", name: "Repeats", min: 0.0, max: 0.9, default: 0.0, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.4, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Pitch(Shifter::new(sr))),
};
/// Kept this much lower in the loop, which clips 6 dB above full scale: a synth is louder than a track.
const ROOM: f32 = 0.25;
/// The two places a sound is read from are faded into each other, and where they differ that takes some of it away.
const LEFT_OVER: f32 = 0.8;

struct Pitch(Shifter);
impl Effect for Pitch {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let side = |cents| Side { level: ROOM, feedback: v[3], cents, wander: 0.0, delay_s: v[2].min(LONGEST_S) };
        self.0.process(&Settings { on: true, clean: true, link: false, sides: [side(v[0]), side(v[1])], dry: 0.0, wet: 1.0 / ROOM }, left, right);
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        blend(v[4], LEFT_OVER / (1.0 - LEFT_OVER * v[3] * v[3]))
    }
    fn gap_s(&self, v: &[f32]) -> f32 {
        v[2] + 0.03
    }
    /// It begins again as the shifter by itself does after a silence, at the knobs as they are now.
    fn wake(&mut self) { self.0.clear() }
    fn clear(&mut self) {
        self.0.clear();
    }
}
