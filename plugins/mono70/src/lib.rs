//! Mono-70, a mono synth plug-in based on the Minimoog Model D: parameters, a panel arranged like the original's,
//! and the glue between host, hardware and voice.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::env::Adsr;
use synth_panel::{Color32, Control, Kind, Panel, Rocker, Section, UPRIGHT};
use synth_plugin::{Instrument, Synth, controls::*};
use voice::{LO, Patch, SHORT_S, Shape, Voice};

synth_plugin::params!(
    tune, glide, mod_mix, mod_osc, range1, wave1, range2, freq2, wave2, range3, freq3, wave3, osc3_control,
    level1, on1, level2, on2, level3, on3, noise, noise_on, noise_type, mod_filter, key1, key2, cutoff, emphasis,
    contour, f_attack, f_decay, f_sustain, attack, decay, sustain, volume, output, a440, drift, glide_on, decay_on,
);

#[derive(Params)]
struct SynthParams {
    #[id = "tune"] tune: FloatParam,
    #[id = "glide"] glide: FloatParam,
    #[id = "mod_mix"] mod_mix: FloatParam,
    #[id = "mod_osc"] mod_osc: IntParam,
    #[id = "range1"] range1: IntParam,
    #[id = "wave1"] wave1: IntParam,
    #[id = "range2"] range2: IntParam,
    #[id = "freq2"] freq2: FloatParam,
    #[id = "wave2"] wave2: IntParam,
    #[id = "range3"] range3: IntParam,
    #[id = "freq3"] freq3: FloatParam,
    #[id = "wave3"] wave3: IntParam,
    #[id = "osc3_control"] osc3_control: IntParam,
    #[id = "level1"] level1: FloatParam,
    #[id = "on1"] on1: IntParam,
    #[id = "level2"] level2: FloatParam,
    #[id = "on2"] on2: IntParam,
    #[id = "level3"] level3: FloatParam,
    #[id = "on3"] on3: IntParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "noise_on"] noise_on: IntParam,
    #[id = "noise_type"] noise_type: IntParam,
    #[id = "mod_filter"] mod_filter: IntParam,
    #[id = "key1"] key1: IntParam,
    #[id = "key2"] key2: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "emphasis"] emphasis: FloatParam,
    #[id = "contour"] contour: FloatParam,
    #[id = "f_attack"] f_attack: FloatParam,
    #[id = "f_decay"] f_decay: FloatParam,
    #[id = "f_sustain"] f_sustain: FloatParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "output"] output: IntParam,
    #[id = "a440"] a440: IntParam,
    #[id = "drift"] drift: FloatParam,
    #[id = "glide_on"] glide_on: IntParam,
    #[id = "decay_on"] decay_on: IntParam,
}

const RANGES: &[&str] = &["LO", "32'", "16'", "8'", "4'", "2'"];
const OCTAVES: [f32; 6] = [LO, -2.0, -1.0, 0.0, 1.0, 2.0];
const WAVES: &[&str] = &["Triangle", "Shark tooth", "Saw", "Square", "Wide pulse", "Narrow pulse"];
const WAVES_3: &[&str] = &["Triangle", "Reverse saw", "Saw", "Square", "Wide pulse", "Narrow pulse"];
const SHAPES: [Shape; 6] = [Shape::Triangle, Shape::Shark, Shape::Saw, Shape::Square, Shape::Wide, Shape::Narrow];

/// The contours' time knobs: seconds printed at these points of the travel. The ends differ between attack and decay.
const TIMES: [(f32, f32); 6] = [(0.114, 0.010), (0.2, 0.2), (0.4, 0.6), (0.6, 1.0), (0.72, 5.0), (0.847, 10.0)];
/// About 1 ms to between the 9 and 14 s measured on an original's two attack knobs.
const ATTACK: (f32, f32) = (0.001, 12.0);
const DECAY: (f32, f32) = (0.004, 30.0);

fn time_points((first, last): (f32, f32)) -> impl Iterator<Item = ((f32, f32), (f32, f32))> {
    let at = move |i: usize| match i { 0 => (0.0, first), 7 => (1.0, last), i => TIMES[i - 1] };
    (0..7).map(move |i| (at(i), at(i + 1)))
}
fn seconds(knob: f32, ends: (f32, f32)) -> f32 {
    let (a, b) = time_points(ends).find(|(_, b)| knob <= b.0).unwrap_or(((0.0, ends.1), (1.0, ends.1)));
    a.1 * (b.1 / a.1).powf((knob - a.0) / (b.0 - a.0))
}
fn knob_at(seconds: f32, ends: (f32, f32)) -> f32 {
    let s = seconds.clamp(ends.0, ends.1);
    let Some((a, b)) = time_points(ends).find(|(_, b)| s <= b.1) else { return 1.0 };
    a.0 + (b.0 - a.0) * (s / a.1).ln() / (b.1 / a.1).ln()
}

/// A knob whose value is its travel, 0..1, and whose text is the time there. Text takes "200 ms" or "1.5 s".
fn times(name: &str, default_s: f32, ends: (f32, f32)) -> FloatParam {
    FloatParam::new(name, knob_at(default_s, ends), FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(move |v| {
            let s = seconds(v, ends);
            if s < 0.01 { format!("{:.1} ms", s * 1e3) } else if s < 1.0 { format!("{:.0} ms", s * 1e3) } else { format!("{s:.2} s") }
        }))
        .with_string_to_value(Arc::new(move |t| {
            let n = t.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').trim().parse::<f32>().ok()?;
            Some(knob_at(if t.contains("ms") { n / 1e3 } else { n }, ends))
        }))
}
/// Semitones either way, in fractions.
fn detune(name: &str, max: f32) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -max, max }).with_unit(" st").with_value_to_string(formatters::v2s_f32_rounded(2))
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            tune: detune("Tune", 2.5),
            glide: amount("Glide", 0.3),
            mod_mix: amount("Modulation Mix", 0.0),
            mod_osc: button("Oscillator Modulation", true),
            range1: choice("Osc 1 Range", 3, RANGES),
            wave1: choice("Osc 1 Waveform", 2, WAVES),
            range2: choice("Osc 2 Range", 3, RANGES),
            freq2: detune("Osc 2 Frequency", 7.0),
            wave2: choice("Osc 2 Waveform", 2, WAVES),
            range3: choice("Osc 3 Range", 0, RANGES),
            freq3: detune("Osc 3 Frequency", 7.0),
            wave3: choice("Osc 3 Waveform", 0, WAVES_3),
            osc3_control: button("Osc 3 Control", false),
            level1: amount("Osc 1 Volume", 0.7),
            on1: button("Osc 1 On", true),
            level2: amount("Osc 2 Volume", 0.7),
            on2: button("Osc 2 On", false),
            level3: amount("Osc 3 Volume", 0.7),
            on3: button("Osc 3 On", false),
            noise: amount("Noise Volume", 0.3),
            noise_on: button("Noise On", false),
            noise_type: choice("Noise Type", 0, &["White", "Pink"]),
            mod_filter: button("Filter Modulation", false),
            key1: button("Keyboard Control 1", true),
            key2: button("Keyboard Control 2", false),
            cutoff: FloatParam::new("Cutoff Frequency", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:.1}", v * 10.0 - 5.0)))
                .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| (v + 5.0) / 10.0))),
            emphasis: amount("Emphasis", 0.1),
            contour: amount("Amount of Contour", 0.4),
            f_attack: times("Filter Attack", 0.001, ATTACK),
            f_decay: times("Filter Decay", 0.6, DECAY),
            f_sustain: amount("Filter Sustain", 0.3),
            attack: times("Loudness Attack", 0.001, ATTACK),
            decay: times("Loudness Decay", 0.4, DECAY),
            sustain: amount("Loudness Sustain", 0.8),
            volume: amount("Volume", 0.8),
            output: button("Main Output", true),
            a440: button("A-440", false),
            drift: amount("Drift", 0.3),
            glide_on: button("Glide On", false),
            decay_on: button("Decay On", true),
        }
    }
}

struct Mono70;

const TEN: &[(f32, &str)] = &[
    (0.0, "0"), (0.1, ""), (0.2, "2"), (0.3, ""), (0.4, "4"), (0.5, ""), (0.6, "6"), (0.7, ""), (0.8, "8"), (0.9, ""), (1.0, "10"),
];
const FIVES: &[(f32, &str)] = &[
    (0.0, ""), (0.1, "-4"), (0.2, ""), (0.3, "-2"), (0.4, ""), (0.5, "0"), (0.6, ""), (0.7, "2"), (0.8, ""), (0.9, "4"), (1.0, ""),
];
const TUNING: &[(f32, &str)] = &[
    (0.0, ""), (0.1, "-2"), (0.2, ""), (0.3, "-1"), (0.4, ""), (0.5, "0"), (0.6, ""), (0.7, "1"), (0.8, ""), (0.9, "2"), (1.0, ""),
];
const SEVENS: &[(f32, &str)] = &[
    (0.0, "-7"), (1.0 / 14.0, ""), (2.0 / 14.0, "-5"), (3.0 / 14.0, ""), (4.0 / 14.0, "-3"), (5.0 / 14.0, ""), (6.0 / 14.0, "-1"), (0.5, ""),
    (8.0 / 14.0, "1"), (9.0 / 14.0, ""), (10.0 / 14.0, "3"), (11.0 / 14.0, ""), (12.0 / 14.0, "5"), (13.0 / 14.0, ""), (1.0, "7"),
];
const CLOCK: &[(f32, &str)] = &[
    (0.0, "MSEC"), (TIMES[0].0, "10"), (TIMES[1].0, "200"), (0.3, ""), (TIMES[2].0, "600"), (0.5, ""), (TIMES[3].0, "1"), (TIMES[4].0, "5"),
    (TIMES[5].0, "10"), (1.0, "SEC"),
];
const MIX: &[(f32, &str)] = &[
    (0.0, "OSC. 3"), (0.1, ""), (0.2, "2"), (0.3, ""), (0.4, "4"), (0.5, ""), (0.6, "6"), (0.7, ""), (0.8, "8"), (0.9, ""), (1.0, "NOISE"),
];

const ORANGE: Color32 = Color32::from_rgb(0xe2, 0x6a, 0x26);
const BLUE: Color32 = Color32::from_rgb(0x3d, 0x7f, 0xa6);
const WHITE: Color32 = Color32::from_rgb(0xd9, 0xd5, 0xc8);
const fn lying(colour: Color32) -> Rocker {
    Rocker { colour, upright: false, ends: ["", "ON"], first_is_on: false }
}
const ORANGE_SWITCH: &Rocker = &lying(ORANGE);
const BLUE_SWITCH: &Rocker = &lying(BLUE);
const WHITE_SWITCH: &Rocker = &lying(WHITE);
const STANDING: &Rocker = &Rocker { colour: ORANGE, upright: true, ends: ["", ""], first_is_on: true };
const NOISES: &Rocker = &Rocker { colour: BLUE, upright: true, ends: ["WHITE", "PINK"], first_is_on: false };

impl Instrument for Mono70 {
    const NAME: &'static str = "Mono-70";
    const CLAP_ID: &'static str = "dev.dpvy.mono70";
    const DESCRIPTION: &'static str = "Mono synth based on the Minimoog Model D";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::level1 as usize, Ix::level2 as usize, Ix::level3 as usize, Ix::noise as usize,
        Ix::f_decay as usize, Ix::f_sustain as usize, Ix::decay as usize, Ix::sustain as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::emphasis as usize, Ix::contour as usize, Ix::f_attack as usize,
        Ix::attack as usize, Ix::freq2 as usize, Ix::freq3 as usize, Ix::glide as usize,
    ];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{BigDial, Dial, Rotary};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let on = |ix: Ix, label, r| c(ix, label, Kind::Rocker(r));
        let s = |title, x0: f32, x1: f32| Section::new(title, WHITE, Vec::new()).at(x0, 40.0, x1 - x0, 372.0);
        const WAVE: Kind = Rotary(&["~tri", "~shark", "~saw", "~square", "~wide", "~narrow"]);
        const WAVE_3: Kind = Rotary(&["~tri", "~fall", "~saw", "~square", "~wide", "~narrow"]);
        // rows of the oscillators and the mixer
        const A: f32 = 132.0;
        const B: f32 = 226.0;
        const C: f32 = 320.0;
        // rows of the filter and the contours
        const F: f32 = 130.0;
        const G: f32 = 218.0;
        const H: f32 = 329.0;
        Panel {
            name: "Mono-70",
            tagline: "monophonic synthesizer",
            size: (1304, 640),
            style: UPRIGHT,
            rows: vec![vec![
                s("CONTROLLERS", 26.0, 204.0)
                    .place(108.0, 172.0, c(Ix::tune, "TUNE", Dial(TUNING)))
                    .place(77.0, 284.0, c(Ix::glide, "GLIDE", Dial(TEN)))
                    .place(158.0, 284.0, c(Ix::mod_mix, "MODULATION MIX", Dial(MIX)))
                    .place(204.0, 172.0, on(Ix::mod_osc, "OSCILLATOR\nMODULATION", ORANGE_SWITCH)),
                s("OSCILLATOR BANK", 204.0, 493.0)
                    .print(368.0, 82.0, "OSCILLATOR-1")
                    .print(368.0, B - 47.0, "OSCILLATOR-2")
                    .print(368.0, C - 47.0, "OSCILLATOR-3")
                    .place(286.0, A, c(Ix::range1, "RANGE", Rotary(RANGES)))
                    .place(450.0, A, c(Ix::wave1, "WAVEFORM", WAVE))
                    .place(286.0, B, c(Ix::range2, "", Rotary(RANGES)))
                    .place(368.0, B, c(Ix::freq2, "", BigDial(SEVENS)))
                    .place(450.0, B, c(Ix::wave2, "", WAVE))
                    .place(286.0, C, c(Ix::range3, "", Rotary(RANGES)))
                    .place(368.0, C, c(Ix::freq3, "", BigDial(SEVENS)))
                    .place(450.0, C, c(Ix::wave3, "", WAVE_3))
                    .place(224.0, C, on(Ix::osc3_control, "OSC. 3\nCONTROL", STANDING)),
                s("MIXER", 493.0, 810.0)
                    .rule(577.0, A, 598.0, A).rule(577.0, B, 598.0, B).rule(577.0, C, 598.0, C)
                    .rule(645.0, 273.0, 660.0, 273.0)
                    .place(536.0, A, c(Ix::level1, "VOLUME", Dial(TEN)))
                    .place(536.0, B, c(Ix::level2, "", Dial(TEN)))
                    .place(536.0, C, c(Ix::level3, "", Dial(TEN)))
                    .place(621.0, A, on(Ix::on1, "", BLUE_SWITCH))
                    .place(621.0, B, on(Ix::on2, "", BLUE_SWITCH))
                    .place(621.0, C, on(Ix::on3, "", BLUE_SWITCH))
                    .place(621.0, 273.0, on(Ix::noise_on, "", BLUE_SWITCH))
                    .place(701.0, 273.0, c(Ix::noise, "NOISE VOLUME", Dial(TEN)))
                    .place(762.0, 273.0, on(Ix::noise_type, "", NOISES)),
                s("MODIFIERS", 810.0, 1118.0)
                    .print(983.0, 61.0, "FILTER")
                    .rule(810.0, 256.0, 1118.0, 256.0)
                    .print(983.0, 267.0, "LOUDNESS CONTOUR")
                    .place(810.0, 119.0, on(Ix::mod_filter, "FILTER\nMODULATION", ORANGE_SWITCH))
                    .place(810.0, 180.0, on(Ix::key1, "KEYBOARD\nCONTROL 1", ORANGE_SWITCH))
                    .place(810.0, 231.0, on(Ix::key2, "CONTROL 2", ORANGE_SWITCH))
                    .place(893.0, F, c(Ix::cutoff, "CUTOFF\nFREQUENCY", Dial(FIVES)))
                    .place(983.0, F, c(Ix::emphasis, "EMPHASIS", Dial(TEN)))
                    .place(1073.0, F, c(Ix::contour, "AMOUNT\nOF CONTOUR", Dial(TEN)))
                    .place(893.0, G, c(Ix::f_attack, "ATTACK TIME", Dial(CLOCK)))
                    .place(983.0, G, c(Ix::f_decay, "DECAY TIME", Dial(CLOCK)))
                    .place(1073.0, G, c(Ix::f_sustain, "SUSTAIN LEVEL", Dial(TEN)))
                    .place(893.0, H, c(Ix::attack, "ATTACK TIME", Dial(CLOCK)))
                    .place(983.0, H, c(Ix::decay, "DECAY TIME", Dial(CLOCK)))
                    .place(1073.0, H, c(Ix::sustain, "SUSTAIN LEVEL", Dial(TEN))),
                s("OUTPUT", 1118.0, 1278.0)
                    .place(1161.0, A, c(Ix::volume, "VOLUME", Dial(TEN)))
                    .place(1236.0, A, on(Ix::output, "MAIN OUTPUT", BLUE_SWITCH))
                    .place(1161.0, 226.0, on(Ix::a440, "A-440", BLUE_SWITCH))
                    .place(1161.0, C, c(Ix::drift, "DRIFT", Dial(TEN))),
                s("", 26.0, 188.0)
                    .place(71.0, 462.0, on(Ix::glide_on, "GLIDE", WHITE_SWITCH))
                    .place(143.0, 462.0, on(Ix::decay_on, "DECAY", WHITE_SWITCH)),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! on { ($i:ident) => { v(Ix::$i) > 0.5 }; }
        macro_rules! pick { ($from:ident, $i:ident) => { $from[(v(Ix::$i) as usize).min(5)] }; }
        macro_rules! level { ($i:ident, $on:ident) => { if on!($on) { v(Ix::$i) } else { 0.0 } }; }
        let wave3 = match v(Ix::wave3) as usize { 1 => Shape::Fall, i => SHAPES[i.min(5)] };
        let decay_on = on!(decay_on);
        let mut env = |a: Ix, d: Ix, s: Ix| {
            let decay_s = seconds(v(d), DECAY);
            Adsr { attack_s: seconds(v(a), ATTACK), decay_s, sustain: v(s), release_s: if decay_on { decay_s } else { SHORT_S } }
        };
        let filter_env = env(Ix::f_attack, Ix::f_decay, Ix::f_sustain);
        let amp_env = env(Ix::attack, Ix::decay, Ix::sustain);
        let glide = v(Ix::glide);
        Patch {
            tune: v(Ix::tune),
            // a second at the top, as specified for an octave
            glide_s: if on!(glide_on) { glide * glide * glide } else { 0.0 },
            mod_mix: v(Ix::mod_mix),
            mod_osc: on!(mod_osc),
            mod_filter: on!(mod_filter),
            octave: [pick!(OCTAVES, range1), pick!(OCTAVES, range2), pick!(OCTAVES, range3)],
            shape: [pick!(SHAPES, wave1), pick!(SHAPES, wave2), wave3],
            freq: [v(Ix::freq2), v(Ix::freq3)],
            three_follows: on!(osc3_control),
            level: [level!(level1, on1), level!(level2, on2), level!(level3, on3)],
            noise: level!(noise, noise_on),
            pink: on!(noise_type),
            cutoff: v(Ix::cutoff),
            emphasis: v(Ix::emphasis),
            contour: v(Ix::contour),
            track: (on!(key1) as u8 as f32 + 2.0 * on!(key2) as u8 as f32) / 3.0,
            filter_env,
            amp_env,
            volume: level!(volume, output),
            a440: on!(a440),
            drift: v(Ix::drift),
        }
    }
}

nih_export_clap!(Synth<Mono70>);
clap_wrapper::export_auv2!();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        Synth::<Mono70>::check_panel_and_presets();
    }

    #[test]
    fn time_knobs_agree_with_their_print() {
        for ends in [ATTACK, DECAY] {
            assert_eq!((seconds(0.0, ends), seconds(1.0, ends)), ends);
            for (knob, s) in TIMES {
                assert!((seconds(knob, ends) / s - 1.0).abs() < 1e-3 && (knob_at(s, ends) - knob).abs() < 1e-3);
            }
            for i in 0..=100 {
                let k = i as f32 / 100.0;
                assert!((knob_at(seconds(k, ends), ends) - k).abs() < 1e-3, "{k}");
            }
        }
    }
}
