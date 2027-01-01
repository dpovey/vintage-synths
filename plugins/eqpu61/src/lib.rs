//! Eq-Pu61: a studio's valve equalizer, based on the Pultec EQP-1A. The sound is `synth_dsp::fx::passive`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Slot, passive};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, ENGRAVED, Kind, Panel, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

const LOWS: &[&str] = &["20 Hz", "30 Hz", "60 Hz", "100 Hz"];
const HIGHS: &[&str] = &["3 kHz", "4 kHz", "5 kHz", "8 kHz", "10 kHz", "12 kHz", "16 kHz"];
const CUTS: &[&str] = &["5 kHz", "10 kHz", "20 kHz"];

/// A knob with the original's dial, from 0 to 10.
fn dial(name: &str, knob: usize) -> Setting<f32> {
    FloatParam::new(name, passive::INFO.knobs[knob].default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.1}", 10.0 * v)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
        .into()
}
fn decibels(name: &str, knob: usize) -> Setting<f32> {
    let k = &passive::INFO.knobs[knob];
    FloatParam::new(name, k.default, FloatRange::Linear { min: k.min, max: k.max })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} dB")))
        .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches(['d', 'D', 'b', 'B', ' ']).parse().ok()))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        out: bool = either("EQ", false, &["In", "Out"]),
        low: usize = pick("Low Frequency", passive::INFO.knobs[1].default as usize, LOWS),
        lowboost: f32 = dial("Low Boost", 2),
        lowatten: f32 = dial("Low Atten", 3),
        high: usize = pick("High Frequency", passive::INFO.knobs[4].default as usize, HIGHS),
        width: f32 = dial("Bandwidth", 5),
        highboost: f32 = dial("High Boost", 6),
        cut: usize = pick("Atten Select", passive::INFO.knobs[7].default as usize, CUTS),
        highatten: f32 = dial("High Atten", 8),
        drive: f32 = decibels("Drive", 9),
        level: f32 = decibels("Level", 10),
    }
}
impl Controls {
    fn knobs(&self) -> [f32; 11] {
        [!self.out as u8 as f32, self.low as f32, self.lowboost, self.lowatten, self.high as f32, self.width, self.highboost, self.cut as f32, self.highatten, self.drive, self.level]
    }
}

struct EqPu61;

impl Unit for EqPu61 {
    const NAME: &'static str = "Eq-Pu61";
    const CLAP_ID: &'static str = "dev.dpvy.eqpu61";
    const DESCRIPTION: &'static str = "Valve equalizer, based on the Pultec EQP-1A";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Eq-Pu61",
            tagline: "Program equalizer",
            size: (940, 290),
            style: ENGRAVED,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 940.0, 290.0)
                    .place(282.0, 82.0, c(Ix::lowboost, "BOOST", Kind::Silver(false)))
                    .place(404.0, 82.0, c(Ix::lowatten, "ATTEN", Kind::Silver(false)))
                    .place(564.0, 82.0, c(Ix::highboost, "BOOST", Kind::Silver(false)))
                    .place(682.0, 82.0, c(Ix::highatten, "ATTEN", Kind::Silver(false)))
                    .place(810.0, 64.0, c(Ix::cut, "ATTEN SEL", Kind::Rotary(&["5", "10", "20"])))
                    .place(218.0, 204.0, c(Ix::out, "", Kind::Switch(&["IN", "OUT"])))
                    .place(342.0, 196.0, c(Ix::low, "LOW FREQUENCY", Kind::Rotary(&["20", "30", "60", "100"])))
                    .place(484.0, 204.0, c(Ix::width, "BANDWIDTH", Kind::Silver(true)))
                    .place(624.0, 196.0, c(Ix::high, "HIGH FREQUENCY", Kind::Rotary(&["3", "4", "5", "8", "10", "12", "16"])))
                    .place(770.0, 222.0, c(Ix::drive, "DRIVE", Kind::Knob))
                    .place(852.0, 222.0, c(Ix::level, "LEVEL", Kind::Knob)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&passive::INFO, sample_rate)
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
        slot.process(true, &Controls::read(&mut |i| read(i)).knobs(), left, right);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(passive::TAIL_S)
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        for (v, k) in Controls::read(&mut |i| read(i)).knobs().iter().zip(passive::INFO.knobs) { assert_eq!(*v, k.default, "{}", k.name) }
    }
}

synth_plugin::export_effect!(EqPu61);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<EqPu61>::check_panel();
}
