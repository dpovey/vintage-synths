//! Desk-E71, a studio's worth of modules patched with pins on two matrices, one for signals and one for control voltages, based on the
//! EMS Synthi 100: the glue between host, panel and engine. notes/deske71.md has the design.

mod circuits;
mod face;
mod keys;
mod places;
mod sequencer;
mod settings;
mod voice;
mod wires;

#[cfg(feature = "plugin")]
use nih_plug::prelude::*;
use places::JACKS;
use settings::{IDS, Settings, at};
use synth_panel::Panel;
use synth_plugin::{Instrument, Jack, Sequencer};
use voice::{Desk, Patch};

struct DeskE71;

impl Instrument for DeskE71 {
    const NAME: &'static str = "Desk-E71";
    const CLAP_ID: &'static str = "dev.dpvy.desk71";
    const DESCRIPTION: &'static str = "Studio synth with two matrices, based on the EMS Synthi 100";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        at(settings::OUT, 0, 3), at(settings::OUT, 1, 3), at(settings::OUT, 2, 3), at(settings::OUT, 3, 3), at(settings::OUT, 4, 3),
        at(settings::OUT, 5, 3), at(settings::OUT, 6, 3), at(settings::OUT, 7, 3), at(settings::REVERB, 0, 1),
    ];
    const RUN: Option<usize> = Some(settings::RUN);
    const KNOBS: &'static [usize] = &[
        at(settings::OSC, 0, 0), at(settings::OSC, 1, 0), at(settings::OSC7, 0, 0), at(settings::LOW, 0, 0), at(settings::LOW, 0, 1),
        at(settings::ENV, 0, 2), at(settings::ENV, 0, 4), at(settings::REVERB, 0, 0),
    ];
    const PRESSED: &'static [usize] = &[settings::RECORD];
    const JACKS: &'static [Jack] = JACKS;
    const MATRIX: bool = true;
    const SEQUENCER: Sequencer = Sequencer::Tape;
    const PLUGGED: &'static str = voice::PLUGGED;
    type Params = Settings;
    type Engine = Desk;
    fn panel() -> Panel { face::panel() }
    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch { Patch::from(read) }
}

synth_plugin::export!(DeskE71);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DeskE71>::check_panel_and_presets();
    }
}
