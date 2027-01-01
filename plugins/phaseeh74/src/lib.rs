//! Phase-Eh74: a phaser with a knob and a COLOR switch, based on the Electro-Harmonix Small Stone. The sound is `synth_dsp::fx::stone`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Info, stone};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

const RATE: &synth_dsp::fx::Knob = &stone::INFO.knobs[0];

synth_plugin::settings! {
    struct Controls {
        rate: f32 = FloatParam::new("Rate", RATE.default, FloatRange::Skewed { min: RATE.min, max: RATE.max, factor: 1.0 / RATE.power })
            .with_unit(" Hz").with_value_to_string(Arc::new(|v| format!("{v:.2}"))).into(),
        color: bool = button("Color", false),
        on: bool = button("On", true),
    }
}

struct PhaseEh74;

impl Effect for PhaseEh74 {
    const NAME: &'static str = "Phase-Eh74";
    const CLAP_ID: &'static str = "dev.dpvy.phaseeh74";
    const DESCRIPTION: &'static str = "Phaser with a COLOR switch, based on the Electro-Harmonix Small Stone";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &stone::INFO;
    const TAIL_S: f32 = stone::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Phase-Eh74",
            tagline: "Phaser",
            size: (460, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x62, 0x6b, 0x72), vec![]).at(80.0, 22.0, 300.0, 452.0)
                    .place(230.0, 100.0, c(Ix::rate, "RATE", Kind::Knob))
                    .place(230.0, 330.0, c(Ix::color, "", Kind::Switch(&["COLOR OFF", "COLOR ON"])))
                    .place(230.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.rate, c.color as u8 as f32]);
        c.on
    }
}

synth_plugin::export_effect!(PhaseEh74);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PhaseEh74>::check_panel();
}
