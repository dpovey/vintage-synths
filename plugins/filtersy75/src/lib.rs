//! Filter-Sy75: a filter pedal with an overdrive, based on the Systech Harmonic Energizer. The sound is `synth_dsp::fx::energizer`.

use nih_plug::prelude::*;
use synth_dsp::fx::{Info, energizer};
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Effect, settings::*};

synth_plugin::settings! {
    struct Controls {
        frequency: f32 = percent("Frequency", energizer::INFO.knobs[0].default),
        bandwidth: f32 = percent("Bandwidth", energizer::INFO.knobs[1].default),
        gain: f32 = percent("Gain", energizer::INFO.knobs[2].default),
        volume: f32 = percent("Volume", energizer::INFO.knobs[3].default),
        on: bool = button("On", true),
    }
}

struct FilterSy75;

impl Effect for FilterSy75 {
    const NAME: &'static str = "Filter-Sy75";
    const CLAP_ID: &'static str = "dev.dpvy.filtersy75";
    const DESCRIPTION: &'static str = "Filter pedal with an overdrive, based on the Systech Harmonic Energizer";
    const IDS: &'static [&'static str] = IDS;
    const INFO: &'static Info = &energizer::INFO;
    const TAIL_S: f32 = energizer::TAIL_S;
    type Params = SynthParams;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Filter-Sy75",
            tagline: "Filter with overdrive",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x3f, 0x6e, 0x8c), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(144.0, 108.0, c(Ix::frequency, "FREQUENCY", Kind::Knob))
                    .place(235.0, 108.0, c(Ix::bandwidth, "BANDWIDTH", Kind::Knob))
                    .place(325.0, 108.0, c(Ix::gain, "GAIN", Kind::Knob))
                    .place(416.0, 108.0, c(Ix::volume, "VOLUME", Kind::Knob))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn settings(read: &dyn Fn(usize) -> f32, knobs: &mut [f32]) -> bool {
        let c = Controls::read(&mut |i| read(i));
        knobs.copy_from_slice(&[c.frequency, c.bandwidth, c.gain, c.volume]);
        c.on
    }
}

synth_plugin::export_effect!(FilterSy75);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FilterSy75>::check_panel();
}
