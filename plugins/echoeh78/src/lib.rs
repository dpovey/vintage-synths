//! Echo-Eh78: an echo from two delay chips, with a chorus and vibrato, based on the Electro-Harmonix Deluxe Memory Man of 1978.
//! The sound is `synth_dsp::chip_echo`; see `notes/echo-eh78.md`.

use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use synth_dsp::chip_echo::{ChipEcho, Settings, TIMES, in_time};
use synth_dsp::fx::echo;
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, STOMP, Section};
use synth_plugin::{controls::signed, outboard::Unit, settings::*};
use synth_surface::Shared;

/// What SYNC has: the knob alone, or a note of the song.
static NOTES: LazyLock<Vec<&str>> = LazyLock::new(|| std::iter::once("Free").chain(echo::NOTES.iter().map(|n| n.0)).collect());

/// The number at the start of a text.
fn number(s: &str) -> Option<f32> {
    s.trim_matches(|c: char| !c.is_ascii_digit() && !"+-.".contains(c)).trim_start_matches('+').parse().ok()
}
fn level(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -13.0, max: 20.0 })
        .with_value_to_string(Arc::new(|v| format!("{} dB", signed(v, 1)))).with_string_to_value(Arc::new(number))
        .into()
}
/// Milliseconds, to a tenth: a song may ask for that.
fn millis(name: &str) -> Setting<f32> {
    let [min, max] = TIMES.map(|t| t as f32 * 1e3);
    FloatParam::new(name, 350.0, FloatRange::Linear { min, max })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} ms"))).with_string_to_value(Arc::new(number))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        level: f32 = level("Level"),
        blend: f32 = percent("Blend", 0.5),
        feedback: f32 = percent("Feedback", 0.6),
        delay: f32 = millis("Delay"),
        sync: usize = pick("Sync", 0, &NOTES),
        depth: f32 = percent("Depth", 0.0),
        vibrato: bool = either("Chorus / Vibrato", false, &["Chorus", "Vibrato"]),
        split: bool = either("Outputs", false, &["Mix", "Dry / Mix"]),
        on: bool = button("On", true),
    }
}

fn settings(c: &Controls, tempo: f64) -> Settings {
    let time = match c.sync.checked_sub(1).and_then(|n| echo::NOTES.get(n)) {
        Some((_, beats)) if tempo > 0.0 => in_time(beats * 60.0 / tempo),
        _ => c.delay as f64 / 1e3,
    };
    Settings { level: 10f32.powf(c.level / 20.0), blend: c.blend, feedback: c.feedback, time, depth: c.depth, vibrato: c.vibrato, on: c.on, split: c.split }
}

struct EchoEh78;

impl Unit for EchoEh78 {
    const NAME: &'static str = "Echo-Eh78";
    const CLAP_ID: &'static str = "dev.dpvy.echoeh78";
    const DESCRIPTION: &'static str = "Echo from two delay chips with a chorus and vibrato, by milliseconds or in time with the song, based on the Electro-Harmonix Deluxe Memory Man";
    const IDS: &'static [&'static str] = IDS;
    const KEEPS: bool = true;
    type Params = SynthParams;
    type Sound = ChipEcho;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Echo-Eh78",
            tagline: "Echo with chorus and vibrato",
            size: (960, 500),
            style: STOMP,
            rows: vec![vec![
                Section::new("OVERLOAD", Color32::from_rgb(0x3a, 0x4c, 0x6e), vec![]).at(80.0, 22.0, 800.0, 452.0)
                    .place(160.0, 88.0, c(Ix::level, "LEVEL", Kind::Knob))
                    .place(288.0, 88.0, c(Ix::blend, "BLEND", Kind::Knob))
                    .place(416.0, 88.0, c(Ix::feedback, "FEEDBACK", Kind::Knob))
                    .place(544.0, 88.0, c(Ix::delay, "DELAY", Kind::Knob))
                    .place(672.0, 88.0, c(Ix::sync, "SYNC", Kind::Knob))
                    .place(800.0, 88.0, c(Ix::depth, "DEPTH", Kind::Knob))
                    .place(736.0, 196.0, c(Ix::vibrato, "", Kind::Switch(&["CHORUS", "VIBRATO"])))
                    .place(416.0, 196.0, c(Ix::split, "", Kind::Switch(&["OUTPUTS: MIX", "DRY / MIX"])))
                    .place(480.0, 402.0, c(Ix::on, "ON", Kind::Button))
                    .light(160.0, 184.0),
            ]],
        }
    }

    fn make(sample_rate: f32) -> ChipEcho {
        ChipEcho::new(sample_rate)
    }
    fn clear(s: &mut ChipEcho) {
        s.clear();
    }

    fn run(s: &mut ChipEcho, read: &dyn Fn(usize) -> f32, song: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        s.process(&settings(&c, song.tempo), left, right);
        let [lamp, _] = s.reading();
        // as fine as can be seen, so that the panel is drawn again only when it has to be
        shared.show_readings([(lamp * 12.0).round() / 12.0, 0.0, 0.0, 0.0]);
    }

    fn tail_s(s: &ChipEcho) -> Option<f32> {
        s.tail_s()
    }
}

synth_plugin::export_effect!(EchoEh78);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_shows_every_parameter() {
        synth_plugin::outboard::Outboard::<EchoEh78>::check_panel();
    }
    #[test]
    fn a_note_sets_the_delay() {
        let with = |sync: usize, tempo| {
            let c = Controls::read(&mut |i| if i == Ix::sync as usize { sync as f32 } else if i == Ix::delay as usize { 317.0 } else { 0.0 });
            (settings(&c, tempo).time * 1e5).round() / 1e5
        };
        let note = |name: &str| NOTES.iter().position(|n| *n == name).unwrap();
        // at 120 bpm an eighth is 250 ms; a half is too long and is halved, a 32nd doubled at 240
        assert_eq!([with(note("1/8"), 120.0), with(note("1/2"), 120.0), with(note("1/32"), 240.0)], [0.25, 0.5, 0.0625]);
        assert_eq!([with(0, 120.0), with(note("1/8"), 0.0)], [0.317; 2]);
    }
}
