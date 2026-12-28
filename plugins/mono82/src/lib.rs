//! Mono-82, a mono synth plug-in: parameters, the panel's layout, and the glue between host, hardware and voice.

mod voice;

use nih_plug::prelude::*;
use synth_dsp::{env::Adsr, lfo::LfoShape, osc::Sub};
use synth_panel::{Color32, Control, Kind, Panel, STEEL, Section};
use synth_plugin::{Instrument, Synth, controls::*};
use voice::{Glide, Patch, PwmSource, Trigger, Voice};

synth_plugin::params!(
    lfo_rate, lfo_shape, range, tune, pitch_mod, width, pwm, pulse, saw, sub, noise, sub_mode, cutoff, resonance,
    env_amt, filter_mod, key_follow, vca_mode, velocity, trigger, attack, decay, sustain, release, glide_time,
    glide_mode, bend_range, volume,
);

#[derive(Params)]
struct SynthParams {
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_shape"] lfo_shape: IntParam,
    #[id = "range"] range: IntParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "pitch_mod"] pitch_mod: FloatParam,
    #[id = "width"] width: FloatParam,
    #[id = "pwm"] pwm: IntParam,
    #[id = "pulse"] pulse: FloatParam,
    #[id = "saw"] saw: FloatParam,
    #[id = "sub"] sub: FloatParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "sub_mode"] sub_mode: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "filter_mod"] filter_mod: FloatParam,
    #[id = "key_follow"] key_follow: FloatParam,
    #[id = "vca_mode"] vca_mode: IntParam,
    #[id = "velocity"] velocity: FloatParam,
    #[id = "trigger"] trigger: IntParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "release"] release: FloatParam,
    #[id = "glide_time"] glide_time: FloatParam,
    #[id = "glide_mode"] glide_mode: IntParam,
    #[id = "bend_range"] bend_range: IntParam,
    #[id = "volume"] volume: FloatParam,
}

const SHAPES: &[&str] = &["Tri", "Sqr", "Rnd", "Noise"];
const RANGES: &[&str] = &["16'", "8'", "4'", "2'"];
const PWMS: &[&str] = &["LFO", "Man", "Env"];
const SUBS: &[&str] = &["-1 oct", "-2 oct", "-2 pls"];
const VCAS: &[&str] = &["Env", "Gate"];
const TRIGGERS: &[&str] = &["G+Trig", "Gate", "LFO"];
const GLIDES: &[&str] = &["Off", "Auto", "On"];

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            lfo_rate: hertz("LFO Rate", 5.0, 0.1, 30.0, 3.03),
            lfo_shape: choice("LFO Shape", 0, SHAPES),
            range: choice("Range", 1, RANGES),
            tune: cents("Tune", 100.0),
            pitch_mod: amount("Pitch Mod", 0.0),
            width: amount("Pulse Width", 0.0),
            pwm: choice("PWM Source", 1, PWMS),
            pulse: amount("Pulse", 0.0),
            saw: amount("Saw", 0.8),
            sub: amount("Sub Osc", 0.0),
            noise: amount("Noise", 0.0),
            sub_mode: choice("Sub Mode", 0, SUBS),
            cutoff: amount("Cutoff", 0.6),
            resonance: amount("Resonance", 0.1),
            env_amt: amount("Filter Env", 0.2),
            filter_mod: amount("Filter Mod", 0.0),
            key_follow: amount("Key Follow", 0.5),
            vca_mode: choice("VCA Mode", 0, VCAS),
            velocity: amount("Velocity", 0.3),
            trigger: choice("Trigger", 0, TRIGGERS),
            attack: time("Attack", 0.002, 0.0015, 4.0, 4.6),
            decay: time("Decay", 0.4, 0.002, 10.0, 4.6),
            sustain: amount("Sustain", 0.6),
            release: time("Release", 0.12, 0.002, 10.0, 4.6),
            glide_time: time("Glide Time", 0.08, 0.0, 3.0, 4.6),
            glide_mode: choice("Glide Mode", 0, GLIDES),
            bend_range: semitones("Bend Range", 2, 0, 12),
            volume: amount("Volume", 0.8),
        }
    }
}

struct Mono82;

impl Instrument for Mono82 {
    const NAME: &'static str = "Mono-82";
    const CLAP_ID: &'static str = "dev.dpvy.mono82";
    const DESCRIPTION: &'static str = "Mono synth in the early-80s style";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::pulse as usize, Ix::saw as usize, Ix::sub as usize, Ix::noise as usize,
        Ix::attack as usize, Ix::decay as usize, Ix::sustain as usize, Ix::release as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::filter_mod as usize,
        Ix::lfo_rate as usize, Ix::pitch_mod as usize, Ix::width as usize, Ix::glide_time as usize,
    ];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{Fader, Knob, Switch};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let s = |title, (r, g, b), controls| Section { title, accent: Color32::from_rgb(r, g, b), controls };
        let (blue, rust, olive, plum) = ((0x2f, 0x5d, 0x7c), (0xb4, 0x4a, 0x26), (0x5f, 0x6b, 0x35), (0x6d, 0x3f, 0x5b));
        Panel {
            name: "Mono-82",
            size: (960, 560),
            style: STEEL,
            tagline: "monophonic synthesizer",
            rows: vec![
                vec![
                    s("MODULATOR", plum, vec![c(Ix::lfo_rate, "Rate", Fader), c(Ix::lfo_shape, "Shape", Switch(SHAPES))]),
                    s("OSCILLATOR", blue, vec![
                        c(Ix::tune, "Tune", Knob), c(Ix::range, "Range", Switch(RANGES)), c(Ix::pitch_mod, "Mod", Fader),
                        c(Ix::width, "Width", Fader), c(Ix::pwm, "PWM", Switch(PWMS)),
                    ]),
                    s("MIXER", olive, vec![
                        c(Ix::pulse, "Pulse", Fader), c(Ix::saw, "Saw", Fader), c(Ix::sub, "Sub", Fader),
                        c(Ix::noise, "Noise", Fader), c(Ix::sub_mode, "Sub osc", Switch(SUBS)),
                    ]),
                ],
                vec![
                    s("FILTER", rust, vec![
                        c(Ix::cutoff, "Freq", Fader), c(Ix::resonance, "Res", Fader), c(Ix::env_amt, "Env", Fader),
                        c(Ix::filter_mod, "Mod", Fader), c(Ix::key_follow, "Key", Fader),
                    ]),
                    s("ENVELOPE", blue, vec![
                        c(Ix::trigger, "Trigger", Switch(TRIGGERS)), c(Ix::attack, "A", Fader), c(Ix::decay, "D", Fader),
                        c(Ix::sustain, "S", Fader), c(Ix::release, "R", Fader),
                    ]),
                    s("AMP", olive, vec![c(Ix::vca_mode, "Source", Switch(VCAS)), c(Ix::velocity, "Velo", Fader)]),
                    s("PERFORM", plum, vec![
                        c(Ix::glide_mode, "Glide", Switch(GLIDES)), c(Ix::glide_time, "Time", Fader),
                        c(Ix::bend_range, "Bend", Knob), c(Ix::volume, "Volume", Knob),
                    ]),
                ],
            ],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        Patch {
            lfo_hz: v(Ix::lfo_rate),
            lfo_shape: [LfoShape::Triangle, LfoShape::Square, LfoShape::Random, LfoShape::Noise][v(Ix::lfo_shape) as usize & 3],
            range: v(Ix::range) - 1.0,
            tune_cents: v(Ix::tune),
            pitch_mod: v(Ix::pitch_mod),
            width: v(Ix::width),
            pwm: [PwmSource::Lfo, PwmSource::Manual, PwmSource::Env][(v(Ix::pwm) as usize).min(2)],
            pulse: v(Ix::pulse),
            saw: v(Ix::saw),
            sub: v(Ix::sub),
            noise: v(Ix::noise),
            sub_mode: [Sub::Oct1, Sub::Oct2, Sub::Oct2Pulse][(v(Ix::sub_mode) as usize).min(2)],
            cutoff: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            env_amt: v(Ix::env_amt),
            filter_mod: v(Ix::filter_mod),
            key_follow: v(Ix::key_follow),
            vca_gate: v(Ix::vca_mode) > 0.5,
            velocity: v(Ix::velocity),
            trigger: [Trigger::GateTrig, Trigger::Gate, Trigger::Lfo][(v(Ix::trigger) as usize).min(2)],
            env: Adsr {
                attack_s: v(Ix::attack),
                decay_s: v(Ix::decay),
                sustain: v(Ix::sustain),
                release_s: v(Ix::release),
            },
            glide_s: v(Ix::glide_time),
            glide: [Glide::Off, Glide::Auto, Glide::On][(v(Ix::glide_mode) as usize).min(2)],
            bend_range: v(Ix::bend_range),
            volume: v(Ix::volume),
        }
    }
}

nih_export_clap!(Synth<Mono82>);
clap_wrapper::export_auv2!();

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    Synth::<Mono82>::check_panel_and_presets();
}
