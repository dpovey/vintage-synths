//! Flange-An79: a flanger with a very wide sweep, based on the A/DA Flanger. The sound is `synth_dsp::fx::widest`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Info, widest};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

const KNOBS: &[synth_dsp::fx::Knob] = widest::INFO.knobs;
const SPEED: &synth_dsp::fx::Knob = &KNOBS[3];

synth_plugin::settings! {
    struct Controls {
        threshold: f32 = percent("Threshold", KNOBS[0].default),
        manual: f32 = percent("Manual", KNOBS[1].default),
        range: f32 = percent("Range", KNOBS[2].default),
        speed: f32 = FloatParam::new("Speed", SPEED.default, FloatRange::Skewed { min: SPEED.min, max: SPEED.max, factor: 1.0 / SPEED.power })
            .with_unit(" Hz").with_value_to_string(Arc::new(|v| format!("{v:.2}"))).into(),
        enhance: f32 = percent("Enhance", KNOBS[4].default),
        harmonics: usize = pick("Harmonics", 0, &["Even", "Odd"]),
        on: bool = button("On", true),
    }
}

struct FlangeAn79;

impl Effect for FlangeAn79 {
    const NAME: &'static str = "Flange-An79";
    const CLAP_ID: &'static str = "dev.dpvy.flangean79";
    const DESCRIPTION: &'static str = "Flanger with a very wide sweep, based on the A/DA Flanger";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &widest::INFO;
    const TAIL_S: f32 = widest::TAIL_S;
    // the original has a jack for a pedal in place of this knob
    const PEDAL: Option<usize> = Some(Ix::manual as usize);
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Flange-An79",
            tagline: "Flanger",
            size: (700, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x2a, 0x2a, 0x2e), vec![]).at(60.0, 22.0, 580.0, 452.0)
                    .block(82.0, 45.0, 536.0, 174.0, "")
                    .place(156.0, 66.0, c(Ix::harmonics, "HARMONICS", Kind::Switch(&["EVEN", "ODD"])))
                    .place(156.0, 137.0, c(Ix::threshold, "THRESHOLD", Kind::Knob))
                    .place(268.0, 137.0, c(Ix::manual, "MANUAL", Kind::Knob))
                    .place(364.0, 137.0, c(Ix::range, "RANGE", Kind::Knob))
                    .place(464.0, 137.0, c(Ix::speed, "SPEED", Kind::Knob))
                    .place(564.0, 137.0, c(Ix::enhance, "ENHANCE", Kind::Knob))
                    .place(350.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.threshold, c.manual, c.range, c.speed, c.enhance, c.harmonics as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FlangeAn79);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FlangeAn79>::check_panel();
}
