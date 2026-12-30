//! Frankensynth-26, an eight-voice synth plug-in built from the parts of the others: parameters and the panel's layout.

mod face;
mod voice;
mod wires;

use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use synth_dsp::{env::Adsr, fm::pair::{IndexEnvelope, PairSet}, osc::Sub, unit::{Cents, Hz, Secs, Semis}};
use synth_panel::Panel;
use synth_parts::*;
use synth_plugin::{Instrument, Jack, controls::signed, settings::*};
use voice::{Origin, Frankensynth, Mode, Oscillating, Patch, Target};
use wires::{J, JACKS};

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
const COLOURS: &[&str; 2] = &["White", "Pink"];
const POSITIONS: &[&str] = &["0", "1", "2", "3"];
const TAILS: &[&str; 2] = &["Stop", "Decay"];
const SH_SOURCES: &[&str] = &["Noise", "Osc 1", "Osc 2"];
const TRIGGERS: &[&str; 2] = &["LFO", "Key"];
const SETTINGS: &[&str] = &["I", "II", "I+II"];
const SOURCES: &[&str] = &["Off", "LFO", "LFO x Wheel", "S&H", "Env 1", "Env 2", "Velocity", "Key", "Wheel", "Osc 1", "Osc 2", "Noise", "Pressure"];
const DESTINATIONS: &[&str] = &[
    "Off", "Pitch 1+2", "Pitch 1", "Pitch 2", "Width", "Cutoff", "Resonance", "High-pass", "Osc 1", "Osc 2", "Ring Mod", "Noise", "Amp", "Pan", "Index 1", "Index 2", "Filter HP",
];
const MATRIX: [[Ix; 3]; voice::ROWS] = [
    [Ix::m1_from, Ix::m1_to, Ix::m1_amount], [Ix::m2_from, Ix::m2_to, Ix::m2_amount], [Ix::m3_from, Ix::m3_to, Ix::m3_amount],
    [Ix::m4_from, Ix::m4_to, Ix::m4_amount], [Ix::m5_from, Ix::m5_to, Ix::m5_amount], [Ix::m6_from, Ix::m6_to, Ix::m6_amount],
];

fn stage(name: &str, default: f32) -> Setting<Secs> {
    time(name, default, 0.001, 15.0, 5.0)
}
fn frequency(name: &str, default: f32, min: f32, max: f32) -> Setting<Hz> {
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor: FloatRange::skew_factor(-2.2) })
        .with_unit(" Hz")
        .with_value_to_string(Arc::new(|v| if v < 100.0 { format!("{v:.1}") } else { format!("{v:.0}") }))
        .into()
}
/// -1..1, shown as -10 to 10.
fn both_ways(name: &str, default: f32) -> Setting<f32> {
    FloatParam::new(name, default, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| signed(v * 10.0, 1)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
        .into()
}
fn decibels(name: &str, default: f32, min: f32, max: f32) -> Setting<f32> {
    FloatParam::new(name, default, FloatRange::Linear { min, max }).with_unit(" dB").with_value_to_string(formatters::v2s_f32_rounded(1)).into()
}

/// An operator's level as on Digi-Y83, 0 to 99.
fn level(name: &str, default: f32) -> Setting<f32> {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0}", v * 99.0)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 99.0)))
        .into()
}
/// Digi-Y83's two controls for an operator's pitch: a half or a whole number, and up to 99 % more.
fn ratio(name: &str, default: i32) -> Setting<usize> {
    IntParam::new(name, default, IntRange::Linear { min: 0, max: 31 })
        .with_value_to_string(Arc::new(|v| if v == 0 { "0.5".to_string() } else { v.to_string() }))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().filter(|v| *v == 0.5 || v.fract() == 0.0).map(|v| v as i32)))
        .into()
}
fn ratio_fine(name: &str) -> Setting<usize> {
    IntParam::new(name, 0, IntRange::Linear { min: 0, max: 99 })
        .with_value_to_string(Arc::new(|v| format!("x1.{v:02}")))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim();
            let v = s.trim_start_matches('x').parse::<f32>().ok()?;
            Some(if s.contains(['x', '.']) { ((v - 1.0) * 100.0).round() as i32 } else { v as i32 })
        }))
        .into()
}

synth_plugin::settings! {
    /// Every control as the panel has it. Where a part is chosen, it is the part's number.
    struct Controls {
        volume: f32 = amount("Volume", 0.7),
        tune: Cents = cents("Tune", 50.0),
        mode: Mode = choice("Mode", Mode::Poly, MODES),
        glide: Secs = time("Glide", 0.0, 0.0, 5.0, 4.0),
        detune: f32 = amount("Unison Detune", 0.4),
        spread: f32 = amount("Pan Spread", 0.3),
        drift: f32 = amount("Drift", 0.2),
        bend: Semis = semitones("Bend Range", 2, 0, 24),
        osc1: usize = pick("Osc 1 Part", 0, &OSC_NAMES),
        osc1_wave: Wave = choice("Osc 1 Wave", Wave::Saw, &WAVE_NAMES),
        osc1_semi: Semis = semitones("Osc 1 Pitch", 0, -24, 24),
        osc1_fine: Cents = cents("Osc 1 Fine", 50.0),
        osc1_width: f32 = amount("Osc 1 Width", 0.0),
        osc1_pwm: f32 = amount("Osc 1 Width LFO", 0.0),
        osc1_lfo: f32 = amount("Osc 1 Pitch LFO", 0.0),
        osc1_sub: f32 = amount("Osc 1 Sub", 0.0),
        osc1_sub_kind: Sub = choice("Osc 1 Sub Wave", Sub::Oct1, SUBS),
        osc2: usize = pick("Osc 2 Part", 1, &OSC_NAMES),
        osc2_wave: Wave = choice("Osc 2 Wave", Wave::Saw, &WAVE_NAMES),
        osc2_semi: Semis = semitones("Osc 2 Pitch", 0, -24, 24),
        osc2_fine: Cents = cents("Osc 2 Fine", 50.0),
        osc2_width: f32 = amount("Osc 2 Width", 0.0),
        osc2_pwm: f32 = amount("Osc 2 Width LFO", 0.0),
        osc2_lfo: f32 = amount("Osc 2 Pitch LFO", 0.0),
        osc2_sub: f32 = amount("Osc 2 Sub", 0.0),
        osc2_sub_kind: Sub = choice("Osc 2 Sub Wave", Sub::Oct1, SUBS),
        osc2_sync: bool = button("Osc 2 Sync", false),
        mix1: f32 = amount("Osc 1 Level", 0.8),
        mix2: f32 = amount("Osc 2 Level", 0.0),
        ring: f32 = amount("Ring Mod Level", 0.0),
        noise: f32 = amount("Noise Level", 0.0),
        noise_colour: bool = either("Noise Colour", false, COLOURS),
        drive: f32 = decibels("Drive", 0.0, -12.0, 18.0),
        hpf: usize = pick("High-pass Part", 0, &HPF_NAMES),
        hpf_freq: Hz = frequency("High-pass Cutoff", 16.0, 16.0, 5000.0),
        hpf_pos: usize = pick("High-pass Position", 0, POSITIONS),
        filter: usize = pick("Filter Part", 0, &FILTER_NAMES),
        cutoff: Hz = frequency("Cutoff", 2000.0, 16.0, 20000.0),
        resonance: f32 = amount("Resonance", 0.1),
        filter_env: f32 = both_ways("Filter Env 1", 0.25),
        filter_lfo: f32 = amount("Filter LFO", 0.0),
        filter_key: f32 = percent("Filter Keyboard", 0.5),
        env1: usize = pick("Env 1 Part", 0, &ENV_NAMES),
        env1_a: Secs = stage("Env 1 Attack", 0.003),
        env1_d: Secs = stage("Env 1 Decay", 0.6),
        env1_s: f32 = amount("Env 1 Sustain", 0.4),
        env1_r: Secs = stage("Env 1 Release", 0.4),
        env1_tail: bool = either("Env 1 Ending", true, TAILS),
        env2: usize = pick("Env 2 Part", 0, &ENV_NAMES),
        env2_a: Secs = stage("Env 2 Attack", 0.003),
        env2_d: Secs = stage("Env 2 Decay", 0.8),
        env2_s: f32 = amount("Env 2 Sustain", 0.8),
        env2_r: Secs = stage("Env 2 Release", 0.3),
        env2_tail: bool = either("Env 2 Ending", true, TAILS),
        lfo: usize = pick("LFO Part", 0, &LFO_NAMES),
        lfo_rate: Hz = hertz("LFO Rate", 5.5, 0.05, 50.0, 6.0),
        lfo_wave: LfoWave = choice("LFO Wave", LfoWave::Triangle, &LFO_WAVE_NAMES),
        lfo_delay: f32 = amount("LFO Delay", 0.0),
        sh: usize = pick("S&H Part", 0, &SH_NAMES),
        sh_rate: Hz = hertz("S&H Rate", 7.0, 0.5, 30.0, 3.0),
        sh_source: Source = choice("S&H Source", Source::Noise, SH_SOURCES),
        sh_trigger: bool = either("S&H Trigger", false, TRIGGERS),
        sh_lag: Secs = time("S&H Lag", 0.0005, 0.0005, 0.5, 3.0),
        amp: usize = pick("Amp Part", 0, &AMP_NAMES),
        amp_drive: f32 = amount("Amp Level", 0.5),
        amp_velocity: f32 = amount("Amp Velocity", 0.5),
        chorus: usize = pick("Chorus Part", 0, &CHORUS_NAMES),
        chorus_set: usize = pick("Chorus Setting", 0, SETTINGS),
        m1_from: Origin = choice("Matrix 1 Source", Origin::LfoWheel, SOURCES),
        m1_to: Target = choice("Matrix 1 Destination", Target::Pitch, DESTINATIONS),
        m1_amount: f32 = both_ways("Matrix 1 Amount", 0.1),
        m2_from: Origin = choice("Matrix 2 Source", Origin::Off, SOURCES),
        m2_to: Target = choice("Matrix 2 Destination", Target::Off, DESTINATIONS),
        m2_amount: f32 = both_ways("Matrix 2 Amount", 0.0),
        m3_from: Origin = choice("Matrix 3 Source", Origin::Off, SOURCES),
        m3_to: Target = choice("Matrix 3 Destination", Target::Off, DESTINATIONS),
        m3_amount: f32 = both_ways("Matrix 3 Amount", 0.0),
        m4_from: Origin = choice("Matrix 4 Source", Origin::Off, SOURCES),
        m4_to: Target = choice("Matrix 4 Destination", Target::Off, DESTINATIONS),
        m4_amount: f32 = both_ways("Matrix 4 Amount", 0.0),
        m5_from: Origin = choice("Matrix 5 Source", Origin::Off, SOURCES),
        m5_to: Target = choice("Matrix 5 Destination", Target::Off, DESTINATIONS),
        m5_amount: f32 = both_ways("Matrix 5 Amount", 0.0),
        m6_from: Origin = choice("Matrix 6 Source", Origin::Off, SOURCES),
        m6_to: Target = choice("Matrix 6 Destination", Target::Off, DESTINATIONS),
        m6_amount: f32 = both_ways("Matrix 6 Amount", 0.0),
        osc1_ratio: usize = ratio("Osc 1 Ratio", 1),
        osc1_ratio_fine: usize = ratio_fine("Osc 1 Ratio Fine"),
        osc1_index: f32 = level("Osc 1 Index", 0.7),
        osc1_feedback: f32 = amount("Osc 1 Feedback", 0.0),
        osc1_index_a: Secs = stage("Osc 1 Index Attack", 0.001),
        osc1_index_d: Secs = stage("Osc 1 Index Decay", 1.0),
        osc1_index_s: f32 = level("Osc 1 Index Sustain", 0.8),
        osc2_ratio: usize = ratio("Osc 2 Ratio", 1),
        osc2_ratio_fine: usize = ratio_fine("Osc 2 Ratio Fine"),
        osc2_index: f32 = level("Osc 2 Index", 0.7),
        osc2_feedback: f32 = amount("Osc 2 Feedback", 0.0),
        osc2_index_a: Secs = stage("Osc 2 Index Attack", 0.001),
        osc2_index_d: Secs = stage("Osc 2 Index Decay", 1.0),
        osc2_index_s: f32 = level("Osc 2 Index Sustain", 0.8),
        hpf_peak: f32 = amount("High-pass Resonance", 0.0),
        pair_freq: Hz = frequency("Filter HP Cutoff", 60.0, 16.0, 10000.0),
        pair_res: f32 = amount("Filter HP Resonance", 0.0),
        rm: usize = pick("Ring Modulator Part", 0, &RING_NAMES),
        rm_mix: f32 = amount("Ring Modulator Mix", 0.5),
        // the ranges of Twin-Y77's levers
        rm_speed: Hz = hertz("Ring Modulator Speed", 60.0, 0.22, 198.0, 6.8),
        rm_depth: f32 = amount("Ring Modulator Depth", 0.0),
        rm_a: Secs = time("Ring Modulator Attack", 0.001, 0.001, 1.0, 5.0),
        rm_d: Secs = time("Ring Modulator Decay", 0.3, 0.01, 10.0, 5.0),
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
        let c = Controls::read(read);
        macro_rules! osc {
            (part $part:ident, wave $wave:ident, tune $semi:ident $fine:ident, width $width:ident, width_lfo $pwm:ident, pitch_lfo $lfo:ident, sub $sub:ident $kind:ident,
                sync $sync:expr, ratio $ratio:ident $more:ident, index $index:ident, feedback $feedback:ident, env $attack:ident $decay:ident $sustain:ident) => {
                Oscillating {
                    part: c.$part,
                    tune: c.$semi + Semis::from(c.$fine),
                    wave: c.$wave,
                    width: c.$width,
                    width_lfo: c.$pwm,
                    pitch_lfo: c.$lfo,
                    sub: c.$sub,
                    sub_kind: c.$kind,
                    pair: PairSet {
                        ratio: (c.$ratio as f32).max(0.5) * (1.0 + 0.01 * c.$more as f32),
                        index: c.$index,
                        feedback: c.$feedback,
                        env: IndexEnvelope { attack_s: c.$attack.0, decay_s: c.$decay.0, sustain: c.$sustain },
                    },
                    sync: $sync,
                }
            };
        }
        let env = |attack: Secs, decay: Secs, sustain, release: Secs, tail| EnvelopeSet {
            adsr: Adsr { attack_s: attack.0, decay_s: decay.0, sustain, release_s: release.0 }, tail,
        };
        Patch {
            volume: c.volume,
            tune: c.tune,
            mode: c.mode,
            glide: c.glide,
            detune: c.detune,
            spread: c.spread,
            drift: c.drift,
            bend: c.bend,
            osc: [
                osc!(part osc1, wave osc1_wave, tune osc1_semi osc1_fine, width osc1_width, width_lfo osc1_pwm, pitch_lfo osc1_lfo, sub osc1_sub osc1_sub_kind,
                    sync false, ratio osc1_ratio osc1_ratio_fine, index osc1_index, feedback osc1_feedback, env osc1_index_a osc1_index_d osc1_index_s),
                osc!(part osc2, wave osc2_wave, tune osc2_semi osc2_fine, width osc2_width, width_lfo osc2_pwm, pitch_lfo osc2_lfo, sub osc2_sub osc2_sub_kind,
                    sync c.osc2_sync, ratio osc2_ratio osc2_ratio_fine, index osc2_index, feedback osc2_feedback, env osc2_index_a osc2_index_d osc2_index_s),
            ],
            level: [c.mix1, c.mix2],
            ring: c.ring,
            noise: c.noise,
            pink: c.noise_colour,
            drive_db: c.drive,
            high_pass: c.hpf,
            high: c.hpf_freq,
            high_step: c.hpf_pos,
            high_peak: c.hpf_peak,
            filter: c.filter,
            cutoff: c.cutoff,
            resonance: c.resonance,
            pair_high: c.pair_freq,
            pair_resonance: c.pair_res,
            filter_env: c.filter_env,
            filter_lfo: c.filter_lfo,
            filter_key: c.filter_key,
            env: [
                (c.env1, env(c.env1_a, c.env1_d, c.env1_s, c.env1_r, c.env1_tail)),
                (c.env2, env(c.env2_a, c.env2_d, c.env2_s, c.env2_r, c.env2_tail)),
            ],
            lfo: c.lfo,
            lfo_hz: c.lfo_rate.0,
            lfo_wave: c.lfo_wave,
            lfo_delay: c.lfo_delay,
            sampler: c.sh,
            sample_hz: c.sh_rate.0,
            sample_source: c.sh_source,
            sample_by_key: c.sh_trigger,
            sample_lag_s: c.sh_lag.0,
            ring_part: c.rm,
            ring_set: RingSet { mix: c.rm_mix, log_hz: c.rm_speed.0.log2(), depth: c.rm_depth, attack_s: c.rm_a.0, decay_s: c.rm_d.0 },
            amp: c.amp,
            amp_drive: c.amp_drive,
            velocity: c.amp_velocity,
            chorus: c.chorus,
            chorus_setting: c.chorus_set,
            rows: [
                (c.m1_from, c.m1_to, c.m1_amount), (c.m2_from, c.m2_to, c.m2_amount), (c.m3_from, c.m3_to, c.m3_amount),
                (c.m4_from, c.m4_to, c.m4_amount), (c.m5_from, c.m5_to, c.m5_amount), (c.m6_from, c.m6_to, c.m6_amount),
            ],
        }
    }
}

synth_plugin::export!(Frankensynth26);

#[cfg(test)]
mod tests;
