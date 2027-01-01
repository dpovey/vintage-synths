//! Phase-Mu75: two phasers in one box, in a row or side by side, with two sweep generators and a pedal, based on the Musitronics Mu-Tron Bi-Phase. The sound is `synth_dsp::fx::twofold`.

use nih_plug::prelude::*;
use synth_dsp::{fx::{Info, twofold}, unit::Hz};
use synth_panel::{Color32, Control, Kind, OUTLINED, Panel, Section};
use synth_plugin::{outboard::Effect, settings::*};

const KNOBS: &[synth_dsp::fx::Knob] = twofold::INFO.knobs;
const RATE_BY: &[&str; 2] = &["Hand", "Pedal"];
const SHAPES: &[&str; 2] = &["Sine", "Square"];
const SWEEP_A: &[&str; 2] = &["Generator 1", "Pedal"];
const INPUTS: &[&str] = &["In A", "Out A", "In B"];
const SYNC: &[&str; 2] = &["Normal", "Reverse"];
const SWEEP_B: &[&str] = &["Generator 1", "Generator 2", "Pedal"];

fn rate(name: &str, k: usize) -> Setting<Hz> {
    hertz(name, KNOBS[k].default, KNOBS[k].min, KNOBS[k].max, KNOBS[k].power)
}
fn starts(name: &str, k: usize) -> Setting<f32> {
    percent(name, KNOBS[k].default)
}

synth_plugin::settings! {
    struct Controls {
        rate_1: Hz = rate("Rate 1", 0),
        rate_by: bool = either("Rate 1 by", false, RATE_BY),
        shape_1: bool = either("Shape 1", false, SHAPES),
        rate_2: Hz = rate("Rate 2", 3),
        shape_2: bool = either("Shape 2", false, SHAPES),
        depth_a: f32 = starts("Depth A", 5),
        feedback_a: f32 = starts("Feedback A", 6),
        sweep_a: bool = either("Sweep A", false, SWEEP_A),
        input_b: usize = pick("Input B", 1, INPUTS),
        sync: bool = either("Sweep Sync", false, SYNC),
        sweep_b: usize = pick("Sweep B", 0, SWEEP_B),
        depth_b: f32 = starts("Depth B", 11),
        feedback_b: f32 = starts("Feedback B", 12),
        pedal: f32 = starts("Pedal", 13),
        on_a: bool = button("Phasor A", true),
        on_b: bool = button("Phasor B", true),
    }
}

struct PhaseMu75;

impl Effect for PhaseMu75 {
    const NAME: &'static str = "Phase-Mu75";
    const CLAP_ID: &'static str = "dev.dpvy.phasemu75";
    const DESCRIPTION: &'static str = "Two phasers in one box, with two sweep generators and a pedal, based on the Musitronics Mu-Tron Bi-Phase";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &twofold::INFO;
    const TAIL_S: f32 = twofold::TAIL_S;
    const PEDAL: Option<usize> = Some(Ix::pedal as usize);
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        let blue = Color32::from_rgb(0x38, 0x52, 0xa8);
        Panel {
            name: "Phase-Mu75",
            tagline: "Two phasers",
            size: (940, 680),
            style: OUTLINED,
            rows: vec![vec![
                Section::new("", blue, vec![]).at(30.0, 24.0, 880.0, 490.0),
                Section::new("SWEEP GENERATOR 1", blue, vec![]).at(50.0, 94.0, 470.0, 132.0)
                    .place(100.0, 172.0, c(Ix::rate_1, "RATE", Kind::Knob))
                    .place(262.0, 164.0, c(Ix::rate_by, "RATE CONTROL", Kind::Switch(&["MAN", "PED"])))
                    .place(424.0, 164.0, c(Ix::shape_1, "SHAPE", Kind::Switch(&["SINE", "SQUARE"]))),
                Section::new("SWEEP GENERATOR 2", blue, vec![]).at(532.0, 94.0, 358.0, 132.0)
                    .place(590.0, 164.0, c(Ix::shape_2, "SHAPE", Kind::Switch(&["SINE", "SQUARE"])))
                    .place(750.0, 172.0, c(Ix::rate_2, "RATE", Kind::Knob)),
                Section::new("PHASOR A", blue, vec![]).at(50.0, 238.0, 286.0, 252.0)
                    .block(240.0, 310.0, 80.0, 150.0, "")
                    .place(100.0, 320.0, c(Ix::depth_a, "DEPTH", Kind::Knob))
                    .place(100.0, 422.0, c(Ix::feedback_a, "FEEDBACK", Kind::Knob))
                    .place(280.0, 372.0, c(Ix::sweep_a, "SWEEP", Kind::Switch(&["GEN 1", "PED"]))),
                Section::new("PHASOR B", blue, vec![]).at(348.0, 238.0, 542.0, 252.0)
                    .block(364.0, 330.0, 152.0, 142.0, "PHASOR B INPUT")
                    .block(534.0, 248.0, 156.0, 232.0, "")
                    .place(440.0, 404.0, c(Ix::input_b, "", Kind::Rotary(&["IN A", "OUT A", "IN B"])))
                    .place(612.0, 292.0, c(Ix::sync, "SWEEP SYNC", Kind::Switch(&["NORM", "REV"])))
                    .place(612.0, 418.0, c(Ix::sweep_b, "SWEEP", Kind::Rotary(&["GEN 1", "GEN 2", "PED"])))
                    .place(742.0, 320.0, c(Ix::depth_b, "DEPTH", Kind::Knob))
                    .place(742.0, 422.0, c(Ix::feedback_b, "FEEDBACK", Kind::Knob)),
                Section::new("FOOT CONTROLLER", blue, vec![]).at(30.0, 534.0, 880.0, 126.0)
                    .place(330.0, 602.0, c(Ix::on_a, "A", Kind::Button))
                    .place(470.0, 602.0, c(Ix::on_b, "B", Kind::Button))
                    .place(640.0, 597.0, c(Ix::pedal, "PEDAL", Kind::Knob)),
            ]],
        }
    }

    /// It has no switch for the whole: with both foot switches off the sound still goes through the circuit, as in the original.
    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        let step = |on: bool| on as u8 as f32;
        knobs.copy_from_slice(&[
            c.rate_1.0, step(c.rate_by), step(c.shape_1), c.rate_2.0, step(c.shape_2), c.depth_a, c.feedback_a, step(c.sweep_a), c.input_b as f32, step(c.sync), c.sweep_b as f32, c.depth_b, c.feedback_b,
            c.pedal, step(c.on_a), step(c.on_b),
        ]);
        true
    }
}

synth_plugin::export_effect!(PhaseMu75);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PhaseMu75>::check_panel();
}
