//! Phase-Mx74: a phaser with one knob, based on the MXR Phase 90. The sound is `synth_dsp::fx::ninety`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Info, ninety};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

const SPEED: &synth_dsp::fx::Knob = &ninety::INFO.knobs[0];

synth_plugin::settings! {
    struct Controls {
        speed: f32 = FloatParam::new("Speed", SPEED.default, FloatRange::Skewed { min: SPEED.min, max: SPEED.max, factor: 1.0 / SPEED.power })
            .with_unit(" Hz").with_value_to_string(Arc::new(|v| format!("{v:.2}"))).into(),
        version: usize = pick("Version", 0, &["Script", "Block"]),
        on: bool = button("On", true),
    }
}

struct PhaseMx74;

impl Effect for PhaseMx74 {
    const NAME: &'static str = "Phase-Mx74";
    const CLAP_ID: &'static str = "dev.dpvy.phasemx74";
    const DESCRIPTION: &'static str = "Phaser with one knob, based on the MXR Phase 90";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &ninety::INFO;
    const TAIL_S: f32 = ninety::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Phase-Mx74",
            tagline: "Phaser",
            size: (460, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0xe0, 0x68, 0x14), vec![]).at(80.0, 22.0, 300.0, 452.0)
                    .place(230.0, 100.0, c(Ix::speed, "SPEED", Kind::Knob))
                    .place(230.0, 330.0, c(Ix::version, "", Kind::Switch(&["SCRIPT", "BLOCK"])))
                    .place(230.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.speed, c.version as f32]);
        c.on
    }
}

synth_plugin::export_effect!(PhaseMx74);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PhaseMx74>::check_panel();
}
