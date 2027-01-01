//! Wah-Du82: a wah that is played with the foot, based on the Dunlop Cry Baby GCB-95. The sound is `synth_dsp::fx::wah`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, wah};
use synth_panel::{Color32, Control, Kind, Panel, Section, WEDGE};
use synth_plugin::{settings::*, outboard::Effect};

const LEVEL: &synth_dsp::fx::Knob = &wah::INFO.knobs[1];

synth_plugin::settings! {
    struct Controls {
        pedal: f32 = percent("Pedal", wah::INFO.knobs[0].default),
        on: bool = button("On", false),
        level: f32 = FloatParam::new("Level", LEVEL.default, FloatRange::Linear { min: LEVEL.min, max: LEVEL.max })
            .with_unit(" dB").with_value_to_string(formatters::v2s_f32_rounded(1)).into(),
    }
}

struct WahDu82;

impl Effect for WahDu82 {
    const NAME: &'static str = "Wah-Du82";
    const CLAP_ID: &'static str = "dev.dpvy.wahdu82";
    const DESCRIPTION: &'static str = "Wah pedal, based on the Dunlop Cry Baby";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &wah::INFO;
    const TAIL_S: f32 = wah::TAIL_S;
    const PEDAL: Option<usize> = Some(Ix::pedal as usize);
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Wah-Du82",
            tagline: "Wah",
            size: (580, 470),
            style: WEDGE,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 580.0, 470.0)
                    .place(290.0, 235.0, c(Ix::pedal, "PEDAL", Kind::Fader))
                    .place(490.0, 100.0, c(Ix::on, "ON", Kind::Button))
                    .place(90.0, 364.0, c(Ix::level, "LEVEL", Kind::Knob)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.pedal, c.level]);
        c.on
    }
}

synth_plugin::export_effect!(WahDu82);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<WahDu82>::check_panel();
}
