//! Chorus-R82: a stereo chorus for any track, based on the one built into the Juno-60. The same sweeps as in Poly-R82, with a
//! knob for the mix, which the original doesn't have.

use synth_dsp::{chorus::Chorus, fx::{Info, sweeps}};
use synth_panel::{Color32, Control, Kind, OUTBOARD, Panel, Section};
use synth_plugin::{settings::*, outboard::Effect};

synth_plugin::settings! {
    struct Controls {
        chorus: usize = pick("Chorus", 1, &["Off", "I", "II", "I+II"]),
        blend: f32 = percent("Mix", sweeps::INFO.knobs[1].default),
    }
}


struct ChorusR82;

impl Effect for ChorusR82 {
    const NAME: &'static str = "Chorus-R82";
    const CLAP_ID: &'static str = "dev.dpvy.chorus82";
    const DESCRIPTION: &'static str = "Stereo chorus based on the one in the Roland Juno-60";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &sweeps::INFO;
    const TAIL_S: f32 = Chorus::TAIL_S;
    type Params = SynthParams;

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
                Section::new("MIX", pale, vec![]).at(247.0, 46.0, 137.0, 150.0).place(315.5, 123.0, c(Ix::blend, Kind::Knob)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs[0] = c.chorus.saturating_sub(1) as f32;
        knobs[1] = c.blend;
        c.chorus > 0
    }
}

synth_plugin::export_effect!(ChorusR82);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<ChorusR82>::check_panel();
}
