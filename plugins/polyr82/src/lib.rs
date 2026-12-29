//! Poly-R82, a six-voice synth plug-in based on the Juno-60: parameters and the panel's layout.

mod voice;

use nih_plug::prelude::*;
use synth_dsp::{env::Adsr, unit::{Cents, Hz, Secs}};
use synth_panel::{BANDED, BANDED_HEIGHT, BANDED_TOP, Color32, Control, Kind, Panel, SHADES, Section};
use synth_plugin::{Instrument, settings::*};
use voice::{Amp, Poly, Pwm, Swing, Trig};

const TRIGS: &[&str] = &["Auto", "Man"];
const PWMS: &[&str] = &["LFO", "Manual", "Env"];
const SWINGS: &[&str] = &["Normal", "Inverted"];
const AMPS: &[&str] = &["Env", "Gate"];
const CHORUSES: &[&str] = &["Off", "I", "II", "I+II"];
const OCTAVES: &[&str] = &["Down", "Normal", "Up"];
impl Position for Trig {
    const ALL: &'static [Self] = &[Self::Auto, Self::Manual];
}
impl Position for Pwm {
    const ALL: &'static [Self] = &[Self::Lfo, Self::Manual, Self::Env];
}
impl Position for Swing {
    const ALL: &'static [Self] = &[Self::Normal, Self::Inverted];
}
impl Position for Amp {
    const ALL: &'static [Self] = &[Self::Env, Self::Gate];
}

/// The slider's marks, -5 to 5.
fn marks(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -5.0, max: 5.0 }).with_value_to_string(formatters::v2s_f32_rounded(1)).into()
}

synth_plugin::settings! {
    /// Everything the panel sets. Amounts without a unit are 0..1.
    pub struct Patch {
        tune: Cents = cents("Tune", 50.0),
        hold: bool = button("Hold", false),
        /// How much velocity matters: to the filter's envelope, and to loudness.
        vel_vcf: f32 = amount("Velocity > VCF Env", 0.0),
        vel_vca: f32 = amount("Velocity > VCA", 0.0),
        lfo_rate: Hz = hertz("LFO Rate", 3.4, 0.3, 22.0, 2.8),
        lfo_delay: f32 = amount("LFO Delay Time", 0.0),
        lfo_mode: Trig = choice("LFO Trig Mode", Trig::Auto, TRIGS),
        dco_lfo: f32 = amount("DCO LFO", 0.0),
        pwm: f32 = amount("PWM", 0.0),
        pwm_mode: Pwm = choice("PWM Mode", Pwm::Manual, PWMS),
        pulse: bool = button("Pulse", false),
        saw: bool = button("Saw", true),
        sub: bool = button("Sub", false),
        sub_level: f32 = amount("Sub Level", 0.0),
        noise: f32 = amount("Noise", 0.0),
        /// Position 0 to 3.
        hpf: usize = IntParam::new("HPF Freq", 0, IntRange::Linear { min: 0, max: 3 }).into(),
        cutoff: f32 = amount("VCF Freq", 0.6),
        resonance: f32 = amount("VCF Res", 0.0),
        env_dir: Swing = choice("VCF Env Direction", Swing::Normal, SWINGS),
        env_amt: f32 = amount("VCF Env", 0.0),
        vcf_lfo: f32 = amount("VCF LFO", 0.0),
        track: f32 = amount("VCF Kybd", 0.5),
        vca_mode: Amp = choice("VCA Mode", Amp::Env, AMPS),
        level: f32 = marks("VCA Level"),
        attack: Secs = time("Attack", 0.003, 0.001, 3.25, 3.76),
        decay: Secs = time("Decay", 1.0, 0.002, 20.0, 4.35),
        sustain: f32 = amount("Sustain", 0.8),
        release: Secs = time("Release", 0.3, 0.002, 20.0, 4.35),
        chorus: usize = pick("Chorus", 1, CHORUSES),
        bend_dco: f32 = amount("Bend DCO", 0.6),
        bend_vcf: f32 = amount("Bend VCF", 0.0),
        volume: f32 = amount("Volume", 0.8),
        lfo_trig: bool = button("LFO Trig", false),
        octave: usize = pick("Octave Transpose", 1, OCTAVES),
    }
}
impl Patch {
    fn env(&self) -> Adsr {
        Adsr { attack_s: self.attack.0, decay_s: self.decay.0, sustain: self.sustain, release_s: self.release.0 }
    }
}

struct PolyR82;

impl Instrument for PolyR82 {
    const NAME: &'static str = "Poly-R82";
    const CLAP_ID: &'static str = "dev.dpvy.poly82";
    const DESCRIPTION: &'static str = "Poly synth with a stereo chorus, based on the Roland Juno-60";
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
            name: "Poly-R82",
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
        Patch::read(read)
    }
}

synth_plugin::export!(PolyR82);

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    synth_plugin::Synth::<PolyR82>::check_panel_and_presets();
}
