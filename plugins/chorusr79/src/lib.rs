//! Chorus-R79: a studio chorus with four buttons, based on the Roland Dimension D. The sound is `synth_dsp::fx::crossed`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, crossed};
use synth_panel::{Color32, Control, Kind, OUTBOARD, Panel, Section};
use synth_plugin::{settings::*, outboard::Effect};

synth_plugin::settings! {
    struct Controls {
        // one bit for each button, as the panel's buttons count them
        mode: usize = pick("Mode", 1, &["Off", "1", "2", "1+2", "3", "1+3", "2+3", "1+2+3", "4", "1+4", "2+4", "1+2+4", "3+4", "1+3+4", "2+3+4", "1+2+3+4"]),
        input: usize = pick("Input", 0, &["Stereo", "Mono"]),
    }
}

struct ChorusR79;

impl Effect for ChorusR79 {
    const NAME: &'static str = "Chorus-R79";
    const CLAP_ID: &'static str = "dev.dpvy.chorusr79";
    const DESCRIPTION: &'static str = "Chorus that widens and stays in place, based on the Roland Dimension D";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &crossed::INFO;
    const TAIL_S: f32 = crossed::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let (red, pale) = (Color32::from_rgb(0xb4, 0x12, 0x20), Color32::from_rgb(0xc6, 0xc1, 0xa8));
        let c = |i: Ix, kind| Control { index: i as usize, label: "", kind };
        Panel {
            name: "Chorus-R79",
            tagline: "Studio chorus",
            size: (460, 208),
            style: OUTBOARD,
            rows: vec![vec![
                Section::new("MODE", red, vec![]).at(16.0, 46.0, 282.0, 150.0).place(157.0, 148.0, c(Ix::mode, Kind::Latch(&["OFF", "1", "2", "3", "4"]))),
                Section::new("INPUT", pale, vec![]).at(299.0, 46.0, 145.0, 150.0).place(371.5, 148.0, c(Ix::input, Kind::Set(&["STEREO", "MONO"]))),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.mode as f32, c.input as f32]);
        c.mode > 0
    }
}

synth_plugin::export_effect!(ChorusR79);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<ChorusR79>::check_panel();
}
