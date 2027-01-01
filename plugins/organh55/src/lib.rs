//! Organ-H55, a tonewheel organ based on the Hammond B-3 and C-3 with a rotating loudspeaker: parameters and the panel's layout.

mod circuits;
mod voice;
mod wheels;
mod wiring;

use synth_dsp::unit::Cents;
use synth_panel::{Color32, Control, Kind, Panel, Section, WALNUT};
use synth_plugin::{Instrument, settings::*};
use voice::Organ;

/// How far a drawbar is out.
const PLACES: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7", "8"];
const KINDS: &[&str] = &["V-1", "V-2", "V-3", "C-1", "C-2", "C-3"];
const ROTOR: &[&str] = &["Stop", "Slow", "Fast"];

synth_plugin::settings! {
    pub struct Patch {
        pedal16: usize = pick("Pedal 16'", 8, PLACES),
        pedal8: usize = pick("Pedal 8'", 5, PLACES),
        feet16: usize = pick("16'", 8, PLACES),
        feet513: usize = pick("5 1/3'", 8, PLACES),
        feet8: usize = pick("8'", 8, PLACES),
        feet4: usize = pick("4'", 0, PLACES),
        feet223: usize = pick("2 2/3'", 0, PLACES),
        feet2: usize = pick("2'", 0, PLACES),
        feet135: usize = pick("1 3/5'", 0, PLACES),
        feet113: usize = pick("1 1/3'", 0, PLACES),
        feet1: usize = pick("1'", 0, PLACES),
        percussion: bool = button("Percussion", false),
        soft: bool = either("Percussion Volume", false, &["Normal", "Soft"]),
        fast: bool = either("Percussion Decay", true, &["Slow", "Fast"]),
        third: bool = either("Percussion Harmonic", true, &["Second", "Third"]),
        shake: bool = button("Vibrato Manual", false),
        shake_pedals: bool = button("Vibrato Pedals", false),
        kind: usize = pick("Vibrato", 5, KINDS),
        quiet: bool = either("Volume", false, &["Normal", "Soft"]),
        volume: f32 = amount("Expression Pedal", 0.75),
        /// Inside the original.
        tone: f32 = amount("Tone Control", 0.82),
        tune: Cents = cents("Tuning", 100.0),
        cabinet: bool = button("Cabinet", true),
        rotor: usize = pick("Rotor", 1, ROTOR),
        drive: f32 = amount("Cabinet Volume", 0.5),
        distance: f32 = amount("Mic Distance", 0.5),
        width: f32 = amount("Mic Width", 0.5),
        level: f32 = amount("Level", 0.7),
    }
}

struct OrganH55;

impl Instrument for OrganH55 {
    const NAME: &'static str = "Organ-H55";
    const CLAP_ID: &'static str = "dev.dpvy.organh55";
    const DESCRIPTION: &'static str = "Tonewheel organ based on the Hammond B-3, with a rotating loudspeaker";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::feet16 as usize, Ix::feet513 as usize, Ix::feet8 as usize, Ix::feet4 as usize, Ix::feet223 as usize, Ix::feet2 as usize, Ix::feet135 as usize, Ix::feet113 as usize, Ix::feet1 as usize,
    ];
    const KNOBS: &'static [usize] = &[Ix::volume as usize, Ix::drive as usize, Ix::distance as usize, Ix::width as usize, Ix::tone as usize, Ix::tune as usize, Ix::level as usize];
    type Params = SynthParams;
    type Engine = Organ;

    fn panel() -> Panel {
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let ink = Color32::from_rgb(0xf0, 0xee, 0xe6);
        const fn bar(r: u8, g: u8, b: u8) -> Kind { Kind::Paddle(Color32::from_rgb(r, g, b), false) }
        const BROWN: Kind = bar(0x6a, 0x3c, 0x22);
        const WHITE: Kind = bar(0xec, 0xea, 0xe0);
        const BLACK: Kind = bar(0x34, 0x34, 0x38);
        const Y: f32 = 216.0;
        let tablet = |ix, label| c(ix, label, Kind::Cap(ink));
        let knob = |ix, label| c(ix, label, Kind::Tuning);
        let mut s = Section::new("", ink, vec![]).at(40.0, 126.0, 1280.0, 168.0);
        for (i, (ix, label, kind)) in [(Ix::pedal16, "16'", BROWN), (Ix::pedal8, "8'", BROWN)].into_iter().enumerate() { s = s.place(68.0 + 35.0 * i as f32, Y, c(ix, label, kind)) }
        for (i, (ix, label, kind)) in [
            (Ix::feet16, "16'", BROWN), (Ix::feet513, "5 1/3'", BROWN), (Ix::feet8, "8'", WHITE), (Ix::feet4, "4'", WHITE), (Ix::feet223, "2 2/3'", BLACK), (Ix::feet2, "2'", WHITE),
            (Ix::feet135, "1 3/5'", BLACK), (Ix::feet113, "1 1/3'", BLACK), (Ix::feet1, "1'", WHITE),
        ].into_iter().enumerate() { s = s.place(152.0 + 35.0 * i as f32, Y, c(ix, label, kind)) }
        for (i, (ix, label)) in [(Ix::percussion, "Percussion"), (Ix::soft, "Volume"), (Ix::fast, "Decay"), (Ix::third, "Harmonic")].into_iter().enumerate() {
            s = s.place(490.0 + 52.0 * i as f32, Y, tablet(ix, label));
        }
        s = s.place(732.0, Y + 4.0, c(Ix::kind, "Vibrato", Kind::Rotary(KINDS)))
            .place(802.0, Y, tablet(Ix::shake, "Manual")).place(854.0, Y, tablet(Ix::shake_pedals, "Pedals"))
            .place(926.0, Y, tablet(Ix::quiet, "Volume"))
            .place(1000.0, Y, tablet(Ix::cabinet, "Cabinet")).place(1066.0, Y + 4.0, c(Ix::rotor, "Rotor", Kind::Rotary(ROTOR)));
        for (i, (ix, label)) in [(Ix::drive, "Cab. volume"), (Ix::distance, "Mic distance"), (Ix::width, "Mic width")].into_iter().enumerate() { s = s.place(1134.0 + 64.0 * i as f32, 160.0, knob(ix, label)) }
        for (i, (ix, label)) in [(Ix::volume, "Expression"), (Ix::tone, "Tone"), (Ix::tune, "Tuning"), (Ix::level, "Level")].into_iter().enumerate() { s = s.place(1126.0 + 54.0 * i as f32, 238.0, knob(ix, label)) }
        let s = s.rule(127.0, 140.0, 127.0, 284.0).rule(460.0, 140.0, 460.0, 284.0).rule(680.0, 140.0, 680.0, 284.0).rule(890.0, 140.0, 890.0, 284.0).rule(963.0, 140.0, 963.0, 284.0)
            .print(85.0, 285.0, "Pedals").print(292.0, 285.0, "Manual");
        Panel { name: "Organ-H55", tagline: "Tonewheel organ", size: (1360, 520), style: WALNUT, rows: vec![vec![s]] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch { Patch::read(read) }
}

synth_plugin::export!(OrganH55);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<OrganH55>::check_panel_and_presets();
    }
}
