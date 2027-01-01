//! Drive-Pc79: a distortion pedal, based on the ProCo Rat. The sound is `synth_dsp::fx::rat`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, rat};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

synth_plugin::settings! {
    struct Controls {
        distortion: f32 = percent("Distortion", rat::INFO.knobs[0].default),
        filter: f32 = percent("Filter", rat::INFO.knobs[1].default),
        volume: f32 = percent("Volume", rat::INFO.knobs[2].default),
        on: bool = button("On", false),
    }
}

struct DrivePc79;

impl Effect for DrivePc79 {
    const NAME: &'static str = "Drive-Pc79";
    const CLAP_ID: &'static str = "dev.dpvy.drivepc79";
    const DESCRIPTION: &'static str = "Distortion pedal, based on the ProCo Rat";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &rat::INFO;
    const TAIL_S: f32 = rat::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Drive-Pc79",
            tagline: "Distortion",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x1c, 0x1c, 0x1e), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(168.0, 100.0, c(Ix::distortion, "DISTORTION", Kind::Knob))
                    .place(280.0, 100.0, c(Ix::filter, "FILTER", Kind::Knob))
                    .place(392.0, 100.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.distortion, c.filter, c.volume]);
        c.on
    }
}

synth_plugin::export_effect!(DrivePc79);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<DrivePc79>::check_panel();
}
