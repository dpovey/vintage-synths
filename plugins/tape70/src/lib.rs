//! Tape-70: a tape recorder to play. It records a phrase, then plays it backwards or at any speed, by hand or run by the song's position.
//! The machine is `synth_dsp::tape`; the echo after it is the one every synth has. See `notes/tape-machine.md`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{Slot, echo};
use synth_dsp::tape::{FASTEST, Key, Machine, Settings, Song, State};
use synth_panel::{Color32, Control, Kind, Panel, REELS, Section};
use synth_plugin::{controls::*, outboard::Unit};
use synth_surface::Shared;

synth_plugin::params!(key, reverse, looped, record_bar, bars, play_bar, speed, motor, wow, drive, input, tape, echo_time, echo_repeats, echo_mix);

#[derive(Params)]
pub struct TapeParams {
    #[id = "key"] key: IntParam,
    #[id = "reverse"] reverse: IntParam,
    #[id = "looped"] looped: IntParam,
    #[id = "record_bar"] record_bar: IntParam,
    #[id = "bars"] bars: IntParam,
    #[id = "play_bar"] play_bar: IntParam,
    /// Octaves, so that the middle is the speed it was recorded at.
    #[id = "speed"] speed: FloatParam,
    #[id = "motor"] motor: FloatParam,
    #[id = "wow"] wow: FloatParam,
    #[id = "drive"] drive: FloatParam,
    #[id = "input"] input: FloatParam,
    #[id = "tape"] tape: FloatParam,
    #[id = "echo_time"] echo_time: FloatParam,
    #[id = "echo_repeats"] echo_repeats: FloatParam,
    #[id = "echo_mix"] echo_mix: FloatParam,
}

const ECHO: &[synth_dsp::fx::Knob] = echo::INFO.knobs;

impl Default for TapeParams {
    fn default() -> Self {
        let bar = |name: &str, default, max| IntParam::new(name, default, IntRange::Linear { min: 1, max });
        let top = FASTEST.log2();
        Self {
            key: choice("Key", 0, &["Stop", "Play", "Record", "Song"]),
            reverse: button("Reverse", false),
            looped: button("Loop", false),
            record_bar: bar("Record From Bar", 1, 999),
            bars: bar("Bars", 4, 64),
            play_bar: bar("Play From Bar", 5, 999),
            speed: FloatParam::new("Speed", 0.0, FloatRange::Linear { min: -top, max: top })
                .with_value_to_string(Arc::new(|v| format!("{:.2} x", v.exp2())))
                .with_string_to_value(Arc::new(|s| s.trim_matches(|c: char| c == 'x' || c == ' ').parse::<f32>().ok().filter(|v| *v > 0.0).map(f32::log2))),
            motor: time("Motor", 0.3, 0.0, 4.0, 2.0),
            wow: percent("Wow", 0.1),
            drive: percent("Drive", 0.2),
            input: percent("Input", 1.0),
            tape: percent("Tape", 1.0),
            echo_time: time("Echo Time", ECHO[0].default, ECHO[0].min, ECHO[0].max, ECHO[0].power),
            echo_repeats: FloatParam::new("Echo Repeats", ECHO[1].default, FloatRange::Linear { min: ECHO[1].min, max: ECHO[1].max })
                .with_value_to_string(Arc::new(|v| format!("{:.0} %", v * 100.0)))
                .with_string_to_value(Arc::new(|s| s.trim_end_matches(['%', ' ']).trim().parse::<f32>().ok().map(|v| v / 100.0))),
            echo_mix: percent("Echo Mix", 0.0),
        }
    }
}

pub struct Tape70;

pub struct Sound {
    machine: Machine,
    echo: Slot,
    /// How long the echo goes on.
    echo_s: f32,
}

impl Unit for Tape70 {
    const NAME: &'static str = "Tape-70";
    const CLAP_ID: &'static str = "dev.dpvy.tape70";
    const DESCRIPTION: &'static str = "Tape recorder that plays a phrase backwards or at any speed, by hand or run by the song";
    const IDS: &'static [&'static str] = IDS;
    const KEEPS: bool = true;
    type Params = TapeParams;
    type Sound = Sound;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        let mut s = Section::new("", Color32::BLACK, vec![]).at(0.0, 336.0, 940.0, 274.0)
            .place(218.0, 420.0, c(Ix::key, "KEYS", Kind::Choice(&[("STOP", 0), ("1 RECORD", 2), ("2 PLAY", 1), ("SONG", 3)])))
            .place(456.0, 420.0, c(Ix::reverse, "REVERSE", Kind::Button))
            .place(534.0, 420.0, c(Ix::looped, "LOOP", Kind::Button))
            .place(664.0, 420.0, c(Ix::record_bar, "RECORD\nFROM BAR", Kind::Stepper))
            .place(764.0, 420.0, c(Ix::bars, "FOR\nBARS", Kind::Stepper))
            .place(886.0, 420.0, c(Ix::play_bar, "PLAY\nFROM BAR", Kind::Stepper));
        let knobs = [
            (Ix::speed, "SPEED"), (Ix::motor, "MOTOR"), (Ix::wow, "WOW"), (Ix::drive, "DRIVE"), (Ix::input, "INPUT"), (Ix::tape, "TAPE"),
            (Ix::echo_time, "ECHO TIME"), (Ix::echo_repeats, "REPEATS"), (Ix::echo_mix, "ECHO MIX"),
        ];
        for (i, (ix, label)) in knobs.into_iter().enumerate() { s = s.place(74.0 + 99.0 * i as f32, 515.0, c(ix, label, Kind::Knob)) }
        for x in [421.0, 619.0] { s = s.rule(x, 478.0, x, 556.0) }
        s = s.print(470.0, 586.0, "THE TAPE HOLDS 60 SECONDS.   A PROJECT SAVES THE SETTINGS, NOT THE TAPE:  WITH SONG, START A BOUNCE BEFORE THE BAR IT RECORDS FROM.");
        Panel { name: "Tape-70", tagline: "Tape recorder", size: (940, 610), style: REELS, rows: vec![vec![s]] }
    }

    fn make(sample_rate: f32) -> Sound {
        Sound { machine: Machine::new(sample_rate), echo: Slot::new(&echo::INFO, sample_rate), echo_s: 0.0 }
    }
    fn clear(s: &mut Sound) {
        s.machine.clear();
        s.echo.clear();
    }

    fn run(s: &mut Sound, read: &dyn Fn(usize) -> f32, song: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let v = |i: Ix| read(i as usize);
        let bar = |i: Ix| v(i).round().max(1.0) as u32;
        s.machine.process(&Settings {
            key: match v(Ix::key).round() as u32 { 1 => Key::Play, 2 => Key::Record, 3 => Key::Song, _ => Key::Stop },
            speed: v(Ix::speed).exp2(), reverse: v(Ix::reverse) > 0.5, motor_s: v(Ix::motor), looped: v(Ix::looped) > 0.5,
            wow: v(Ix::wow), drive: v(Ix::drive), input: v(Ix::input), tape: v(Ix::tape),
            record_bar: bar(Ix::record_bar), bars: bar(Ix::bars), play_bar: bar(Ix::play_bar),
        }, song, left, right);
        let knobs = [v(Ix::echo_time), v(Ix::echo_repeats), v(Ix::echo_mix)];
        s.echo.process(knobs[2] > 0.0, &knobs, left, right);
        // until the repeats are 60 dB down
        s.echo_s = if knobs[2] > 0.0 { knobs[0] * (1.0 + 0.001f32.ln() / knobs[1].max(0.01).ln()) } else { 0.0 };

        let r = s.machine.reading();
        let state = match r.state {
            State::Empty => 0, State::Stopped => 1, State::Waiting => 2, State::Recording => 3, State::Full => 4, State::Playing => 5, State::Ended => 6,
        };
        // a fortieth of a second is as often as the reels need to be drawn again
        shared.show_readings([state as f32, (r.place_s * 40.0).floor() / 40.0, r.length_s, 0.0]);
    }

    fn tail_s(s: &Sound) -> Option<f32> {
        (!s.machine.busy()).then_some(s.echo_s)
    }
}

synth_plugin::export_effect!(Tape70);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<Tape70>::check_panel();
}
