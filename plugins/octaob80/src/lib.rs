//! Octa-Ob80, an eight-voice synth plug-in with a two-pole and a four-pole filter in every voice, based on the Oberheim OB-Xa:
//! parameters and the panel's layout.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::env::Adsr;
use synth_dsp::unit::{Cents, Semis};
use synth_panel::{Color32, Control, Kind, Panel, Section, pinstripe};
use synth_plugin::{Instrument, controls::signed, settings::*};
use voice::{Both, HALF, LeverShape, Patch, Play, Poly, Shape, Wave, attack_s, cutoff_hz, fall_s, glide_s, lfo_hz, width};

impl Position for Wave {
    const ALL: &'static [Self] = &[Self::Saw, Self::Pulse];
}
impl Position for Shape {
    const ALL: &'static [Self] = &[Self::Sine, Self::Square, Self::Random];
}
impl Position for LeverShape {
    const ALL: &'static [Self] = &[Self::Sine, Self::Saw, Self::Square];
}

const WAVES: &[&str] = &["Saw", "Pulse"];

fn portamento(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 1e3)))
        .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok().map(|v| (v / 4e3).max(0.0).sqrt())))
        .into()
}
fn pulse_width(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} %", 100.0 * width(v))))
        .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches('%').trim().parse::<f32>().ok().map(|v| (v / 100.0 - 0.5) / 0.37)))
        .into()
}

/// A key by its name, middle C being C3, as in Logic.
fn key(name: &str, default: u8, min: u8, max: u8) -> Setting<u8> {
    IntParam::new(name, default as i32, IntRange::Linear { min: min as i32, max: max as i32 })
        .with_value_to_string(Arc::new(|v| format!("{}{}", KEYS[v as usize % 12], v / 12 - 2)))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim().to_uppercase();
            let at = s.find(|c: char| c == '-' || c.is_ascii_digit())?;
            Some(12 * (s[at..].parse::<i32>().ok()? + 2) + KEYS.iter().position(|k| *k == s[..at].trim())? as i32)
        }))
        .into()
}
const KEYS: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

/// The table, given what each half has of its own. The upper half has it as a copy; the lower half's stand among the synth's, where they were when there was
/// only one patch, in two places.
macro_rules! both_halves {
    ($($id:ident: $means:ty = $make:ident($name:literal $(, $with:expr)*)),*; $($id_2:ident: $means_2:ty = $make_2:ident($name_2:literal $(, $with_2:expr)*)),*) => {
        synth_plugin::settings! {
            // the lower half's are read as a `Half`, by their numbers
            #[allow(dead_code)]
            struct Controls {
                volume: f32 = amount("Volume", 0.7),
                spread: f32 = amount("Spread", 0.6),
                auto: bool = button("Auto Tune", true),
                hold: bool = button("Hold", false),
                chord: bool = button("Chord", false),
                tune: Cents = cents("Master Tune", 50.0),
                variation: f32 = amount("Variation", 0.5),
                $($id: $means = $make($name $(, $with)*),)*
                steps: bool = button("Portamento Steps", false),
                offset: bool = button("Portamento Offset", true),
                $($id_2: $means_2 = $make_2($name_2 $(, $with_2)*),)*
                vib_rate: f32 = law("Vibrato Rate", 0.72, 1.0, lfo_hz, "Hz"),
                vib_wave: LeverShape = choice("Vibrato Wave", LeverShape::Sine, &["Sine", "Saw", "Square"]),
                vib_depth: f32 = amount("Vibrato Depth", 0.0),
                vib_osc1: bool = button("Vibrato Osc 1", true),
                vib_osc2: bool = button("Vibrato Osc 2", true),
                bend_osc2: bool = button("Bend Osc 2 Only", false),
                narrow: bool = button("Bend Narrow", true),
                transpose: usize = pick("Transpose", 0, &["Normal", "Down", "Up"]),
                keyboard: usize = pick("Keyboard", 0, &["Normal", "Split", "Double"]),
                split: u8 = key("Split Point", 60, 36, 96),
                // as far as the original's five octaves reach
                shift_lower: Semis = semitones("Lower Transpose", 0, -24, 60),
                shift_upper: Semis = semitones("Upper Transpose", 0, -24, 36),
                balance: f32 = FloatParam::new("Balance", 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
                    .with_value_to_string(Arc::new(|v| signed(10.0 * v, 1)))
                    .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0))).into(),
                edit: usize = pick("Panel Half", 0, &["Lower", "Upper"]),
                mod_lower: bool = button("Levers Lower", true),
                mod_upper: bool = button("Levers Upper", true),
            }
            for { u: "Upper " in "Upper" }
            struct Half(of, Of) {
                $($id: $means = $make(&format!("{}{}", of, $name) $(, $with)*),)*
                $($id_2: $means_2 = $make_2(&format!("{}{}", of, $name_2) $(, $with_2)*),)*
            }
        }
    };
}
both_halves! {
    porta: f32 = portamento("Portamento"),
    unison: bool = button("Unison", false),
    detune: Cents = cents("Osc 2 Detune", 30.0),
    lfo_rate: f32 = law("LFO Rate", 0.7, 1.0, lfo_hz, "Hz"),
    lfo_wave: Shape = choice("LFO Wave", Shape::Sine, &["Sine", "Square", "S/H"]),
    fm_depth: f32 = amount("Freq Mod Depth", 0.0),
    fm_osc1: bool = button("Freq Mod Osc 1", false),
    fm_osc2: bool = button("Freq Mod Osc 2", false),
    fm_filter: bool = button("Freq Mod Filter", false),
    pwm_depth: f32 = amount("Pulse Width Mod Depth", 0.0),
    pwm_osc1: bool = button("PWM Osc 1", false),
    pwm_osc2: bool = button("PWM Osc 2", false),
    osc1_freq: usize = pick("Osc 1 Frequency", 0, &["0", "+1 oct", "+2 oct", "+3 oct", "+4 oct"]),
    osc1_wave: Wave = choice("Osc 1 Wave", Wave::Saw, WAVES),
    pw: f32 = pulse_width("Pulse Width"),
    sync: bool = button("Sync", false),
    f_env: bool = button("F-Env", false),
    osc2_freq: Semis = semitones("Osc 2 Frequency", 12, 0, 60),
    osc2_wave: Wave = choice("Osc 2 Wave", Wave::Saw, WAVES),
    cutoff: f32 = law("Filter Frequency", 0.6, 1.0, cutoff_hz, "Hz"),
    resonance: f32 = amount("Resonance", 0.1),
    env_amt: f32 = amount("Filter Modulation", 0.2),
    osc1_on: bool = button("Osc 1", true),
    osc2_level: usize = pick("Osc 2", 2, &["Off", "Half", "Full"]),
    noise: bool = button("Noise", false),
    four_pole: bool = button("4 Pole", false),
    track: bool = button("Track", true),
    vcf_a: f32 = law("Filter Attack", 0.05, 1.0, attack_s, "s"),
    vcf_d: f32 = law("Filter Decay", 0.6, 1.0, fall_s, "s"),
    vcf_s: f32 = amount("Filter Sustain", 0.5),
    vcf_r: f32 = law("Filter Release", 0.5, 1.0, fall_s, "s"),
    vca_a: f32 = law("Loudness Attack", 0.05, 1.0, attack_s, "s"),
    vca_d: f32 = law("Loudness Decay", 0.6, 1.0, fall_s, "s"),
    vca_s: f32 = amount("Loudness Sustain", 0.8),
    vca_r: f32 = law("Loudness Release", 0.5, 1.0, fall_s, "s");
    vel_filter: bool = button("Velocity to Filter", false),
    vel_loud: bool = button("Velocity to Loudness", false)
}

/// The number of what a half has in place `i` of its own.
const fn place(half: usize, i: usize) -> usize {
    const SECOND: usize = Of::vel_filter as usize;
    match half {
        0 if i < SECOND => Ix::porta as usize + i,
        0 => Ix::vel_filter as usize + i - SECOND,
        _ => Half::at(0, i),
    }
}

static HALVES: synth_panel::Halves = synth_panel::Halves { mode: Ix::keyboard as usize, split: Ix::split as usize, edit: Ix::edit as usize };

struct OctaOb80;

impl Instrument for OctaOb80 {
    const NAME: &'static str = "Octa-Ob80";
    const CLAP_ID: &'static str = "dev.dpvy.octa80";
    const DESCRIPTION: &'static str = "Eight voices with two filters, based on the Oberheim OB-Xa";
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
            let h = |i: Of, label, kind| Control { index: place(half, i as usize), label, kind };
            let own = |title, x: f32, to: f32, y: f32, foot: f32| Section::new(title, colour, vec![]).at(x, y, to - x, foot - y).when(Ix::edit as usize, &[half as u8]);
            sections.extend([
            own("CONTROL", 195.0, 278.0, TOP, 390.0)
                .place(236.0, K, h(Of::porta, "PORTAMENTO", Knob)).place(236.0, B, h(Of::unison, "UNISON", Button))
                .place(236.0, LOW, h(Of::detune, "OSC 2 DETUNE", Centred))
                .rule(278.0, TOP, 278.0, 390.0),
            own("MODULATION", 278.0, 494.0, TOP, 390.0)
                .print(315.0, 130.0, "LFO").print(384.0, 130.0, "FREQUENCY").print(455.0, 130.0, "PULSE WIDTH")
                .place(315.0, K, h(Of::lfo_rate, "RATE", Knob)).place(384.0, K, h(Of::fm_depth, "DEPTH", Knob)).place(455.0, K, h(Of::pwm_depth, "DEPTH", Knob))
                .place(315.0, B2, h(Of::lfo_wave, "", Choice(&[("SINE", 0), ("SQUARE", 1), ("S/H", 2)])))
                .place(384.0, B, h(Of::fm_osc1, "OSC 1", Button)).place(384.0, B2, h(Of::fm_osc2, "OSC 2", Button)).place(384.0, B3, h(Of::fm_filter, "FILTER", Button))
                .place(455.0, B, h(Of::pwm_osc1, "OSC 1", Button)).place(455.0, B2, h(Of::pwm_osc2, "OSC 2", Button))
                .rule(349.0, 124.0, 349.0, 380.0).rule(419.0, 124.0, 419.0, 380.0).rule(494.0, TOP, 494.0, 390.0),
            own("OSCILLATORS", 494.0, 758.0, TOP, 255.0)
                .print(552.0, 129.0, "1").print(704.0, 129.0, "2")
                .place(552.0, K, h(Of::osc1_freq, "FREQUENCY", Knob)).place(628.0, K, h(Of::pw, "PULSE WIDTH", Knob)).place(704.0, K, h(Of::osc2_freq, "FREQUENCY", Knob))
                .print(552.0, 197.0, "WAVEFORM").print(628.0, 197.0, "OSC 2").print(704.0, 197.0, "WAVEFORM")
                .place(552.0, B, h(Of::osc1_wave, "", WAVE)).place(608.0, B, h(Of::sync, "SYNC", Button)).place(645.0, B, h(Of::f_env, "F-ENV", Button))
                .place(704.0, B, h(Of::osc2_wave, "", WAVE))
                .rule(758.0, TOP, 758.0, 255.0),
            own("FILTER", 758.0, 1016.0, TOP, 255.0)
                .place(806.0, K, h(Of::cutoff, "FREQUENCY", Knob)).place(886.0, K, h(Of::resonance, "RESONANCE", Knob)).place(970.0, K, h(Of::env_amt, "MODULATION", Knob))
                .print(845.0, 197.0, "OSC 2")
                .place(786.0, B, h(Of::osc1_on, "OSC 1", Button)).place(845.0, B, h(Of::osc2_level, "", Choice(&[("HALF", 1), ("FULL", 2)])))
                .place(903.0, B, h(Of::noise, "NOISE", Button)).place(945.0, B, h(Of::four_pole, "4 POLE", Button)).place(987.0, B, h(Of::track, "TRACK", Button))
                .rule(1016.0, TOP, 1016.0, 255.0),
            own("ENVELOPES", 1016.0, 1318.0, TOP, 255.0)
                .print(1167.0, 128.0, "FILTER ENVELOPE")
                .place(1062.0, K, h(Of::vcf_a, "ATTACK", Knob)).place(1132.0, K, h(Of::vcf_d, "DECAY", Knob))
                .place(1202.0, K, h(Of::vcf_s, "SUSTAIN", Knob)).place(1272.0, K, h(Of::vcf_r, "RELEASE", Knob))
                .place(1062.0, 232.0, h(Of::vca_a, "ATTACK", Knob)).place(1132.0, 232.0, h(Of::vca_d, "DECAY", Knob))
                .place(1202.0, 232.0, h(Of::vca_s, "SUSTAIN", Knob)).place(1272.0, 232.0, h(Of::vca_r, "RELEASE", Knob))
                .print(1167.0, 259.0, "LOUDNESS ENVELOPE"),
                own("", 840.0, 930.0, 345.0, 390.0)
                    .place(860.0, FOOT, h(Of::vel_filter, "FILTER", Button)).place(908.0, FOOT, h(Of::vel_loud, "LOUDNESS", Button)),
            ]);
        }
        Panel { name: "Octa-Ob80", tagline: "Eight-voice synthesizer", size: (1360, 634), style: pinstripe(&HALVES), rows: vec![sections] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Both {
        let c = Controls::read(read);
        let env = |a, d, s, r| Adsr { attack_s: attack_s(a), decay_s: fall_s(d), sustain: s, release_s: fall_s(r) };
        let halves = [0, 1].map(|half| {
            let h = Half::of(|i| read(place(half, i)));
            Patch {
                volume: c.volume,
                spread: c.spread,
                auto: c.auto,
                hold: c.hold,
                chord: c.chord,
                tune: c.tune,
                variation: c.variation,
                porta: h.porta,
                unison: h.unison,
                detune: h.detune,
                lfo_rate: h.lfo_rate,
                lfo_shape: h.lfo_wave,
                fm_depth: h.fm_depth,
                fm_osc: [h.fm_osc1, h.fm_osc2],
                fm_filter: h.fm_filter,
                pwm_depth: h.pwm_depth,
                pwm_osc: [h.pwm_osc1, h.pwm_osc2],
                freq: [12.0 * h.osc1_freq as f32, h.osc2_freq.0],
                wave: [h.osc1_wave, h.osc2_wave],
                width: h.pw,
                sync: h.sync,
                f_env: h.f_env,
                cutoff: h.cutoff,
                resonance: h.resonance,
                env_amt: h.env_amt,
                osc_1: h.osc1_on,
                osc_2: [0.0, HALF, 1.0][h.osc2_level.min(2)],
                noise: h.noise,
                four_pole: h.four_pole,
                track: h.track,
                vcf: env(h.vcf_a, h.vcf_d, h.vcf_s, h.vcf_r),
                vca: env(h.vca_a, h.vca_d, h.vca_s, h.vca_r),
                steps: c.steps,
                offset: c.offset,
                vel_filter: h.vel_filter,
                vel_amp: h.vel_loud,
                lever_rate: c.vib_rate,
                lever_shape: c.vib_wave,
                lever_depth: c.vib_depth,
                lever_osc: [c.vib_osc1, c.vib_osc2],
                bend_osc_2: c.bend_osc2,
                narrow: c.narrow,
                transpose: [0.0, -1.0, 1.0][c.transpose.min(2)],
            }
        });
        Both {
            halves,
            play: match c.keyboard {
                0 => Play::One(c.edit.min(1)),
                1 => Play::Split(c.split),
                _ => Play::Double,
            },
            balance: c.balance,
            shift: [c.shift_lower.0, c.shift_upper.0],
            levers: [c.mod_lower, c.mod_upper],
        }
    }
}

synth_plugin::export!(OctaOb80);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<OctaOb80>::check_panel_and_presets();
    }

    #[test]
    fn both_halves_have_the_same_settings() {
        for (i, id) in Half::IDS.iter().enumerate() {
            assert_eq!((IDS[place(0, i)], IDS[place(1, i)].strip_prefix("u_")), (*id, Some(*id)));
        }
    }

    #[test]
    fn knobs_read_back_what_they_show() {
        let params = SynthParams::default();
        let map = params.param_map();
        for i in [Ix::cutoff, Ix::lfo_rate, Ix::vib_rate, Ix::vca_a, Ix::vcf_d, Ix::porta, Ix::pw, Ix::balance] {
            // Safety: `params` lives
            let (q, name) = unsafe { (map[i as usize].1, map[i as usize].1.name()) };
            for v in [0.2, 0.55, 0.9] {
                let text = unsafe { q.normalized_value_to_string(v, true) };
                let back = unsafe { q.string_to_normalized_value(&text) }.unwrap();
                assert!((back - v).abs() < 0.02, "{name}: {text} came back as {back}, not {v}");
            }
        }
    }
}
