//! Twin-77, an eight-voice synth plug-in with two layers to a voice, played by velocity and key pressure, based on the Yamaha
//! CS-80: parameters and the panel's layout.

mod tones;
mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::lfo::LfoShape;
use synth_panel::{Color32, Control, Kind, MEMORY_STEP, MEMORY_TOP, Panel, Rocker, Section, TOURING};
use synth_plugin::{Instrument, controls::*};
use tones::TONES;
use voice::{Patch, Poly, Tone, attack_s, fall_s, glide_s, hpf_hz, lpf_hz, pwm_hz, ring_hz, sub_hz, sustain_s};

/// Numbers the controls of the whole synth, then the 26 of each layer's panel and of each memory.
macro_rules! numbered {
    ([$($id:ident),* $(,)?], [$($layer:literal),*], $sliders:tt) => {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),*, layers }
        const IDS: &[&str] = &{
            let own = [$(stringify!($id)),*];
            let layers = [$(numbered!(@one $layer $sliders)),*];
            let mut all = [""; Ix::layers as usize + [$($layer),*].len() * Tone::LEN];
            let mut i = 0;
            while i < all.len() {
                all[i] = if i < own.len() { own[i] } else { let k = i - own.len(); layers[k / Tone::LEN][k % Tone::LEN] };
                i += 1;
            }
            all
        };
    };
    (@one $layer:literal [$($s:ident),*]) => { [$(concat!($layer, "_", stringify!($s))),*] };
}
numbered!(
    [
        tune_coarse, tune_fine, detune,
        ring_a, ring_d, ring_depth, ring_speed, ring_mod,
        sub_wave, sub_speed, sub_vco, sub_vcf, sub_vca,
        feet_1, feet_2, tone_1, tone_2, mix, brilliance, resonance,
        pitchbend, after_speed, after_vco, after_vcf,
        key_bril_low, key_bril_high, key_level_low, key_level_high, volume,
        pedal, sustain, glide, foot_sustain, foot_glide, sustain_mode, glissando,
        trem_speed, trem_depth, trem_mode, trem_on, spread, bend_range,
    ],
    ["i", "ii", "m1", "m2", "m3", "m4"],
    [speed, pwm, pw, square, saw, noise, hpf, res_h, lpf, res_l, il, al, fa, fd, fr, vcf, sine, a, d, s, r, level, ib, ilv, ab, alv]
);

#[derive(Params)]
struct SynthParams {
    #[id = "tune_coarse"] tune_coarse: FloatParam,
    #[id = "tune_fine"] tune_fine: FloatParam,
    #[id = "detune"] detune: FloatParam,
    #[id = "ring_a"] ring_a: FloatParam,
    #[id = "ring_d"] ring_d: FloatParam,
    #[id = "ring_depth"] ring_depth: FloatParam,
    #[id = "ring_speed"] ring_speed: FloatParam,
    #[id = "ring_mod"] ring_mod: FloatParam,
    #[id = "sub_wave"] sub_wave: IntParam,
    #[id = "sub_speed"] sub_speed: FloatParam,
    #[id = "sub_vco"] sub_vco: FloatParam,
    #[id = "sub_vcf"] sub_vcf: FloatParam,
    #[id = "sub_vca"] sub_vca: FloatParam,
    #[id = "feet_1"] feet_1: IntParam,
    #[id = "feet_2"] feet_2: IntParam,
    #[id = "tone_1"] tone_1: IntParam,
    #[id = "tone_2"] tone_2: IntParam,
    #[id = "mix"] mix: FloatParam,
    #[id = "brilliance"] brilliance: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "pitchbend"] pitchbend: FloatParam,
    #[id = "after_speed"] after_speed: FloatParam,
    #[id = "after_vco"] after_vco: FloatParam,
    #[id = "after_vcf"] after_vcf: FloatParam,
    #[id = "key_bril_low"] key_bril_low: FloatParam,
    #[id = "key_bril_high"] key_bril_high: FloatParam,
    #[id = "key_level_low"] key_level_low: FloatParam,
    #[id = "key_level_high"] key_level_high: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "pedal"] pedal: IntParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "glide"] glide: FloatParam,
    #[id = "foot_sustain"] foot_sustain: IntParam,
    #[id = "foot_glide"] foot_glide: IntParam,
    #[id = "sustain_mode"] sustain_mode: IntParam,
    #[id = "glissando"] glissando: IntParam,
    #[id = "trem_speed"] trem_speed: FloatParam,
    #[id = "trem_depth"] trem_depth: FloatParam,
    #[id = "trem_mode"] trem_mode: IntParam,
    #[id = "trem_on"] trem_on: IntParam,
    #[id = "spread"] spread: FloatParam,
    #[id = "bend_range"] bend_range: IntParam,
    #[nested(id_prefix = "i", group = "Panel I")] i: LayerParams,
    #[nested(id_prefix = "ii", group = "Panel II")] ii: LayerParams,
    #[nested(id_prefix = "m1", group = "Memory 1")] m1: LayerParams,
    #[nested(id_prefix = "m2", group = "Memory 2")] m2: LayerParams,
    #[nested(id_prefix = "m3", group = "Memory 3")] m3: LayerParams,
    #[nested(id_prefix = "m4", group = "Memory 4")] m4: LayerParams,
}

/// The sliders of one layer, 0 to 10 as in the original's charts.
#[derive(Params)]
struct LayerParams {
    #[id = "speed"] speed: FloatParam,
    #[id = "pwm"] pwm: FloatParam,
    #[id = "pw"] pw: FloatParam,
    #[id = "square"] square: IntParam,
    #[id = "saw"] saw: IntParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "hpf"] hpf: FloatParam,
    #[id = "res_h"] res_h: FloatParam,
    #[id = "lpf"] lpf: FloatParam,
    #[id = "res_l"] res_l: FloatParam,
    #[id = "il"] il: FloatParam,
    #[id = "al"] al: FloatParam,
    #[id = "fa"] fa: FloatParam,
    #[id = "fd"] fd: FloatParam,
    #[id = "fr"] fr: FloatParam,
    #[id = "vcf"] vcf: FloatParam,
    #[id = "sine"] sine: FloatParam,
    #[id = "a"] a: FloatParam,
    #[id = "d"] d: FloatParam,
    #[id = "s"] s: FloatParam,
    #[id = "r"] r: FloatParam,
    #[id = "level"] level: FloatParam,
    #[id = "ib"] ib: FloatParam,
    #[id = "ilv"] ilv: FloatParam,
    #[id = "ab"] ab: FloatParam,
    #[id = "alv"] alv: FloatParam,
}

// levers and rockers count from the top
const SUB_WAVES: &[&str] = &["Sine", "Falling Saw", "Rising Saw", "Square", "Noise", "Off"];
const FEET: &[&str] = &["16'", "8'", "5 1/3'", "4'", "2 2/3'", "2'"];
const RATIOS: [f32; 6] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
const TONES_1: &[&str] = &[
    "String 1", "String 3", "Brass 1", "Flute", "Electric Piano", "Clavi 1", "Harpsi 1", "Organ 1", "Guitar 1", "Funky 1", "Funky 3", "Memory 1", "Memory 3", "Panel",
];
const TONES_2: &[&str] = &[
    "String 2", "String 4", "Brass 2", "Brass 3", "Bass", "Clavi 2", "Harpsi 2", "Organ 2", "Guitar 2", "Funky 2", "Funky 4", "Memory 2", "Memory 4", "Panel",
];

/// A control that is kept as its travel, 0 to `top`, but shown as the hertz or seconds it stands for.
fn law(name: String, default: f32, top: f32, to: fn(f32) -> f32, unit: &'static str) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: top })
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
            let (mut lo, mut hi) = (0.0f32, top);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if to(mid) < x { lo = mid } else { hi = mid }
            }
            Some(0.5 * (lo + hi))
        }))
}
/// A lever that rests in the middle, shown as -5 to +5.
fn centred(name: &str) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:+.1}", v * 5.0)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 5.0)))
}

/// What a panel or a memory holds to begin with: a saw that answers to touch.
const START: Tone = Tone([5., 0., 0.,  0., 1., 0.,  0., 0., 5., 2.,  0., 3., 3., 6., 4.,  10., 0., 2., 6., 8., 4., 5.,  4., 6., 3., 5.]);

impl LayerParams {
    fn new(layer: &str) -> Self {
        let mut n = START.0.into_iter();
        let mut next = || n.next().unwrap_or(0.0);
        let mut plain = |name: &str| FloatParam::new(format!("{layer} {name}"), next(), FloatRange::Linear { min: 0.0, max: 10.0 })
            .with_value_to_string(Arc::new(|v| format!("{v:.1}")));
        let shown = |p: FloatParam, name: &str, to, unit| law(format!("{layer} {name}"), p.default_plain_value(), 10.0, to, unit);
        let wave = |p: FloatParam, name: &str| button(&format!("{layer} {name}"), p.default_plain_value() > 0.5);
        // in the order of `START`
        Self {
            speed: shown(plain(""), "PWM Speed", pwm_hz, "Hz"),
            pwm: plain("PWM"),
            pw: plain("PW"),
            square: wave(plain(""), "Square"),
            saw: wave(plain(""), "Saw"),
            noise: plain("Noise"),
            hpf: shown(plain(""), "HPF", hpf_hz, "Hz"),
            res_h: plain("HPF Resonance"),
            lpf: shown(plain(""), "LPF", lpf_hz, "Hz"),
            res_l: plain("LPF Resonance"),
            il: plain("VCF Initial Level"),
            al: plain("VCF Attack Level"),
            fa: shown(plain(""), "VCF Attack", attack_s, "s"),
            fd: shown(plain(""), "VCF Decay", fall_s, "s"),
            fr: shown(plain(""), "VCF Release", fall_s, "s"),
            vcf: plain("VCF Level"),
            sine: plain("Sine"),
            a: shown(plain(""), "VCA Attack", attack_s, "s"),
            d: shown(plain(""), "VCA Decay", fall_s, "s"),
            s: plain("VCA Sustain"),
            r: shown(plain(""), "VCA Release", fall_s, "s"),
            level: plain("Level"),
            ib: plain("Initial Brilliance"),
            ilv: plain("Initial Level"),
            ab: plain("After Brilliance"),
            alv: plain("After Level"),
        }
    }
}

impl Default for SynthParams {
    fn default() -> Self {
        let law = |name: &str, default, to, unit| law(name.into(), default, 1.0, to, unit);
        fn ring_attack(v: f32) -> f32 { attack_s(10.0 * v) }
        fn ring_decay(v: f32) -> f32 { fall_s(10.0 * v) }
        Self {
            tune_coarse: FloatParam::new("Pitch Coarse", 0.0, FloatRange::Linear { min: -500.0, max: 700.0 }).with_unit(" ct").with_value_to_string(formatters::v2s_f32_rounded(0)),
            tune_fine: cents("Pitch Fine", 30.0),
            detune: cents("Detune Ch II", 100.0),
            ring_a: law("Ring Mod Attack", 0.0, ring_attack, "s"),
            ring_d: law("Ring Mod Decay", 0.5, ring_decay, "s"),
            ring_depth: amount("Ring Mod Depth", 0.0),
            ring_speed: law("Ring Mod Speed", 0.5, ring_hz, "Hz"),
            ring_mod: amount("Ring Modulation", 0.0),
            sub_wave: choice("Sub Osc Function", 0, SUB_WAVES),
            sub_speed: law("Sub Osc Speed", 0.45, sub_hz, "Hz"),
            sub_vco: amount("Sub Osc VCO", 0.0),
            sub_vcf: amount("Sub Osc VCF", 0.0),
            sub_vca: amount("Sub Osc VCA", 0.0),
            feet_1: choice("Feet I", 1, FEET),
            feet_2: choice("Feet II", 1, FEET),
            tone_1: choice("Tone I", 13, TONES_1),
            tone_2: choice("Tone II", 13, TONES_2),
            mix: FloatParam::new("Mix", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("I {:.0} : II {:.0}", 100.0 * (2.0 - 2.0 * v).min(1.0), 100.0 * (2.0 * v).min(1.0))))
                .with_string_to_value(Arc::new(|s| {
                    let [a, b] = s.split_once(':').map(|(a, b)| [a, b].map(|x| x.trim().trim_start_matches('I').trim().parse::<f32>().ok()))?;
                    let (a, b) = (a?, b?);
                    Some(if a >= b { 0.5 * b / a.max(1.0) } else { 1.0 - 0.5 * a / b })
                })),
            brilliance: centred("Brilliance"),
            resonance: centred("Resonance"),
            pitchbend: amount("Touch Pitchbend", 0.0),
            after_speed: amount("Touch Speed", 0.0),
            after_vco: amount("Touch VCO", 0.2),
            after_vcf: amount("Touch VCF", 0.0),
            key_bril_low: centred("Kbd Brilliance Low"),
            key_bril_high: centred("Kbd Brilliance High"),
            key_level_low: centred("Kbd Level Low"),
            key_level_high: centred("Kbd Level High"),
            volume: amount("Volume", 0.7),
            pedal: choice("Foot Pedal", 0, &["Exp", "Exp Wah"]),
            sustain: law("Sustain", 0.0, sustain_s, "s"),
            glide: FloatParam::new("Portamento", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 12e3)))
                .with_string_to_value(Arc::new(|s| {
                    let ms = s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok()?;
                    Some(if ms <= 0.0 { 0.0 } else { (ms / 12e3 / 0.17e-3).ln() / 1000f32.ln() })
                })),
            foot_sustain: button("Foot Switch Sustain", false),
            foot_glide: button("Foot Switch Portamento", false),
            sustain_mode: choice("Sustain Mode", 0, &["I", "II"]),
            glissando: choice("Portamento Mode", 0, &["Portamento", "Glissando"]),
            // its range depends on the mode, so it is shown as on the knob
            trem_speed: amount("Tremolo Speed", 0.3),
            trem_depth: amount("Tremolo Depth", 0.6),
            trem_mode: choice("Tremolo Mode", 1, &["Tremolo", "Chorus"]),
            trem_on: button("Tremolo/Chorus", false),
            spread: amount("Voice Spread", 0.25),
            bend_range: semitones("Bend Range", 2, 0, 12),
            i: LayerParams::new("I"),
            ii: LayerParams::new("II"),
            m1: LayerParams::new("M1"),
            m2: LayerParams::new("M2"),
            m3: LayerParams::new("M3"),
            m4: LayerParams::new("M4"),
        }
    }
}

struct Twin77;

/// Number `slider` of panel I, panel II or one of the four memories.
fn slider(layer: usize, slider: usize) -> usize { Ix::layers as usize + layer * Tone::LEN + slider }

// the original's code: green for the filters, red for resonance, grey for level, yellow for release, white for pitch and speed
const GREEN: Color32 = Color32::from_rgb(0x3c, 0x8c, 0x50);
const RED: Color32 = Color32::from_rgb(0xc4, 0x34, 0x2a);
const GREY: Color32 = Color32::from_rgb(0x9c, 0x9e, 0xa0);
const YELLOW: Color32 = Color32::from_rgb(0xe6, 0xb8, 0x2a);
const WHITE: Color32 = Color32::from_rgb(0xf0, 0xee, 0xe8);
const DARK: Color32 = Color32::from_rgb(0x46, 0x46, 0x4a);

/// Where a layer's controls are across the panel, their colours, and what is printed at their ends and below.
type Column = (f32, Option<Color32>, &'static [(f32, &'static str)], &'static str);
const HIGH: &[(f32, &str)] = &[(1.0, "High"), (0.0, "Low")];
const LONG: &[(f32, &str)] = &[(1.0, "Long"), (0.0, "Short")];
const TEN: &[(f32, &str)] = &[(1.0, "10"), (0.0, "0")];
const FIVE: &[(f32, &str)] = &[(1.0, "5"), (0.0, "0")];
const COLUMNS: [Column; Tone::LEN] = [
    (396.0, Some(WHITE), &[(1.0, "Fast"), (0.0, "Slow")], "Speed"), (433.0, Some(GREEN), TEN, "PWM"), (470.0, Some(GREEN), &[(1.0, "90%"), (0.0, "50%")], "PW"),
    (507.0, None, &[], ""), (544.0, None, &[], ""), (581.0, Some(WHITE), TEN, "Noise"),
    (634.0, Some(GREEN), HIGH, "HPF"), (671.0, Some(RED), HIGH, "Res H"), (708.0, Some(GREEN), HIGH, "LPF"), (745.0, Some(RED), HIGH, "Res L"),
    (782.0, Some(GREEN), &[(1.0, "-5"), (0.0, "0")], "IL"), (817.0, Some(GREEN), FIVE, "AL"),
    (854.0, Some(GREEN), LONG, "A"), (890.0, Some(GREEN), LONG, "D"), (927.0, Some(YELLOW), LONG, "R"),
    (980.0, Some(GREY), TEN, "VCF level"), (1017.0, Some(GREY), TEN, "~sine"), (1054.0, Some(DARK), LONG, "A"), (1090.0, Some(DARK), LONG, "D"),
    (1127.0, Some(DARK), TEN, "S"), (1162.0, Some(YELLOW), LONG, "R"), (1200.0, Some(GREY), TEN, "Level"),
    (1254.0, Some(GREEN), TEN, "Brilliance"), (1291.0, Some(GREY), TEN, "Level"), (1328.0, Some(GREEN), TEN, "Brilliance"), (1365.0, Some(GREY), TEN, "Level"),
];
const HEADINGS: [&str; Tone::LEN] = [
    "Speed", "PWM", "PW", "~square", "~saw", "Noise", "HPF", "Res H", "LPF", "Res L", "IL", "AL", "A", "D", "R", "VCF level", "~sine", "A", "D", "S", "R", "Level",
    "Brill.", "Level", "Brill.", "Level",
];
/// The buttons in the space they have.
macro_rules! caps {
    ($($name:literal)*) => { &{ let mut n = 0; [$(($name, { n += 1; n - 1 })),*] } };
}
const CAPS_1: &[(&str, u8)] = caps!("String\n1" "String\n3" "Brass\n1" "Flute" "Electric\npiano" "Clavi-\nchord 1" "Harpsi-\nchord 1" "Organ\n1" "Guitar\n1" "Funky\n1" "Funky\n3" "Memory\n1" "Memory\n3" "Panel");
const CAPS_2: &[(&str, u8)] = caps!("String\n2" "String\n4" "Brass\n2" "Brass\n3" "Bass" "Clavi-\nchord 2" "Harpsi-\nchord 2" "Organ\n2" "Guitar\n2" "Funky\n2" "Funky\n4" "Memory\n2" "Memory\n4" "Panel");
const fn rocker(top: &'static str, bottom: &'static str) -> Rocker {
    Rocker { colour: DARK, upright: true, ends: [top, bottom], first_is_on: false }
}
const FOOT_SUSTAIN: Rocker = rocker("", "On\nSustain");
const FOOT_GLIDE: Rocker = rocker("", "On\nPorta/\nGliss");
const SUSTAIN_MODE: Rocker = rocker("I", "II");
const GLISSANDO: Rocker = rocker("Portamento", "Glissando");
const TREMOLO_ON: Rocker = rocker("Off", "On");

/// The two panels, beside the lid.
fn panels() -> Section {
    let mut s = Section::new("", WHITE, vec![]).at(350.0, 48.0, 1066.0, 254.0).beside_lid();
    for (layer, y) in [108.0, 228.0].into_iter().enumerate() {
        for (i, (x, colour, marks, label)) in COLUMNS.into_iter().enumerate() {
            let index = slider(layer, i);
            s = match colour {
                Some(c) => s.place(x, y, Control { index, label, kind: Kind::Slider(c, marks) }),
                None => s.place(x, y, Control { index, label, kind: Kind::Button }).print(x, y + 27.0, ["~square", "~saw"][i - voice::at::SQUARE]),
            };
        }
        s = s.print(368.0, y, ["I", "II"][layer]);
        for (a, b, name) in [(1254.0, 1291.0, "Initial"), (1328.0, 1365.0, "After")] {
            let (y, mid) = (y - 47.0, (a + b) / 2.0);
            s = s.print(mid, y, name).rule(a, y, mid - 17.0, y).rule(mid + 17.0, y, b, y).rule(a, y, a, y + 4.0).rule(b, y, b, y + 4.0);
        }
    }
    for (a, b, name, wide) in [(382.0, 595.0, "VCO", 12.0), (620.0, 941.0, "VCF", 12.0), (966.0, 1214.0, "VCA", 12.0), (1240.0, 1379.0, "Touch response", 34.0)] {
        let mid = (a + b) / 2.0;
        s = s.print(mid, 171.0, name).rule(a, 171.0, mid - wide, 171.0).rule(mid + wide, 171.0, b, 171.0);
    }
    s
}
/// The four memories, under it.
fn memories() -> Section {
    let mut s = Section::new("", WHITE, vec![]).at(350.0, 48.0, 1066.0, 254.0).under_lid();
    for m in 0..4 {
        let y = MEMORY_TOP + MEMORY_STEP * m as f32;
        for (i, (x, colour, ..)) in COLUMNS.into_iter().enumerate() {
            let kind = colour.map_or(Kind::Button, |c| Kind::Slider(c, &[]));
            s = s.place(x, y, Control { index: slider(2 + m, i), label: "", kind });
        }
    }
    for (c, name) in COLUMNS.iter().zip(HEADINGS) { s = s.print(c.0, 62.0, name).print(c.0, 286.0, name) }
    s
}

impl Instrument for Twin77 {
    const NAME: &'static str = "Twin-77";
    const CLAP_ID: &'static str = "dev.dpvy.twin77";
    const DESCRIPTION: &'static str = "Eight-voice synth with two layers a voice, played by velocity and key pressure, based on the Yamaha CS-80";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::mix as usize, Ix::brilliance as usize, Ix::resonance as usize, Ix::sustain as usize, Ix::glide as usize,
        Ix::after_speed as usize, Ix::after_vco as usize, Ix::after_vcf as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::sub_speed as usize, Ix::sub_vco as usize, Ix::sub_vcf as usize, Ix::sub_vca as usize,
        Ix::ring_speed as usize, Ix::ring_mod as usize, Ix::trem_speed as usize, Ix::trem_depth as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let lever = |colour| Kind::Paddle(colour, false);
        let rests = |colour| Kind::Paddle(colour, true);
        const Y: f32 = 366.0; // the middle of the levers
        const T: f32 = 319.0; // their sections' titles
        let bracket = |s: Section, a: f32, b: f32, wide: f32, name| {
            let mid = (a + b) / 2.0;
            s.print(mid, T, name).rule(a, T, mid - wide, T).rule(mid + wide, T, b, T)
        };
        let mut plate = Section::new("", WHITE, vec![]).at(24.0, 309.0, 1392.0, 99.0)
            // the fine knob stands on the coarse one, and comes first for the mouse
            .place(68.0, Y, c(Ix::tune_fine, "", Kind::Tuning)).place(68.0, Y, c(Ix::tune_coarse, "", Kind::Silver(true))).print(68.0, T, "Pitch")
            .place(126.0, Y, c(Ix::detune, "", rests(WHITE))).print(126.0, T, "Detune").print(126.0, T + 9.0, "Ch II")
            .place(172.0, Y, c(Ix::ring_a, "Attack\ntime", lever(DARK))).place(200.0, Y, c(Ix::ring_d, "Decay\ntime", lever(DARK)))
            .place(228.0, Y, c(Ix::ring_depth, "Depth", lever(GREY))).place(256.0, Y, c(Ix::ring_speed, "Speed", lever(WHITE)))
            .place(286.0, Y, c(Ix::ring_mod, "Modu-\nlation", lever(GREY)))
            .rule(172.0, 395.0, 228.0, 395.0).rule(172.0, 395.0, 172.0, 391.0).rule(200.0, 395.0, 200.0, 391.0).rule(228.0, 395.0, 228.0, 391.0)
            .place(352.0, Y, c(Ix::sub_wave, "Function", lever(DARK))).place(384.0, Y, c(Ix::sub_speed, "Speed", lever(WHITE)))
            .place(412.0, Y, c(Ix::sub_vco, "VCO", lever(WHITE))).place(440.0, Y, c(Ix::sub_vcf, "VCF", lever(GREEN))).place(468.0, Y, c(Ix::sub_vca, "VCA", lever(GREY)))
            .place(520.0, Y, c(Ix::feet_1, "I", lever(WHITE))).place(560.0, Y, c(Ix::feet_2, "II", lever(WHITE))).print(540.0, T, "Feet")
            .place(776.0, 347.0, c(Ix::tone_1, "", Kind::Choice(CAPS_1))).place(776.0, 379.0, c(Ix::tone_2, "", Kind::Choice(CAPS_2)))
            .print(975.0, 347.0, "I").print(975.0, 379.0, "II")
            .place(1000.0, Y, c(Ix::mix, "", rests(DARK))).print(1000.0, T, "Mix").print(1000.0, 337.0, "I").print(1000.0, 396.0, "II")
            .place(1029.0, Y, c(Ix::brilliance, "Brilliance", rests(GREEN)))
            .place(1073.0, Y, c(Ix::resonance, "Resonance", rests(RED)))
            .place(1111.0, Y, c(Ix::pitchbend, "Pitch\nbend", lever(WHITE))).place(1141.0, Y, c(Ix::after_speed, "Speed", lever(WHITE)))
            .place(1169.0, Y, c(Ix::after_vco, "VCO", lever(WHITE))).place(1197.0, Y, c(Ix::after_vcf, "VCF", lever(GREEN)))
            .print(1111.0, 396.0, "Initial").print(1169.0, 396.0, "Sub osc").rule(1131.0, 396.0, 1150.0, 396.0).rule(1188.0, 396.0, 1207.0, 396.0)
            .place(1240.0, Y, c(Ix::key_bril_low, "Low", rests(GREEN))).place(1268.0, Y, c(Ix::key_bril_high, "High", rests(GREEN)))
            .place(1300.0, Y, c(Ix::key_level_low, "Low", rests(GREY))).place(1328.0, Y, c(Ix::key_level_high, "High", rests(GREY)))
            .print(1254.0, 396.0, "Brilliance").print(1314.0, 396.0, "Level")
            .place(1380.0, Y, c(Ix::volume, "", Kind::Knob)).print(1380.0, T, "Volume");
        for (i, name) in ["~sine", "~fall", "~saw", "~square", "Noise", "Off"].into_iter().enumerate() { plate = plate.print(if i % 2 == 0 && i < 4 { 317.0 } else { 330.0 }, Y + 38.0 * (i as f32 / 5.0 - 0.5), name) }
        for (i, name) in ["16'", "8'", "5 1/3", "4'", "2 2/3", "2'"].into_iter().enumerate() { plate = plate.print(540.0, Y + 38.0 * (i as f32 / 5.0 - 0.5), name) }
        for (a, b, wide, name) in [
            (162.0, 296.0, 40.0, "Ring modulator"), (312.0, 478.0, 38.0, "Sub oscillator"), (586.0, 966.0, 36.0, "Tone selector"),
            (1100.0, 1208.0, 42.0, "Touch response"), (1230.0, 1338.0, 46.0, "Keyboard control"),
        ] { plate = bracket(plate, a, b, wide, name) }

        let playing = Section::new("", WHITE, vec![]).at(24.0, 478.0, 268.0, 224.0)
            .place(48.0, 526.0, c(Ix::pedal, "Foot pedal\nselector", Kind::Switch(&["Exp", "Exp\nwah"])))
            .place(128.0, 526.0, c(Ix::sustain, "Sustain", Kind::Slider(YELLOW, LONG))).place(168.0, 526.0, c(Ix::glide, "Porta/\ngliss", Kind::Slider(WHITE, LONG)))
            .place(218.0, 520.0, c(Ix::trem_speed, "Speed", Kind::Knob)).place(264.0, 520.0, c(Ix::trem_depth, "Depth", Kind::Knob))
            .place(44.0, 632.0, c(Ix::foot_sustain, "", Kind::Rocker(&FOOT_SUSTAIN))).place(84.0, 632.0, c(Ix::foot_glide, "", Kind::Rocker(&FOOT_GLIDE)))
            .place(128.0, 632.0, c(Ix::sustain_mode, "", Kind::Rocker(&SUSTAIN_MODE))).place(168.0, 632.0, c(Ix::glissando, "", Kind::Rocker(&GLISSANDO)))
            .print(64.0, 683.0, "Foot switch").rule(44.0, 676.0, 84.0, 676.0).rule(44.0, 676.0, 44.0, 672.0).rule(84.0, 676.0, 84.0, 674.0)
            .place(225.0, 632.0, c(Ix::trem_mode, "", Kind::Slide(&[("Tremolo", 0), ("Chorus", 1)]))).place(268.0, 632.0, c(Ix::trem_on, "", Kind::Rocker(&TREMOLO_ON)));
        // what the original does without
        let ours = Section::new("", WHITE, vec![]).at(1337.0, 478.0, 79.0, 224.0)
            .place(1376.0, 530.0, c(Ix::spread, "Voice\nspread", Kind::Knob)).place(1376.0, 622.0, c(Ix::bend_range, "Bend\nrange", Kind::Dial(&[(0.0, "0"), (1.0, "12")])));
        Panel {
            name: "Twin-77",
            tagline: "Eight-voice two-layer synthesizer",
            size: (1440, 716),
            style: TOURING,
            rows: vec![vec![panels(), memories(), plate, playing, ours]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let tones = [Ix::tone_1, Ix::tone_2].map(|i| read(i as usize) as usize);
        let tones = std::array::from_fn(|row| {
            let layer = match tones[row] {
                b if b < TONES[row].len() => return TONES[row][b],
                11 => 2 + row,
                12 => 4 + row,
                _ => row,
            };
            Tone(std::array::from_fn(|i| read(slider(layer, i))))
        });
        let mut v = |i: Ix| read(i as usize);
        macro_rules! at { ($i:ident) => { v(Ix::$i) as usize }; }
        Patch {
            tones,
            tune_cents: v(Ix::tune_coarse) + v(Ix::tune_fine),
            detune_cents: v(Ix::detune),
            feet: [RATIOS[at!(feet_1).min(5)], RATIOS[at!(feet_2).min(5)]],
            ring_a: v(Ix::ring_a),
            ring_d: v(Ix::ring_d),
            ring_depth: v(Ix::ring_depth),
            ring_speed: v(Ix::ring_speed),
            ring_mod: v(Ix::ring_mod),
            sub: [Some(LfoShape::Sine), Some(LfoShape::Fall), Some(LfoShape::Saw), Some(LfoShape::Square), Some(LfoShape::Noise), None][at!(sub_wave).min(5)],
            sub_speed: v(Ix::sub_speed),
            sub_vco: v(Ix::sub_vco),
            sub_vcf: v(Ix::sub_vcf),
            sub_vca: v(Ix::sub_vca),
            mix: v(Ix::mix),
            brilliance: v(Ix::brilliance),
            resonance: v(Ix::resonance),
            pitchbend: v(Ix::pitchbend),
            after_speed: v(Ix::after_speed),
            after_vco: v(Ix::after_vco),
            after_vcf: v(Ix::after_vcf),
            key_bril: [v(Ix::key_bril_low), v(Ix::key_bril_high)],
            key_level: [v(Ix::key_level_low), v(Ix::key_level_high)],
            volume: v(Ix::volume),
            wah: at!(pedal) == 1,
            sustain: v(Ix::sustain),
            glide: v(Ix::glide),
            foot_sustain: at!(foot_sustain) == 1,
            foot_glide: at!(foot_glide) == 1,
            one_tail: at!(sustain_mode) == 1,
            glissando: at!(glissando) == 1,
            trem_on: at!(trem_on) == 1,
            trem_fast: at!(trem_mode) == 0,
            trem_speed: v(Ix::trem_speed),
            trem_depth: v(Ix::trem_depth),
            spread: v(Ix::spread),
            bend_range: v(Ix::bend_range),
        }
    }
}

synth_plugin::export!(Twin77);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Twin77>::check_panel_and_presets();
    }

    /// Every parameter at its default but for these.
    fn patch(set: &[(usize, f32)]) -> Patch {
        let p = SynthParams::default();
        let map = p.param_map();
        Twin77::patch(&mut |i| set.iter().find(|s| s.0 == i).map_or_else(|| unsafe { map[i].1.preview_plain(map[i].1.default_normalized_value()) }, |s| s.1))
    }

    #[test]
    fn each_button_brings_its_own_tone() {
        assert_eq!(patch(&[]).tones, [START; 2]);
        // a mark on one slider of every panel and memory
        let mut set: Vec<(usize, f32)> = (0..6).map(|l| (slider(l, voice::at::LPF), 1.0 + l as f32)).collect();
        for (button, want) in [(13.0, [1.0, 2.0]), (11.0, [3.0, 4.0]), (12.0, [5.0, 6.0])] {
            set.extend([(Ix::tone_1 as usize, button), (Ix::tone_2 as usize, button)]);
            assert_eq!(patch(&set).tones.map(|t| t.0[voice::at::LPF]), want);
            set.truncate(6);
        }
        assert_eq!(patch(&[(Ix::tone_1 as usize, 3.0), (Ix::tone_2 as usize, 4.0)]).tones, [TONES[0][3], TONES[1][4]]);
        assert_eq!([TONES_1.len(), TONES_2.len(), CAPS_1.len(), CAPS_2.len()], [TONES[0].len() + 3; 4]);
    }

    #[test]
    fn sliders_read_back_what_they_show() {
        let p = SynthParams::default();
        for q in [&p.i.lpf, &p.i.hpf, &p.ii.speed, &p.m1.fa, &p.m4.r, &p.ring_speed, &p.sub_speed, &p.sustain, &p.glide, &p.ring_d, &p.brilliance, &p.mix, &p.trem_speed] {
            for v in [0.2, 0.55, 0.9] {
                let text = q.normalized_value_to_string(v, true);
                let back = q.string_to_normalized_value(&text).unwrap();
                assert!((back - v).abs() < 0.02, "{}: {text} came back as {back}, not {v}", q.name());
            }
        }
    }
}
