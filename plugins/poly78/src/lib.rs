//! Poly-78, a five-voice synth plug-in in the style of the Prophet-5: parameters and the panel's layout.

mod voice;

use nih_plug::prelude::*;
use synth_dsp::env::Adsr;
use synth_panel::{BLACK, Color32, Control, Kind, Panel, Section, Wave};
use synth_plugin::{Instrument, Synth, controls::*};
use voice::{Patch, Poly, Track};

synth_plugin::params!(
    pm_env, pm_b, pm_freq, pm_width, pm_filter,
    a_freq, a_saw, a_pulse, a_width, sync,
    b_freq, b_fine, b_saw, b_tri, b_pulse, b_width, b_low, b_key,
    mix_a, mix_b, mix_noise,
    lfo_rate, lfo_amt, lfo_saw, lfo_tri, lfo_square,
    wheel_mix, wheel_a, wheel_b, wheel_width_a, wheel_width_b, wheel_filter,
    cutoff, resonance, env_amt, track, vel_filter, f_attack, f_decay, f_sustain, f_release,
    attack, decay, sustain, release, vel_amp,
    glide, unison, detune, release_on, voices, vintage, spread, bend_range, tune, volume,
);

#[derive(Params)]
struct SynthParams {
    #[id = "pm_env"] pm_env: FloatParam,
    #[id = "pm_b"] pm_b: FloatParam,
    #[id = "pm_freq"] pm_freq: IntParam,
    #[id = "pm_width"] pm_width: IntParam,
    #[id = "pm_filter"] pm_filter: IntParam,
    #[id = "a_freq"] a_freq: IntParam,
    #[id = "a_saw"] a_saw: IntParam,
    #[id = "a_pulse"] a_pulse: IntParam,
    #[id = "a_width"] a_width: FloatParam,
    #[id = "sync"] sync: IntParam,
    #[id = "b_freq"] b_freq: IntParam,
    #[id = "b_fine"] b_fine: FloatParam,
    #[id = "b_saw"] b_saw: IntParam,
    #[id = "b_tri"] b_tri: IntParam,
    #[id = "b_pulse"] b_pulse: IntParam,
    #[id = "b_width"] b_width: FloatParam,
    #[id = "b_low"] b_low: IntParam,
    #[id = "b_key"] b_key: IntParam,
    #[id = "mix_a"] mix_a: FloatParam,
    #[id = "mix_b"] mix_b: FloatParam,
    #[id = "mix_noise"] mix_noise: FloatParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_amt"] lfo_amt: FloatParam,
    #[id = "lfo_saw"] lfo_saw: IntParam,
    #[id = "lfo_tri"] lfo_tri: IntParam,
    #[id = "lfo_square"] lfo_square: IntParam,
    #[id = "wheel_mix"] wheel_mix: FloatParam,
    #[id = "wheel_a"] wheel_a: IntParam,
    #[id = "wheel_b"] wheel_b: IntParam,
    #[id = "wheel_width_a"] wheel_width_a: IntParam,
    #[id = "wheel_width_b"] wheel_width_b: IntParam,
    #[id = "wheel_filter"] wheel_filter: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "track"] track: IntParam,
    #[id = "vel_filter"] vel_filter: IntParam,
    #[id = "f_attack"] f_attack: FloatParam,
    #[id = "f_decay"] f_decay: FloatParam,
    #[id = "f_sustain"] f_sustain: FloatParam,
    #[id = "f_release"] f_release: FloatParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "release"] release: FloatParam,
    #[id = "vel_amp"] vel_amp: IntParam,
    #[id = "glide"] glide: FloatParam,
    #[id = "unison"] unison: IntParam,
    #[id = "detune"] detune: FloatParam,
    #[id = "release_on"] release_on: IntParam,
    #[id = "voices"] voices: IntParam,
    #[id = "vintage"] vintage: FloatParam,
    #[id = "spread"] spread: FloatParam,
    #[id = "bend_range"] bend_range: IntParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "volume"] volume: FloatParam,
}

const TRACKS: &[&str] = &["Off", "Half", "Full"];
const COUNTS: &[&str] = &["5", "10"];

/// The service manual's test has attack and decay at about 1 s with the knob at 6, which this scale gives.
fn stage(name: &str, default: f32) -> FloatParam {
    time(name, default, 0.0015, 20.0, 5.87)
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            pm_env: amount("Poly-Mod Filt Env", 0.0),
            pm_b: amount("Poly-Mod Osc B", 0.0),
            pm_freq: button("Poly-Mod > Freq A", false),
            pm_width: button("Poly-Mod > PW A", false),
            pm_filter: button("Poly-Mod > Filter", false),
            a_freq: semitones("Osc A Freq", 0, -24, 24),
            a_saw: button("Osc A Saw", true),
            a_pulse: button("Osc A Pulse", false),
            a_width: amount("Osc A Width", 0.5),
            sync: button("Osc A Sync", false),
            b_freq: semitones("Osc B Freq", 0, -24, 24),
            b_fine: amount("Osc B Fine", 0.06),
            b_saw: button("Osc B Saw", true),
            b_tri: button("Osc B Triangle", false),
            b_pulse: button("Osc B Pulse", false),
            b_width: amount("Osc B Width", 0.5),
            b_low: button("Osc B Lo Freq", false),
            b_key: button("Osc B Keyboard", true),
            mix_a: amount("Mix Osc A", 0.8),
            mix_b: amount("Mix Osc B", 0.8),
            mix_noise: amount("Mix Noise", 0.0),
            lfo_rate: hertz("LFO Rate", 5.5, 0.05, 50.0, 6.0),
            lfo_amt: amount("LFO Initial Amount", 0.0),
            lfo_saw: button("LFO Saw", false),
            lfo_tri: button("LFO Triangle", true),
            lfo_square: button("LFO Square", false),
            wheel_mix: amount("Wheel-Mod Source Mix", 0.0),
            wheel_a: button("Wheel-Mod > Freq A", true),
            wheel_b: button("Wheel-Mod > Freq B", true),
            wheel_width_a: button("Wheel-Mod > PW A", false),
            wheel_width_b: button("Wheel-Mod > PW B", false),
            wheel_filter: button("Wheel-Mod > Filter", false),
            cutoff: amount("Cutoff", 0.5),
            resonance: amount("Resonance", 0.1),
            env_amt: amount("Filter Env Amount", 0.35),
            track: choice("Filter Keyboard", 1, TRACKS),
            vel_filter: button("Velocity > Filter", false),
            f_attack: stage("Filter Attack", 0.003),
            f_decay: stage("Filter Decay", 0.8),
            f_sustain: amount("Filter Sustain", 0.4),
            f_release: stage("Filter Release", 0.5),
            attack: stage("Amp Attack", 0.003),
            decay: stage("Amp Decay", 0.8),
            sustain: amount("Amp Sustain", 0.8),
            release: stage("Amp Release", 0.4),
            vel_amp: button("Velocity > Amp", true),
            glide: time("Glide", 0.0, 0.0, 5.0, 4.0),
            unison: button("Unison", false),
            detune: amount("Unison Detune", 0.3),
            release_on: button("Release Switch", true),
            voices: choice("Voices", 0, COUNTS),
            vintage: amount("Vintage", 0.25),
            spread: amount("Spread", 0.0),
            bend_range: semitones("Bend Range", 2, 0, 12),
            tune: cents("Master Tune", 100.0),
            volume: amount("Volume", 0.8),
        }
    }
}

struct Poly78;

impl Instrument for Poly78 {
    const NAME: &'static str = "Poly-78";
    const CLAP_ID: &'static str = "dev.dpvy.poly78";
    const DESCRIPTION: &'static str = "Poly synth in the late-70s style";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::f_attack as usize, Ix::f_decay as usize, Ix::f_sustain as usize, Ix::f_release as usize,
        Ix::attack as usize, Ix::decay as usize, Ix::sustain as usize, Ix::release as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::mix_a as usize,
        Ix::mix_b as usize, Ix::lfo_rate as usize, Ix::pm_env as usize, Ix::pm_b as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        use Kind::{Button, Knob, Silver, Switch};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let wave = |ix: Ix, w| Control { index: ix as usize, label: "", kind: Kind::Wave(w) };
        let s = |title, controls| Section::new(title, Color32::from_rgb(0xf4, 0xf0, 0xe6), controls);
        // three lines of sections in four columns, placed as on the original
        const Y: [f32; 3] = [59.0, 187.0, 315.0];
        const H: f32 = 122.0;
        Panel {
            name: "Poly-78",
            tagline: "polyphonic synthesizer",
            size: (1304, 600),
            style: BLACK,
            rows: vec![vec![
                s("POLY-MOD", vec![
                    c(Ix::pm_env, "Filter Env", Knob), c(Ix::pm_b, "Osc B", Knob),
                    c(Ix::pm_freq, "Freq A", Button), c(Ix::pm_width, "PW A", Button), c(Ix::pm_filter, "Filter", Button),
                ]).group(2, 4, "DESTINATION").at(30.0, Y[0], 270.0, H),
                s("LFO", vec![
                    c(Ix::lfo_rate, "Frequency", Knob), c(Ix::lfo_amt, "Initial", Knob),
                    wave(Ix::lfo_saw, Wave::Saw), wave(Ix::lfo_tri, Wave::Triangle), wave(Ix::lfo_square, Wave::Pulse),
                ]).group(2, 4, "SHAPE").at(30.0, Y[1], 270.0, H),
                s("WHEEL-MOD", vec![
                    c(Ix::wheel_mix, "LFO/Noise", Knob), c(Ix::wheel_a, "Freq A", Button), c(Ix::wheel_b, "Freq B", Button),
                    c(Ix::wheel_width_a, "PW A", Button), c(Ix::wheel_width_b, "PW B", Button), c(Ix::wheel_filter, "Filter", Button),
                ]).group(1, 5, "DESTINATION").at(30.0, Y[2], 270.0, H),
                s("OSCILLATOR A", vec![
                    c(Ix::a_freq, "Frequency", Knob), wave(Ix::a_saw, Wave::Saw), wave(Ix::a_pulse, Wave::Pulse),
                    c(Ix::a_width, "Pulse Width", Knob), c(Ix::sync, "Sync", Button),
                ]).group(1, 2, "SHAPE").at(316.0, Y[0], 252.0, H),
                s("MIXER", vec![c(Ix::mix_a, "Osc A", Knob), c(Ix::mix_b, "Osc B", Knob), c(Ix::mix_noise, "Noise", Knob)])
                    .at(576.0, Y[0], 188.0, H),
                s("OSCILLATOR B", vec![
                    c(Ix::b_freq, "Frequency", Knob), c(Ix::b_fine, "Fine", Knob), wave(Ix::b_saw, Wave::Saw),
                    wave(Ix::b_tri, Wave::Triangle), wave(Ix::b_pulse, Wave::Pulse), c(Ix::b_width, "Pulse Width", Knob),
                    c(Ix::b_low, "Lo Freq", Button), c(Ix::b_key, "Kbd", Button),
                ]).group(2, 4, "SHAPE").at(316.0, Y[1], 448.0, H),
                s("", vec![c(Ix::glide, "Glide", Knob), c(Ix::unison, "Unison", Button), c(Ix::detune, "Detune", Knob)])
                    .at(316.0, Y[2], 200.0, H),
                s("VOICES", vec![
                    c(Ix::voices, "Number", Switch(COUNTS)), c(Ix::vintage, "Vintage", Knob), c(Ix::spread, "Spread", Knob),
                ]).at(524.0, Y[2], 240.0, H),
                s("FILTER", vec![
                    c(Ix::cutoff, "Cutoff", Knob), c(Ix::resonance, "Resonance", Knob), c(Ix::env_amt, "Env Amt", Knob),
                    c(Ix::track, "Keyboard", Switch(TRACKS)),
                    c(Ix::f_attack, "Attack", Knob), c(Ix::f_decay, "Decay", Knob), c(Ix::f_sustain, "Sustain", Knob),
                    c(Ix::f_release, "Release", Knob),
                ]).lines(2).at(772.0, Y[0], 254.0, Y[1] + H - Y[0]),
                s("PLAYING", vec![
                    c(Ix::vel_filter, "Filter", Button), c(Ix::vel_amp, "Amp", Button), c(Ix::release_on, "Release", Button),
                    c(Ix::bend_range, "Bend Range", Knob),
                ]).group(0, 1, "VELOCITY").at(772.0, Y[2], 254.0, H),
                s("", vec![c(Ix::tune, "Master Tune", Silver(true)), c(Ix::volume, "Volume", Silver(false))])
                    .at(1034.0, Y[0], 240.0, H),
                s("AMPLIFIER", vec![
                    c(Ix::attack, "Attack", Knob), c(Ix::decay, "Decay", Knob),
                    c(Ix::sustain, "Sustain", Knob), c(Ix::release, "Release", Knob),
                ]).at(1034.0, Y[1], 240.0, H),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! on { ($i:ident) => { v(Ix::$i) > 0.5 }; }
        Patch {
            a_freq: v(Ix::a_freq),
            a_saw: on!(a_saw),
            a_pulse: on!(a_pulse),
            a_width: v(Ix::a_width),
            sync: on!(sync),
            b_freq: v(Ix::b_freq),
            b_fine: v(Ix::b_fine),
            b_saw: on!(b_saw),
            b_tri: on!(b_tri),
            b_pulse: on!(b_pulse),
            b_width: v(Ix::b_width),
            b_low: on!(b_low),
            b_key: on!(b_key),
            mix_a: v(Ix::mix_a),
            mix_b: v(Ix::mix_b),
            mix_noise: v(Ix::mix_noise),
            cutoff: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            env_amt: v(Ix::env_amt),
            track: [Track::Off, Track::Half, Track::Full][(v(Ix::track) as usize).min(2)],
            filter_env: Adsr { attack_s: v(Ix::f_attack), decay_s: v(Ix::f_decay), sustain: v(Ix::f_sustain), release_s: v(Ix::f_release) },
            amp_env: Adsr { attack_s: v(Ix::attack), decay_s: v(Ix::decay), sustain: v(Ix::sustain), release_s: v(Ix::release) },
            vel_filter: on!(vel_filter),
            vel_amp: on!(vel_amp),
            pm_env: v(Ix::pm_env),
            pm_b: v(Ix::pm_b),
            pm_freq: on!(pm_freq),
            pm_width: on!(pm_width),
            pm_filter: on!(pm_filter),
            lfo_hz: v(Ix::lfo_rate),
            lfo_amt: v(Ix::lfo_amt),
            lfo_saw: on!(lfo_saw),
            lfo_tri: on!(lfo_tri),
            lfo_square: on!(lfo_square),
            wheel_mix: v(Ix::wheel_mix),
            wheel_a: on!(wheel_a),
            wheel_b: on!(wheel_b),
            wheel_width_a: on!(wheel_width_a),
            wheel_width_b: on!(wheel_width_b),
            wheel_filter: on!(wheel_filter),
            glide_s: v(Ix::glide),
            unison: on!(unison),
            detune: v(Ix::detune),
            release: on!(release_on),
            ten: on!(voices),
            vintage: v(Ix::vintage),
            spread: v(Ix::spread),
            tune_cents: v(Ix::tune),
            bend_range: v(Ix::bend_range),
            volume: v(Ix::volume),
        }
    }
}

nih_export_clap!(Synth<Poly78>);
clap_wrapper::export_auv2!();

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    Synth::<Poly78>::check_panel_and_presets();
}
