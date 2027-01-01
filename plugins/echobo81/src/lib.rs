//! Echo-Bo81: an echo from one delay chip, based on the Boss DM-2 Delay of 1981. The sound is `synth_dsp::pedal_echo`; see `notes/echo-bo81.md`.

use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use synth_dsp::pedal_echo::{PedalEcho, Settings, delay, in_time, turn};
use synth_dsp::fx::echo;
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

/// What SYNC has: the knob alone, or a note of the song.
static NOTES: LazyLock<Vec<&str>> = LazyLock::new(|| std::iter::once("Free").chain(echo::NOTES.iter().map(|n| n.0)).collect());

/// How far the knob is turned, as the original's: to the right the echoes come quicker, most so near its end. It says the milliseconds, and takes them.
fn rate(name: &str) -> Setting<f32> {
    FloatParam::new(name, turn(0.25) as f32, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.1} ms", 1e3 * delay(v as f64))))
        .with_string_to_value(Arc::new(|s| s.trim_matches(|c: char| !c.is_ascii_digit() && c != '.').parse().ok().map(|ms: f64| turn(ms / 1e3) as f32)))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        rate: f32 = rate("Repeat Rate"),
        echo: f32 = percent("Echo", 0.7),
        intensity: f32 = percent("Intensity", 0.5),
        sync: usize = pick("Sync", 0, &NOTES),
        on: bool = button("On", true),
    }
}

fn settings(c: &Controls, tempo: f64) -> Settings {
    let time = match c.sync.checked_sub(1).and_then(|n| echo::NOTES.get(n)) {
        Some((_, beats)) if tempo > 0.0 => in_time(beats * 60.0 / tempo),
        _ => delay(c.rate as f64),
    };
    Settings { time, intensity: c.intensity, echo: c.echo, on: c.on }
}

struct EchoBo81;

impl Unit for EchoBo81 {
    const NAME: &'static str = "Echo-Bo81";
    const CLAP_ID: &'static str = "dev.dpvy.echobo81";
    const DESCRIPTION: &'static str = "Short, dark echo from one delay chip, by milliseconds or in time with the song, based on the Boss DM-2 Delay";
    const IDS: &'static [&'static str] = IDS;
    const KEEPS: bool = true;
    type Params = SynthParams;
    type Sound = PedalEcho;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Echo-Bo81",
            tagline: "Delay",
            size: (560, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0xa8, 0x34, 0x58), vec![]).at(90.0, 22.0, 380.0, 452.0)
                    .place(152.0, 88.0, c(Ix::rate, "REPEAT RATE", Kind::Knob))
                    .place(238.0, 88.0, c(Ix::echo, "ECHO", Kind::Knob))
                    .place(324.0, 88.0, c(Ix::intensity, "INTENSITY", Kind::Knob))
                    .place(410.0, 88.0, c(Ix::sync, "SYNC", Kind::Knob))
                    .place(280.0, 402.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> PedalEcho {
        PedalEcho::new(sample_rate)
    }
    fn clear(s: &mut PedalEcho) {
        s.clear();
    }

    fn run(s: &mut PedalEcho, read: &dyn Fn(usize) -> f32, song: &Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        s.process(&settings(&c, song.tempo), left, right);
    }

    fn tail_s(s: &PedalEcho) -> Option<f32> {
        s.tail_s()
    }
}

synth_plugin::export_effect!(EchoBo81);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_shows_every_parameter() {
        synth_plugin::outboard::Outboard::<EchoBo81>::check_panel();
    }
    #[test]
    fn a_note_sets_the_delay() {
        let with = |sync: usize, tempo| {
            let c = Controls::read(&mut |i| if i == Ix::sync as usize { sync as f32 } else if i == Ix::rate as usize { turn(0.123) as f32 } else { 0.0 });
            (settings(&c, tempo).time * 1e4).round() / 1e4
        };
        let note = |name: &str| NOTES.iter().position(|n| *n == name).unwrap();
        // at 120 bpm an eighth is 250 ms; a half is too long and is halved until it fits, a 32nd at 240 is 31 ms
        assert_eq!([with(note("1/8"), 120.0), with(note("1/2"), 120.0), with(note("1/32"), 240.0)], [0.25, 0.25, 0.0313]);
        assert_eq!([with(0, 120.0), with(note("1/8"), 0.0)], [0.123; 2]);
    }
    /// The knob says its milliseconds and takes them; to the right is quicker.
    #[test]
    fn the_knob_goes_by_milliseconds() {
        for ms in [18.0, 50.0, 123.0, 250.0, 298.0] { assert!((1e3 * delay(turn(ms / 1e3) as f32 as f64) - ms).abs() < 0.1, "{ms}") }
        assert!(delay(1.0) < 0.019 && delay(0.0) > 0.298 && turn(1.0) == 0.0 && turn(0.0) == 1.0);
    }
}
