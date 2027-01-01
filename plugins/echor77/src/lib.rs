//! Echo-R77: a tape echo with several heads, a chorus and a spring reverb. Modelled on the Roland RE-301 of 1977.
//! The machine is `synth_dsp::tape_echo`; see `notes/echo-r77.md`.

use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use synth_dsp::fx::echo;
use synth_dsp::tape::Song;
use synth_dsp::tape_echo::{Mode, Settings, TIMES, TapeEcho, in_time};
use synth_panel::{Color32, Control, Kind, LOOPED, Panel, Section};
use synth_plugin::{controls::signed, outboard::Unit, settings::*};
use synth_surface::Shared;

/// What SYNC has: the knob alone, or a note of the song for the farthest head that plays.
static NOTES: LazyLock<Vec<&str>> = LazyLock::new(|| std::iter::once("Free").chain(echo::NOTES.iter().map(|n| n.0)).collect());

/// The number at the start of a text.
fn number(s: &str) -> Option<f32> {
    s.trim_matches(|c: char| !c.is_ascii_digit() && !"+-.".contains(c)).trim_start_matches('+').parse().ok()
}
fn level(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -24.0, max: 24.0 })
        .with_value_to_string(Arc::new(|v| format!("{} dB", signed(v, 1)))).with_string_to_value(Arc::new(number))
        .into()
}
/// Milliseconds to the third head, to a tenth: a song may ask for that.
fn millis(name: &str) -> Setting<f32> {
    let [min, max] = TIMES.map(|t| t as f32 * 1e3);
    FloatParam::new(name, 320.0, FloatRange::Linear { min, max })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} ms"))).with_string_to_value(Arc::new(number))
        .into()
}
/// A tone control: -5 to 5, as printed round such knobs.
fn tone(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -5.0, max: 5.0 })
        .with_value_to_string(Arc::new(|v| signed(v, 1))).with_string_to_value(Arc::new(number))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        input: f32 = level("Input"),
        direct: bool = button("Direct", true),
        chorus: bool = button("Chorus", false),
        chorus_rate: f32 = percent("Chorus Intensity", 0.5),
        echo: bool = button("Echo", true),
        mode: Mode = choice("Mode", Mode::Three, &["1", "2", "3", "4: 1+2", "5: 2+3", "6: 1+2+3"]),
        volume: f32 = percent("Echo Volume", 0.5),
        time: f32 = millis("Repeat Time"),
        sync: usize = pick("Sync", 0, &NOTES),
        intensity: f32 = percent("Intensity", 0.35),
        single: bool = button("Single Delay", false),
        again: bool = button("Sound On Sound", false),
        reverb: f32 = percent("Reverb Volume", 0.0),
        bass: f32 = tone("Bass"),
        treble: f32 = tone("Treble"),
        split: bool = either("Outputs", false, &["A+B", "A / B"]),
        wear: f32 = percent("Wear", 0.0),
    }
}

fn settings(c: &Controls, tempo: f64) -> Settings {
    let time = match c.sync.checked_sub(1).and_then(|n| echo::NOTES.get(n)) {
        Some((_, beats)) if tempo > 0.0 => in_time(beats * 60.0 / tempo, c.mode),
        _ => c.time as f64 / 1e3,
    };
    Settings {
        input: 10f32.powf(c.input / 20.0), direct: c.direct, chorus: c.chorus, chorus_rate: c.chorus_rate, echo: c.echo, mode: c.mode, volume: c.volume, time,
        intensity: c.intensity, single: c.single, sound_on_sound: c.again, reverb: c.reverb, bass: 0.5 + c.bass / 10.0, treble: 0.5 + c.treble / 10.0, split: c.split, wear: c.wear,
    }
}

struct EchoR77;

impl Unit for EchoR77 {
    const NAME: &'static str = "Echo-R77";
    const CLAP_ID: &'static str = "dev.dpvy.echor77";
    const DESCRIPTION: &'static str = "Tape echo with three heads, sound on sound, a chorus and a spring reverb, by milliseconds or in time with the song";
    const IDS: &'static [&'static str] = IDS;
    const KEEPS: bool = true;
    type Params = SynthParams;
    type Sound = TapeEcho;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        let (top, low) = (224.0, 366.0);
        let box_ = |title, colour, x: f32, w: f32| Section::new(title, colour, vec![]).at(x, 156.0, w, 258.0);
        let (grey, green) = (Color32::from_rgb(0x24, 0x28, 0x2a), Color32::from_rgb(0x1f, 0x55, 0x48));
        let input = box_("INPUT", grey, 34.0, 86.0)
            .place(77.0, top, c(Ix::input, "LEVEL", Kind::Knob)).place(77.0, low, c(Ix::direct, "DIRECT", Kind::Button));
        let chorus = box_("CHORUS", green, 128.0, 96.0)
            .place(176.0, top, c(Ix::chorus_rate, "INTENSITY", Kind::Knob)).place(176.0, low, c(Ix::chorus, "CHORUS", Kind::Button));
        let echo = box_("ECHO", green, 232.0, 452.0)
            .place(292.0, top, c(Ix::mode, "MODE", Kind::Rotary(&["1", "2", "3", "4", "5", "6"])))
            .place(412.0, top, c(Ix::volume, "VOLUME", Kind::Knob)).place(518.0, top, c(Ix::time, "REPEAT TIME", Kind::Knob)).place(624.0, top, c(Ix::intensity, "INTENSITY", Kind::Knob))
            .place(292.0, low, c(Ix::echo, "ECHO", Kind::Button)).place(412.0, low, c(Ix::again, "SOUND\nON SOUND", Kind::Button))
            .place(518.0, low, c(Ix::sync, "SYNC", Kind::Knob)).place(624.0, low, c(Ix::single, "SINGLE\nDELAY", Kind::Button));
        let reverb = box_("REVERB", green, 692.0, 86.0)
            .place(735.0, top, c(Ix::reverb, "VOLUME", Kind::Knob)).place(735.0, low, c(Ix::wear, "WEAR", Kind::Knob));
        let tone = box_("TONE", grey, 786.0, 180.0)
            .place(832.0, top, c(Ix::bass, "BASS", Kind::Knob)).place(920.0, top, c(Ix::treble, "TREBLE", Kind::Knob))
            .place(876.0, low, c(Ix::split, "OUTPUTS", Kind::Choice(&[("A+B", 0), ("A / B", 1)])));
        Panel { name: "Echo-R77", tagline: "Tape echo", size: (1000, 442), style: LOOPED, rows: vec![vec![input, chorus, echo, reverb, tone]] }
    }

    fn make(sample_rate: f32) -> TapeEcho {
        TapeEcho::new(sample_rate)
    }
    fn clear(s: &mut TapeEcho) {
        s.clear();
    }

    fn run(s: &mut TapeEcho, read: &dyn Fn(usize) -> f32, song: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        s.process(&settings(&c, song.tempo), left, right);
        let [vu, peak, third] = s.reading();
        // which heads are at work, in the order in which the tape meets them: the one for sound on sound, the one that erases, the one that records, and the three that play
        let heads = c.mode.heads().into_iter().enumerate().fold(0b110 | c.again as u8, |sum, (i, on)| sum | ((on && c.echo) as u8) << (3 + i));
        // as fine as can be seen, so that the panel is drawn again only when it has to be
        shared.show_readings([(vu * 50.0).round() / 50.0, peak, (third * 1e3).round() / 1e3, heads as f32]);
    }

    fn tail_s(s: &TapeEcho) -> Option<f32> {
        s.tail_s()
    }
}

synth_plugin::export_effect!(EchoR77);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_shows_every_parameter() {
        synth_plugin::outboard::Outboard::<EchoR77>::check_panel();
    }
    #[test]
    fn a_note_sets_the_farthest_head_that_plays() {
        let with = |mode, sync: usize, tempo| {
            let c = Controls::read(&mut |i| if i == Ix::mode as usize { mode as u8 as f32 } else if i == Ix::sync as usize { sync as f32 } else if i == Ix::time as usize { 317.0 } else { 0.0 });
            let s = settings(&c, tempo);
            (s.mode.longest(s.time) * 1e5).round() / 1e5
        };
        let note = |name: &str| NOTES.iter().position(|n| *n == name).unwrap();
        // at 120 bpm an eighth is 250 ms
        assert_eq!([with(Mode::Three, note("1/8"), 120.0), with(Mode::Two, note("1/8"), 120.0), with(Mode::One, note("1/8"), 120.0)], [0.25, 0.25, 0.125]);
        assert_eq!([with(Mode::Three, 0, 120.0), with(Mode::Three, note("1/8"), 0.0)], [0.317; 2]);
    }
}
