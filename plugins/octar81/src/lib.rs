//! Octa-R81, an eight-voice synth plug-in with two patches at once, whose filter plays from its circuit, based on the Roland Jupiter-8: parameters and
//! the panel's layout.

#[doc(hidden)]
pub mod drawing;
mod keys;
mod laws;
mod voice;

use keys::{Buttons, How, Play};
use laws::{arp_hz, attack_s, cutoff_hz, delay_s, fall_s, glide_s, high_hz, lfo_hz, rise_s};
use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{arp::Climb, env::Adsr, lfo::LfoShape, unit::{Cents, Semis}};
use synth_panel::{Color32, Control, Kind, Panel, Section, spectrum};
use synth_plugin::{Instrument, controls::signed, settings::*};
use voice::{Both, Glide, Mover, Patch, Poly, Reach, Second, Wave};

impl Position for Wave {
    const ALL: &'static [Self] = &[Self::Triangle, Self::Saw, Self::Pulse, Self::Square];
}
impl Position for Second {
    const ALL: &'static [Self] = &[Self::Sine, Self::Saw, Self::Pulse, Self::Noise];
}
impl Position for Reach {
    const ALL: &'static [Self] = &[Self::One, Self::Both, Self::Two];
}
impl Position for Mover {
    const ALL: &'static [Self] = &[Self::Lfo, Self::Manual, Self::Env];
}
impl Position for Glide {
    const ALL: &'static [Self] = &[Self::Upper, Self::Off, Self::All];
}
impl Position for How {
    const ALL: &'static [Self] = &[Self::Solo, Self::Unison, Self::Poly1, Self::Poly2];
}

// switches count from the position at the top, or the left
const SHAPES: &[&str] = &["Sine", "Saw", "Square", "S/H"];
const LFO: [LfoShape; 4] = [LfoShape::Sine, LfoShape::Saw, LfoShape::Square, LfoShape::Random];
const REACHES: &[&str] = &["VCO-1", "Both", "VCO-2"];
const MOVERS: &[&str] = &["LFO", "Manual", "Env-1"];
const RANGES: &[&str] = &["16'", "8'", "4'", "2'"];
const WAVES: &[&str] = &["Triangle", "Saw", "Pulse", "Square"];
const SECONDS: &[&str] = &["Sine", "Saw", "Pulse", "Noise"];
const FREQS: &[&str; 2] = &["Normal", "Low Freq"];
const SLOPES: &[&str; 2] = &["-24 dB/oct", "-12 dB/oct"];
const ENVS: &[&str; 2] = &["Env-1", "Env-2"];
const POLARITIES: &[&str; 2] = &["Normal", "Inverted"];
const HOWS: &[&str] = &["Solo", "Unison", "Poly 1", "Poly 2"];
const CLOCKS: &[&str; 2] = &["Int", "Ext"];
const STEPS: &[&str] = &["1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
const CLIMBS: [Option<Climb>; 5] = [None, Some(Climb::Up), Some(Climb::Down), Some(Climb::UpDown), Some(Climb::Random)];

fn portamento(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.3, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 1e3)))
        .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok().map(|v| (v / 2e3).max(0.0).sqrt())))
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

/// The table, given what each half has of its own: the lower half's stand among the synth's, and the upper half has them as a copy.
macro_rules! both_halves {
    ($($id:ident: $means:ty = $make:ident($name:literal $(, $with:expr)*)),* $(,)?) => {
        synth_plugin::settings! {
            // the lower half's are read as a `Half`, by their numbers
            #[allow(dead_code)]
            struct Controls {
                volume: f32 = amount("Volume", 0.7),
                balance: f32 = FloatParam::new("Balance", 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
                    .with_value_to_string(Arc::new(|v| signed(10.0 * v, 1)))
                    .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0))).into(),
                tune: Cents = cents("Master Tune", 50.0),
                keyboard: usize = pick("Key Mode", 0, &["Whole", "Split", "Dual"]),
                split: u8 = key("Split Point", 60, 36, 96),
                edit: usize = pick("Panel Half", 0, &["Lower", "Upper"]),
                hold_lower: bool = button("Hold Lower", false),
                hold_upper: bool = button("Hold Upper", false),
                arp: usize = pick("Arpeggio", 0, &["Off", "Up", "Down", "Up & Down", "Random"]),
                arp_range: usize = pick("Arpeggio Range", 0, &["1", "2", "3", "4"]),
                arp_rate: f32 = law("Arpeggio Rate", 0.7, 1.0, arp_hz, "Hz"),
                arp_ext: bool = either("Arpeggio Clock", false, CLOCKS),
                ext_step: usize = pick("Ext Clock", 3, STEPS),
                $($id: $means = $make($name $(, $with)*),)*
                porta: f32 = portamento("Portamento"),
                porta_mode: Glide = choice("Portamento Switch", Glide::Off, &["Upper Only", "Off", "All"]),
                bend_vco: f32 = amount("Bend VCO", 2.0 / 12.0),
                bend_vcf: f32 = amount("Bend VCF", 0.0),
                bend_vco1: bool = button("Bend VCO-1", true),
                bend_vco2: bool = button("Bend VCO-2", true),
                bend_filter: bool = button("Bend VCF On", true),
                hand_vco: f32 = amount("LFO Mod VCO", 0.2),
                hand_vcf: f32 = amount("LFO Mod VCF", 0.0),
                hand_vco_on: bool = button("LFO Mod VCO On", true),
                hand_vcf_on: bool = button("LFO Mod VCF On", true),
                rise: f32 = law("LFO Mod Rise Time", 0.3, 1.0, rise_s, "s"),
                hand: bool = button("LFO Mod", false),
                outputs: bool = either("Outputs", false, &["Mix", "Apart"]),
                vel_filter: bool = button("Velocity to Filter", false),
                vel_level: bool = button("Velocity to Level", false),
            }
            for { u: "Upper " in "Upper" }
            struct Half(of, Of) {
                $($id: $means = $make(&format!("{}{}", of, $name) $(, $with)*),)*
            }
        }
    };
}
both_halves! {
    lfo_rate: f32 = law("LFO Rate", 0.7, 1.0, lfo_hz, "Hz"),
    lfo_delay: f32 = law("LFO Delay Time", 0.0, 1.0, delay_s, "s"),
    lfo_wave: usize = pick("LFO Wave", 0, SHAPES),
    vco_lfo: f32 = amount("VCO LFO Mod", 0.0),
    vco_env: f32 = amount("VCO Env-1 Mod", 0.0),
    vco_mod: Reach = choice("VCO Freq Mod", Reach::Both, REACHES),
    pw: f32 = amount("Pulse Width Mod", 0.0),
    pw_mode: Mover = choice("PWM Source", Mover::Manual, MOVERS),
    cross: f32 = amount("Cross Mod", 0.0),
    range1: usize = pick("VCO-1 Range", 1, RANGES),
    wave1: Wave = choice("VCO-1 Wave", Wave::Saw, WAVES),
    sync: bool = button("Sync", false),
    low: bool = either("VCO-2 Freq", false, FREQS),
    range2: Semis = semitones("VCO-2 Range", 0, -12, 24),
    fine: Cents = cents("VCO-2 Fine Tune", 50.0),
    wave2: Second = choice("VCO-2 Wave", Second::Saw, SECONDS),
    mix: f32 = amount("Source Mix", 0.5),
    hpf: f32 = law("HPF Cutoff", 0.0, 1.0, high_hz, "Hz"),
    cutoff: f32 = law("VCF Cutoff", 0.6, 1.0, cutoff_hz, "Hz"),
    resonance: f32 = amount("VCF Resonance", 0.0),
    slope: bool = either("VCF Slope", false, SLOPES),
    env_amt: f32 = amount("VCF Env Mod", 0.4),
    env_from: bool = either("VCF Env", false, ENVS),
    vcf_lfo: f32 = amount("VCF LFO Mod", 0.0),
    follow: f32 = amount("VCF Key Follow", 0.5),
    level: f32 = amount("VCA Level", 0.8),
    vca_lfo: usize = pick("VCA LFO Mod", 0, &["0", "1", "2", "3"]),
    env1_a: f32 = law("Env-1 Attack", 0.0, 1.0, attack_s, "s"),
    env1_d: f32 = law("Env-1 Decay", 0.5, 1.0, fall_s, "s"),
    env1_s: f32 = amount("Env-1 Sustain", 0.5),
    env1_r: f32 = law("Env-1 Release", 0.4, 1.0, fall_s, "s"),
    env1_key: bool = button("Env-1 Key Follow", false),
    polarity: bool = either("Env-1 Polarity", false, POLARITIES),
    env2_a: f32 = law("Env-2 Attack", 0.0, 1.0, attack_s, "s"),
    env2_d: f32 = law("Env-2 Decay", 0.5, 1.0, fall_s, "s"),
    env2_s: f32 = amount("Env-2 Sustain", 0.8),
    env2_r: f32 = law("Env-2 Release", 0.4, 1.0, fall_s, "s"),
    env2_key: bool = button("Env-2 Key Follow", false),
    assign: How = choice("Assign Mode", How::Poly1, HOWS),
}

/// The number of what a half has in place `i` of its own.
const fn place(half: usize, i: usize) -> usize {
    if half == 0 { Ix::lfo_rate as usize + i } else { Half::at(0, i) }
}

static HALVES: synth_panel::Halves = synth_panel::Halves { mode: Ix::keyboard as usize, split: Ix::split as usize, edit: Ix::edit as usize };

struct OctaR81;

impl Instrument for OctaR81 {
    const NAME: &'static str = "Octa-R81";
    const CLAP_ID: &'static str = "dev.dpvy.octa81";
    const DESCRIPTION: &'static str = "Eight voices and two patches at once, based on the Roland Jupiter-8";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::env1_a as usize, Ix::env1_d as usize, Ix::env1_s as usize, Ix::env1_r as usize,
        Ix::env2_a as usize, Ix::env2_d as usize, Ix::env2_s as usize, Ix::env2_r as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::cross as usize,
        Ix::pw as usize, Ix::lfo_rate as usize, Ix::mix as usize, Ix::hpf as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        use Kind::{Cap, Choice, Dial, Fader, Knob, Rotary, Switch, Tuning, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let rgb = Color32::from_rgb;
        // the buttons, from the left: the original's colours in its order
        let (orange, yellow, white, green, blue, deep) = (rgb(0xe8, 0x7a, 0x22), rgb(0xe8, 0xc2, 0x2c), rgb(0xe4, 0xe2, 0xda), rgb(0x4c, 0xa8, 0x5a), rgb(0x3c, 0x86, 0xd2), rgb(0x2c, 0x50, 0xa8));
        let red = rgb(0xc8, 0x34, 0x28);
        const Y: f32 = 206.0; // the middle of the sliders
        const R: f32 = 214.0; // and of the rotary switches
        const B: f32 = 368.0; // the rail
        const FOOT: f32 = 292.0;
        let on_plate = |title, colour, x: f32, to: f32| Section::new(title, colour, vec![]).at(x, 84.0, to - x, FOOT - 84.0);
        let rail = |colour, x: f32, to: f32| Section::new("", colour, vec![]).at(x, 312.0, to - x, 74.0);
        let block = Section::new("", white, vec![]).at(24.0, 396.0, 230.0, 254.0);
        let mut sections = vec![
            on_plate("MASTER", white, 26.0, 124.0).place(52.0, R, c(Ix::volume, "Volume", Knob)).place(98.0, R, c(Ix::balance, "Balance", Tuning))
                .print(80.0, 246.0, "Low").print(116.0, 246.0, "Up"),
            on_plate("ARPEGGIO", white, 128.0, 188.0).place(149.0, Y, c(Ix::arp_rate, "Rate", Fader)).place(174.0, Y, c(Ix::arp_ext, "Clock", Switch(CLOCKS))),
            rail(white, 26.0, 88.0).place(56.0, 366.0, c(Ix::tune, "Master tune", Tuning)),
            rail(orange, 92.0, 216.0).place(154.0, B, c(Ix::arp_range, "", Choice(&[("1", 0), ("2", 1), ("3", 2), ("4", 3)]))).print(154.0, 322.0, "Arpeggio range"),
            rail(yellow, 220.0, 344.0).place(282.0, B, c(Ix::arp, "", Choice(&[("Up", 1), ("Down", 2), ("U & D", 3), ("Rnd", 4)]))).print(282.0, 322.0, "Arpeggio mode"),
            rail(white, 348.0, 404.0).place(376.0, B, c(Ix::ext_step, "Ext clock", Value)),
            rail(green, 540.0, 604.0).place(557.0, B, c(Ix::hold_lower, "Lower", Cap(green))).place(587.0, B, c(Ix::hold_upper, "Upper", Cap(green))).print(572.0, 322.0, "Hold"),
            rail(blue, 612.0, 706.0).place(659.0, B, c(Ix::keyboard, "", Choice(&[("Dual", 2), ("Split", 1), ("Whole", 0)]))).print(659.0, 322.0, "Key mode"),
            rail(deep, 714.0, 778.0).place(746.0, B, c(Ix::edit, "", Choice(&[("Lower", 0), ("Upper", 1)]))).print(746.0, 322.0, "Panel mode"),
            rail(white, 784.0, 840.0).place(812.0, B, c(Ix::split, "Split point", Value)),
            rail(white, 1246.0, 1352.0).place(1264.0, B, c(Ix::vel_filter, "VCF", Cap(white))).place(1294.0, B, c(Ix::vel_level, "VCA", Cap(white))).print(1279.0, 322.0, "Velocity")
                .place(1334.0, B, c(Ix::outputs, "Apart", Cap(red))).print(1334.0, 322.0, "Outputs"),
            // beside the keys
            block
                .place(56.0, 450.0, c(Ix::porta, "Portamento", Knob)).place(100.0, 450.0, c(Ix::porta_mode, "", Switch(&["Upper", "Off", "All"])))
                .place(176.0, 450.0, c(Ix::rise, "Rise time", Knob)).place(226.0, 452.0, c(Ix::hand, "LFO mod", Cap(red)))
                .place(50.0, 536.0, c(Ix::bend_vco, "VCO", Fader)).place(76.0, 536.0, c(Ix::bend_vcf, "VCF", Fader))
                .place(114.0, 508.0, c(Ix::bend_vco1, "VCO-1", Cap(yellow))).place(114.0, 546.0, c(Ix::bend_vco2, "VCO-2", Cap(yellow))).place(114.0, 584.0, c(Ix::bend_filter, "VCF", Cap(yellow)))
                .place(162.0, 536.0, c(Ix::hand_vco, "VCO", Fader)).place(188.0, 536.0, c(Ix::hand_vcf, "VCF", Fader))
                .place(226.0, 520.0, c(Ix::hand_vco_on, "VCO", Cap(orange))).place(226.0, 562.0, c(Ix::hand_vcf_on, "VCF", Cap(orange)))
                .print(63.0, 482.0, "Bend").print(175.0, 482.0, "LFO mod"),
        ];
        // what each half has of its own, for the one that PANEL MODE shows
        for (half, colour) in synth_panel::HALVES.into_iter().enumerate() {
            let h = |i: Of, label, kind| Control { index: place(half, i as usize), label, kind };
            let own = |title, x: f32, to: f32| on_plate(title, colour, x, to).when(Ix::edit as usize, &[half as u8]);
            sections.extend([
                own("LFO", 192.0, 306.0).place(213.0, Y, h(Of::lfo_rate, "Rate", Fader)).place(237.0, Y, h(Of::lfo_delay, "Delay\ntime", Fader))
                    .place(278.0, R, h(Of::lfo_wave, "Wave form", Rotary(&["~sine", "~saw", "~square", "S/H"]))),
                own("VCO MODULATOR", 310.0, 468.0).place(331.0, Y, h(Of::vco_lfo, "LFO", Fader)).place(355.0, Y, h(Of::vco_env, "Env-1", Fader))
                    .place(379.0, Y, h(Of::vco_mod, "Freq\nmod", Switch(&["1", "Both", "2"])))
                    .place(423.0, Y, h(Of::pw, "Pulse\nwidth", Fader)).place(446.0, Y, h(Of::pw_mode, "", Switch(&["LFO", "Man", "Env"]))),
                own("VCO-1", 472.0, 624.0).place(493.0, Y, h(Of::cross, "Cross\nmod", Fader))
                    .place(533.0, R, h(Of::range1, "Range", Rotary(RANGES))).place(592.0, R, h(Of::wave1, "Wave form", Rotary(&["~tri", "~saw", "~pulse", "~square"]))),
                own("VCO-2", 628.0, 850.0).place(644.0, Y, h(Of::sync, "Sync", Switch(&["Off", "On"]))).place(674.0, Y, h(Of::low, "", Switch(&["Normal", "Low\nfreq"])))
                    .place(718.0, R, h(Of::range2, "Range", Dial(&[(0.0, "16'"), (1.0 / 3.0, "8'"), (2.0 / 3.0, "4'"), (1.0, "2'")]))).place(766.0, R, h(Of::fine, "Fine tune", Tuning))
                    .place(814.0, R, h(Of::wave2, "Wave form", Rotary(&["~sine", "~saw", "~pulse", "Noise"]))),
                own("MIX", 854.0, 908.0).place(881.0, R, h(Of::mix, "Source", Knob)).print(866.0, 248.0, "VCO-1").print(897.0, 248.0, "VCO-2"),
                own("HPF", 912.0, 944.0).place(932.0, Y, h(Of::hpf, "Cutoff\nfreq", Fader)),
                own("VCF", 948.0, 1132.0).place(969.0, Y, h(Of::cutoff, "Cutoff\nfreq", Fader)).place(992.0, Y, h(Of::resonance, "Res", Fader))
                    .place(1017.0, Y, h(Of::slope, "Slope", Switch(&["-24", "-12"])))
                    .place(1043.0, Y, h(Of::env_amt, "Env\nmod", Fader)).place(1069.0, Y, h(Of::env_from, "", Switch(&["Env-1", "Env-2"])))
                    .place(1093.0, Y, h(Of::vcf_lfo, "LFO\nmod", Fader)).place(1117.0, Y, h(Of::follow, "Key\nfollow", Fader)),
                own("VCA", 1136.0, 1192.0).place(1156.0, Y, h(Of::level, "Level", Fader)).place(1178.0, Y, h(Of::vca_lfo, "LFO\nmod", Switch(&["0", "1", "2", "3"]))),
                own("ENV-1", 1196.0, 1330.0).place(1217.0, Y, h(Of::env1_a, "A", Fader)).place(1239.0, Y, h(Of::env1_d, "D", Fader))
                    .place(1261.0, Y, h(Of::env1_s, "S", Fader)).place(1283.0, Y, h(Of::env1_r, "R", Fader))
                    .place(1303.0, Y, h(Of::env1_key, "Key\nfollow", Switch(&["Off", "On"]))).place(1320.0, Y, h(Of::polarity, "", Switch(&["~env", "~dip"]))),
                own("ENV-2", 1334.0, 1454.0).place(1355.0, Y, h(Of::env2_a, "A", Fader)).place(1377.0, Y, h(Of::env2_d, "D", Fader))
                    .place(1399.0, Y, h(Of::env2_s, "S", Fader)).place(1421.0, Y, h(Of::env2_r, "R", Fader))
                    .place(1440.0, Y, h(Of::env2_key, "Key\nfollow", Switch(&["Off", "On"]))),
                Section::new("", white, vec![]).at(410.0, 312.0, 124.0, 74.0).when(Ix::edit as usize, &[half as u8])
                    .place(472.0, B, h(Of::assign, "", Choice(&[("Solo", 0), ("Unison", 1), ("Poly 1", 2), ("Poly 2", 3)]))).print(472.0, 322.0, "Assign mode"),
            ]);
        }
        Panel { name: "Octa-R81", tagline: "Eight-voice synthesizer", size: (1480, 664), style: spectrum(&HALVES), rows: vec![sections] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Both {
        let c = Controls::read(read);
        let env = |a, d, s, r| Adsr { attack_s: attack_s(a), decay_s: fall_s(d), sustain: s, release_s: fall_s(r) };
        let of = [0, 1].map(|half| Half::of(|i| read(place(half, i))));
        let halves = of.map(|h| Patch {
            lfo_rate: h.lfo_rate,
            lfo_delay: h.lfo_delay,
            lfo_shape: LFO[h.lfo_wave.min(3)],
            vco_lfo: h.vco_lfo,
            vco_env: h.vco_env,
            vco_mod: h.vco_mod,
            pw: h.pw,
            pw_by: h.pw_mode,
            cross: h.cross,
            range: [12.0 * (h.range1 as f32 - 1.0), h.range2.0],
            wave: h.wave1,
            sync: h.sync,
            low: h.low,
            fine: h.fine,
            second: h.wave2,
            mix: h.mix,
            hpf: h.hpf,
            cutoff: h.cutoff,
            resonance: h.resonance,
            four_pole: !h.slope,
            env_amt: h.env_amt,
            env_two: h.env_from,
            vcf_lfo: h.vcf_lfo,
            follow: h.follow,
            level: h.level,
            tremolo: h.vca_lfo,
            env: [env(h.env1_a, h.env1_d, h.env1_s, h.env1_r), env(h.env2_a, h.env2_d, h.env2_s, h.env2_r)],
            env_follow: [h.env1_key, h.env2_key],
            inverted: h.polarity,
        });
        Both {
            halves,
            buttons: Buttons {
                play: match c.keyboard {
                    0 => Play::Whole(c.edit.min(1)),
                    1 => Play::Split(c.split),
                    _ => Play::Dual,
                },
                how: of.map(|h| h.assign),
                hold: [c.hold_lower, c.hold_upper],
                arp: CLIMBS[c.arp.min(4)],
                octaves: c.arp_range + 1,
                ext: c.arp_ext,
                ext_step: BEATS[c.ext_step.min(5)],
            },
            volume: c.volume,
            balance: c.balance,
            tune: c.tune,
            arp_rate: c.arp_rate,
            apart: c.outputs,
            glide: c.porta,
            glides: c.porta_mode,
            bend: [c.bend_vco, c.bend_vcf],
            bends: [c.bend_vco1, c.bend_vco2, c.bend_filter],
            hand: [c.hand_vco, c.hand_vcf],
            hands: [c.hand_vco_on, c.hand_vcf_on],
            hand_on: c.hand,
            rise: c.rise,
            vel_filter: c.vel_filter,
            vel_level: c.vel_level,
        }
    }
}

synth_plugin::export!(OctaR81);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<OctaR81>::check_panel_and_presets();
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
        for i in [Ix::cutoff, Ix::hpf, Ix::lfo_rate, Ix::arp_rate, Ix::env1_a, Ix::env2_d, Ix::porta, Ix::balance, Ix::fine] {
            // Safety: `params` lives
            let (q, name) = unsafe { (map[i as usize].1, map[i as usize].1.name()) };
            for v in [0.25, 0.55, 0.9] {
                let text = unsafe { q.normalized_value_to_string(v, true) };
                let back = unsafe { q.string_to_normalized_value(&text) }.unwrap();
                assert!((back - v).abs() < 0.02, "{name}: {text} came back as {back}, not {v}");
            }
        }
    }
}
