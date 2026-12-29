//! Chorus-R82: a stereo chorus for any track, based on the one built into the Juno-60. The same sweeps as in Poly-R82, with a
//! knob for the mix, which the original doesn't have.

use nih_plug::prelude::*;
use synth_dsp::{chorus::Chorus, fx::{Info, sweeps}};
use synth_panel::{Color32, Control, Kind, OUTBOARD, Panel, Section};
use synth_plugin::{controls::*, outboard::Effect};

synth_plugin::params!(chorus, mix);

#[derive(Params)]
pub struct ChorusParams {
    #[id = "chorus"] chorus: IntParam,
    #[id = "mix"] mix: FloatParam,
}

impl Default for ChorusParams {
    fn default() -> Self {
        Self {
            chorus: choice("Chorus", 1, &["Off", "I", "II", "I+II"]),
            mix: percent("Mix", sweeps::INFO.knobs[1].default),
        }
    }
}

pub struct ChorusR82;

impl Effect for ChorusR82 {
    const NAME: &'static str = "Chorus-R82";
    const CLAP_ID: &'static str = "dev.dpvy.chorus82";
    const DESCRIPTION: &'static str = "Stereo chorus based on the one in the Roland Juno-60";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &sweeps::INFO;
    const TAIL_S: f32 = Chorus::TAIL_S;
    type Params = ChorusParams;

    fn panel() -> Panel {
        let (red, pale) = (Color32::from_rgb(0xb4, 0x12, 0x20), Color32::from_rgb(0xc6, 0xc1, 0xa8));
        let c = |i: Ix, kind| Control { index: i as usize, label: "", kind };
        Panel {
            name: "Chorus-R82",
            tagline: "Stereo chorus",
            size: (400, 208),
            style: OUTBOARD,
            rows: vec![vec![
                Section::new("CHORUS", red, vec![]).at(16.0, 46.0, 230.0, 150.0).place(131.0, 148.0, c(Ix::chorus, Kind::Set(&["OFF", "I", "II"]))),
                Section::new("MIX", pale, vec![]).at(247.0, 46.0, 137.0, 150.0).place(315.5, 123.0, c(Ix::mix, Kind::Knob)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let chorus = read(Ix::chorus as usize).round();
        knobs[0] = (chorus - 1.0).max(0.0);
        knobs[1] = read(Ix::mix as usize);
        chorus > 0.0
    }
}

synth_plugin::export_effect!(ChorusR82);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<ChorusR82>::check_panel();
}
