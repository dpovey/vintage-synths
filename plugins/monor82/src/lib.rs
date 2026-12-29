//! Mono-R82, a mono synth plug-in based on the SH-101: parameters, the panel's layout, and the glue between host, hardware and voice.

mod voice;

use synth_dsp::{arp::Order, env::Adsr, unit::{Cents, Hz, Secs, Semis}};
use synth_panel::{Color32, Control, Kind, MOULDED, Panel, Section};
use synth_plugin::{Instrument, settings::*};
use voice::{Amp, Glide, PwmSource, Trigger, Voice};

const SHAPES: &[&str] = &["Tri", "Sqr", "Rnd", "Noise"];
const RANGES: &[&str] = &["16'", "8'", "4'", "2'"];
const PWMS: &[&str] = &["LFO", "Man", "Env"];
const SUBS: &[&str] = &["-1 oct", "-2 oct", "-2 pls"];
const AMPS: &[&str] = &["Env", "Gate"];
const TRIGGERS: &[&str] = &["G+Trig", "Gate", "LFO"];
const GLIDES: &[&str] = &["Off", "Auto", "On"];
const TRANSPOSES: &[&str] = &["L", "M", "H"];
const ARPS: &[&str] = &["Off", "Up", "U&D", "Down"];
/// The arpeggiator's clock: the LFO, or notes of the song.
const CLOCKS: &[&str] = &["LFO", "1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 7] = [0.0, 1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];

impl Position for PwmSource {
    const ALL: &'static [Self] = &[Self::Lfo, Self::Manual, Self::Env];
}
impl Position for Amp {
    const ALL: &'static [Self] = &[Self::Env, Self::Gate];
}
impl Position for Trigger {
    const ALL: &'static [Self] = &[Self::GateTrig, Self::Gate, Self::Lfo];
}
impl Position for Glide {
    const ALL: &'static [Self] = &[Self::Off, Self::Auto, Self::On];
}

synth_plugin::settings! {
    /// Everything the panel sets. Amounts without a unit are 0..1.
    pub struct Patch {
        lfo_rate: Hz = hertz("LFO Rate", 5.0, 0.1, 30.0, 3.03),
        lfo_shape: usize = pick("LFO Shape", 0, SHAPES),
        range: usize = pick("Range", 1, RANGES),
        tune: Cents = cents("Tune", 100.0),
        pitch_mod: f32 = amount("Pitch Mod", 0.0),
        width: f32 = amount("Pulse Width", 0.0),
        pwm: PwmSource = choice("PWM Source", PwmSource::Manual, PWMS),
        pulse: f32 = amount("Pulse", 0.0),
        saw: f32 = amount("Saw", 0.8),
        sub: f32 = amount("Sub Osc", 0.0),
        noise: f32 = amount("Noise", 0.0),
        sub_mode: usize = pick("Sub Mode", 0, SUBS),
        cutoff: f32 = amount("Cutoff", 0.6),
        resonance: f32 = amount("Resonance", 0.1),
        env_amt: f32 = amount("Filter Env", 0.2),
        filter_mod: f32 = amount("Filter Mod", 0.0),
        key_follow: f32 = amount("Key Follow", 0.5),
        vca_mode: Amp = choice("VCA Mode", Amp::Env, AMPS),
        velocity: f32 = amount("Velocity", 0.3),
        trigger: Trigger = choice("Trigger", Trigger::GateTrig, TRIGGERS),
        attack: Secs = time("Attack", 0.002, 0.0015, 4.0, 4.6),
        decay: Secs = time("Decay", 0.4, 0.002, 10.0, 4.6),
        sustain: f32 = amount("Sustain", 0.6),
        release: Secs = time("Release", 0.12, 0.002, 10.0, 4.6),
        glide_time: Secs = time("Glide Time", 0.08, 0.0, 3.0, 4.6),
        glide_mode: Glide = choice("Glide Mode", Glide::Off, GLIDES),
        bend_range: Semis = semitones("Bend Range", 2, 0, 12),
        volume: f32 = amount("Volume", 0.8),
        bend_vcf: f32 = amount("Bend Filter", 0.0),
        /// How much modulation a full push of the bender, or the wheel, brings in.
        bend_mod: f32 = amount("Bend Mod", 0.5),
        transpose: usize = pick("Transpose", 1, TRANSPOSES),
        arp: usize = pick("Arpeggio", 0, ARPS),
        hold: bool = button("Hold", false),
        clock: usize = pick("Arpeggio Clock", 0, CLOCKS),
    }
}
impl Patch {
    fn env(&self) -> Adsr {
        Adsr { attack_s: self.attack.0, decay_s: self.decay.0, sustain: self.sustain, release_s: self.release.0 }
    }
    /// The arpeggio, if it is on.
    fn order(&self) -> Option<Order> {
        [None, Some(Order::Up), Some(Order::UpDown), Some(Order::Down)][self.arp.min(3)]
    }
    /// The arpeggiator's step in beats; none: a cycle of the LFO.
    fn beats(&self) -> Option<f64> {
        Some(BEATS[self.clock.min(6)]).filter(|b| *b > 0.0)
    }
}

struct MonoR82;

impl Instrument for MonoR82 {
    const NAME: &'static str = "Mono-R82";
    const CLAP_ID: &'static str = "dev.dpvy.mono82";
    const DESCRIPTION: &'static str = "Mono synth based on the Roland SH-101";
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
        use Kind::{Button, Choice, Fader, Knob, Rotary, Slide, Switch, Tuning};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let (orange, green) = (Color32::from_rgb(0xff, 0x8a, 0x2a), Color32::from_rgb(0x4c, 0xd9, 0x4a));
        let s = |title, line, controls| Section::new(title, line, controls);
        // the sections in the original's order, filling the width between the case's sides
        let row = |x: f32, w: f32, s: Section| s.at(x, 54.0, w, 162.0);
        // the playing controls, left of the keys
        let own = |x: f32, y: f32, w: f32, h: f32, line, control| Section::new("", line, vec![control]).at(x, y, w, h).spots(&[(w / 2.0, w / 2.0, w / 2.0)]);
        const F: f32 = 15.0; // a slider's reach to either side
        Panel {
            name: "Mono-R82",
            tagline: "monophonic synthesizer",
            size: (1200, 600),
            style: MOULDED,
            rows: vec![vec![
                row(24.0, 88.0, s("", orange, vec![c(Ix::tune, "Tune", Tuning)]).spots(&[(44.0, 30.0, 30.0)])),
                row(112.0, 128.0, s("MODULATOR", green, vec![
                    c(Ix::lfo_rate, "LFO/CLK\nRate", Fader), c(Ix::lfo_shape, "Wave form", Rotary(&["~tri", "~square", "Random", "Noise"])),
                ]).spots(&[(28.0, 24.0, F), (84.0, 40.0, 44.0)]).light(162.0, 76.0)),
                row(240.0, 218.0, s("VCO", orange, vec![
                    c(Ix::pitch_mod, "Mod", Fader), c(Ix::range, "Range", Rotary(RANGES)), c(Ix::width, "", Fader),
                    c(Ix::pwm, "", Switch(&["LFO\n~tri", "Man", "Env\n~env"])),
                ]).spots(&[(28.0, 24.0, F), (84.0, 38.0, 38.0), (142.0, F, F), (181.0, F, 36.0)]).group(2, 3, "Pulse width")),
                row(458.0, 216.0, s("SOURCE MIXER", green, vec![
                    c(Ix::pulse, "~square", Fader), c(Ix::saw, "~saw", Fader), c(Ix::sub, "", Fader),
                    c(Ix::sub_mode, "", Switch(&["-1 oct\n~square", "-2 oct\n~square", "-2 oct\n~pulse"])), c(Ix::noise, "Noise", Fader),
                ]).spots(&[(27.0, F, F), (57.0, F, F), (87.0, F, F), (123.0, F, 42.0), (190.0, 24.0, 24.0)]).group(2, 3, "Sub osc")),
                row(674.0, 198.0, s("VCF", orange, vec![
                    c(Ix::cutoff, "Freq", Fader), c(Ix::resonance, "Res", Fader), c(Ix::env_amt, "Env", Fader),
                    c(Ix::filter_mod, "Mod", Fader), c(Ix::key_follow, "Kybd", Fader),
                ]).spots(&[(27.0, F, F), (57.0, F, F), (109.0, F, F), (139.0, F, F), (169.0, F, F)])),
                row(872.0, 108.0, s("VCA", orange, vec![
                    c(Ix::vca_mode, "", Switch(&["Env\n~env", "Gate\n~gate"])), c(Ix::velocity, "Velo", Fader),
                ]).spots(&[(42.0, 40.0, F), (82.0, F, F)])),
                row(980.0, 196.0, s("ENV", orange, vec![
                    c(Ix::trigger, "", Switch(&["Gate\n+ Trig", "Gate", "LFO"])),
                    c(Ix::attack, "A", Fader), c(Ix::decay, "D", Fader), c(Ix::sustain, "S", Fader), c(Ix::release, "R", Fader),
                ]).spots(&[(46.0, 44.0, F), (84.0, F, 14.0), (113.0, 14.0, 14.0), (142.0, 14.0, 14.0), (171.0, 14.0, F)])),
                own(14.0, 304.0, 72.0, 84.0, orange, c(Ix::volume, "Volume", Knob)),
                own(104.0, 304.0, 80.0, 84.0, orange, c(Ix::glide_time, "Portamento", Knob)),
                own(114.0, 404.0, 60.0, 44.0, orange, c(Ix::glide_mode, "Portamento", Slide(&[("AUTO", 1), ("OFF", 0), ("ON", 2)]))),
                own(114.0, 452.0, 60.0, 44.0, orange, c(Ix::transpose, "Transpose", Slide(&[("L", 0), ("M", 1), ("H", 2)]))),
                Section::new("", orange, vec![
                    c(Ix::bend_range, "VCO", Fader), c(Ix::bend_vcf, "VCF", Fader), c(Ix::bend_mod, "LFO\nMod", Fader),
                ]).at(14.0, 384.0, 96.0, 128.0).spots(&[(14.0, 14.0, F), (45.0, F, F), (78.0, F, F)]).group(0, 1, "").print(43.5, 512.0, "Bender"),
                Section::new("", orange, vec![
                    c(Ix::arp, "", Choice(&[("Down", 3), ("U & D", 2), ("Up", 1)])), c(Ix::hold, "Hold", Button),
                    c(Ix::clock, "", Rotary(CLOCKS)),
                ]).at(168.0, 220.0, 260.0, 74.0).spots(&[(55.0, 51.0, 51.0), (134.0, 18.0, 18.0), (212.0, 48.0, 48.0)]).print(223.0, 281.0, "Arpeggio").print(343.0, 281.0, "Clock"),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        Patch::read(read)
    }
}

synth_plugin::export!(MonoR82);

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    synth_plugin::Synth::<MonoR82>::check_panel_and_presets();
}
