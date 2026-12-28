//! Frankensynth-26, an eight-voice synth plug-in built from the parts of the others: parameters and the panel's layout.

mod face;
mod voice;
mod wires;

use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use synth_dsp::{env::Adsr, fm::pair::{IndexEnvelope, PairSet}, osc::Sub};
use synth_panel::Panel;
use synth_parts::*;
use synth_plugin::{Instrument, Jack, controls::*};
use voice::{Origin, Frankensynth, Mode, Oscillating, Patch, Target};
use wires::{J, JACKS};

synth_plugin::params!(
    volume, tune, mode, glide, detune, spread, drift, bend, osc1, osc1_wave, osc1_semi, osc1_fine, osc1_width, osc1_pwm,
    osc1_lfo, osc1_sub, osc1_sub_kind, osc2, osc2_wave, osc2_semi, osc2_fine, osc2_width, osc2_pwm, osc2_lfo, osc2_sub,
    osc2_sub_kind, osc2_sync, mix1, mix2, ring, noise, noise_colour, drive, hpf, hpf_freq, hpf_pos, filter, cutoff,
    resonance, filter_env, filter_lfo, filter_key, env1, env1_a, env1_d, env1_s, env1_r, env1_tail, env2, env2_a,
    env2_d, env2_s, env2_r, env2_tail, lfo, lfo_rate, lfo_wave, lfo_delay, sh, sh_rate, sh_source, sh_trigger, sh_lag,
    amp, amp_drive, amp_velocity, chorus, chorus_set, m1_from, m1_to, m1_amount, m2_from, m2_to, m2_amount, m3_from,
    m3_to, m3_amount, m4_from, m4_to, m4_amount, m5_from, m5_to, m5_amount, m6_from, m6_to, m6_amount,
    osc1_ratio, osc1_ratio_fine, osc1_index, osc1_feedback, osc1_index_a, osc1_index_d, osc1_index_s,
    osc2_ratio, osc2_ratio_fine, osc2_index, osc2_feedback, osc2_index_a, osc2_index_d, osc2_index_s,
    hpf_peak,
    pair_freq, pair_res, rm, rm_mix, rm_speed, rm_depth, rm_a, rm_d,
);

#[derive(Params)]
struct SynthParams {
    #[id = "volume"] volume: FloatParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "mode"] mode: IntParam,
    #[id = "glide"] glide: FloatParam,
    #[id = "detune"] detune: FloatParam,
    #[id = "spread"] spread: FloatParam,
    #[id = "drift"] drift: FloatParam,
    #[id = "bend"] bend: IntParam,
    #[id = "osc1"] osc1: IntParam,
    #[id = "osc1_wave"] osc1_wave: IntParam,
    #[id = "osc1_semi"] osc1_semi: IntParam,
    #[id = "osc1_fine"] osc1_fine: FloatParam,
    #[id = "osc1_width"] osc1_width: FloatParam,
    #[id = "osc1_pwm"] osc1_pwm: FloatParam,
    #[id = "osc1_lfo"] osc1_lfo: FloatParam,
    #[id = "osc1_sub"] osc1_sub: FloatParam,
    #[id = "osc1_sub_kind"] osc1_sub_kind: IntParam,
    #[id = "osc2"] osc2: IntParam,
    #[id = "osc2_wave"] osc2_wave: IntParam,
    #[id = "osc2_semi"] osc2_semi: IntParam,
    #[id = "osc2_fine"] osc2_fine: FloatParam,
    #[id = "osc2_width"] osc2_width: FloatParam,
    #[id = "osc2_pwm"] osc2_pwm: FloatParam,
    #[id = "osc2_lfo"] osc2_lfo: FloatParam,
    #[id = "osc2_sub"] osc2_sub: FloatParam,
    #[id = "osc2_sub_kind"] osc2_sub_kind: IntParam,
    #[id = "osc2_sync"] osc2_sync: IntParam,
    #[id = "mix1"] mix1: FloatParam,
    #[id = "mix2"] mix2: FloatParam,
    #[id = "ring"] ring: FloatParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "noise_colour"] noise_colour: IntParam,
    #[id = "drive"] drive: FloatParam,
    #[id = "hpf"] hpf: IntParam,
    #[id = "hpf_freq"] hpf_freq: FloatParam,
    #[id = "hpf_pos"] hpf_pos: IntParam,
    #[id = "filter"] filter: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "filter_env"] filter_env: FloatParam,
    #[id = "filter_lfo"] filter_lfo: FloatParam,
    #[id = "filter_key"] filter_key: FloatParam,
    #[id = "env1"] env1: IntParam,
    #[id = "env1_a"] env1_a: FloatParam,
    #[id = "env1_d"] env1_d: FloatParam,
    #[id = "env1_s"] env1_s: FloatParam,
    #[id = "env1_r"] env1_r: FloatParam,
    #[id = "env1_tail"] env1_tail: IntParam,
    #[id = "env2"] env2: IntParam,
    #[id = "env2_a"] env2_a: FloatParam,
    #[id = "env2_d"] env2_d: FloatParam,
    #[id = "env2_s"] env2_s: FloatParam,
    #[id = "env2_r"] env2_r: FloatParam,
    #[id = "env2_tail"] env2_tail: IntParam,
    #[id = "lfo"] lfo: IntParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_wave"] lfo_wave: IntParam,
    #[id = "lfo_delay"] lfo_delay: FloatParam,
    #[id = "sh"] sh: IntParam,
    #[id = "sh_rate"] sh_rate: FloatParam,
    #[id = "sh_source"] sh_source: IntParam,
    #[id = "sh_trigger"] sh_trigger: IntParam,
    #[id = "sh_lag"] sh_lag: FloatParam,
    #[id = "amp"] amp: IntParam,
    #[id = "amp_drive"] amp_drive: FloatParam,
    #[id = "amp_velocity"] amp_velocity: FloatParam,
    #[id = "chorus"] chorus: IntParam,
    #[id = "chorus_set"] chorus_set: IntParam,
    #[id = "m1_from"] m1_from: IntParam,
    #[id = "m1_to"] m1_to: IntParam,
    #[id = "m1_amount"] m1_amount: FloatParam,
    #[id = "m2_from"] m2_from: IntParam,
    #[id = "m2_to"] m2_to: IntParam,
    #[id = "m2_amount"] m2_amount: FloatParam,
    #[id = "m3_from"] m3_from: IntParam,
    #[id = "m3_to"] m3_to: IntParam,
    #[id = "m3_amount"] m3_amount: FloatParam,
    #[id = "m4_from"] m4_from: IntParam,
    #[id = "m4_to"] m4_to: IntParam,
    #[id = "m4_amount"] m4_amount: FloatParam,
    #[id = "m5_from"] m5_from: IntParam,
    #[id = "m5_to"] m5_to: IntParam,
    #[id = "m5_amount"] m5_amount: FloatParam,
    #[id = "m6_from"] m6_from: IntParam,
    #[id = "m6_to"] m6_to: IntParam,
    #[id = "m6_amount"] m6_amount: FloatParam,
    #[id = "osc1_ratio"] osc1_ratio: IntParam,
    #[id = "osc1_ratio_fine"] osc1_ratio_fine: IntParam,
    #[id = "osc1_index"] osc1_index: FloatParam,
    #[id = "osc1_feedback"] osc1_feedback: FloatParam,
    #[id = "osc1_index_a"] osc1_index_a: FloatParam,
    #[id = "osc1_index_d"] osc1_index_d: FloatParam,
    #[id = "osc1_index_s"] osc1_index_s: FloatParam,
    #[id = "osc2_ratio"] osc2_ratio: IntParam,
    #[id = "osc2_ratio_fine"] osc2_ratio_fine: IntParam,
    #[id = "osc2_index"] osc2_index: FloatParam,
    #[id = "osc2_feedback"] osc2_feedback: FloatParam,
    #[id = "osc2_index_a"] osc2_index_a: FloatParam,
    #[id = "osc2_index_d"] osc2_index_d: FloatParam,
    #[id = "osc2_index_s"] osc2_index_s: FloatParam,
    #[id = "hpf_peak"] hpf_peak: FloatParam,
    #[id = "pair_freq"] pair_freq: FloatParam,
    #[id = "pair_res"] pair_res: FloatParam,
    #[id = "rm"] rm: IntParam,
    #[id = "rm_mix"] rm_mix: FloatParam,
    #[id = "rm_speed"] rm_speed: FloatParam,
    #[id = "rm_depth"] rm_depth: FloatParam,
    #[id = "rm_a"] rm_a: FloatParam,
    #[id = "rm_d"] rm_d: FloatParam,
}

/// The names of a slot's parts, by number.
macro_rules! names {
    ($($name:ident: $n:expr => $of:expr;)*) => { $(static $name: LazyLock<Vec<&'static str>> = LazyLock::new(|| (0..$n).map($of).collect());)* };
}
fn part(from: &'static str) -> &'static str {
    if from.is_empty() { "Off" } else { from }
}
names! {
    OSC_NAMES: OSCILLATORS.len() => |i| part(OSCILLATORS[i].from);
    HPF_NAMES: HIGH_PASSES.len() => |i| part(HIGH_PASSES[i].from);
    FILTER_NAMES: FILTERS.len() => |i| part(FILTERS[i].from);
    ENV_NAMES: ENVELOPES.len() => |i| part(ENVELOPES[i].from);
    LFO_NAMES: LFOS.len() => |i| part(LFOS[i].from);
    SH_NAMES: SAMPLERS.len() => |i| part(SAMPLERS[i].from);
    RING_NAMES: RING_MODS.len() => |i| part(RING_MODS[i].from);
    AMP_NAMES: AMPS.len() => |i| part(AMPS[i].from);
    CHORUS_NAMES: CHORUSES.len() => |i| part(CHORUSES[i].from);
    WAVE_NAMES: Wave::ALL.len() => |i| Wave::ALL[i].name();
    LFO_WAVE_NAMES: LfoWave::ALL.len() => |i| LfoWave::ALL[i].name();
}
const MODES: &[&str] = &["Poly", "Mono", "Unison"];
const SUBS: &[&str] = &["-1 Oct", "-2 Oct", "-2 Pulse"];
const COLOURS: &[&str] = &["White", "Pink"];
const POSITIONS: &[&str] = &["0", "1", "2", "3"];
const TAILS: &[&str] = &["Stop", "Decay"];
const SH_SOURCES: &[&str] = &["Noise", "Osc 1", "Osc 2"];
const TRIGGERS: &[&str] = &["LFO", "Key"];
const SETTINGS: &[&str] = &["I", "II", "I+II"];
const SOURCES: &[&str] = &["Off", "LFO", "LFO x Wheel", "S&H", "Env 1", "Env 2", "Velocity", "Key", "Wheel", "Osc 1", "Osc 2", "Noise", "Pressure"];
const DESTINATIONS: &[&str] = &[
    "Off", "Pitch 1+2", "Pitch 1", "Pitch 2", "Width", "Cutoff", "Resonance", "High-pass", "Osc 1", "Osc 2", "Ring Mod", "Noise", "Amp", "Pan", "Index 1", "Index 2", "Filter HP",
];
const MATRIX: [[Ix; 3]; voice::ROWS] = [
    [Ix::m1_from, Ix::m1_to, Ix::m1_amount], [Ix::m2_from, Ix::m2_to, Ix::m2_amount], [Ix::m3_from, Ix::m3_to, Ix::m3_amount],
    [Ix::m4_from, Ix::m4_to, Ix::m4_amount], [Ix::m5_from, Ix::m5_to, Ix::m5_amount], [Ix::m6_from, Ix::m6_to, Ix::m6_amount],
];

fn stage(name: &str, default: f32) -> FloatParam {
    time(name, default, 0.001, 15.0, 5.0)
}
fn frequency(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor: FloatRange::skew_factor(-2.2) })
        .with_unit(" Hz")
        .with_value_to_string(Arc::new(|v| if v < 100.0 { format!("{v:.1}") } else { format!("{v:.0}") }))
}
/// -1..1, shown as -10 to 10.
fn both_ways(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:+.1}", v * 10.0)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
}
fn decibels(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max }).with_unit(" dB").with_value_to_string(formatters::v2s_f32_rounded(1))
}

/// An operator's level as on Digi-83, 0 to 99.
fn level(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0}", v * 99.0)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 99.0)))
}
/// Digi-83's two controls for an operator's pitch: a half or a whole number, and up to 99 % more.
fn ratio(name: &str, default: i32) -> IntParam {
    IntParam::new(name, default, IntRange::Linear { min: 0, max: 31 })
        .with_value_to_string(Arc::new(|v| if v == 0 { "0.5".to_string() } else { v.to_string() }))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().filter(|v| *v == 0.5 || v.fract() == 0.0).map(|v| v as i32)))
}
fn ratio_fine(name: &str) -> IntParam {
    IntParam::new(name, 0, IntRange::Linear { min: 0, max: 99 })
        .with_value_to_string(Arc::new(|v| format!("x1.{v:02}")))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim();
            let v = s.trim_start_matches('x').parse::<f32>().ok()?;
            Some(if s.contains(['x', '.']) { ((v - 1.0) * 100.0).round() as i32 } else { v as i32 })
        }))
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            volume: amount("Volume", 0.7),
            tune: cents("Tune", 50.0),
            mode: choice("Mode", 0, MODES),
            glide: time("Glide", 0.0, 0.0, 5.0, 4.0),
            detune: amount("Unison Detune", 0.4),
            spread: amount("Pan Spread", 0.3),
            drift: amount("Drift", 0.2),
            bend: semitones("Bend Range", 2, 0, 24),
            osc1: choice("Osc 1 Part", 0, &OSC_NAMES),
            osc1_wave: choice("Osc 1 Wave", 0, &WAVE_NAMES),
            osc1_semi: semitones("Osc 1 Pitch", 0, -24, 24),
            osc1_fine: cents("Osc 1 Fine", 50.0),
            osc1_width: amount("Osc 1 Width", 0.0),
            osc1_pwm: amount("Osc 1 Width LFO", 0.0),
            osc1_lfo: amount("Osc 1 Pitch LFO", 0.0),
            osc1_sub: amount("Osc 1 Sub", 0.0),
            osc1_sub_kind: choice("Osc 1 Sub Wave", 0, SUBS),
            osc2: choice("Osc 2 Part", 1, &OSC_NAMES),
            osc2_wave: choice("Osc 2 Wave", 0, &WAVE_NAMES),
            osc2_semi: semitones("Osc 2 Pitch", 0, -24, 24),
            osc2_fine: cents("Osc 2 Fine", 50.0),
            osc2_width: amount("Osc 2 Width", 0.0),
            osc2_pwm: amount("Osc 2 Width LFO", 0.0),
            osc2_lfo: amount("Osc 2 Pitch LFO", 0.0),
            osc2_sub: amount("Osc 2 Sub", 0.0),
            osc2_sub_kind: choice("Osc 2 Sub Wave", 0, SUBS),
            osc2_sync: button("Osc 2 Sync", false),
            mix1: amount("Osc 1 Level", 0.8),
            mix2: amount("Osc 2 Level", 0.0),
            ring: amount("Ring Mod Level", 0.0),
            noise: amount("Noise Level", 0.0),
            noise_colour: choice("Noise Colour", 0, COLOURS),
            drive: decibels("Drive", 0.0, -12.0, 18.0),
            hpf: choice("High-pass Part", 0, &HPF_NAMES),
            hpf_freq: frequency("High-pass Cutoff", 16.0, 16.0, 5000.0),
            hpf_pos: choice("High-pass Position", 0, POSITIONS),
            filter: choice("Filter Part", 0, &FILTER_NAMES),
            cutoff: frequency("Cutoff", 2000.0, 16.0, 20000.0),
            resonance: amount("Resonance", 0.1),
            filter_env: both_ways("Filter Env 1", 0.25),
            filter_lfo: amount("Filter LFO", 0.0),
            filter_key: percent("Filter Keyboard", 0.5),
            env1: choice("Env 1 Part", 0, &ENV_NAMES),
            env1_a: stage("Env 1 Attack", 0.003),
            env1_d: stage("Env 1 Decay", 0.6),
            env1_s: amount("Env 1 Sustain", 0.4),
            env1_r: stage("Env 1 Release", 0.4),
            env1_tail: choice("Env 1 Ending", 1, TAILS),
            env2: choice("Env 2 Part", 0, &ENV_NAMES),
            env2_a: stage("Env 2 Attack", 0.003),
            env2_d: stage("Env 2 Decay", 0.8),
            env2_s: amount("Env 2 Sustain", 0.8),
            env2_r: stage("Env 2 Release", 0.3),
            env2_tail: choice("Env 2 Ending", 1, TAILS),
            lfo: choice("LFO Part", 0, &LFO_NAMES),
            lfo_rate: hertz("LFO Rate", 5.5, 0.05, 50.0, 6.0),
            lfo_wave: choice("LFO Wave", 0, &LFO_WAVE_NAMES),
            lfo_delay: amount("LFO Delay", 0.0),
            sh: choice("S&H Part", 0, &SH_NAMES),
            sh_rate: hertz("S&H Rate", 7.0, 0.5, 30.0, 3.0),
            sh_source: choice("S&H Source", 0, SH_SOURCES),
            sh_trigger: choice("S&H Trigger", 0, TRIGGERS),
            sh_lag: time("S&H Lag", 0.0005, 0.0005, 0.5, 3.0),
            amp: choice("Amp Part", 0, &AMP_NAMES),
            amp_drive: amount("Amp Level", 0.5),
            amp_velocity: amount("Amp Velocity", 0.5),
            chorus: choice("Chorus Part", 0, &CHORUS_NAMES),
            chorus_set: choice("Chorus Setting", 0, SETTINGS),
            m1_from: choice("Matrix 1 Source", 2, SOURCES),
            m1_to: choice("Matrix 1 Destination", 1, DESTINATIONS),
            m1_amount: both_ways("Matrix 1 Amount", 0.1),
            m2_from: choice("Matrix 2 Source", 0, SOURCES),
            m2_to: choice("Matrix 2 Destination", 0, DESTINATIONS),
            m2_amount: both_ways("Matrix 2 Amount", 0.0),
            m3_from: choice("Matrix 3 Source", 0, SOURCES),
            m3_to: choice("Matrix 3 Destination", 0, DESTINATIONS),
            m3_amount: both_ways("Matrix 3 Amount", 0.0),
            m4_from: choice("Matrix 4 Source", 0, SOURCES),
            m4_to: choice("Matrix 4 Destination", 0, DESTINATIONS),
            m4_amount: both_ways("Matrix 4 Amount", 0.0),
            m5_from: choice("Matrix 5 Source", 0, SOURCES),
            m5_to: choice("Matrix 5 Destination", 0, DESTINATIONS),
            m5_amount: both_ways("Matrix 5 Amount", 0.0),
            m6_from: choice("Matrix 6 Source", 0, SOURCES),
            m6_to: choice("Matrix 6 Destination", 0, DESTINATIONS),
            m6_amount: both_ways("Matrix 6 Amount", 0.0),
            osc1_ratio: ratio("Osc 1 Ratio", 1),
            osc1_ratio_fine: ratio_fine("Osc 1 Ratio Fine"),
            osc1_index: level("Osc 1 Index", 0.7),
            osc1_feedback: amount("Osc 1 Feedback", 0.0),
            osc1_index_a: stage("Osc 1 Index Attack", 0.001),
            osc1_index_d: stage("Osc 1 Index Decay", 1.0),
            osc1_index_s: level("Osc 1 Index Sustain", 0.8),
            osc2_ratio: ratio("Osc 2 Ratio", 1),
            osc2_ratio_fine: ratio_fine("Osc 2 Ratio Fine"),
            osc2_index: level("Osc 2 Index", 0.7),
            osc2_feedback: amount("Osc 2 Feedback", 0.0),
            osc2_index_a: stage("Osc 2 Index Attack", 0.001),
            osc2_index_d: stage("Osc 2 Index Decay", 1.0),
            osc2_index_s: level("Osc 2 Index Sustain", 0.8),
            hpf_peak: amount("High-pass Resonance", 0.0),
            pair_freq: frequency("Filter HP Cutoff", 60.0, 16.0, 10000.0),
            pair_res: amount("Filter HP Resonance", 0.0),
            rm: choice("Ring Modulator Part", 0, &RING_NAMES),
            rm_mix: amount("Ring Modulator Mix", 0.5),
            // the ranges of Twin-77's levers
            rm_speed: hertz("Ring Modulator Speed", 60.0, 0.22, 198.0, 6.8),
            rm_depth: amount("Ring Modulator Depth", 0.0),
            rm_a: time("Ring Modulator Attack", 0.001, 0.001, 1.0, 5.0),
            rm_d: time("Ring Modulator Decay", 0.3, 0.01, 10.0, 5.0),
        }
    }
}

struct Frankensynth26;

impl Instrument for Frankensynth26 {
    const NAME: &'static str = "Frankensynth-26";
    const CLAP_ID: &'static str = "dev.dpvy.frankensynth26";
    const DESCRIPTION: &'static str = "Eight-voice synth built from the parts of the others";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::env1_a as usize, Ix::env1_d as usize, Ix::env1_s as usize, Ix::env1_r as usize,
        Ix::env2_a as usize, Ix::env2_d as usize, Ix::env2_s as usize, Ix::env2_r as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::filter_env as usize, Ix::drive as usize,
        Ix::mix1 as usize, Ix::mix2 as usize, Ix::ring as usize, Ix::lfo_rate as usize,
    ];
    const JACKS: &'static [Jack] = JACKS;
    type Params = SynthParams;
    type Engine = Frankensynth;

    fn panel() -> Panel {
        face::panel()
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        let mut osc = |[part, wave, semi, fine, width, pwm, vibrato, sub, kind]: [Ix; 9], [coarse, more, index, feedback, attack, decay, sustain]: [Ix; 7]| Oscillating {
            part: v(part) as usize,
            tune: v(semi) + 0.01 * v(fine),
            wave: Wave::ALL[(v(wave) as usize).min(Wave::ALL.len() - 1)],
            width: v(width),
            width_lfo: v(pwm),
            pitch_lfo: v(vibrato),
            sub: v(sub),
            sub_kind: [Sub::Oct1, Sub::Oct2, Sub::Oct2Pulse][(v(kind) as usize).min(2)],
            pair: PairSet {
                ratio: v(coarse).max(0.5) * (1.0 + 0.01 * v(more)),
                index: v(index),
                feedback: v(feedback),
                env: IndexEnvelope { attack_s: v(attack), decay_s: v(decay), sustain: v(sustain) },
            },
            sync: false,
        };
        let one = osc([Ix::osc1, Ix::osc1_wave, Ix::osc1_semi, Ix::osc1_fine, Ix::osc1_width, Ix::osc1_pwm, Ix::osc1_lfo, Ix::osc1_sub, Ix::osc1_sub_kind],
            [Ix::osc1_ratio, Ix::osc1_ratio_fine, Ix::osc1_index, Ix::osc1_feedback, Ix::osc1_index_a, Ix::osc1_index_d, Ix::osc1_index_s]);
        let two = osc([Ix::osc2, Ix::osc2_wave, Ix::osc2_semi, Ix::osc2_fine, Ix::osc2_width, Ix::osc2_pwm, Ix::osc2_lfo, Ix::osc2_sub, Ix::osc2_sub_kind],
            [Ix::osc2_ratio, Ix::osc2_ratio_fine, Ix::osc2_index, Ix::osc2_feedback, Ix::osc2_index_a, Ix::osc2_index_d, Ix::osc2_index_s]);
        let two = Oscillating { sync: v(Ix::osc2_sync) > 0.5, ..two };
        let mut env = |[part, a, d, s, r, tail]: [Ix; 6]| {
            let adsr = Adsr { attack_s: v(a), decay_s: v(d), sustain: v(s), release_s: v(r) };
            (v(part) as usize, EnvelopeSet { adsr, tail: v(tail) > 0.5 })
        };
        let env = [
            env([Ix::env1, Ix::env1_a, Ix::env1_d, Ix::env1_s, Ix::env1_r, Ix::env1_tail]),
            env([Ix::env2, Ix::env2_a, Ix::env2_d, Ix::env2_s, Ix::env2_r, Ix::env2_tail]),
        ];
        let rows = MATRIX.map(|[from, to, amount]| (
            Origin::ALL[(v(from) as usize).min(Origin::ALL.len() - 1)],
            Target::ALL[(v(to) as usize).min(Target::ALL.len() - 1)],
            v(amount),
        ));
        Patch {
            volume: v(Ix::volume),
            tune_cents: v(Ix::tune),
            mode: [Mode::Poly, Mode::Mono, Mode::Unison][(v(Ix::mode) as usize).min(2)],
            glide_s: v(Ix::glide),
            detune: v(Ix::detune),
            spread: v(Ix::spread),
            drift: v(Ix::drift),
            bend: v(Ix::bend),
            osc: [one, two],
            level: [v(Ix::mix1), v(Ix::mix2)],
            ring: v(Ix::ring),
            noise: v(Ix::noise),
            pink: v(Ix::noise_colour) > 0.5,
            drive_db: v(Ix::drive),
            high_pass: v(Ix::hpf) as usize,
            high_hz: v(Ix::hpf_freq),
            high_step: v(Ix::hpf_pos) as usize,
            high_peak: v(Ix::hpf_peak),
            filter: v(Ix::filter) as usize,
            cutoff_hz: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            pair_hz: v(Ix::pair_freq),
            pair_resonance: v(Ix::pair_res),
            filter_env: v(Ix::filter_env),
            filter_lfo: v(Ix::filter_lfo),
            filter_key: v(Ix::filter_key),
            env,
            lfo: v(Ix::lfo) as usize,
            lfo_hz: v(Ix::lfo_rate),
            lfo_wave: LfoWave::ALL[(v(Ix::lfo_wave) as usize).min(LfoWave::ALL.len() - 1)],
            lfo_delay: v(Ix::lfo_delay),
            sampler: v(Ix::sh) as usize,
            sample_hz: v(Ix::sh_rate),
            sample_source: [Source::Noise, Source::Osc1, Source::Osc2][(v(Ix::sh_source) as usize).min(2)],
            sample_by_key: v(Ix::sh_trigger) > 0.5,
            sample_lag_s: v(Ix::sh_lag),
            ring_part: v(Ix::rm) as usize,
            ring_set: RingSet { mix: v(Ix::rm_mix), log_hz: v(Ix::rm_speed).log2(), depth: v(Ix::rm_depth), attack_s: v(Ix::rm_a), decay_s: v(Ix::rm_d) },
            amp: v(Ix::amp) as usize,
            amp_drive: v(Ix::amp_drive),
            velocity: v(Ix::amp_velocity),
            chorus: v(Ix::chorus) as usize,
            chorus_setting: v(Ix::chorus_set) as usize,
            rows,
        }
    }
}

synth_plugin::export!(Frankensynth26);

#[cfg(test)]
mod tests;
