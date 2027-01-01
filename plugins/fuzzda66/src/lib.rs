//! Fuzz-Da66: a fuzz pedal and a treble booster, based on the Dallas Arbiter Fuzz Face and the Dallas Rangemaster. The sound is `synth_dsp::fx::face`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, face};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Effect, settings::*};

const CIRCUITS: &[&str] = &["Germanium", "Unsorted", "Silicon", "Booster"];
const PICKUP: &[&str] = &["LINE", "PICKUP"];

synth_plugin::settings! {
    struct Controls {
        volume: f32 = percent("Volume", face::INFO.knobs[0].default),
        fuzz: f32 = percent("Fuzz", face::INFO.knobs[1].default),
        guitar: f32 = percent("Guitar", face::INFO.knobs[2].default),
        pickup: usize = pick("Pickup", face::INFO.knobs[3].default as usize, PICKUP),
        circuit: usize = pick("Circuit", face::INFO.knobs[4].default as usize, CIRCUITS),
        on: bool = button("On", true),
    }
}

struct FuzzDa66;

impl Effect for FuzzDa66 {
    const NAME: &'static str = "Fuzz-Da66";
    const CLAP_ID: &'static str = "dev.dpvy.fuzzda66";
    const DESCRIPTION: &'static str = "Fuzz pedal and treble booster, based on the Dallas Arbiter Fuzz Face and the Dallas Rangemaster";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &face::INFO;
    const TAIL_S: f32 = face::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Fuzz-Da66",
            tagline: "Fuzz",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x5b, 0x74, 0x80), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(168.0, 88.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(280.0, 88.0, c(Ix::fuzz, "FUZZ", Kind::Knob))
                    .place(392.0, 88.0, c(Ix::guitar, "GUITAR", Kind::Knob))
                    .place(370.0, 194.0, c(Ix::pickup, "", Kind::Switch(PICKUP)))
                    .place(168.0, 386.0, c(Ix::circuit, "CIRCUIT", Kind::Rotary(CIRCUITS)))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.volume, c.fuzz, c.guitar, c.pickup as f32, c.circuit as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FuzzDa66);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FuzzDa66>::check_panel();
}
