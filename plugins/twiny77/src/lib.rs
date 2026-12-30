//! Twin-Y77, an eight-voice synth plug-in with two layers to a voice, played by velocity and key pressure, based on the Yamaha
//! CS-80: parameters and the panel's layout.

mod tones;
mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{lfo::LfoShape, unit::{Cents, Semis}};
use synth_panel::{Color32, Control, Kind, MEMORY_STEP, MEMORY_TOP, Panel, Rocker, Section, TOURING};
use synth_plugin::{Instrument, controls::{rounded, signed}, settings::*};
use tones::TONES;
use voice::{Poly, attack_s, fall_s, glide_s, hpf_hz, lpf_hz, pwm_hz, ring_hz, sub_hz, sustain_s};

// levers and rockers count from the top
const SUB_WAVES: &[&str] = &["Sine", "Falling Saw", "Rising Saw", "Square", "Noise", "Off"];
const SUB_SHAPES: [Option<LfoShape>; 6] = [Some(LfoShape::Sine), Some(LfoShape::Fall), Some(LfoShape::Saw), Some(LfoShape::Square), Some(LfoShape::Noise), None];
const FEET: &[&str] = &["16'", "8'", "5 1/3'", "4'", "2 2/3'", "2'"];
const RATIOS: [f32; 6] = [0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
const TONES_1: &[&str] = &[
    "String 1", "String 3", "Brass 1", "Flute", "Electric Piano", "Clavi 1", "Harpsi 1", "Organ 1", "Guitar 1", "Funky 1", "Funky 3", "Memory 1", "Memory 3", "Panel",
];
const TONES_2: &[&str] = &[
    "String 2", "String 4", "Brass 2", "Brass 3", "Bass", "Clavi 2", "Harpsi 2", "Organ 2", "Guitar 2", "Funky 2", "Funky 4", "Memory 2", "Memory 4", "Panel",
];

/// A control that is kept as its travel, 0 to `top`, but shown as the hertz or seconds it stands for.
fn law(name: &str, default: f32, top: f32, to: fn(f32) -> f32, unit: &'static str) -> Setting<f32> {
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
        .into()
}
/// A lever that rests in the middle, shown as -5 to +5.
fn centred(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| signed(v * 5.0, 1)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 5.0)))
        .into()
}

fn balance(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("I {:.0} : II {:.0}", 100.0 * (2.0 - 2.0 * v).min(1.0), 100.0 * (2.0 * v).min(1.0))))
        .with_string_to_value(Arc::new(|s| {
            let [a, b] = s.split_once(':').map(|(a, b)| [a, b].map(|x| x.trim().trim_start_matches('I').trim().parse::<f32>().ok()))?;
            let (a, b) = (a?, b?);
            Some(if a >= b { 0.5 * b / a.max(1.0) } else { 1.0 - 0.5 * a / b })
        }))
        .into()
}
fn portamento(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 12e3)))
        .with_string_to_value(Arc::new(|s| {
            let ms = s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok()?;
            Some(if ms <= 0.0 { 0.0 } else { ((ms / 12e3 / 0.17e-3).ln() / 1000f32.ln()).max(0.005) })
        }))
        .into()
}
/// A layer's slider, 0 to 10.
fn slider(layer: &str, name: &str, default: f32) -> Setting<f32> {
    FloatParam::new(format!("{layer} {name}"), default, FloatRange::Linear { min: 0.0, max: 10.0 }).with_value_to_string(Arc::new(|v| format!("{v:.1}"))).into()
}
/// One that shows what it stands for.
fn slider_as(layer: &str, name: &str, default: f32, to: fn(f32) -> f32, unit: &'static str) -> Setting<f32> {
    law(&format!("{layer} {name}"), default, 10.0, to, unit)
}

synth_plugin::settings! {
    /// Everything the panel sets. Levers are 0..1, or -1..1 where they rest in the middle.
    pub struct Patch {
        tune_coarse: Cents = FloatParam::new("Pitch Coarse", 0.0, FloatRange::Linear { min: -500.0, max: 700.0 })
            .with_unit(" ct").with_value_to_string(rounded(0)).into(),
        tune_fine: Cents = cents("Pitch Fine", 30.0),
        /// Of layer II.
        detune: Cents = cents("Detune Ch II", 100.0),
        ring_a: f32 = law("Ring Mod Attack", 0.0, 1.0, |v| attack_s(10.0 * v), "s"),
        ring_d: f32 = law("Ring Mod Decay", 0.5, 1.0, |v| fall_s(10.0 * v), "s"),
        ring_depth: f32 = amount("Ring Mod Depth", 0.0),
        ring_speed: f32 = law("Ring Mod Speed", 0.5, 1.0, ring_hz, "Hz"),
        ring_mod: f32 = amount("Ring Modulation", 0.0),
        sub_wave: usize = pick("Sub Osc Function", 0, SUB_WAVES),
        sub_speed: f32 = law("Sub Osc Speed", 0.45, 1.0, sub_hz, "Hz"),
        sub_vco: f32 = amount("Sub Osc VCO", 0.0),
        sub_vcf: f32 = amount("Sub Osc VCF", 0.0),
        sub_vca: f32 = amount("Sub Osc VCA", 0.0),
        feet_1: usize = pick("Feet I", 1, FEET),
        feet_2: usize = pick("Feet II", 1, FEET),
        tone_1: usize = pick("Tone I", 13, TONES_1),
        tone_2: usize = pick("Tone II", 13, TONES_2),
        /// 0 is layer I, 1 is layer II.
        mix: f32 = balance("Mix"),
        brilliance: f32 = centred("Brilliance"),
        resonance: f32 = centred("Resonance"),
        pitchbend: f32 = amount("Touch Pitchbend", 0.0),
        after_speed: f32 = amount("Touch Speed", 0.0),
        after_vco: f32 = amount("Touch VCO", 0.2),
        after_vcf: f32 = amount("Touch VCF", 0.0),
        key_bril_low: f32 = centred("Kbd Brilliance Low"),
        key_bril_high: f32 = centred("Kbd Brilliance High"),
        key_level_low: f32 = centred("Kbd Level Low"),
        key_level_high: f32 = centred("Kbd Level High"),
        volume: f32 = amount("Volume", 0.7),
        /// The expression pedal moves the filters too.
        pedal: bool = either("Foot Pedal", false, &["Exp", "Exp Wah"]),
        sustain: f32 = law("Sustain", 0.0, 1.0, sustain_s, "s"),
        glide: f32 = portamento("Portamento"),
        /// These two work only while the foot switch is down.
        foot_sustain: bool = button("Foot Switch Sustain", false),
        foot_glide: bool = button("Foot Switch Portamento", false),
        /// II: each new note ends the tails of the last ones.
        sustain_mode: bool = either("Sustain Mode", false, &["I", "II"]),
        glissando: bool = either("Portamento Mode", false, &["Portamento", "Glissando"]),
        // its range depends on the mode, so it is shown as on the knob
        trem_speed: f32 = amount("Tremolo Speed", 0.3),
        trem_depth: f32 = amount("Tremolo Depth", 0.6),
        /// The chorus, which is slower.
        trem_mode: bool = either("Tremolo Mode", true, &["Tremolo", "Chorus"]),
        trem_on: bool = button("Tremolo/Chorus", false),
        /// How far apart the voices are.
        spread: f32 = amount("Voice Spread", 0.25),
        bend_range: Semis = semitones("Bend Range", 2, 0, 12),
    }
    with {
        /// Of layer I and layer II, from wherever the tone selector points.
        tones: [Tone; 2] = chosen,
    }
    for {
        i: "I" in "Panel I", ii: "II" in "Panel II",
        m1: "M1" in "Memory 1", m2: "M2" in "Memory 2", m3: "M3" in "Memory 3", m4: "M4" in "Memory 4",
    }
    /// The sliders of one layer, 0 to 10 as in the original's charts, in their order. They start as a saw that answers to touch.
    #[derive(PartialEq)]
    pub struct Tone(layer) {
        speed: f32 = slider_as(layer, "PWM Speed", 5.0, pwm_hz, "Hz"),
        pwm: f32 = slider(layer, "PWM", 0.0),
        pw: f32 = slider(layer, "PW", 0.0),
        square: bool = button(&format!("{layer} Square"), false),
        saw: bool = button(&format!("{layer} Saw"), true),
        noise: f32 = slider(layer, "Noise", 0.0),
        hpf: f32 = slider_as(layer, "HPF", 0.0, hpf_hz, "Hz"),
        res_h: f32 = slider(layer, "HPF Resonance", 0.0),
        lpf: f32 = slider_as(layer, "LPF", 5.0, lpf_hz, "Hz"),
        res_l: f32 = slider(layer, "LPF Resonance", 0.0),
        il: f32 = slider(layer, "VCF Initial Level", 0.0),
        al: f32 = slider(layer, "VCF Attack Level", 3.0),
        fa: f32 = slider_as(layer, "VCF Attack", 3.0, attack_s, "s"),
        fd: f32 = slider_as(layer, "VCF Decay", 6.0, fall_s, "s"),
        fr: f32 = slider_as(layer, "VCF Release", 4.0, fall_s, "s"),
        vcf: f32 = slider(layer, "VCF Level", 10.0),
        sine: f32 = slider(layer, "Sine", 0.0),
        a: f32 = slider_as(layer, "VCA Attack", 2.0, attack_s, "s"),
        d: f32 = slider_as(layer, "VCA Decay", 4.8, fall_s, "s"),
        s: f32 = slider(layer, "VCA Sustain", 8.0),
        r: f32 = slider_as(layer, "VCA Release", 4.0, fall_s, "s"),
        level: f32 = slider(layer, "Level", 5.0),
        ib: f32 = slider(layer, "Initial Brilliance", 4.0),
        ilv: f32 = slider(layer, "Initial Level", 6.0),
        ab: f32 = slider(layer, "After Brilliance", 3.0),
        alv: f32 = slider(layer, "After Level", 5.0),
    }
}

impl Patch {
    /// Times the pitch of 8'.
    pub fn feet(&self) -> [f32; 2] { [self.feet_1, self.feet_2].map(|i| RATIOS[i.min(5)]) }
    /// What the sub oscillator plays; `None` stops it.
    pub fn sub(&self) -> Option<LfoShape> { SUB_SHAPES[self.sub_wave.min(5)] }
}

/// The tones that the selector's buttons bring: 11 of its own, two memories, or the panel.
fn chosen(read: &mut dyn FnMut(usize) -> f32) -> [Tone; 2] {
    let buttons = [Ix::tone_1, Ix::tone_2].map(|i| read(i as usize) as usize);
    std::array::from_fn(|row| {
        let copy = match buttons[row] {
            b if b < TONES[row].len() => return Tone::of(|i| TONES[row][b][i]),
            11 => 2 + row,
            12 => 4 + row,
            _ => row,
        };
        Tone::of(|i| read(Tone::at(copy, i)))
    })
}

struct TwinY77;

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
const COLUMNS: [Column; Tone::IDS.len()] = [
    (396.0, Some(WHITE), &[(1.0, "Fast"), (0.0, "Slow")], "Speed"), (433.0, Some(GREEN), TEN, "PWM"), (470.0, Some(GREEN), &[(1.0, "90%"), (0.0, "50%")], "PW"),
    (507.0, None, &[], ""), (544.0, None, &[], ""), (581.0, Some(WHITE), TEN, "Noise"),
    (634.0, Some(GREEN), HIGH, "HPF"), (671.0, Some(RED), HIGH, "Res H"), (708.0, Some(GREEN), HIGH, "LPF"), (745.0, Some(RED), HIGH, "Res L"),
    (782.0, Some(GREEN), &[(1.0, "-5"), (0.0, "0")], "IL"), (817.0, Some(GREEN), FIVE, "AL"),
    (854.0, Some(GREEN), LONG, "A"), (890.0, Some(GREEN), LONG, "D"), (927.0, Some(YELLOW), LONG, "R"),
    (980.0, Some(GREY), TEN, "VCF level"), (1017.0, Some(GREY), TEN, "~sine"), (1054.0, Some(DARK), LONG, "A"), (1090.0, Some(DARK), LONG, "D"),
    (1127.0, Some(DARK), TEN, "S"), (1162.0, Some(YELLOW), LONG, "R"), (1200.0, Some(GREY), TEN, "Level"),
    (1254.0, Some(GREEN), TEN, "Brilliance"), (1291.0, Some(GREY), TEN, "Level"), (1328.0, Some(GREEN), TEN, "Brilliance"), (1365.0, Some(GREY), TEN, "Level"),
];
const HEADINGS: [&str; Tone::IDS.len()] = [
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
            let index = Tone::at(layer, i);
            s = match colour {
                Some(c) => s.place(x, y, Control { index, label, kind: Kind::Slider(c, marks) }),
                None => s.place(x, y, Control { index, label, kind: Kind::Button }).print(x, y + 27.0, HEADINGS[i]),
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
            s = s.place(x, y, Control { index: Tone::at(2 + m, i), label: "", kind });
        }
    }
    for (c, name) in COLUMNS.iter().zip(HEADINGS) { s = s.print(c.0, 62.0, name).print(c.0, 286.0, name) }
    s
}

impl Instrument for TwinY77 {
    const NAME: &'static str = "Twin-Y77";
    const CLAP_ID: &'static str = "dev.dpvy.twin77";
    const DESCRIPTION: &'static str = "Eight voices with two layers, based on the Yamaha CS-80";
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
            name: "Twin-Y77",
            tagline: "Eight-voice two-layer synthesizer",
            size: (1440, 716),
            style: TOURING,
            rows: vec![vec![panels(), memories(), plate, playing, ours]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        Patch::read(read)
    }
}

synth_plugin::export!(TwinY77);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<TwinY77>::check_panel_and_presets();
    }

    /// Every parameter at its default but for these.
    fn patch(set: &[(usize, f32)]) -> Patch {
        let p = SynthParams::default();
        let map = p.param_map();
        TwinY77::patch(&mut |i| set.iter().find(|s| s.0 == i).map_or_else(|| unsafe { map[i].1.preview_plain(map[i].1.default_normalized_value()) }, |s| s.1))
    }

    #[test]
    fn each_button_brings_its_own_tone() {
        let start = [5., 0., 0., 0., 1., 0., 0., 0., 5., 0., 0., 3., 3., 6., 4., 10., 0., 2., 4.8, 8., 4., 5., 4., 6., 3., 5.];
        assert_eq!(patch(&[]).tones, [Tone::of(|i| start[i]); 2]);
        // a mark on one slider of every panel and memory
        let lpf = Tone::IDS.iter().position(|id| *id == "lpf").unwrap();
        let mut set: Vec<(usize, f32)> = (0..6).map(|copy| (Tone::at(copy, lpf), 1.0 + copy as f32)).collect();
        for (button, want) in [(13.0, [1.0, 2.0]), (11.0, [3.0, 4.0]), (12.0, [5.0, 6.0])] {
            set.extend([(Ix::tone_1 as usize, button), (Ix::tone_2 as usize, button)]);
            assert_eq!(patch(&set).tones.map(|t| t.lpf), want);
            set.truncate(6);
        }
        assert_eq!(patch(&[(Ix::tone_1 as usize, 3.0), (Ix::tone_2 as usize, 4.0)]).tones, [TONES[0][3], TONES[1][4]].map(|t| Tone::of(|i| t[i])));
        assert_eq!([TONES_1.len(), TONES_2.len(), CAPS_1.len(), CAPS_2.len()], [TONES[0].len() + 3; 4]);
    }

    #[test]
    fn sliders_read_back_what_they_show() {
        let p = SynthParams::default();
        let map = p.param_map();
        for id in ["i_lpf", "i_hpf", "ii_speed", "m1_fa", "m4_r", "ring_speed", "sub_speed", "sustain", "glide", "ring_d", "brilliance", "mix", "trem_speed"] {
            let q = map.iter().find(|m| m.0 == id).unwrap().1;
            for v in [0.2, 0.55, 0.9] {
                let text = unsafe { q.normalized_value_to_string(v, true) };
                let back = unsafe { q.string_to_normalized_value(&text) }.unwrap();
                assert!((back - v).abs() < 0.02, "{id}: {text} came back as {back}, not {v}");
            }
        }
    }
}
