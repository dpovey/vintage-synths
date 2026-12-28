//! Octa-80, an eight-voice synth plug-in with a two-pole and a four-pole filter in every voice, based on the Oberheim OB-Xa:
//! parameters and the panel's layout.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::env::Adsr;
use synth_panel::{Color32, Control, Kind, Panel, Section, pinstripe};
use synth_plugin::{Instrument, controls::*};
use voice::{Both, HALF, LeverShape, Patch, Play, Poly, Shape, Wave, attack_s, cutoff_hz, fall_s, glide_s, lfo_hz, width};

synth_plugin::params!(
    volume, spread, auto, hold, chord, tune, variation, porta, unison, detune, lfo_rate, lfo_wave, fm_depth, fm_osc1,
    fm_osc2, fm_filter, pwm_depth, pwm_osc1, pwm_osc2, osc1_freq, osc1_wave, pw, sync, f_env, osc2_freq, osc2_wave,
    cutoff, resonance, env_amt, osc1_on, osc2_level, noise, four_pole, track, vcf_a, vcf_d, vcf_s, vcf_r, vca_a, vca_d,
    vca_s, vca_r, steps, offset, vel_filter, vel_loud, vib_rate, vib_wave, vib_depth, vib_osc1, vib_osc2, bend_osc2,
    narrow, transpose,
    keyboard, split, shift_lower, shift_upper, balance, edit, mod_lower, mod_upper,
    u_porta, u_unison, u_detune, u_lfo_rate, u_lfo_wave, u_fm_depth, u_fm_osc1, u_fm_osc2, u_fm_filter, u_pwm_depth, u_pwm_osc1,
    u_pwm_osc2, u_osc1_freq, u_osc1_wave, u_pw, u_sync, u_f_env, u_osc2_freq, u_osc2_wave, u_cutoff, u_resonance, u_env_amt,
    u_osc1_on, u_osc2_level, u_noise, u_four_pole, u_track, u_vcf_a, u_vcf_d, u_vcf_s, u_vcf_r, u_vca_a, u_vca_d, u_vca_s,
    u_vca_r, u_vel_filter, u_vel_loud,
);

#[derive(Params)]
struct SynthParams {
    #[id = "volume"] volume: FloatParam,
    #[id = "spread"] spread: FloatParam,
    #[id = "auto"] auto: IntParam,
    #[id = "hold"] hold: IntParam,
    #[id = "chord"] chord: IntParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "variation"] variation: FloatParam,
    #[id = "porta"] porta: FloatParam,
    #[id = "unison"] unison: IntParam,
    #[id = "detune"] detune: FloatParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_wave"] lfo_wave: IntParam,
    #[id = "fm_depth"] fm_depth: FloatParam,
    #[id = "fm_osc1"] fm_osc1: IntParam,
    #[id = "fm_osc2"] fm_osc2: IntParam,
    #[id = "fm_filter"] fm_filter: IntParam,
    #[id = "pwm_depth"] pwm_depth: FloatParam,
    #[id = "pwm_osc1"] pwm_osc1: IntParam,
    #[id = "pwm_osc2"] pwm_osc2: IntParam,
    #[id = "osc1_freq"] osc1_freq: IntParam,
    #[id = "osc1_wave"] osc1_wave: IntParam,
    #[id = "pw"] pw: FloatParam,
    #[id = "sync"] sync: IntParam,
    #[id = "f_env"] f_env: IntParam,
    #[id = "osc2_freq"] osc2_freq: IntParam,
    #[id = "osc2_wave"] osc2_wave: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "osc1_on"] osc1_on: IntParam,
    #[id = "osc2_level"] osc2_level: IntParam,
    #[id = "noise"] noise: IntParam,
    #[id = "four_pole"] four_pole: IntParam,
    #[id = "track"] track: IntParam,
    #[id = "vcf_a"] vcf_a: FloatParam,
    #[id = "vcf_d"] vcf_d: FloatParam,
    #[id = "vcf_s"] vcf_s: FloatParam,
    #[id = "vcf_r"] vcf_r: FloatParam,
    #[id = "vca_a"] vca_a: FloatParam,
    #[id = "vca_d"] vca_d: FloatParam,
    #[id = "vca_s"] vca_s: FloatParam,
    #[id = "vca_r"] vca_r: FloatParam,
    #[id = "steps"] steps: IntParam,
    #[id = "offset"] offset: IntParam,
    #[id = "vel_filter"] vel_filter: IntParam,
    #[id = "vel_loud"] vel_loud: IntParam,
    #[id = "vib_rate"] vib_rate: FloatParam,
    #[id = "vib_wave"] vib_wave: IntParam,
    #[id = "vib_depth"] vib_depth: FloatParam,
    #[id = "vib_osc1"] vib_osc1: IntParam,
    #[id = "vib_osc2"] vib_osc2: IntParam,
    #[id = "bend_osc2"] bend_osc2: IntParam,
    #[id = "narrow"] narrow: IntParam,
    #[id = "transpose"] transpose: IntParam,
    #[id = "keyboard"] keyboard: IntParam,
    #[id = "split"] split: IntParam,
    #[id = "shift_lower"] shift_lower: IntParam,
    #[id = "shift_upper"] shift_upper: IntParam,
    #[id = "balance"] balance: FloatParam,
    #[id = "edit"] edit: IntParam,
    #[id = "mod_lower"] mod_lower: IntParam,
    #[id = "mod_upper"] mod_upper: IntParam,
    #[nested(id_prefix = "u", group = "Upper")] upper: HalfParams,
}

/// The settings that each half has of its own. The lower half's are among `SynthParams`, where they were when there was only one patch.
#[derive(Params)]
struct HalfParams {
    #[id = "porta"] porta: FloatParam,
    #[id = "unison"] unison: IntParam,
    #[id = "detune"] detune: FloatParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_wave"] lfo_wave: IntParam,
    #[id = "fm_depth"] fm_depth: FloatParam,
    #[id = "fm_osc1"] fm_osc1: IntParam,
    #[id = "fm_osc2"] fm_osc2: IntParam,
    #[id = "fm_filter"] fm_filter: IntParam,
    #[id = "pwm_depth"] pwm_depth: FloatParam,
    #[id = "pwm_osc1"] pwm_osc1: IntParam,
    #[id = "pwm_osc2"] pwm_osc2: IntParam,
    #[id = "osc1_freq"] osc1_freq: IntParam,
    #[id = "osc1_wave"] osc1_wave: IntParam,
    #[id = "pw"] pw: FloatParam,
    #[id = "sync"] sync: IntParam,
    #[id = "f_env"] f_env: IntParam,
    #[id = "osc2_freq"] osc2_freq: IntParam,
    #[id = "osc2_wave"] osc2_wave: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "osc1_on"] osc1_on: IntParam,
    #[id = "osc2_level"] osc2_level: IntParam,
    #[id = "noise"] noise: IntParam,
    #[id = "four_pole"] four_pole: IntParam,
    #[id = "track"] track: IntParam,
    #[id = "vcf_a"] vcf_a: FloatParam,
    #[id = "vcf_d"] vcf_d: FloatParam,
    #[id = "vcf_s"] vcf_s: FloatParam,
    #[id = "vcf_r"] vcf_r: FloatParam,
    #[id = "vca_a"] vca_a: FloatParam,
    #[id = "vca_d"] vca_d: FloatParam,
    #[id = "vca_s"] vca_s: FloatParam,
    #[id = "vca_r"] vca_r: FloatParam,
    #[id = "vel_filter"] vel_filter: IntParam,
    #[id = "vel_loud"] vel_loud: IntParam,
}

const WAVES: &[&str] = &["Saw", "Pulse"];

/// A knob that is kept as its travel, 0..1, but shown as the hertz or seconds it stands for.
fn law(name: &str, default: f32, to: fn(f32) -> f32, unit: &'static str) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(move |v| match (to(v), unit) {
            (x, "s") if x < 0.9995 => format!("{:.*} ms", (x < 0.00995) as usize, x * 1e3),
            (x, "Hz") if x >= 999.5 => format!("{:.2} kHz", x / 1e3),
            (x, u) if x < 9.995 => format!("{x:.2} {u}"),
            (x, u) => format!("{x:.0} {u}"),
        }))
        .with_string_to_value(Arc::new(move |s| {
            let s = s.trim().to_lowercase();
            let x = s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse::<f32>().ok()?;
            let x = if s.ends_with("ms") { x / 1e3 } else if s.ends_with("khz") { x * 1e3 } else { x };
            // every law rises, so halving the travel finds it
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if to(mid) < x { lo = mid } else { hi = mid }
            }
            Some(0.5 * (lo + hi))
        }))
}

fn half(of: &str) -> HalfParams {
    let name = |s: &str| format!("{of}{s}");
    HalfParams {
        porta: FloatParam::new(&name("Portamento"), 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 1e3)))
            .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok().map(|v| (v / 4e3).max(0.0).sqrt()))),
        unison: button(&name("Unison"), false),
        detune: cents(&name("Osc 2 Detune"), 30.0),
        lfo_rate: law(&name("LFO Rate"), 0.7, lfo_hz, "Hz"),
        lfo_wave: choice(&name("LFO Wave"), 0, &["Sine", "Square", "S/H"]),
        fm_depth: amount(&name("Freq Mod Depth"), 0.0),
        fm_osc1: button(&name("Freq Mod Osc 1"), false),
        fm_osc2: button(&name("Freq Mod Osc 2"), false),
        fm_filter: button(&name("Freq Mod Filter"), false),
        pwm_depth: amount(&name("Pulse Width Mod Depth"), 0.0),
        pwm_osc1: button(&name("PWM Osc 1"), false),
        pwm_osc2: button(&name("PWM Osc 2"), false),
        osc1_freq: choice(&name("Osc 1 Frequency"), 0, &["0", "+1 oct", "+2 oct", "+3 oct", "+4 oct"]),
        osc1_wave: choice(&name("Osc 1 Wave"), 0, WAVES),
        pw: FloatParam::new(&name("Pulse Width"), 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| format!("{:.0} %", 100.0 * width(v))))
            .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches('%').trim().parse::<f32>().ok().map(|v| (v / 100.0 - 0.5) / 0.37))),
        sync: button(&name("Sync"), false),
        f_env: button(&name("F-Env"), false),
        osc2_freq: semitones(&name("Osc 2 Frequency"), 12, 0, 60),
        osc2_wave: choice(&name("Osc 2 Wave"), 0, WAVES),
        cutoff: law(&name("Filter Frequency"), 0.6, cutoff_hz, "Hz"),
        resonance: amount(&name("Resonance"), 0.1),
        env_amt: amount(&name("Filter Modulation"), 0.2),
        osc1_on: button(&name("Osc 1"), true),
        osc2_level: choice(&name("Osc 2"), 2, &["Off", "Half", "Full"]),
        noise: button(&name("Noise"), false),
        four_pole: button(&name("4 Pole"), false),
        track: button(&name("Track"), true),
        vcf_a: law(&name("Filter Attack"), 0.05, attack_s, "s"),
        vcf_d: law(&name("Filter Decay"), 0.6, fall_s, "s"),
        vcf_s: amount(&name("Filter Sustain"), 0.5),
        vcf_r: law(&name("Filter Release"), 0.5, fall_s, "s"),
        vca_a: law(&name("Loudness Attack"), 0.05, attack_s, "s"),
        vca_d: law(&name("Loudness Decay"), 0.6, fall_s, "s"),
        vca_s: amount(&name("Loudness Sustain"), 0.8),
        vca_r: law(&name("Loudness Release"), 0.5, fall_s, "s"),
        vel_filter: button(&name("Velocity to Filter"), false),
        vel_loud: button(&name("Velocity to Loudness"), false),
    }
}

/// A key by its name, middle C being C3, as in Logic.
fn key(name: &str, default: u8, min: u8, max: u8) -> IntParam {
    IntParam::new(name, default as i32, IntRange::Linear { min: min as i32, max: max as i32 })
        .with_value_to_string(Arc::new(|v| format!("{}{}", KEYS[v as usize % 12], v / 12 - 2)))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim().to_uppercase();
            let at = s.find(|c: char| c == '-' || c.is_ascii_digit())?;
            Some(12 * (s[at..].parse::<i32>().ok()? + 2) + KEYS.iter().position(|k| *k == s[..at].trim())? as i32)
        }))
}
const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

impl Default for SynthParams {
    fn default() -> Self {
        let HalfParams {
            porta, unison, detune, lfo_rate, lfo_wave, fm_depth, fm_osc1, fm_osc2, fm_filter, pwm_depth, pwm_osc1, pwm_osc2, osc1_freq,
            osc1_wave, pw, sync, f_env, osc2_freq, osc2_wave, cutoff, resonance, env_amt, osc1_on, osc2_level, noise, four_pole, track,
            vcf_a, vcf_d, vcf_s, vcf_r, vca_a, vca_d, vca_s, vca_r, vel_filter, vel_loud,
        } = half("");
        Self {
            volume: amount("Volume", 0.7),
            spread: amount("Spread", 0.6),
            auto: button("Auto Tune", true),
            hold: button("Hold", false),
            chord: button("Chord", false),
            tune: cents("Master Tune", 50.0),
            variation: amount("Variation", 0.5),
            porta, unison, detune, lfo_rate, lfo_wave, fm_depth, fm_osc1, fm_osc2, fm_filter, pwm_depth, pwm_osc1, pwm_osc2,
            osc1_freq, osc1_wave, pw, sync, f_env, osc2_freq, osc2_wave, cutoff, resonance, env_amt, osc1_on, osc2_level, noise,
            four_pole, track, vcf_a, vcf_d, vcf_s, vcf_r, vca_a, vca_d, vca_s, vca_r,
            steps: button("Portamento Steps", false),
            offset: button("Portamento Offset", true),
            vel_filter, vel_loud,
            vib_rate: law("Vibrato Rate", 0.72, lfo_hz, "Hz"),
            vib_wave: choice("Vibrato Wave", 0, &["Sine", "Saw", "Square"]),
            vib_depth: amount("Vibrato Depth", 0.0),
            vib_osc1: button("Vibrato Osc 1", true),
            vib_osc2: button("Vibrato Osc 2", true),
            bend_osc2: button("Bend Osc 2 Only", false),
            narrow: button("Bend Narrow", true),
            transpose: choice("Transpose", 0, &["Normal", "Down", "Up"]),
            keyboard: choice("Keyboard", 0, &["Normal", "Split", "Double"]),
            split: key("Split Point", 60, 36, 96),
            // as far as the original's five octaves reach
            shift_lower: semitones("Lower Transpose", 0, -24, 60),
            shift_upper: semitones("Upper Transpose", 0, -24, 36),
            balance: FloatParam::new("Balance", 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:+.1}", 10.0 * v)))
                .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0))),
            edit: choice("Panel Half", 0, &["Lower", "Upper"]),
            mod_lower: button("Levers Lower", true),
            mod_upper: button("Levers Upper", true),
            upper: half("Upper "),
        }
    }
}

/// The number of a setting of one half, by its name in the lower half. The upper half's are in the same order.
fn of(half: usize, i: Ix) -> usize {
    let i = i as usize;
    match half {
        0 => i,
        _ if i < Ix::steps as usize => i + Ix::u_porta as usize - Ix::porta as usize,
        _ => i + Ix::u_vel_filter as usize - Ix::vel_filter as usize,
    }
}

static HALVES: synth_panel::Halves = synth_panel::Halves { mode: Ix::keyboard as usize, split: Ix::split as usize, edit: Ix::edit as usize };

struct Octa80;

impl Instrument for Octa80 {
    const NAME: &'static str = "Octa-80";
    const CLAP_ID: &'static str = "dev.dpvy.octa80";
    const DESCRIPTION: &'static str = "Eight-voice synth with two filters in every voice, based on the Oberheim OB-Xa";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::vcf_a as usize, Ix::vcf_d as usize, Ix::vcf_s as usize, Ix::vcf_r as usize,
        Ix::vca_a as usize, Ix::vca_d as usize, Ix::vca_s as usize, Ix::vca_r as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::osc2_freq as usize,
        Ix::pw as usize, Ix::lfo_rate as usize, Ix::fm_depth as usize, Ix::pwm_depth as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        use Kind::{Button, Centred, Choice, Knob, Tuning, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let ink = Color32::from_rgb(0xf0, 0xee, 0xe6);
        // a section from x to x and between two heights; an upright rule is the gap at its right
        let part = |title, x: f32, to: f32, y: f32, foot: f32| Section::new(title, ink, vec![]).at(x, y, to - x, foot - y);
        const WAVE: Kind = Choice(&[("SAW", 0), ("PULSE", 1)]);
        // the rows: knobs, the buttons below them, and the lower half
        const K: f32 = 172.0;
        const B: f32 = 226.0;
        const B2: f32 = 277.0;
        const B3: f32 = 328.0;
        const LOW: f32 = 300.0;
        const FOOT: f32 = 368.0;
        const TOP: f32 = 98.0;
        let mut sections = vec![
            part("MANUAL", 42.0, 195.0, TOP, 390.0)
                .place(87.0, K, c(Ix::volume, "VOLUME", Knob)).place(151.0, K, c(Ix::balance, "BALANCE", Tuning))
                .place(83.0, B, c(Ix::auto, "AUTO", Button)).place(118.0, B, c(Ix::hold, "HOLD", Button)).place(153.0, B, c(Ix::chord, "CHORD", Button))
                .place(82.0, LOW, c(Ix::tune, "MASTER TUNE", Tuning)).place(156.0, LOW, c(Ix::variation, "VARIATION", Knob))
                .rule(195.0, TOP, 195.0, 390.0),
            part("KEYBOARD", 494.0, 700.0, 266.0, 390.0)
                .place(548.0, 315.0, c(Ix::keyboard, "", Choice(&[("SPLIT", 1), ("DOUBLE", 2)])))
                .place(646.0, 315.0, c(Ix::edit, "", Choice(&[("LOWER", 0), ("UPPER", 1)])))
                .place(531.0, FOOT, c(Ix::split, "SPLIT POINT", Value)).print(630.0, 340.0, "TRANSPOSE")
                .place(600.0, FOOT, c(Ix::shift_lower, "LOWER", Value)).place(660.0, FOOT, c(Ix::shift_upper, "UPPER", Value))
                .rule(700.0, 268.0, 700.0, 390.0),
            part("PROGRAMMER", 700.0, 1318.0, 266.0, 390.0)
                .print(780.0, 339.0, "PORTAMENTO").print(884.0, 339.0, "VELOCITY")
                .place(760.0, FOOT, c(Ix::steps, "STEPS", Button)).place(801.0, FOOT, c(Ix::offset, "OFFSET", Button))
                .place(980.0, FOOT, c(Ix::spread, "SPREAD", Knob)),
            // beside the keys
            part("", 34.0, 200.0, 442.0, 620.0)
                .place(59.0, 464.0, c(Ix::vib_rate, "RATE", Knob)).place(177.0, 464.0, c(Ix::vib_depth, "DEPTH", Knob))
                .place(104.0, 464.0, c(Ix::mod_lower, "LOWER", Button)).place(132.0, 464.0, c(Ix::mod_upper, "UPPER", Button))
                .place(57.0, 526.0, c(Ix::vib_wave, "", Choice(&[("SAW", 1), ("SQUARE", 2)])))
                .place(48.0, 576.0, c(Ix::vib_osc1, "OSC 1", Button)).place(74.0, 576.0, c(Ix::vib_osc2, "OSC 2", Button))
                .place(104.0, 576.0, c(Ix::bend_osc2, "OSC 2", Button)).place(130.0, 576.0, c(Ix::narrow, "NARR.", Button))
                .place(174.0, 576.0, c(Ix::transpose, "", Choice(&[("DOWN", 1), ("UP", 2)])))
                .print(61.0, 606.0, "MOD").print(117.0, 606.0, "BEND").print(174.0, 606.0, "TRANSPOSE"),
        ];
        // what each half has of its own, for the one that LOWER and UPPER choose
        for (half, colour) in synth_panel::HALVES.into_iter().enumerate() {
            let h = |ix: Ix, label, kind| Control { index: of(half, ix), label, kind };
            let own = |title, x: f32, to: f32, y: f32, foot: f32| Section::new(title, colour, vec![]).at(x, y, to - x, foot - y).when(Ix::edit as usize, &[half as u8]);
            sections.extend([
            own("CONTROL", 195.0, 278.0, TOP, 390.0)
                .place(236.0, K, h(Ix::porta, "PORTAMENTO", Knob)).place(236.0, B, h(Ix::unison, "UNISON", Button))
                .place(236.0, LOW, h(Ix::detune, "OSC 2 DETUNE", Centred))
                .rule(278.0, TOP, 278.0, 390.0),
            own("MODULATION", 278.0, 494.0, TOP, 390.0)
                .print(315.0, 130.0, "LFO").print(384.0, 130.0, "FREQUENCY").print(455.0, 130.0, "PULSE WIDTH")
                .place(315.0, K, h(Ix::lfo_rate, "RATE", Knob)).place(384.0, K, h(Ix::fm_depth, "DEPTH", Knob)).place(455.0, K, h(Ix::pwm_depth, "DEPTH", Knob))
                .place(315.0, B2, h(Ix::lfo_wave, "", Choice(&[("SINE", 0), ("SQUARE", 1), ("S/H", 2)])))
                .place(384.0, B, h(Ix::fm_osc1, "OSC 1", Button)).place(384.0, B2, h(Ix::fm_osc2, "OSC 2", Button)).place(384.0, B3, h(Ix::fm_filter, "FILTER", Button))
                .place(455.0, B, h(Ix::pwm_osc1, "OSC 1", Button)).place(455.0, B2, h(Ix::pwm_osc2, "OSC 2", Button))
                .rule(349.0, 124.0, 349.0, 380.0).rule(419.0, 124.0, 419.0, 380.0).rule(494.0, TOP, 494.0, 390.0),
            own("OSCILLATORS", 494.0, 758.0, TOP, 255.0)
                .print(552.0, 129.0, "1").print(704.0, 129.0, "2")
                .place(552.0, K, h(Ix::osc1_freq, "FREQUENCY", Knob)).place(628.0, K, h(Ix::pw, "PULSE WIDTH", Knob)).place(704.0, K, h(Ix::osc2_freq, "FREQUENCY", Knob))
                .print(552.0, 197.0, "WAVEFORM").print(628.0, 197.0, "OSC 2").print(704.0, 197.0, "WAVEFORM")
                .place(552.0, B, h(Ix::osc1_wave, "", WAVE)).place(608.0, B, h(Ix::sync, "SYNC", Button)).place(645.0, B, h(Ix::f_env, "F-ENV", Button))
                .place(704.0, B, h(Ix::osc2_wave, "", WAVE))
                .rule(758.0, TOP, 758.0, 255.0),
            own("FILTER", 758.0, 1016.0, TOP, 255.0)
                .place(806.0, K, h(Ix::cutoff, "FREQUENCY", Knob)).place(886.0, K, h(Ix::resonance, "RESONANCE", Knob)).place(970.0, K, h(Ix::env_amt, "MODULATION", Knob))
                .print(845.0, 197.0, "OSC 2")
                .place(786.0, B, h(Ix::osc1_on, "OSC 1", Button)).place(845.0, B, h(Ix::osc2_level, "", Choice(&[("HALF", 1), ("FULL", 2)])))
                .place(903.0, B, h(Ix::noise, "NOISE", Button)).place(945.0, B, h(Ix::four_pole, "4 POLE", Button)).place(987.0, B, h(Ix::track, "TRACK", Button))
                .rule(1016.0, TOP, 1016.0, 255.0),
            own("ENVELOPES", 1016.0, 1318.0, TOP, 255.0)
                .print(1167.0, 128.0, "FILTER ENVELOPE")
                .place(1062.0, K, h(Ix::vcf_a, "ATTACK", Knob)).place(1132.0, K, h(Ix::vcf_d, "DECAY", Knob))
                .place(1202.0, K, h(Ix::vcf_s, "SUSTAIN", Knob)).place(1272.0, K, h(Ix::vcf_r, "RELEASE", Knob))
                .place(1062.0, 232.0, h(Ix::vca_a, "ATTACK", Knob)).place(1132.0, 232.0, h(Ix::vca_d, "DECAY", Knob))
                .place(1202.0, 232.0, h(Ix::vca_s, "SUSTAIN", Knob)).place(1272.0, 232.0, h(Ix::vca_r, "RELEASE", Knob))
                .print(1167.0, 259.0, "LOUDNESS ENVELOPE"),
                own("", 840.0, 930.0, 345.0, 390.0)
                    .place(860.0, FOOT, h(Ix::vel_filter, "FILTER", Button)).place(908.0, FOOT, h(Ix::vel_loud, "LOUDNESS", Button)),
            ]);
        }
        Panel { name: "Octa-80", tagline: "Eight-voice synthesizer", size: (1360, 634), style: pinstripe(&HALVES), rows: vec![sections] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Both {
        let mut v = |i: usize| read(i);
        macro_rules! at { ($i:ident) => { v(Ix::$i as usize).round() as usize }; }
        let wave = |x: usize| if x == 0 { Wave::Saw } else { Wave::Pulse };
        let env = |a, d, s, r| Adsr { attack_s: attack_s(a), decay_s: fall_s(d), sustain: s, release_s: fall_s(r) };
        let halves = [0, 1].map(|half| {
            macro_rules! own { ($i:ident) => { v(of(half, Ix::$i)) }; }
            macro_rules! step { ($i:ident) => { own!($i).round() as usize }; }
            Patch {
                volume: v(Ix::volume as usize),
                spread: v(Ix::spread as usize),
                auto: at!(auto) == 1,
                hold: at!(hold) == 1,
                chord: at!(chord) == 1,
                tune_cents: v(Ix::tune as usize),
                variation: v(Ix::variation as usize),
                porta: own!(porta),
                unison: step!(unison) == 1,
                detune_cents: own!(detune),
                lfo_rate: own!(lfo_rate),
                lfo_shape: [Shape::Sine, Shape::Square, Shape::Random][step!(lfo_wave).min(2)],
                fm_depth: own!(fm_depth),
                fm_osc: [step!(fm_osc1) == 1, step!(fm_osc2) == 1],
                fm_filter: step!(fm_filter) == 1,
                pwm_depth: own!(pwm_depth),
                pwm_osc: [step!(pwm_osc1) == 1, step!(pwm_osc2) == 1],
                freq: [12.0 * own!(osc1_freq), own!(osc2_freq)],
                wave: [wave(step!(osc1_wave)), wave(step!(osc2_wave))],
                width: own!(pw),
                sync: step!(sync) == 1,
                f_env: step!(f_env) == 1,
                cutoff: own!(cutoff),
                resonance: own!(resonance),
                env_amt: own!(env_amt),
                osc_1: step!(osc1_on) == 1,
                osc_2: [0.0, HALF, 1.0][step!(osc2_level).min(2)],
                noise: step!(noise) == 1,
                four_pole: step!(four_pole) == 1,
                track: step!(track) == 1,
                vcf: env(own!(vcf_a), own!(vcf_d), own!(vcf_s), own!(vcf_r)),
                vca: env(own!(vca_a), own!(vca_d), own!(vca_s), own!(vca_r)),
                steps: at!(steps) == 1,
                offset: at!(offset) == 1,
                vel_filter: step!(vel_filter) == 1,
                vel_amp: step!(vel_loud) == 1,
                lever_rate: v(Ix::vib_rate as usize),
                lever_shape: [LeverShape::Sine, LeverShape::Saw, LeverShape::Square][at!(vib_wave).min(2)],
                lever_depth: v(Ix::vib_depth as usize),
                lever_osc: [at!(vib_osc1) == 1, at!(vib_osc2) == 1],
                bend_osc_2: at!(bend_osc2) == 1,
                narrow: at!(narrow) == 1,
                transpose: [0.0, -1.0, 1.0][at!(transpose).min(2)],
            }
        });
        Both {
            halves,
            play: match at!(keyboard) {
                0 => Play::One(at!(edit).min(1)),
                1 => Play::Split(at!(split) as u8),
                _ => Play::Double,
            },
            balance: v(Ix::balance as usize),
            shift: [v(Ix::shift_lower as usize), v(Ix::shift_upper as usize)],
            levers: [at!(mod_lower) == 1, at!(mod_upper) == 1],
        }
    }
}

synth_plugin::export!(Octa80);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Octa80>::check_panel_and_presets();
    }

    #[test]
    fn the_upper_half_has_every_setting_of_the_lower_under_its_own_number() {
        let (steps, shared) = (Ix::steps as usize, Ix::keyboard as usize);
        let own = IDS[Ix::porta as usize..steps].iter().chain(&IDS[Ix::vel_filter as usize..=Ix::vel_loud as usize]);
        assert!(IDS[shared..].iter().filter_map(|id| id.strip_prefix("u_")).eq(own.copied()));
        for i in [Ix::porta, Ix::unison, Ix::vca_r, Ix::vel_filter, Ix::vel_loud] {
            assert_eq!(IDS[of(1, i)].strip_prefix("u_"), Some(IDS[of(0, i)]));
        }
    }

    #[test]
    fn knobs_read_back_what_they_show() {
        let p = SynthParams::default();
        for q in [&p.cutoff, &p.lfo_rate, &p.vib_rate, &p.vca_a, &p.vcf_d, &p.porta, &p.pw, &p.balance] {
            for v in [0.2, 0.55, 0.9] {
                let text = q.normalized_value_to_string(v, true);
                let back = q.string_to_normalized_value(&text).unwrap();
                assert!((back - v).abs() < 0.02, "{}: {text} came back as {back}, not {v}", q.name());
            }
        }
    }
}
