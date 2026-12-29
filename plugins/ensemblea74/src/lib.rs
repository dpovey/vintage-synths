//! Ensemble-A74: the ensemble of String-A74 for any track, based on the one in the ARP Solina, with a knob for the mix, which the
//! original doesn't have.

use nih_plug::prelude::*;
use synth_dsp::{ensemble::Ensemble, fx::{Info, ensemble}};
use synth_panel::{Color32, Control, Kind, OUTBOARD, Panel, Section};
use synth_plugin::{controls::*, outboard::Effect};

synth_plugin::params!(modulation, mix);

#[derive(Params)]
pub struct EnsembleParams {
    #[id = "modulation"] modulation: IntParam,
    #[id = "mix"] mix: FloatParam,
}

impl Default for EnsembleParams {
    fn default() -> Self {
        Self { modulation: button("Modulation", true), mix: percent("Mix", ensemble::INFO.knobs[0].default) }
    }
}

pub struct EnsembleA74;

impl Effect for EnsembleA74 {
    const NAME: &'static str = "Ensemble-A74";
    const CLAP_ID: &'static str = "dev.dpvy.ensemble74";
    const DESCRIPTION: &'static str = "Three-line ensemble based on the one in the ARP Solina";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &ensemble::INFO;
    const TAIL_S: f32 = Ensemble::TAIL_S;
    type Params = EnsembleParams;

    fn panel() -> Panel {
        let (red, pale) = (Color32::from_rgb(0xb4, 0x12, 0x20), Color32::from_rgb(0xc6, 0xc1, 0xa8));
        let c = |i: Ix, kind| Control { index: i as usize, label: "", kind };
        Panel {
            name: "Ensemble-A74",
            tagline: "String ensemble",
            size: (400, 208),
            style: OUTBOARD,
            rows: vec![vec![
                Section::new("MODULATION", red, vec![]).at(16.0, 46.0, 230.0, 150.0).place(131.0, 148.0, c(Ix::modulation, Kind::Set(&["OFF", "ON"]))),
                Section::new("MIX", pale, vec![]).at(247.0, 46.0, 137.0, 150.0).place(315.5, 123.0, c(Ix::mix, Kind::Knob)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        knobs[0] = read(Ix::mix as usize);
        read(Ix::modulation as usize) > 0.5
    }
}

synth_plugin::export_effect!(EnsembleA74);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<EnsembleA74>::check_panel();
}
