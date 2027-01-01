//! Fuzz-If75: a fuzz pedal of a germanium and a silicon transistor, based on the Interfax Harmonic Percolator. The sound is `synth_dsp::fx::percolator`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, percolator};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Effect, settings::*};

const VALUES: &[&str] = &["MEASURED", "USUAL"];
const PICKUP: &[&str] = &["LINE", "PICKUP"];

synth_plugin::settings! {
    struct Controls {
        harmonics: f32 = percent("Harmonics", percolator::INFO.knobs[0].default),
        balance: f32 = percent("Balance", percolator::INFO.knobs[1].default),
        diodes: bool = button("Diodes", true),
        pickup: usize = pick("Pickup", percolator::INFO.knobs[3].default as usize, PICKUP),
        values: usize = pick("Values", percolator::INFO.knobs[4].default as usize, VALUES),
        on: bool = button("On", true),
    }
}

struct FuzzIf75;

impl Effect for FuzzIf75 {
    const NAME: &'static str = "Fuzz-If75";
    const CLAP_ID: &'static str = "dev.dpvy.fuzzif75";
    const DESCRIPTION: &'static str = "Fuzz pedal, based on the Interfax Harmonic Percolator";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &percolator::INFO;
    const TAIL_S: f32 = percolator::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Fuzz-If75",
            tagline: "Two-transistor fuzz",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x8a, 0x5a, 0x3a), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(190.0, 88.0, c(Ix::harmonics, "HARMONICS", Kind::Knob))
                    .place(370.0, 88.0, c(Ix::balance, "BALANCE", Kind::Knob))
                    .place(206.0, 194.0, c(Ix::values, "", Kind::Switch(VALUES)))
                    .place(370.0, 194.0, c(Ix::pickup, "", Kind::Switch(PICKUP)))
                    .place(190.0, 402.0, c(Ix::diodes, "DIODES", Kind::Button))
                    .place(370.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.harmonics, c.balance, c.diodes as u8 as f32, c.pickup as f32, c.values as f32]);
        c.on
    }
}

synth_plugin::export_effect!(FuzzIf75);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FuzzIf75>::check_panel();
}
