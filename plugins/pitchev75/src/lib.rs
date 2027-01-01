//! Pitch-Ev75: two pitch shifters, one for each side, each in a loop with a delay. Modelled on the Eventide H910 of 1975.
//! The sound is `synth_dsp::shifter`; see `notes/pitch-shifter.md`.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::shifter::{Settings, Shifter, Side};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, Section, UNITS};
use synth_plugin::{settings::*, outboard::Unit};
use synth_surface::Shared;

/// The shortest delay button, in ms. The others are twice, four and eight times as long.
const STEP_MS: f32 = 7.5;
/// How far the anti-feedback goes either way, in cents.
const WANDER: f32 = 15.0;
/// What PITCH SELECT has after MAN and A-F, in semitones.
const SEMITONES: [i32; 7] = [-12, -7, -5, 3, 4, 7, 12];
const SELECT: &[&str] = &["Manual", "Anti-Feedback", "-12 st", "-7 st", "-5 st", "+3 st", "+4 st", "+7 st", "+12 st"];

/// The number at the start of a text.
fn number(s: &str) -> Option<f32> {
    s.trim_matches(|c: char| !c.is_ascii_digit() && !"+-.".contains(c)).trim_start_matches('+').parse().ok()
}
fn level(side: &str) -> Setting<f32> {
    FloatParam::new(format!("{side} Input Level"), 0.0, FloatRange::Linear { min: -24.0, max: 12.0 })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} dB"))).with_string_to_value(Arc::new(number))
        .into()
}
fn feedback(side: &str) -> Setting<f32> {
    FloatParam::new(format!("{side} Feedback"), 0.0, FloatRange::Linear { min: 0.0, max: 1.1 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} %", v * 100.0))).with_string_to_value(Arc::new(|s| number(s).map(|v| v / 100.0)))
        .into()
}
/// A third of the way from the middle to an end is still less than half a semitone.
fn pitch(side: &str, cents: f32) -> Setting<f32> {
    synth_plugin::controls::as_cents(FloatParam::new(format!("{side} Manual Pitch"), cents, FloatRange::SymmetricalSkewed { min: -1200.0, max: 1200.0, factor: 1.0 / 3.0, center: 0.0 })).into()
}
fn wander(side: &str) -> Setting<f32> {
    FloatParam::new(format!("{side} Anti-Feedback"), 5.0, FloatRange::Skewed { min: 0.0, max: WANDER, factor: 0.5 })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} ct"))).with_string_to_value(Arc::new(number))
        .into()
}
fn delay(side: &str, steps: i32) -> Setting<usize> {
    IntParam::new(format!("{side} Added Delay"), steps, IntRange::Linear { min: 0, max: 15 })
        .with_value_to_string(Arc::new(|v| format!("{} ms", v as f32 * STEP_MS))).with_string_to_value(Arc::new(|s| number(s).map(|v| (v / STEP_MS).round() as i32)))
        .into()
}
fn fine(side: &str) -> Setting<f32> {
    FloatParam::new(format!("{side} Fine Delay"), 0.0, FloatRange::Linear { min: 0.0, max: STEP_MS })
        .with_value_to_string(Arc::new(|v| format!("{v:.1} ms"))).with_string_to_value(Arc::new(number))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        line: bool = button("Line", true),
        sound: bool = either("Sound", false, &["1975", "Clean"]),
        link: bool = button("Link", false),
        dry: f32 = percent("Dry", 0.8),
        wet: f32 = percent("Wet", 0.6),
    }
    with { sides: [Strip; 2] = both }
    for { left: "Left" in "", right: "Right" in "" }
    /// What each side has.
    struct Strip(side, Of) {
        level: f32 = level(side),
        feedback: f32 = feedback(side),
        pitch: f32 = pitch(side, if side == "Left" { -9.0 } else { 9.0 }),
        wander: f32 = wander(side),
        delay: usize = delay(side, if side == "Left" { 0 } else { 1 }),
        fine: f32 = fine(side),
        select: usize = pick(&format!("{side} Pitch Select"), 0, SELECT),
    }
}

fn both(read: &mut dyn FnMut(usize) -> f32) -> [Strip; 2] {
    [0, 1].map(|side| Strip::of(|i| read(Strip::at(side, i))))
}

fn settings(read: &dyn Fn(usize) -> f32) -> Settings {
    let c = Controls::read(&mut |i| read(i));
    let side = |s: Strip| {
        let (cents, wander) = match s.select { 0 => (s.pitch, 0.0), 1 => (0.0, s.wander), n => (100.0 * SEMITONES[(n - 2).min(SEMITONES.len() - 1)] as f32, 0.0) };
        Side { level: 10f32.powf(s.level / 20.0), feedback: s.feedback, cents, wander, delay_s: (s.delay as f32 * STEP_MS + s.fine) / 1e3 }
    };
    Settings { on: c.line, clean: c.sound, link: c.link, sides: c.sides.map(side), dry: c.dry, wet: c.wet }
}

struct PitchEv75;

struct Sound {
    shifter: Shifter,
    tail_s: Option<f32>,
}

impl Unit for PitchEv75 {
    const NAME: &'static str = "Pitch-Ev75";
    const CLAP_ID: &'static str = "dev.dpvy.pitchev75";
    const DESCRIPTION: &'static str = "Two pitch shifters, each in a loop with a delay, for sounds that shimmer, climb and sink";
    const IDS: &'static [&'static str] = IDS;
    const KEEPS: bool = true;
    type Params = SynthParams;
    type Sound = Sound;

    fn panel() -> Panel {
        let c = |index: usize, label, kind| Control { index, label, kind };
        let mut s = Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 940.0, 456.0);
        for i in 0..2 {
            let y = 180.0 * i as f32;
            let c = |of: Of, label, kind| c(Strip::at(i, of as usize), label, kind);
            s = s.place(92.0, 62.0 + y, c(Of::level, "INPUT LEVEL", Kind::Knob)).place(208.0, 62.0 + y, c(Of::feedback, "FEEDBACK", Kind::Knob))
                .place(520.0, 62.0 + y, c(Of::pitch, "MANUAL", Kind::Knob)).place(619.0, 62.0 + y, c(Of::wander, "ANTI-FEEDBACK", Kind::Knob)).place(718.0, 62.0 + y, c(Of::fine, "FINE DELAY", Kind::Knob))
                .place(160.0, 150.0 + y, c(Of::delay, "ADD'L DELAY", Kind::Set(&["0", "7.5", "15", "30", "60"])))
                .place(531.0, 150.0 + y, c(Of::select, "PITCH SELECT", Kind::Choice(&[
                    ("MAN", 0), ("A-F", 1), ("-12", 2), ("-7", 3), ("-5", 4), ("+3", 5), ("+4", 6), ("+7", 7), ("+12", 8),
                ])));
        }
        let c = |i: Ix, label, kind| c(i as usize, label, kind);
        s = s.place(350.0, 406.0, c(Ix::line, "LINE", Kind::Button)).place(480.0, 406.0, c(Ix::sound, "SOUND", Kind::Choice(&[("1975", 0), ("CLEAN", 1)])))
            .place(610.0, 406.0, c(Ix::link, "LINK", Kind::Button)).place(740.0, 408.0, c(Ix::dry, "DRY", Kind::Knob)).place(836.0, 408.0, c(Ix::wet, "WET", Kind::Knob));
        Panel { name: "Pitch-Ev75", tagline: "Pitch shifter", size: (940, 456), style: UNITS, rows: vec![vec![s]] }
    }

    fn make(sample_rate: f32) -> Sound {
        Sound { shifter: Shifter::new(sample_rate), tail_s: Some(0.0) }
    }
    fn clear(s: &mut Sound) {
        s.shifter.clear();
    }

    fn run(s: &mut Sound, read: &dyn Fn(usize) -> f32, _: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let set = settings(read);
        s.shifter.process(&set, left, right);
        s.tail_s = set.tail_s();
        let r = s.shifter.reading();
        // the display has two decimals
        shared.show_readings([r.limit[0] as u8 as f32, r.limit[1] as u8 as f32, (r.ratio[0] * 100.0).round() / 100.0, (r.ratio[1] * 100.0).round() / 100.0]);
    }

    fn tail_s(s: &Sound) -> Option<f32> {
        s.tail_s
    }

    fn check(read: &dyn Fn(usize) -> f32) {
        let s = settings(read);
        assert!(s.on && !s.clean && !s.link && s.sides[0].cents == -9.0 && s.sides[1].delay_s == 0.0075, "{s:?}");
        assert_eq!(SELECT.len(), SEMITONES.len() + 2);
    }
}

synth_plugin::export_effect!(PitchEv75);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<PitchEv75>::check_panel();
}
#[cfg(test)]
#[test]
fn texts_can_be_typed() {
    for (text, n) in [("+14.0 ct", 14.0), ("-3", -3.0), ("22.5 ms", 22.5), ("84 %", 84.0), ("0 ct", 0.0)] { assert_eq!(number(text), Some(n), "{text}") }
}

#[cfg(test)]
mod review;
