//! Phase-Mx76: a phaser with two widths of sweep and feedback, based on the MXR Phase 100. The sound is `synth_dsp::fx::hundred`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Info, hundred};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

const SPEED: &synth_dsp::fx::Knob = &hundred::INFO.knobs[0];
const PLACES: &[&str] = &["1", "2", "3", "4"];

synth_plugin::settings! {
    struct Controls {
        speed: f32 = FloatParam::new("Speed", SPEED.default, FloatRange::Skewed { min: SPEED.min, max: SPEED.max, factor: 1.0 / SPEED.power })
            .with_unit(" Hz").with_value_to_string(Arc::new(|v| format!("{v:.2}"))).into(),
        // as the knob's four places are marked: 1 is the wide sweep and 3 the narrow one, 2 and 4 the same with feedback
        intensity: usize = pick("Intensity", 0, PLACES),
        on: bool = button("On", true),
    }
}

struct PhaseMx76;

impl Effect for PhaseMx76 {
    const NAME: &'static str = "Phase-Mx76";
    const CLAP_ID: &'static str = "dev.dpvy.phasemx76";
    const DESCRIPTION: &'static str = "Phaser with two widths of sweep and feedback, based on the MXR Phase 100";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &hundred::INFO;
    const TAIL_S: f32 = hundred::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Phase-Mx76",
            tagline: "Phaser",
            size: (460, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0xea, 0x6a, 0x1e), vec![]).at(60.0, 22.0, 340.0, 452.0)
                    .place(155.0, 106.0, c(Ix::speed, "SPEED", Kind::Knob))
                    .place(305.0, 106.0, c(Ix::intensity, "INTENSITY", Kind::Rotary(PLACES)))
                    .place(230.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.speed, c.intensity as f32]);
        c.on
    }
}

synth_plugin::export_effect!(PhaseMx76);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PhaseMx76>::check_panel();
}
