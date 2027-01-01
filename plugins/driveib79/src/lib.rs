//! Drive-Ib79: an overdrive pedal in three versions, based on the Ibanez Tube Screamer. The sound is `synth_dsp::fx::overdrive`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, overdrive};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

const VERSIONS: &[&str] = &["1979", "1982", "Uneven"];

synth_plugin::settings! {
    struct Controls {
        drive: f32 = percent("Drive", overdrive::INFO.knobs[0].default),
        tone: f32 = percent("Tone", overdrive::INFO.knobs[1].default),
        level: f32 = percent("Level", overdrive::INFO.knobs[2].default),
        version: usize = pick("Version", overdrive::INFO.knobs[3].default as usize, VERSIONS),
        on: bool = button("On", true),
    }
}

struct DriveIb79;

impl Effect for DriveIb79 {
    const NAME: &'static str = "Drive-Ib79";
    const CLAP_ID: &'static str = "dev.dpvy.driveib79";
    const DESCRIPTION: &'static str = "Overdrive pedal in three versions, based on the Ibanez Tube Screamer";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &overdrive::INFO;
    const TAIL_S: f32 = overdrive::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Drive-Ib79",
            tagline: "Overdrive",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x2f, 0x7d, 0x4a), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(168.0, 100.0, c(Ix::drive, "DRIVE", Kind::Knob))
                    .place(280.0, 100.0, c(Ix::tone, "TONE", Kind::Knob))
                    .place(392.0, 100.0, c(Ix::level, "LEVEL", Kind::Knob))
                    .place(168.0, 386.0, c(Ix::version, "VERSION", Kind::Rotary(VERSIONS)))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.drive, c.tone, c.level, c.version as f32]);
        c.on
    }
}

synth_plugin::export_effect!(DriveIb79);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<DriveIb79>::check_panel();
}
