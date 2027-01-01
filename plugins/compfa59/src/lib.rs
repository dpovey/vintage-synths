//! Comp-Fa59: a valve limiter for two channels, based on the Fairchild 670. The sound is `synth_dsp::fx::variable`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Slot, variable};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, Section, TWIN};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

const TIMES: &[&str] = &["1", "2", "3", "4", "5", "6"];
/// The dB that INPUT GAIN takes away, as printed round it. 0 to 20 lets that many more through.
fn away(name: &str, knob: usize) -> Setting<f32> {
    let k = &variable::INFO.knobs[knob];
    let most = k.max;
    FloatParam::new(name, k.default, FloatRange::Linear { min: k.min, max: most })
        .with_step_size(1.0)
        .with_value_to_string(Arc::new(move |v| format!("-{:.0} dB", most - v).replace("-0 ", "0 ")))
        .with_string_to_value(Arc::new(move |s| s.trim().trim_end_matches(['d', 'D', 'b', 'B', ' ']).parse::<f32>().ok().map(|v| most - v.abs())))
        .into()
}
/// A knob with the original's dial, from 0 to 10.
fn dial(name: &str, knob: usize) -> Setting<f32> {
    FloatParam::new(name, variable::INFO.knobs[knob].default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.1}", 10.0 * v)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
        .into()
}
fn decibels(name: &str, knob: usize) -> Setting<f32> {
    let k = &variable::INFO.knobs[knob];
    FloatParam::new(name, k.default, FloatRange::Linear { min: k.min, max: k.max })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} dB")))
        .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches(['d', 'D', 'b', 'B', ' ']).parse().ok()))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        input: f32 = away("Input Gain", 0),
        input2: f32 = away("Input Gain 2", 1),
        threshold: f32 = dial("Threshold", 2),
        threshold2: f32 = dial("Threshold 2", 3),
        time: usize = pick("Time Constant", variable::INFO.knobs[4].default as usize - 1, TIMES),
        time2: usize = pick("Time Constant 2", variable::INFO.knobs[5].default as usize - 1, TIMES),
        dc: f32 = dial("DC Threshold", 6),
        dc2: f32 = dial("DC Threshold 2", 7),
        mode: bool = either("Mode", false, &["Left-Right", "Lat-Vert"]),
        gang: bool = either("Gang", true, &["Apart", "Together"]),
        output: f32 = decibels("Output", 10),
        on: bool = button("On", true),
    }
}
impl Controls {
    fn knobs(&self) -> [f32; 11] {
        let one = |b: bool| b as u8 as f32;
        [self.input, self.input2, self.threshold, self.threshold2, self.time as f32 + 1.0, self.time2 as f32 + 1.0, self.dc, self.dc2, one(self.mode), one(self.gang), self.output]
    }
}

/// What is printed round the knobs: how many dB INPUT GAIN takes away, every other one as a ring, and figures without a unit.
const AWAY: &[(f32, &str)] = &[
    (0.0, "20"), (0.05, ""), (0.1, "18"), (0.15, ""), (0.2, "16"), (0.25, ""), (0.3, "14"), (0.35, ""), (0.4, "12"), (0.45, ""), (0.5, "10"), (0.55, ""), (0.6, "8"), (0.65, ""), (0.7, "6"), (0.75, ""), (0.8, "4"),
    (0.85, ""), (0.9, "2"), (0.95, ""), (1.0, "0"),
];
const TEN: &[(f32, &str)] = &[(0.0, "0"), (0.1, "1"), (0.2, "2"), (0.3, "3"), (0.4, "4"), (0.5, "5"), (0.6, "6"), (0.7, "7"), (0.8, "8"), (0.9, "9"), (1.0, "10")];
const LOUDER: &[(f32, &str)] = &[(0.0, "-20"), (0.5, "0"), (1.0, "20")];

struct CompFa59;

impl Unit for CompFa59 {
    const NAME: &'static str = "Comp-Fa59";
    const CLAP_ID: &'static str = "dev.dpvy.compfa59";
    const DESCRIPTION: &'static str = "Stereo valve limiter, based on the Fairchild 670";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        let (one, two) = (118.0, 300.0);
        Panel {
            name: "Comp-Fa59",
            tagline: "Stereo limiter",
            size: (940, 432),
            style: TWIN,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 940.0, 432.0)
                    .place(62.0, one, c(Ix::on, "ON", Kind::Button))
                    .place(345.0, one + 10.0, c(Ix::dc, "DC THRESHOLD", Kind::Knob))
                    .place(345.0, two + 10.0, c(Ix::dc2, "DC THRESHOLD", Kind::Knob))
                    .place(470.0, one + 10.0, c(Ix::input, "INPUT GAIN", Kind::BigDial(AWAY)))
                    .place(470.0, two + 10.0, c(Ix::input2, "INPUT GAIN", Kind::BigDial(AWAY)))
                    .place(615.0, one + 10.0, c(Ix::threshold, "THRESHOLD", Kind::BigDial(TEN)))
                    .place(615.0, two + 10.0, c(Ix::threshold2, "THRESHOLD", Kind::BigDial(TEN)))
                    .place(750.0, one - 6.0, c(Ix::time, "TIME CONSTANT", Kind::Rotary(TIMES)))
                    .place(750.0, two + 6.0, c(Ix::time2, "TIME CONSTANT", Kind::Rotary(TIMES)))
                    .place(750.0, 200.0, c(Ix::mode, "MODE", Kind::Rotary(&["L-R", "LAT-VERT"])))
                    .place(868.0, one + 10.0, c(Ix::gang, "GANG", Kind::Switch(&["APART", "TOGETHER"])))
                    .place(868.0, two + 10.0, c(Ix::output, "OUTPUT", Kind::Dial(LOUDER))),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&variable::INFO, sample_rate)
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        slot.process(c.on, &c.knobs(), left, right);
        // to a third of a needle's width, so that still ones cost no drawing
        let [one, two] = slot.points().map(|x| (x * 300.0).round() / 300.0);
        shared.show_readings([one, two, 0.0, 0.0]);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(variable::TAIL_S)
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        let c = Controls::read(&mut |i| read(i));
        assert!(c.on);
        for (v, k) in c.knobs().iter().zip(variable::INFO.knobs) { assert_eq!(*v, k.default, "{}", k.name) }
    }
}

synth_plugin::export_effect!(CompFa59);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<CompFa59>::check_panel();
}
