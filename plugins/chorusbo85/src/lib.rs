//! Chorus-Bo85: a chorus with four buttons, based on the Boss DC-2 Dimension C. The sound is `synth_dsp::fx::dimension`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, dimension};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

synth_plugin::settings! {
    struct Controls {
        mode: usize = pick("Mode", 0, &["1", "2", "3", "4"]),
        output: usize = pick("Output", 0, &["Stereo", "Mono"]),
        on: bool = button("On", true),
    }
}

struct ChorusBo85;

impl Effect for ChorusBo85 {
    const NAME: &'static str = "Chorus-Bo85";
    const CLAP_ID: &'static str = "dev.dpvy.chorusbo85";
    const DESCRIPTION: &'static str = "Chorus with two opposed delays, based on the Boss DC-2 Dimension C";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &dimension::INFO;
    const TAIL_S: f32 = dimension::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Chorus-Bo85",
            tagline: "Twin chorus",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x8a, 0x6c, 0xa6), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(280.0, 92.0, c(Ix::mode, "MODE", Kind::Choice(&[("1", 0), ("2", 1), ("3", 2), ("4", 3)])))
                    .place(280.0, 176.0, c(Ix::output, "", Kind::Switch(&["STEREO", "MONO"])))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.mode as f32, c.output as f32]);
        c.on
    }
}

synth_plugin::export_effect!(ChorusBo85);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<ChorusBo85>::check_panel();
}
