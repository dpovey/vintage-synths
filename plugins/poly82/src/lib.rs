//! Poly-82, a six-voice synth plug-in based on the Juno-60: parameters and the panel's layout.

mod voice;

use nih_plug::prelude::*;
use synth_dsp::{chorus::Sweep, env::Adsr};
use synth_panel::{BANDED, BANDED_HEIGHT, BANDED_TOP, Color32, Control, Kind, Panel, SHADES, Section};
use synth_plugin::{Instrument, Synth, controls::*};
use voice::{Patch, Poly, Pwm};

synth_plugin::params!(
    tune, hold, vel_vcf, vel_vca,
    lfo_rate, lfo_delay, lfo_mode,
    dco_lfo, pwm, pwm_mode, pulse, saw, sub, sub_level, noise,
    hpf,
    cutoff, resonance, env_dir, env_amt, vcf_lfo, track,
    vca_mode, level,
    attack, decay, sustain, release,
    chorus,
    bend_dco, bend_vcf, volume, lfo_trig, octave,
);

#[derive(Params)]
struct SynthParams {
    #[id = "tune"] tune: FloatParam,
    #[id = "hold"] hold: IntParam,
    #[id = "vel_vcf"] vel_vcf: FloatParam,
    #[id = "vel_vca"] vel_vca: FloatParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_delay"] lfo_delay: FloatParam,
    #[id = "lfo_mode"] lfo_mode: IntParam,
    #[id = "dco_lfo"] dco_lfo: FloatParam,
    #[id = "pwm"] pwm: FloatParam,
    #[id = "pwm_mode"] pwm_mode: IntParam,
    #[id = "pulse"] pulse: IntParam,
    #[id = "saw"] saw: IntParam,
    #[id = "sub"] sub: IntParam,
    #[id = "sub_level"] sub_level: FloatParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "hpf"] hpf: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_dir"] env_dir: IntParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "vcf_lfo"] vcf_lfo: FloatParam,
    #[id = "track"] track: FloatParam,
    #[id = "vca_mode"] vca_mode: IntParam,
    #[id = "level"] level: FloatParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "release"] release: FloatParam,
    #[id = "chorus"] chorus: IntParam,
    #[id = "bend_dco"] bend_dco: FloatParam,
    #[id = "bend_vcf"] bend_vcf: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "lfo_trig"] lfo_trig: IntParam,
    #[id = "octave"] octave: IntParam,
}

const LFO_MODES: &[&str] = &["Auto", "Man"];
const PWM_MODES: &[&str] = &["LFO", "Manual", "Env"];
const ENV_DIRS: &[&str] = &["Normal", "Inverted"];
const VCA_MODES: &[&str] = &["Env", "Gate"];
const CHORUSES: &[&str] = &["Off", "I", "II", "I+II"];
const OCTAVES: &[&str] = &["Down", "Normal", "Up"];

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            tune: cents("Tune", 50.0),
            hold: button("Hold", false),
            vel_vcf: amount("Velocity > VCF Env", 0.0),
            vel_vca: amount("Velocity > VCA", 0.0),
            lfo_rate: hertz("LFO Rate", 3.4, 0.3, 22.0, 2.8),
            lfo_delay: amount("LFO Delay Time", 0.0),
            lfo_mode: choice("LFO Trig Mode", 0, LFO_MODES),
            dco_lfo: amount("DCO LFO", 0.0),
            pwm: amount("PWM", 0.0),
            pwm_mode: choice("PWM Mode", 1, PWM_MODES),
            pulse: button("Pulse", false),
            saw: button("Saw", true),
            sub: button("Sub", false),
            sub_level: amount("Sub Level", 0.0),
            noise: amount("Noise", 0.0),
            hpf: IntParam::new("HPF Freq", 0, IntRange::Linear { min: 0, max: 3 }),
            cutoff: amount("VCF Freq", 0.6),
            resonance: amount("VCF Res", 0.0),
            env_dir: choice("VCF Env Direction", 0, ENV_DIRS),
            env_amt: amount("VCF Env", 0.0),
            vcf_lfo: amount("VCF LFO", 0.0),
            track: amount("VCF Kybd", 0.5),
            vca_mode: choice("VCA Mode", 0, VCA_MODES),
            level: FloatParam::new("VCA Level", 0.0, FloatRange::Linear { min: -5.0, max: 5.0 }).with_value_to_string(formatters::v2s_f32_rounded(1)),
            attack: time("Attack", 0.003, 0.001, 3.25, 3.76),
            decay: time("Decay", 1.0, 0.002, 20.0, 4.35),
            sustain: amount("Sustain", 0.8),
            release: time("Release", 0.3, 0.002, 20.0, 4.35),
            chorus: choice("Chorus", 1, CHORUSES),
            bend_dco: amount("Bend DCO", 0.6),
            bend_vcf: amount("Bend VCF", 0.0),
            volume: amount("Volume", 0.8),
            lfo_trig: button("LFO Trig", false),
            octave: choice("Octave Transpose", 1, OCTAVES),
        }
    }
}

struct Poly82;

impl Instrument for Poly82 {
    const NAME: &'static str = "Poly-82";
    const CLAP_ID: &'static str = "dev.dpvy.poly82";
    const DESCRIPTION: &'static str = "Poly synth with a stereo chorus, based on the Juno-60";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::attack as usize, Ix::decay as usize, Ix::sustain as usize, Ix::release as usize, Ix::sub_level as usize,
        Ix::noise as usize, Ix::pwm as usize, Ix::level as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::vcf_lfo as usize,
        Ix::track as usize, Ix::lfo_rate as usize, Ix::hpf as usize, Ix::chorus as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        use Kind::{Cap, Centred, Fader, Knob, Pad, Set, Slide, Switch, Tuning};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let [cream, yellow, orange] = SHADES;
        let (red, blue, pale) = (Color32::from_rgb(0xb4, 0x12, 0x20), Color32::from_rgb(0x0c, 0x4c, 0xc0), Color32::from_rgb(0xc6, 0xc1, 0xa8));
        // the strip, in the original's order and proportions
        let strip = |x: f32, to: f32, title, colour, controls| Section::new(title, colour, controls).at(x, BANDED_TOP, to - x, BANDED_HEIGHT);
        // the playing controls, left of the keys
        let own = |x: f32, y: f32, w: f32, h: f32, control| {
            Section::new("", red, vec![control]).at(x, y, w, h).spots(&[(w / 2.0, w / 2.0, w / 2.0)])
        };
        const F: f32 = 11.5; // half the room between two faders
        Panel {
            name: "Poly-82",
            tagline: "Polyphonic synthesizer with chorus",
            size: (1360, 560),
            style: BANDED,
            rows: vec![vec![
                strip(44.0, 104.0, "TUNE", pale, vec![c(Ix::tune, "", Tuning)]).spots(&[(30.0, 27.0, 27.0)]),
                strip(104.0, 158.0, "HOLD", pale, vec![c(Ix::hold, "", Cap(yellow))]).spots(&[(27.0, 18.0, 18.0)]),
                strip(158.0, 254.0, "VELOCITY", blue, vec![c(Ix::vel_vcf, "VCF", Fader), c(Ix::vel_vca, "VCA", Fader)])
                    .spots(&[(36.5, 17.0, F), (59.5, F, 17.0)]),
                strip(254.0, 354.0, "LFO", red, vec![
                    c(Ix::lfo_rate, "Rate", Fader), c(Ix::lfo_delay, "Delay\nTime", Fader), c(Ix::lfo_mode, "Trig\nMode", Switch(&["Auto", "Man"])),
                ]).spots(&[(20.0, 17.0, F), (43.0, F, 15.0), (72.0, 8.0, 26.0)]),
                strip(354.0, 598.0, "DCO", red, vec![
                    c(Ix::dco_lfo, "LFO", Fader), c(Ix::pwm, "PWM", Fader), c(Ix::pwm_mode, "", Switch(&["~tri\nLFO", "Man", "~env\nEnv"])),
                    c(Ix::pulse, "~pulse", Cap(cream)), c(Ix::saw, "~saw", Cap(yellow)), c(Ix::sub, "~square\nSub", Cap(orange)),
                    c(Ix::sub_level, "Sub", Fader), c(Ix::noise, "Noise", Fader),
                ]).spots(&[(20.0, 17.0, F), (43.0, F, 16.0), (72.0, 8.0, 26.0), (114.0, 9.7, 9.7), (133.4, 9.7, 9.7), (152.8, 9.7, 9.7), (199.0, 17.0, F), (222.0, F, 17.0)])
                    .group(1, 3, "").group(5, 6, ""),
                strip(598.0, 640.0, "HPF", red, vec![c(Ix::hpf, "Freq", Fader)]).spots(&[(21.0, 17.0, 17.0)]),
                strip(640.0, 818.0, "VCF", red, vec![
                    c(Ix::cutoff, "Freq", Fader), c(Ix::resonance, "Res", Fader), c(Ix::env_dir, "", Switch(&["~env", "~dip"])),
                    c(Ix::env_amt, "Env", Fader), c(Ix::vcf_lfo, "LFO", Fader), c(Ix::track, "Kybd", Fader),
                ]).spots(&[(20.0, 17.0, F), (43.0, F, 17.0), (74.0, 8.0, 23.0), (112.0, 14.0, F), (135.0, F, F), (158.0, F, 17.0)]).group(2, 3, ""),
                strip(818.0, 896.0, "VCA", red, vec![c(Ix::vca_mode, "", Switch(&["~env\nEnv", "~gate\nGate"])), c(Ix::level, "Level", Centred)])
                    .spots(&[(14.0, 9.0, 24.0), (57.0, 18.0, 18.0)]),
                strip(896.0, 1005.0, "ENV", red, vec![
                    c(Ix::attack, "A", Fader), c(Ix::decay, "D", Fader), c(Ix::sustain, "S", Fader), c(Ix::release, "R", Fader),
                ]).spots(&[(20.0, 17.0, F), (43.0, F, F), (66.0, F, F), (89.0, F, 17.0)]),
                strip(1005.0, 1082.0, "CHORUS", red, vec![c(Ix::chorus, "", Set(&["OFF", "I", "II"]))]).spots(&[(38.5, 30.0, 30.0)]),
                strip(1082.0, 1316.0, "MEMORY", blue, vec![]),
                own(68.0, 366.0, 23.0, 96.0, c(Ix::bend_dco, "DCO", Fader)),
                own(91.0, 366.0, 23.0, 96.0, c(Ix::bend_vcf, "VCF", Fader)),
                own(150.0, 346.0, 60.0, 66.0, c(Ix::volume, "Volume", Knob)),
                own(126.0, 420.0, 48.0, 39.0, c(Ix::lfo_trig, "LFO Trig", Pad(Color32::from_rgb(0xee, 0xd8, 0x74)))),
                own(180.0, 420.0, 50.0, 48.0, c(Ix::octave, "Octave\nTranspose", Slide(&[("DOWN", 0), ("NORMAL", 1), ("UP", 2)]))),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! on { ($i:ident) => { v(Ix::$i) > 0.5 }; }
        Patch {
            hold: on!(hold),
            tune_cents: v(Ix::tune),
            vel_vcf: v(Ix::vel_vcf),
            vel_vca: v(Ix::vel_vca),
            lfo_hz: v(Ix::lfo_rate),
            lfo_delay: v(Ix::lfo_delay),
            lfo_auto: !on!(lfo_mode),
            lfo_trig: on!(lfo_trig),
            dco_lfo: v(Ix::dco_lfo),
            pwm: v(Ix::pwm),
            pwm_mode: [Pwm::Lfo, Pwm::Manual, Pwm::Env][(v(Ix::pwm_mode) as usize).min(2)],
            pulse: on!(pulse),
            saw: on!(saw),
            sub: on!(sub),
            sub_level: v(Ix::sub_level),
            noise: v(Ix::noise),
            hpf: v(Ix::hpf) as usize,
            cutoff: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            invert: on!(env_dir),
            env_amt: v(Ix::env_amt),
            vcf_lfo: v(Ix::vcf_lfo),
            track: v(Ix::track),
            gate: on!(vca_mode),
            level: v(Ix::level),
            env: Adsr { attack_s: v(Ix::attack), decay_s: v(Ix::decay), sustain: v(Ix::sustain), release_s: v(Ix::release) },
            chorus: [None, Some(Sweep::SLOW), Some(Sweep::FAST), Some(Sweep::SHIMMER)][(v(Ix::chorus) as usize).min(3)],
            bend_dco: v(Ix::bend_dco),
            bend_vcf: v(Ix::bend_vcf),
            octave: v(Ix::octave) as i32 - 1,
            volume: v(Ix::volume),
        }
    }
}

nih_export_clap!(Synth<Poly82>);
clap_wrapper::export_auv2!();

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    Synth::<Poly82>::check_panel_and_presets();
}
