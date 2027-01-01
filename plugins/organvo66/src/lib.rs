//! Organ-Vo66, a transistor organ based on the Vox Continental V301H: parameters and the panel's layout.

mod circuits;
mod voice;

use nih_plug::prelude::*;
use synth_dsp::unit::Cents;
use synth_panel::{Color32, Control, DRAWBARS, Kind, Panel, Section};
use synth_plugin::{Instrument, settings::*};
use voice::Organ;

/// How far a drawbar is out.
const PLACES: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7", "8"];

synth_plugin::settings! {
    pub struct Patch {
        feet16: usize = pick("16'", 8, PLACES),
        feet8: usize = pick("8'", 8, PLACES),
        feet4: usize = pick("4'", 0, PLACES),
        mixture: usize = pick("Mixture IV", 0, PLACES),
        flutes: usize = pick("Flutes", 8, PLACES),
        reeds: usize = pick("Reeds", 4, PLACES),
        vibrato: bool = button("Vibrato", false),
        volume: f32 = amount("Swell", 0.8),
        /// The three that the original has inside.
        speed: f32 = amount("Vibrato Speed", 0.37),
        gain: f32 = amount("Preamp Gain", 0.2),
        tune: Cents = cents("Tuning", 100.0),
    }
}

struct OrganVo66;

impl Instrument for OrganVo66 {
    const NAME: &'static str = "Organ-Vo66";
    const CLAP_ID: &'static str = "dev.dpvy.organvo66";
    const DESCRIPTION: &'static str = "Transistor organ based on the Vox Continental";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::feet16 as usize, Ix::feet8 as usize, Ix::feet4 as usize, Ix::mixture as usize, Ix::flutes as usize, Ix::reeds as usize, Ix::vibrato as usize, Ix::gain as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[Ix::speed as usize, Ix::tune as usize];
    type Params = SynthParams;
    type Engine = Organ;

    fn panel() -> Panel {
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let ink = Color32::from_rgb(0xf0, 0xee, 0xe6);
        const fn bar(r: u8, g: u8, b: u8) -> Kind { Kind::Paddle(Color32::from_rgb(r, g, b), false) }
        const BLACK: Kind = bar(0x34, 0x34, 0x38);
        const Y: f32 = 194.0;
        const KNOB: f32 = 184.0;
        Panel {
            name: "Organ-Vo66",
            tagline: "Transistor organ",
            size: (1360, 476),
            style: DRAWBARS,
            rows: vec![vec![
                Section::new("", ink, vec![]).at(40.0, 126.0, 1280.0, 124.0)
                    .place(92.0, Y, c(Ix::feet16, "16'", BLACK)).place(144.0, Y, c(Ix::feet8, "8'", BLACK))
                    .place(196.0, Y, c(Ix::feet4, "4'", BLACK)).place(248.0, Y, c(Ix::mixture, "IV", BLACK))
                    .place(340.0, Y, c(Ix::flutes, "Flutes", bar(0xec, 0xea, 0xe0))).place(392.0, Y, c(Ix::reeds, "Reeds", bar(0xc4, 0x22, 0x18)))
                    .place(500.0, Y, c(Ix::vibrato, "Vibrato", Kind::Cap(ink)))
                    .place(760.0, KNOB, c(Ix::volume, "Swell pedal", Kind::Tuning))
                    .place(1010.0, KNOB, c(Ix::speed, "Vibrato speed", Kind::Tuning)).place(1110.0, KNOB, c(Ix::gain, "Preamp gain", Kind::Tuning))
                    .place(1210.0, KNOB, c(Ix::tune, "Tuning", Kind::Tuning))
                    .rule(296.0, 140.0, 296.0, 238.0).rule(446.0, 140.0, 446.0, 238.0)
                    .print(1110.0, 142.0, "Inside the original"),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        Patch::read(read)
    }
}

synth_plugin::export!(OrganVo66);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<OrganVo66>::check_panel_and_presets();
    }
}
