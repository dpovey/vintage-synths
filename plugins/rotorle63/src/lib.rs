//! Rotor-Le63: an organ's rotating loudspeaker for any track, based on the Leslie 122. The sound is `synth_dsp::fx::turning`, around the cabinet that Organ-H55 plays through.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Slot, turning};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, LOUVRED, Panel, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

const SPEEDS: &[&str] = &["Slow", "Stop", "Fast"];

synth_plugin::settings! {
    struct Controls {
        speed: usize = pick("Speed", 0, SPEEDS),
        drive: f32 = percent("Drive", turning::INFO.knobs[1].default),
        distance: f32 = FloatParam::new("Mic Distance", turning::INFO.knobs[2].default, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| format!("{:.2} m", turning::metres(v))))
            .with_string_to_value(Arc::new(|s| turning::share(s.trim().trim_end_matches(['m', ' ']).parse().ok()?))).into(),
        width: f32 = FloatParam::new("Mic Width", turning::INFO.knobs[3].default, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| format!("{:.0}°", 180.0 * v)))
            .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches(['°', ' ']).parse::<f32>().ok().map(|d| d / 180.0))).into(),
        balance: f32 = FloatParam::new("Balance", turning::INFO.knobs[4].default, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| match (200.0 * v - 100.0).round() as i32 { 0 => "even".into(), b if b < 0 => format!("drum {}", -b), b => format!("horn {b}") }))
            .with_string_to_value(Arc::new(|s| {
                let s = s.trim().to_lowercase();
                let much = |s: &str| s.trim().parse::<f32>().ok();
                match (s.strip_prefix("drum"), s.strip_prefix("horn")) {
                    _ if s == "even" => Some(0.5),
                    (Some(x), _) => much(x).map(|x| 0.5 - x / 200.0),
                    (_, Some(x)) => much(x).map(|x| 0.5 + x / 200.0),
                    _ => None,
                }
            })).into(),
        level: f32 = FloatParam::new("Level", turning::INFO.knobs[5].default, FloatRange::Linear { min: turning::INFO.knobs[5].min, max: turning::INFO.knobs[5].max })
            .with_value_to_string(Arc::new(|v| format!("{v:.1} dB")))
            .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches(['d', 'D', 'b', 'B', ' ']).parse().ok())).into(),
    }
}
impl Controls {
    fn knobs(&self) -> [f32; 6] {
        [self.speed as f32, self.drive, self.distance, self.width, self.balance, self.level]
    }
}

struct RotorLe63;

impl Unit for RotorLe63 {
    const NAME: &'static str = "Rotor-Le63";
    const CLAP_ID: &'static str = "dev.dpvy.rotorle63";
    const DESCRIPTION: &'static str = "Rotating loudspeaker, based on the Leslie 122";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Rotor-Le63",
            tagline: "Rotating loudspeaker",
            size: (740, 376),
            style: LOUVRED,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 740.0, 376.0)
                    .place(408.0, 150.0, c(Ix::speed, "SPEED", Kind::Switch(&["SLOW", "STOP", "FAST"])))
                    .place(590.0, 146.0, c(Ix::drive, "DRIVE", Kind::Silver(false)))
                    .place(362.0, 256.0, c(Ix::distance, "DISTANCE", Kind::Knob))
                    .place(458.0, 256.0, c(Ix::width, "WIDTH", Kind::Knob))
                    .place(554.0, 256.0, c(Ix::balance, "BALANCE", Kind::Knob))
                    .place(650.0, 256.0, c(Ix::level, "LEVEL", Kind::Knob)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&turning::INFO, sample_rate)
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        slot.process(true, &Controls::read(&mut |i| read(i)).knobs(), left, right);
        // in steps of two degrees, so that what stands still costs no drawing
        let [horn, drum] = slot.points().map(|x| (x * 180.0).round() / 180.0);
        shared.show_readings([horn, drum, 0.0, 0.0]);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(turning::TAIL_S)
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        for (v, k) in Controls::read(&mut |i| read(i)).knobs().iter().zip(turning::INFO.knobs) { assert_eq!(*v, k.default, "{}", k.name) }
    }
}

synth_plugin::export_effect!(RotorLe63);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<RotorLe63>::check_panel();
}
