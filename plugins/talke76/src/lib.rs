//! Talk-E76, a vocoder based on the full-size EMS Vocoder of 1976: parameters and the panel's layout. It is two plug-ins with one sound: `TalkE76`
//! is played from the keys and hears the voice as its input, `TalkE76Insert` goes on the voice's own track and hears another one at the side.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::vocoder::full::BANDS;
use synth_panel::{Color32, Control, DESKTOP, Kind, Panel, Section};
use synth_plugin::{Inputs, Instrument, controls::*};
use voice::{Gate, MOST_FOLLOW, OSCS, OscPatch, Patch, ShiftPatch, Vocoder};

synth_plugin::params!(
    speech, squelch, path, bands, quality, zero, slew, run, slew_wheel,
    osc1_hz, osc1_pitch, osc1_follow, osc1_wheel, osc1_keys, osc1_wave, osc1_gate, osc1,
    osc2_hz, osc2_pitch, osc2_follow, osc2_wheel, osc2_keys, osc2_wave, osc2_gate, osc2,
    side, side_gate, own, own_gate, colour, noise_gate, noise,
    mix_speech, mix_excitation, mix_vocoder, volume, position,
    shift, shift_pitch, shift_follow, shift_wheel, shifter, pan, up_mix, down_mix, shift_squelch,
    spread, glide,
    level1, level2, level3, level4, level5, level6, level7, level8, level9, level10, level11, level12, level13, level14, level15, level16, level17,
    level18, level19, level20, level21, level22,
    pin1, pin2, pin3, pin4, pin5, pin6, pin7, pin8, pin9, pin10, pin11, pin12, pin13, pin14, pin15, pin16, pin17, pin18, pin19, pin20, pin21, pin22,
);
/// What is printed beside each row of the patchboard: the maker's own list, in which the brochure lacks the nineteenth frequency.
const HZ: [&str; BANDS] = [
    "Low-pass", "205 Hz", "249", "303", "367", "444", "539", "653", "791", "958", "1161", "1406", "1703", "2064", "2500", "3030", "3670", "4447", "5388", "6519", "7888",
    "High-pass",
];
const LEVELS: usize = Ix::level1 as usize;
const PINS: usize = Ix::pin1 as usize;
/// A parameter of the second oscillator, from the first one's.
const TWIN: usize = Ix::osc2_hz as usize - Ix::osc1_hz as usize;
/// The FREQUENCY dials' pitch when a key is to play its own note.
const IN_TUNE: f32 = 261.625_58;

enum Param {
    Float(FloatParam),
    Int(IntParam),
}
/// In the order of `IDS`. A list, because the two plug-ins start out differently and the bands are many.
struct TalkParams<const INSERT: bool>(Vec<Param>);

// Safety: the list never changes, so the pointers are good for as long as it lives
unsafe impl<const INSERT: bool> Params for TalkParams<INSERT> {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        let of = |(id, p): (&&str, &Param)| {
            let ptr = match p { Param::Float(p) => nih_plug::prelude::Param::as_ptr(p), Param::Int(p) => nih_plug::prelude::Param::as_ptr(p) };
            (id.to_string(), ptr, String::new())
        };
        IDS.iter().zip(&self.0).map(of).collect()
    }
}

/// The bands with a pin in this column, as text: "3 5", or "None".
fn pins_text(v: i32) -> String {
    let all: Vec<String> = (0..BANDS).filter(|b| v >> b & 1 == 1).map(|b| (b + 1).to_string()).collect();
    if all.is_empty() { "None".into() } else { all.join(" ") }
}
fn pins_value(s: &str) -> Option<i32> {
    if s.trim().eq_ignore_ascii_case("none") { return Some(0) }
    s.split(|c: char| !c.is_ascii_digit()).filter(|t| !t.is_empty()).try_fold(0, |v, t| {
        let b: usize = t.parse().ok()?;
        (1..=BANDS).contains(&b).then(|| v | 1 << (b - 1))
    })
}
/// Which bands of the voice open this one of the excitation: a bit for each.
fn pin(band: usize) -> IntParam {
    IntParam::new(format!("Pins {}", band + 1), 1 << band, IntRange::Linear { min: 0, max: (1 << BANDS) - 1 })
        .with_value_to_string(Arc::new(pins_text)).with_string_to_value(Arc::new(pins_value))
}
/// As on the panel, -5 to 5.
fn pitch(name: &str) -> FloatParam {
    FloatParam::new(name, 2.5, FloatRange::Linear { min: -5.0, max: 5.0 })
        .with_value_to_string(Arc::new(|v| if v.abs() < 0.05 { "0.0".into() } else { format!("{v:+.1}") }))
        .with_string_to_value(Arc::new(|s| s.trim().parse().ok()))
}
fn dial(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    // the same turn for every octave
    let text = |v: f32| if v < 9.995 { format!("{v:.3}") } else if v < 999.95 { format!("{v:.2}") } else { format!("{v:.1}") };
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor: 0.25 }).with_unit(" Hz").with_value_to_string(Arc::new(text))
}

/// The low-pass before the pitch is read, from 1000 Hz at the knob's 0, erratic, to 100 Hz at 10, normal.
fn quality() -> FloatParam {
    const UP: FloatRange = FloatRange::Skewed { min: 100.0, max: 1000.0, factor: 0.5 };
    FloatParam::new("Pitch Quality", 150.0, FloatRange::Reversed(&UP)).with_unit(" Hz").with_value_to_string(formatters::v2s_f32_rounded(0))
}

const FOLLOW: &[&str] = &["Variable", "Off", "Calibrated"];
const TONE_GATE: &[&str] = &["Voiced", "Off", "On"];
const SIDE_GATE: &[&str] = &["Voiced", "On", "Unvoiced"];
const NOISE_GATE: &[&str] = &["On", "Off", "Unvoiced"];

impl<const INSERT: bool> Default for TalkParams<INSERT> {
    fn default() -> Self {
        use Param::{Float, Int};
        let osc = |n: usize| {
            let named = |t: &str| format!("Osc {n} {t}");
            [
                Float(dial(&named("Frequency"), if INSERT { IN_TUNE / 2.0 } else { IN_TUNE }, 1.0, 10000.0)),
                Float(pitch(&named("Pitch"))),
                Int(choice(&named("Pitch Reader"), 1, FOLLOW)),
                Int(button(&named("Wheel"), false)),
                Int(choice(&named("Plays"), !INSERT as i32, &["Drone", "Keys"])),
                Int(choice(&named("Wave"), 0, &["Ramp", "Square"])),
                Int(choice(&named("Gate"), 2, TONE_GATE)),
                Float(amount(&named("Level"), if n == 1 { 0.7 } else { 0.0 })),
            ]
        };
        let mut p = vec![
            Float(amount("Speech Level", 0.7)),
            Int(button("Squelch", true)),
            Int(choice("Speech Path", 0, &["Direct", "Equaliser"])),
            Int(choice("Bands", 0, &["Exact", "Within 3 %"])),
            Float(quality()),
            Float(dial("Pitch Zero", IN_TUNE, 50.0, 1000.0)),
            Float(amount("Slew", 1.0)),
            Int(choice("Freeze", 1, &["Frozen", "Run"])),
            Float(amount("Wheel To Slew", 0.0)),
        ];
        p.extend(osc(1));
        p.extend(osc(2));
        p.extend([
            Float(amount("Excitation A Level", 0.7)),
            Int(choice("Excitation A Gate", 1, SIDE_GATE)),
            Float(amount("Excitation B Level", 0.0)),
            Int(choice("Excitation B Gate", 1, SIDE_GATE)),
            Float(hertz("Noise Colour", 1400.0, 100.0, 16000.0, 4.0)),
            Int(choice("Noise Gate", 2, NOISE_GATE)),
            Float(amount("Noise Level", 0.7)),
            Float(amount("Mix Speech", 0.0)),
            Float(amount("Mix Excitation", 0.0)),
            Float(amount("Mix Vocoder", 0.7)),
            Float(amount("Volume", 0.7)),
            Int(choice("Shifter Position", 2, &["A Speech", "B Excitation", "C Vocoder", "D Mix"])),
            Float(dial("Shift", 0.0, 0.0, 1000.0)),
            Float(pitch("Shift Pitch")),
            Int(choice("Shift Pitch Reader", 1, FOLLOW)),
            Int(button("Shift Wheel", false)),
            Int(button("Shifter", false)),
            Float(amount("Shift Output", 1.0)),
            Float(amount("Up Mix", 1.0)),
            Float(amount("Down Mix", 1.0)),
            Float(amount("Shift Squelch", 0.0)),
            Float(FloatParam::new("Key Spread", 1.0, FloatRange::Linear { min: 0.0, max: 2.0 }).with_value_to_string(formatters::v2s_f32_rounded(2))),
            Float(time("Glide", 0.0, 0.0, 2.0, 2.0)),
        ]);
        p.extend((0..BANDS).map(|b| Float(amount(&format!("Level {}", b + 1), 0.7))));
        p.extend((0..BANDS).map(|b| Int(pin(b))));
        Self(p)
    }
}

/// The sizes are the panel's own, from the top left.
fn front() -> Panel {
    use Kind::{Holes, Knob, Rotary, Silver, Switch, Tuning};
    let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
    let cap = |r, g, b| Color32::from_rgb(r, g, b);
    let (green, white, blue, red) = (cap(0x3e, 0x72, 0x46), cap(0xd8, 0xd8, 0xd4), cap(0x34, 0x74, 0xc4), cap(0xd0, 0x4a, 0x48));
    const OFF_ON: Kind = Switch(&["Off", "On"]);
    const READER: Kind = Switch(&["Var.", "Off", "Cal."]);
    // a section's box, and more of its controls in another colour
    let bay = |title, x, y, w, h| Section::new(title, white, vec![]).at(x, y, w, h);
    let more = |colour| Section::new("", colour, vec![]).at(0.0, 0.0, 0.0, 0.0);

    let mut levels = bay("", 36.0, 534.0, 1368.0, 126.0);
    for b in 0..BANDS {
        levels = levels.place(74.0 + 61.5 * b as f32, if b % 2 == 0 { 624.0 } else { 584.0 }, Control { index: LEVELS + b, label: "", kind: Tuning });
    }
    let mut pins = bay("Filter bank patching", 36.0, 176.0, 494.0, 274.0);
    for b in 0..BANDS {
        pins = pins.print(401.0, 195.0 + Kind::HOLE * (b as f32 + 0.5), HZ[b]).place(150.0 + Kind::HOLE * (b as f32 + 0.5), 316.0, Control { index: PINS + b, label: "", kind: Holes(BANDS as u8) });
    }
    let osc = |n: usize| {
        let at = |ix: Ix, label, kind| Control { index: ix as usize + n * TWIN, label, kind };
        let x = 538.0 + 158.0 * n as f32;
        [
            bay(["VCO  1", "VCO  2"][n], x, 98.0, 154.0, 352.0).place(x + 106.0, 410.0, at(Ix::osc1, "Level", Knob))
                .place(x + 34.0, 269.0, at(Ix::osc1_wheel, "Wheel", OFF_ON)).place(x + 78.0, 269.0, at(Ix::osc1_follow, "Pitch", READER))
                .place(x + 122.0, 269.0, at(Ix::osc1_keys, "Plays", Switch(&["Drone", "Keys"])))
                .place(x + 34.0, 354.0, at(Ix::osc1_wave, "Wave", Switch(&["~saw", "~square"]))).place(x + 106.0, 340.0, at(Ix::osc1_gate, "", Switch(&["V", "Off", "On"]))),
            more(blue).place(x + 77.0, 146.0, at(Ix::osc1_hz, "Frequency", Silver(false))).place(x + 77.0, 212.0, at(Ix::osc1_pitch, "Pitch", Tuning)),
        ]
    };
    let [osc1, blue1] = osc(0);
    let [osc2, blue2] = osc(1);
    Panel {
        name: "Talk-E76",
        tagline: "Vocoder",
        size: (1440, 824),
        style: DESKTOP,
        rows: vec![vec![
            bay("Speech", 36.0, 18.0, 150.0, 76.0),
            more(red).place(110.0, 62.0, c(Ix::speech, "Level", Knob)),
            bay("Pitch extractor", 36.0, 98.0, 220.0, 74.0),
            more(red).place(98.0, 146.0, c(Ix::quality, "Quality", Knob)),
            more(blue).place(200.0, 137.0, c(Ix::zero, "Set zero", Silver(false))),
            bay("Slew-freeze", 260.0, 98.0, 270.0, 74.0).place(350.0, 138.0, c(Ix::run, "", Switch(&["Freeze", "Run"]))),
            more(red).place(422.0, 140.0, c(Ix::slew, "Slew", Knob)).place(490.0, 140.0, c(Ix::slew_wheel, "Wheel", Knob)),
            pins,
            osc1, blue1, osc2, blue2,
            bay("Excitation A", 854.0, 98.0, 226.0, 108.0).place(910.0, 152.0, c(Ix::side, "Level", Knob)).place(1006.0, 154.0, c(Ix::side_gate, "", Switch(&["V", "On", "UV"]))),
            bay("Excitation B: the voice", 854.0, 210.0, 226.0, 108.0).place(910.0, 264.0, c(Ix::own, "Level", Knob)).place(1006.0, 266.0, c(Ix::own_gate, "", Switch(&["V", "On", "UV"]))),
            bay("Noise", 854.0, 322.0, 226.0, 128.0).place(962.0, 390.0, c(Ix::noise, "Level", Knob)).place(1036.0, 390.0, c(Ix::noise_gate, "", Switch(&["On", "Off", "UV"]))),
            more(blue).place(894.0, 390.0, c(Ix::colour, "Colour", Knob)),
            bay("Output mixer", 1084.0, 98.0, 320.0, 220.0).place(1136.0, 156.0, c(Ix::mix_speech, "Speech", Knob)).place(1216.0, 156.0, c(Ix::mix_excitation, "Excitation", Knob))
                .place(1136.0, 252.0, c(Ix::mix_vocoder, "Vocoder", Knob)).place(1216.0, 252.0, c(Ix::volume, "Mixed output", Knob))
                .place(1330.0, 160.0, c(Ix::path, "Speech path", Switch(&["Direct", "Equaliser"]))).place(1330.0, 256.0, c(Ix::bands, "Bands", Switch(&["Exact", "Within 3 %"]))),
            bay("", 1084.0, 322.0, 320.0, 128.0).place(1330.0, 390.0, c(Ix::squelch, "Squelch", OFF_ON)),
            more(blue).place(1176.0, 390.0, c(Ix::position, "Shifter position", Rotary(&["A", "B", "C", "D"]))),
            bay("Frequency shifter", 36.0, 454.0, 1368.0, 76.0).place(424.0, 494.0, c(Ix::shift_follow, "", Switch(&["Variable", "Off", "Calibrated"])))
                .place(540.0, 494.0, c(Ix::shift_wheel, "Wheel", OFF_ON)).place(640.0, 494.0, c(Ix::shifter, "Shifter", OFF_ON)),
            more(blue).place(180.0, 492.0, c(Ix::shift, "Shift", Silver(false))).place(340.0, 498.0, c(Ix::shift_pitch, "Pitch", Knob)),
            more(green).place(808.0, 498.0, c(Ix::pan, "Output", Knob)).place(976.0, 498.0, c(Ix::up_mix, "Up mix", Knob))
                .place(1144.0, 498.0, c(Ix::down_mix, "Down mix", Knob)).place(1312.0, 498.0, c(Ix::shift_squelch, "Squelch", Knob)),
            levels,
            bay("Keyboard controls", 1084.0, 664.0, 320.0, 56.0),
            more(blue).place(1240.0, 694.0, c(Ix::spread, "Key spread", Tuning)).place(1332.0, 694.0, c(Ix::glide, "Glide", Tuning)),
        ]],
    }
}

fn settings(read: &mut dyn FnMut(usize) -> f32) -> Patch {
    let mut at = |i: usize| read(i);
    macro_rules! v { ($i:ident) => { at(Ix::$i as usize) }; }
    macro_rules! on { ($i:ident) => { v!($i) > 0.5 }; }
    let gate = |x: f32, of: [Gate; 3]| of[(x.round() as usize).min(2)];
    let follow = |how: f32, knob: f32| match how.round() as u8 { 0 => knob / 5.0 * MOST_FOLLOW, 1 => 0.0, _ => 1.0 };
    const SIDE: [Gate; 3] = [Gate::Voiced, Gate::On, Gate::Unvoiced];
    let osc: [OscPatch; OSCS] = std::array::from_fn(|n| {
        let mut o = |i: Ix| at(i as usize + n * TWIN);
        OscPatch {
            hz: o(Ix::osc1_hz), follow: follow(o(Ix::osc1_follow), o(Ix::osc1_pitch)), wheel: o(Ix::osc1_wheel) > 0.5, keys: o(Ix::osc1_keys) > 0.5,
            square: o(Ix::osc1_wave) > 0.5, gate: gate(o(Ix::osc1_gate), [Gate::Voiced, Gate::Off, Gate::On]), level: o(Ix::osc1),
        }
    });
    Patch {
        speech: v!(speech), squelch: on!(squelch), equalised: on!(path), loose: on!(bands), quality_hz: v!(quality), zero_hz: v!(zero),
        slew: v!(slew), run: on!(run), slew_wheel: v!(slew_wheel),
        osc,
        outside: [(v!(side), gate(v!(side_gate), SIDE)), (v!(own), gate(v!(own_gate), SIDE))],
        noise: v!(noise), noise_gate: gate(v!(noise_gate), [Gate::On, Gate::Off, Gate::Unvoiced]), colour_hz: v!(colour),
        mix: [v!(mix_speech), v!(mix_excitation), v!(mix_vocoder)], volume: v!(volume),
        shift: ShiftPatch {
            on: on!(shifter), hz: v!(shift), follow: follow(v!(shift_follow), v!(shift_pitch)), wheel: on!(shift_wheel),
            pan: v!(pan), up: v!(up_mix), down: v!(down_mix), squelch: v!(shift_squelch), at: v!(position).round() as u8,
        },
        spread: v!(spread), glide_s: v!(glide),
        levels: std::array::from_fn(|b| at(LEVELS + b)),
        pins: std::array::from_fn(|b| at(PINS + b).round() as u32),
    }
}

/// `INSERT`: the one for the voice's own track.
struct Unit<const INSERT: bool>;
type TalkE76 = Unit<false>;
#[cfg_attr(not(any(test, feature = "plugin")), allow(dead_code))]
type TalkE76Insert = Unit<true>;

impl<const INSERT: bool> Instrument for Unit<INSERT> {
    const NAME: &'static str = if INSERT { "Talk-E76 Insert" } else { "Talk-E76" };
    const CLAP_ID: &'static str = if INSERT { "dev.dpvy.talk76.insert" } else { "dev.dpvy.talk76" };
    const DESCRIPTION: &'static str = "Vocoder based on the full-size EMS Vocoder of 1976";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    // every third band's level and the volume; the front's own knobs
    const FADERS: &'static [usize] = &[
        LEVELS, LEVELS + 3, LEVELS + 6, LEVELS + 9, LEVELS + 12, LEVELS + 15, LEVELS + 18, LEVELS + 21, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::speech as usize, Ix::slew as usize, Ix::osc1 as usize, Ix::osc2 as usize,
        Ix::noise as usize, Ix::shift as usize, Ix::pan as usize, Ix::glide as usize,
    ];
    const INPUTS: Inputs = if INSERT { Inputs::MainAndSide } else { Inputs::Main };
    type Params = TalkParams<INSERT>;
    type Engine = Vocoder;

    fn panel() -> Panel {
        front()
    }
    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        settings(read)
    }
}

synth_plugin::export!(TalkE76, TalkE76Insert);

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::prelude::Param;

    #[test]
    fn pins_go_into_words_and_back() {
        for v in [0, 1, 0b101, 1 << 21, (1 << BANDS) - 1, 0x2a_5a5a] {
            assert_eq!(pins_value(&pins_text(v)), Some(v));
            // and through a host, which keeps a number from 0 to 1
            let p = pin(0);
            assert_eq!(p.preview_plain(p.preview_normalized(v)), v);
        }
        assert_eq!((pins_value("3, 5"), pins_value("23"), pins_text(20)), (Some(20), None, "3 5".into()));
    }

    #[test]
    fn the_panel_prints_the_bands_real_frequencies() {
        for (b, t) in HZ.iter().enumerate().skip(1).take(BANDS - 2) { assert_eq!(t.trim_end_matches(" Hz").parse(), Ok(synth_dsp::vocoder::full::centre_hz(b))) }
    }

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<TalkE76>::check_panel_and_presets();
        synth_plugin::Synth::<TalkE76Insert>::check_panel_and_presets();
    }
}
