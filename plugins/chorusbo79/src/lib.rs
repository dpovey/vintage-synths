//! Chorus-Bo79: a chorus with two knobs, based on the Boss CE-2 of 1979. The sound is `synth_dsp::pedal_chorus`; see `notes/chorus-bo79.md`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::pedal_chorus::{PedalChorus, Settings, TAIL_S, hertz, turn};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

/// How far the knob is turned, as the original's. It says the sweeps in a second, and takes them.
fn rate(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.2} Hz", hertz(v as f64))))
        .with_string_to_value(Arc::new(|s| s.trim_matches(|c: char| !c.is_ascii_digit() && c != '.').parse().ok().map(|hz: f64| turn(hz) as f32)))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        rate: f32 = rate("Rate"),
        depth: f32 = percent("Depth", 0.5),
        on: bool = button("On", true),
    }
}

struct ChorusBo79;

impl Unit for ChorusBo79 {
    const NAME: &'static str = "Chorus-Bo79";
    const CLAP_ID: &'static str = "dev.dpvy.chorusbo79";
    const DESCRIPTION: &'static str = "Chorus with one swept delay beside the dry sound, based on the Boss CE-2";
    const IDS: &'static [&'static str] = IDS;
    const KEEPS: bool = true;
    type Params = SynthParams;
    type Sound = PedalChorus;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Chorus-Bo79",
            tagline: "Chorus",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x62, 0xa2, 0xc4), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(196.0, 88.0, c(Ix::rate, "RATE", Kind::Knob))
                    .place(364.0, 88.0, c(Ix::depth, "DEPTH", Kind::Knob))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> PedalChorus {
        PedalChorus::new(sample_rate)
    }
    fn clear(s: &mut PedalChorus) {
        s.clear();
    }

    fn run(s: &mut PedalChorus, read: &dyn Fn(usize) -> f32, _: &Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        s.process(&Settings { rate: c.rate, depth: c.depth, on: c.on }, left, right);
    }

    fn tail_s(_: &PedalChorus) -> Option<f32> {
        Some(TAIL_S)
    }
}

synth_plugin::export_effect!(ChorusBo79);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<ChorusBo79>::check_panel();
}
