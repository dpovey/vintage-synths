//! Phase-Se68: a phaser of four unequal stages that one light bulb moves, based on the Shin-ei Uni-Vibe. The sound is `synth_dsp::fx::throb`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Info, throb};
use synth_panel::{Color32, Control, Kind, Panel, Section, TREADLE};
use synth_plugin::{settings::*, outboard::Effect};

const SPEED: &synth_dsp::fx::Knob = &throb::INFO.knobs[0];

synth_plugin::settings! {
    struct Controls {
        speed: f32 = FloatParam::new("Speed", SPEED.default, FloatRange::Skewed { min: SPEED.min, max: SPEED.max, factor: 1.0 / SPEED.power })
            .with_unit(" Hz").with_value_to_string(Arc::new(|v| format!("{v:.2}"))).into(),
        intensity: f32 = percent("Intensity", throb::INFO.knobs[1].default),
        volume: f32 = percent("Volume", throb::INFO.knobs[2].default),
        mode: usize = pick("Mode", 0, &["Chorus", "Vibrato"]),
        cancel: bool = button("Cancel", false),
    }
}

struct PhaseSe68;

impl Effect for PhaseSe68 {
    const NAME: &'static str = "Phase-Se68";
    const CLAP_ID: &'static str = "dev.dpvy.phasese68";
    const DESCRIPTION: &'static str = "Phaser that throbs, based on the Shin-ei Uni-Vibe";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &throb::INFO;
    const TAIL_S: f32 = throb::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Phase-Se68",
            tagline: "Phaser",
            size: (760, 418),
            style: TREADLE,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 760.0, 418.0)
                    .place(88.0, 146.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(208.0, 146.0, c(Ix::mode, "", Kind::Switch(&["CHORUS", "VIBRATO"])))
                    .place(344.0, 146.0, c(Ix::intensity, "INTENSITY", Kind::Knob))
                    .place(664.0, 196.0, c(Ix::speed, "SPEED", Kind::Fader))
                    .place(704.0, 369.0, c(Ix::cancel, "CANCEL", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.speed, c.intensity, c.volume, c.mode as f32, c.cancel as u8 as f32]);
        // the lamp goes out at CANCEL, but the sound still goes through the stages, as in the original
        true
    }
}

synth_plugin::export_effect!(PhaseSe68);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PhaseSe68>::check_panel();
}
