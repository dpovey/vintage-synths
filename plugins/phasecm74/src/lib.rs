//! Phase-Cm74: a phaser whose notches follow the level of the sound, based on the Countryman 968. The sound is
//! `synth_dsp::fx::phase`, which every synth also has among its effects. Its fault recreates the BBC Radiophonic Workshop's, from the evidence of a
//! 1982 film.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Info, phase};
use synth_panel::{BENCH, Color32, Control, Kind, Panel, Section};
use synth_plugin::{controls::*, outboard::Effect};

synth_plugin::params!(delay, follow, output, fault);

#[derive(Params)]
pub struct PhaseParams {
    #[id = "delay"] delay: FloatParam,
    #[id = "follow"] follow: FloatParam,
    #[id = "output"] output: IntParam,
    #[id = "fault"] fault: FloatParam,
}

const DELAY: &synth_dsp::fx::Knob = &phase::INFO.knobs[0];
/// As on the original, towards + is shorter.
static RANGE: FloatRange = FloatRange::Skewed { min: DELAY.min, max: DELAY.max, factor: 1.0 / DELAY.power };

impl Default for PhaseParams {
    fn default() -> Self {
        Self {
            delay: FloatParam::new("Delay Bias", DELAY.default, FloatRange::Reversed(&RANGE))
                .with_value_to_string(Arc::new(|v| format!("{:.*} ms", if v < 0.995e-3 { 2 } else if v < 9.95e-3 { 1 } else { 0 }, v * 1e3)))
                .with_string_to_value(Arc::new(|s| {
                    let number = s.trim().trim_end_matches(|c: char| c.is_alphabetic() || c == ' ');
                    let seconds = s.contains('s') && !s.contains("ms");
                    number.parse::<f32>().ok().map(|v| if seconds { v } else { v / 1e3 })
                })),
            follow: percent("Control Sensitivity", phase::INFO.knobs[1].default),
            output: choice("Output", 1, &["Direct", "Both", "Delayed"]),
            fault: percent("Fault", phase::INFO.knobs[2].default),
        }
    }
}

pub struct PhaseCm74;

impl Effect for PhaseCm74 {
    const NAME: &'static str = "Phase-Cm74";
    const CLAP_ID: &'static str = "dev.dpvy.phase74";
    const DESCRIPTION: &'static str = "Phaser that follows the level of the sound, based on the Countryman 968";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &phase::INFO;
    const TAIL_S: f32 = phase::TAIL_S;
    type Params = PhaseParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Phase-Cm74",
            tagline: "Phase unit",
            size: (680, 318),
            style: BENCH,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 680.0, 318.0)
                    .place(285.0, 70.0, c(Ix::follow, "CONTROL\nSENSITIVITY", Kind::Knob))
                    .place(515.0, 142.0, c(Ix::delay, "DELAY\nBIAS", Kind::Silver(true)))
                    .place(236.0, 258.0, c(Ix::output, "", Kind::Switch(&["DIRECT\nSIGNAL", "BOTH", "DELAYED\nSIGNAL"])))
                    .place(371.0, 252.0, c(Ix::fault, "FIREWORKS", Kind::Tuning)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let output = read(Ix::output as usize).round();
        knobs.copy_from_slice(&[read(Ix::delay as usize), read(Ix::follow as usize), read(Ix::fault as usize), 0.5 * output.max(1.0)]);
        output > 0.0
    }
}

synth_plugin::export_effect!(PhaseCm74);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PhaseCm74>::check_panel();
}
