//! Fuzz-Eh70: a fuzz pedal in four versions, based on the Electro-Harmonix Big Muff. The sound is `synth_dsp::fx::muff`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, muff};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{settings::*, outboard::Effect};

const VERSIONS: &[&str] = &["Triangle", "Ram's Head", "Late 1970s", "Green Russian"];

synth_plugin::settings! {
    struct Controls {
        volume: f32 = percent("Volume", muff::INFO.knobs[0].default),
        tone: f32 = percent("Tone", muff::INFO.knobs[1].default),
        sustain: f32 = percent("Sustain", muff::INFO.knobs[2].default),
        version: usize = pick("Version", muff::INFO.knobs[3].default as usize, VERSIONS),
        on: bool = button("On", true),
    }
}

struct FuzzEh70;

impl Effect for FuzzEh70 {
    const NAME: &'static str = "Fuzz-Eh70";
    const CLAP_ID: &'static str = "dev.dpvy.fuzzeh70";
    const DESCRIPTION: &'static str = "Fuzz pedal in four versions, based on the Electro-Harmonix Big Muff";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &muff::INFO;
    const TAIL_S: f32 = muff::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Fuzz-Eh70",
            tagline: "Fuzz",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x8c, 0x1f, 0x1a), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(168.0, 100.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(280.0, 100.0, c(Ix::tone, "TONE", Kind::Knob))
                    .place(392.0, 100.0, c(Ix::sustain, "SUSTAIN", Kind::Knob))
                    .place(168.0, 386.0, c(Ix::version, "VERSION", Kind::Rotary(VERSIONS)))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.volume, c.tone, c.sustain, c.version as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FuzzEh70);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FuzzEh70>::check_panel();
}
