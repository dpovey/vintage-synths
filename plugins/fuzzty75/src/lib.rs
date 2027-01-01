//! Fuzz-Ty75: an octave fuzz pedal, based on the Tycobrahe Octavia. The sound is `synth_dsp::fx::octave`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, octave};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Effect, settings::*};

const CIRCUITS: &[&str] = &["NEWER", "OLDER"];

synth_plugin::settings! {
    struct Controls {
        volume: f32 = percent("Volume", octave::INFO.knobs[0].default),
        boost: f32 = percent("Boost", octave::INFO.knobs[1].default),
        guitar: f32 = percent("Guitar", octave::INFO.knobs[2].default),
        tone: f32 = percent("Tone", octave::INFO.knobs[3].default),
        octave: bool = button("Octave", true),
        on: bool = button("On", true),
        circuit: usize = pick("Circuit", octave::INFO.knobs[5].default as usize, CIRCUITS),
    }
}

struct FuzzTy75;

impl Effect for FuzzTy75 {
    const NAME: &'static str = "Fuzz-Ty75";
    const CLAP_ID: &'static str = "dev.dpvy.fuzzty75";
    const DESCRIPTION: &'static str = "Octave fuzz pedal, based on the Tycobrahe Octavia";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &octave::INFO;
    const TAIL_S: f32 = octave::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Fuzz-Ty75",
            tagline: "Octave fuzz",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x2f, 0x55, 0x8c), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(145.0, 88.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(235.0, 88.0, c(Ix::boost, "BOOST", Kind::Knob))
                    .place(325.0, 88.0, c(Ix::guitar, "GUITAR", Kind::Knob))
                    .place(415.0, 88.0, c(Ix::tone, "TONE", Kind::Knob))
                    .place(370.0, 194.0, c(Ix::circuit, "", Kind::Switch(CIRCUITS)))
                    .place(190.0, 402.0, c(Ix::octave, "OCTAVE", Kind::Button))
                    .place(370.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.volume, c.boost, c.guitar, c.tone, c.octave as u8 as f32, c.circuit as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FuzzTy75);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FuzzTy75>::check_panel();
}
