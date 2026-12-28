//! Octa-80, an eight-voice synth plug-in with a two-pole and a four-pole filter in every voice, based on the Oberheim OB-Xa:
//! parameters and the panel's layout.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::env::Adsr;
use synth_panel::{Color32, Control, Kind, PINSTRIPE, Panel, Section};
use synth_plugin::{Instrument, controls::*};
use voice::{HALF, LeverShape, Patch, Poly, Shape, Wave, attack_s, cutoff_hz, fall_s, glide_s, lfo_hz, width};

synth_plugin::params!(
    volume, spread, auto, hold, chord, tune, variation, porta, unison, detune, lfo_rate, lfo_wave, fm_depth, fm_osc1,
    fm_osc2, fm_filter, pwm_depth, pwm_osc1, pwm_osc2, osc1_freq, osc1_wave, pw, sync, f_env, osc2_freq, osc2_wave,
    cutoff, resonance, env_amt, osc1_on, osc2_level, noise, four_pole, track, vcf_a, vcf_d, vcf_s, vcf_r, vca_a, vca_d,
    vca_s, vca_r, steps, offset, vel_filter, vel_loud, vib_rate, vib_wave, vib_depth, vib_osc1, vib_osc2, bend_osc2,
    narrow, transpose,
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

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            volume: amount("Volume", 0.7),
            spread: amount("Spread", 0.6),
            auto: button("Auto Tune", true),
            hold: button("Hold", false),
            chord: button("Chord", false),
            tune: cents("Master Tune", 50.0),
            variation: amount("Variation", 0.5),
            porta: FloatParam::new("Portamento", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 1e3)))
                .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok().map(|v| (v / 4e3).max(0.0).sqrt()))),
            unison: button("Unison", false),
            detune: cents("Osc 2 Detune", 30.0),
            lfo_rate: law("LFO Rate", 0.7, lfo_hz, "Hz"),
            lfo_wave: choice("LFO Wave", 0, &["Sine", "Square", "S/H"]),
            fm_depth: amount("Freq Mod Depth", 0.0),
            fm_osc1: button("Freq Mod Osc 1", false),
            fm_osc2: button("Freq Mod Osc 2", false),
            fm_filter: button("Freq Mod Filter", false),
            pwm_depth: amount("Pulse Width Mod Depth", 0.0),
            pwm_osc1: button("PWM Osc 1", false),
            pwm_osc2: button("PWM Osc 2", false),
            osc1_freq: choice("Osc 1 Frequency", 0, &["0", "+1 oct", "+2 oct", "+3 oct", "+4 oct"]),
            osc1_wave: choice("Osc 1 Wave", 0, WAVES),
            pw: FloatParam::new("Pulse Width", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:.0} %", 100.0 * width(v))))
                .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches('%').trim().parse::<f32>().ok().map(|v| (v / 100.0 - 0.5) / 0.37))),
            sync: button("Sync", false),
            f_env: button("F-Env", false),
            osc2_freq: semitones("Osc 2 Frequency", 12, 0, 60),
            osc2_wave: choice("Osc 2 Wave", 0, WAVES),
            cutoff: law("Filter Frequency", 0.6, cutoff_hz, "Hz"),
            resonance: amount("Resonance", 0.1),
            env_amt: amount("Filter Modulation", 0.2),
            osc1_on: button("Osc 1", true),
            osc2_level: choice("Osc 2", 2, &["Off", "Half", "Full"]),
            noise: button("Noise", false),
            four_pole: button("4 Pole", false),
            track: button("Track", true),
            vcf_a: law("Filter Attack", 0.05, attack_s, "s"),
            vcf_d: law("Filter Decay", 0.6, fall_s, "s"),
            vcf_s: amount("Filter Sustain", 0.5),
            vcf_r: law("Filter Release", 0.5, fall_s, "s"),
            vca_a: law("Loudness Attack", 0.05, attack_s, "s"),
            vca_d: law("Loudness Decay", 0.6, fall_s, "s"),
            vca_s: amount("Loudness Sustain", 0.8),
            vca_r: law("Loudness Release", 0.5, fall_s, "s"),
            steps: button("Portamento Steps", false),
            offset: button("Portamento Offset", true),
            vel_filter: button("Velocity to Filter", false),
            vel_loud: button("Velocity to Loudness", false),
            vib_rate: law("Vibrato Rate", 0.72, lfo_hz, "Hz"),
            vib_wave: choice("Vibrato Wave", 0, &["Sine", "Saw", "Square"]),
            vib_depth: amount("Vibrato Depth", 0.0),
            vib_osc1: button("Vibrato Osc 1", true),
            vib_osc2: button("Vibrato Osc 2", true),
            bend_osc2: button("Bend Osc 2 Only", false),
            narrow: button("Bend Narrow", true),
            transpose: choice("Transpose", 0, &["Normal", "Down", "Up"]),
        }
    }
}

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
        use Kind::{Button, Centred, Choice, Knob, Tuning};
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
        const KEYS: f32 = 338.0;
        const TOP: f32 = 98.0;
        Panel {
            name: "Octa-80",
            tagline: "Eight-voice synthesizer",
            size: (1360, 634),
            style: PINSTRIPE,
            rows: vec![vec![
                part("MANUAL", 42.0, 195.0, TOP, 390.0)
                    .place(87.0, K, c(Ix::volume, "VOLUME", Knob)).place(151.0, K, c(Ix::spread, "SPREAD", Knob))
                    .place(83.0, B, c(Ix::auto, "AUTO", Button)).place(118.0, B, c(Ix::hold, "HOLD", Button)).place(153.0, B, c(Ix::chord, "CHORD", Button))
                    .place(82.0, LOW, c(Ix::tune, "MASTER TUNE", Tuning)).place(156.0, LOW, c(Ix::variation, "VARIATION", Knob))
                    .rule(195.0, TOP, 195.0, 390.0),
                part("CONTROL", 195.0, 278.0, TOP, 390.0)
                    .place(236.0, K, c(Ix::porta, "PORTAMENTO", Knob)).place(236.0, B, c(Ix::unison, "UNISON", Button))
                    .place(236.0, LOW, c(Ix::detune, "OSC 2 DETUNE", Centred))
                    .rule(278.0, TOP, 278.0, 390.0),
                part("MODULATION", 278.0, 494.0, TOP, 390.0)
                    .print(315.0, 130.0, "LFO").print(384.0, 130.0, "FREQUENCY").print(455.0, 130.0, "PULSE WIDTH")
                    .place(315.0, K, c(Ix::lfo_rate, "RATE", Knob)).place(384.0, K, c(Ix::fm_depth, "DEPTH", Knob)).place(455.0, K, c(Ix::pwm_depth, "DEPTH", Knob))
                    .place(315.0, B2, c(Ix::lfo_wave, "", Choice(&[("SINE", 0), ("SQUARE", 1), ("S/H", 2)])))
                    .place(384.0, B, c(Ix::fm_osc1, "OSC 1", Button)).place(384.0, B2, c(Ix::fm_osc2, "OSC 2", Button)).place(384.0, B3, c(Ix::fm_filter, "FILTER", Button))
                    .place(455.0, B, c(Ix::pwm_osc1, "OSC 1", Button)).place(455.0, B2, c(Ix::pwm_osc2, "OSC 2", Button))
                    .rule(349.0, 124.0, 349.0, 380.0).rule(419.0, 124.0, 419.0, 380.0).rule(494.0, TOP, 494.0, 390.0),
                part("OSCILLATORS", 494.0, 758.0, TOP, 255.0)
                    .print(552.0, 129.0, "1").print(704.0, 129.0, "2")
                    .place(552.0, K, c(Ix::osc1_freq, "FREQUENCY", Knob)).place(628.0, K, c(Ix::pw, "PULSE WIDTH", Knob)).place(704.0, K, c(Ix::osc2_freq, "FREQUENCY", Knob))
                    .print(552.0, 197.0, "WAVEFORM").print(628.0, 197.0, "OSC 2").print(704.0, 197.0, "WAVEFORM")
                    .place(552.0, B, c(Ix::osc1_wave, "", WAVE)).place(608.0, B, c(Ix::sync, "SYNC", Button)).place(645.0, B, c(Ix::f_env, "F-ENV", Button))
                    .place(704.0, B, c(Ix::osc2_wave, "", WAVE))
                    .rule(758.0, TOP, 758.0, 255.0),
                part("FILTER", 758.0, 1016.0, TOP, 255.0)
                    .place(806.0, K, c(Ix::cutoff, "FREQUENCY", Knob)).place(886.0, K, c(Ix::resonance, "RESONANCE", Knob)).place(970.0, K, c(Ix::env_amt, "MODULATION", Knob))
                    .print(845.0, 197.0, "OSC 2")
                    .place(786.0, B, c(Ix::osc1_on, "OSC 1", Button)).place(845.0, B, c(Ix::osc2_level, "", Choice(&[("HALF", 1), ("FULL", 2)])))
                    .place(903.0, B, c(Ix::noise, "NOISE", Button)).place(945.0, B, c(Ix::four_pole, "4 POLE", Button)).place(987.0, B, c(Ix::track, "TRACK", Button))
                    .rule(1016.0, TOP, 1016.0, 255.0),
                part("ENVELOPES", 1016.0, 1318.0, TOP, 255.0)
                    .print(1167.0, 128.0, "FILTER ENVELOPE")
                    .place(1062.0, K, c(Ix::vcf_a, "ATTACK", Knob)).place(1132.0, K, c(Ix::vcf_d, "DECAY", Knob))
                    .place(1202.0, K, c(Ix::vcf_s, "SUSTAIN", Knob)).place(1272.0, K, c(Ix::vcf_r, "RELEASE", Knob))
                    .place(1062.0, 232.0, c(Ix::vca_a, "ATTACK", Knob)).place(1132.0, 232.0, c(Ix::vca_d, "DECAY", Knob))
                    .place(1202.0, 232.0, c(Ix::vca_s, "SUSTAIN", Knob)).place(1272.0, 232.0, c(Ix::vca_r, "RELEASE", Knob))
                    .print(1167.0, 259.0, "LOUDNESS ENVELOPE"),
                part("KEYBOARD", 494.0, 700.0, 266.0, 390.0)
                    .print(552.0, 306.0, "PORTAMENTO").print(642.0, 306.0, "VELOCITY")
                    .place(532.0, KEYS, c(Ix::steps, "STEPS", Button)).place(573.0, KEYS, c(Ix::offset, "OFFSET", Button))
                    .place(617.0, KEYS, c(Ix::vel_filter, "FILTER", Button)).place(665.0, KEYS, c(Ix::vel_loud, "LOUDNESS", Button))
                    .rule(700.0, 268.0, 700.0, 390.0),
                part("PROGRAMMER", 700.0, 1318.0, 266.0, 390.0),
                // beside the keys
                part("", 34.0, 200.0, 442.0, 620.0)
                    .place(59.0, 464.0, c(Ix::vib_rate, "RATE", Knob)).place(177.0, 464.0, c(Ix::vib_depth, "DEPTH", Knob))
                    .place(118.0, 474.0, c(Ix::vib_wave, "", Choice(&[("SAW", 1), ("SQUARE", 2)])))
                    .place(48.0, 576.0, c(Ix::vib_osc1, "OSC 1", Button)).place(74.0, 576.0, c(Ix::vib_osc2, "OSC 2", Button))
                    .place(104.0, 576.0, c(Ix::bend_osc2, "OSC 2", Button)).place(130.0, 576.0, c(Ix::narrow, "NARR.", Button))
                    .place(174.0, 576.0, c(Ix::transpose, "", Choice(&[("DOWN", 1), ("UP", 2)])))
                    .print(61.0, 606.0, "MOD").print(117.0, 606.0, "BEND").print(174.0, 606.0, "TRANSPOSE"),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! at { ($i:ident) => { v(Ix::$i).round() as usize }; }
        let wave = |x: usize| if x == 0 { Wave::Saw } else { Wave::Pulse };
        let env = |a, d, s, r| Adsr { attack_s: attack_s(a), decay_s: fall_s(d), sustain: s, release_s: fall_s(r) };
        Patch {
            volume: v(Ix::volume),
            spread: v(Ix::spread),
            auto: at!(auto) == 1,
            hold: at!(hold) == 1,
            chord: at!(chord) == 1,
            tune_cents: v(Ix::tune),
            variation: v(Ix::variation),
            porta: v(Ix::porta),
            unison: at!(unison) == 1,
            detune_cents: v(Ix::detune),
            lfo_rate: v(Ix::lfo_rate),
            lfo_shape: [Shape::Sine, Shape::Square, Shape::Random][at!(lfo_wave).min(2)],
            fm_depth: v(Ix::fm_depth),
            fm_osc: [at!(fm_osc1) == 1, at!(fm_osc2) == 1],
            fm_filter: at!(fm_filter) == 1,
            pwm_depth: v(Ix::pwm_depth),
            pwm_osc: [at!(pwm_osc1) == 1, at!(pwm_osc2) == 1],
            freq: [12.0 * v(Ix::osc1_freq), v(Ix::osc2_freq)],
            wave: [wave(at!(osc1_wave)), wave(at!(osc2_wave))],
            width: v(Ix::pw),
            sync: at!(sync) == 1,
            f_env: at!(f_env) == 1,
            cutoff: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            env_amt: v(Ix::env_amt),
            osc_1: at!(osc1_on) == 1,
            osc_2: [0.0, HALF, 1.0][at!(osc2_level).min(2)],
            noise: at!(noise) == 1,
            four_pole: at!(four_pole) == 1,
            track: at!(track) == 1,
            vcf: env(v(Ix::vcf_a), v(Ix::vcf_d), v(Ix::vcf_s), v(Ix::vcf_r)),
            vca: env(v(Ix::vca_a), v(Ix::vca_d), v(Ix::vca_s), v(Ix::vca_r)),
            steps: at!(steps) == 1,
            offset: at!(offset) == 1,
            vel_filter: at!(vel_filter) == 1,
            vel_amp: at!(vel_loud) == 1,
            lever_rate: v(Ix::vib_rate),
            lever_shape: [LeverShape::Sine, LeverShape::Saw, LeverShape::Square][at!(vib_wave).min(2)],
            lever_depth: v(Ix::vib_depth),
            lever_osc: [at!(vib_osc1) == 1, at!(vib_osc2) == 1],
            bend_osc_2: at!(bend_osc2) == 1,
            narrow: at!(narrow) == 1,
            transpose: [0.0, -1.0, 1.0][at!(transpose).min(2)],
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
    fn knobs_read_back_what_they_show() {
        let p = SynthParams::default();
        for q in [&p.cutoff, &p.lfo_rate, &p.vib_rate, &p.vca_a, &p.vcf_d, &p.porta, &p.pw] {
            for v in [0.2, 0.55, 0.9] {
                let text = q.normalized_value_to_string(v, true);
                let back = q.string_to_normalized_value(&text).unwrap();
                assert!((back - v).abs() < 0.02, "{}: {text} came back as {back}, not {v}", q.name());
            }
        }
    }
}
