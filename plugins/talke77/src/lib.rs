//! Talk-E77, a vocoder based on the EMS Vocoder 2000: parameters and the panel's layout. It is two plug-ins with one sound: `TalkE77` is
//! played from the keys and hears the voice as its input, `TalkE77Insert` goes on the voice's own track and hears another one at the side.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::vocoder::{BANDS, Motion};
use synth_panel::{Color32, Control, FASCIA, Kind, Panel, Section};
use synth_plugin::{Inputs, Instrument, controls::*};
use voice::{Gate, Patch, Select, Vocoder};

synth_plugin::params!(
    speech, meter, excitation, s_generator, noise, noise_gate, osc, osc_gate, pitch, vary, slew, run, symmetry, stuffing, stuff_signal,
    stuff_release, output, swell, keys, wave, detune, glide, volume,
    level1, level2, level3, level4, level5, level6, level7, level8, level9, level10, level11, level12, level13, level14, level15, level16,
    pin1, pin2, pin3, pin4, pin5, pin6, pin7, pin8, pin9, pin10, pin11, pin12, pin13, pin14, pin15, pin16,
);
/// What is printed under each band's knob: its frequency.
const HZ: [&str; BANDS] = ["129", "203", "256", "323", "407", "512", "646", "814", "1.0k", "1.3k", "1.6k", "2.1k", "2.6k", "3.3k", "4.1k", "6.0k"];
const LEVELS: usize = Ix::level1 as usize;
const PINS: usize = Ix::pin1 as usize;
/// The PITCH knob's pitch when a key is to play its own note.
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

/// Which band of the voice opens this one of the excitation, or none.
fn pin(band: usize) -> IntParam {
    IntParam::new(format!("Pin {}", band + 1), band as i32 + 1, IntRange::Linear { min: 0, max: BANDS as i32 })
        .with_value_to_string(Arc::new(|v| if v == 0 { "None".into() } else { format!("Band {v}") }))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim();
            if s.eq_ignore_ascii_case("none") { Some(0) } else { s.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok() }
        }))
}

impl<const INSERT: bool> Default for TalkParams<INSERT> {
    fn default() -> Self {
        use Param::{Float, Int};
        const GATE: &[&str] = &["V/UV", "Off", "On"];
        let mut p = vec![
            Float(amount("Speech Level", 0.7)),
            Int(choice("Meter", 0, &["Speech", "Excitation"])),
            Float(amount("Excitation Level", 0.7)),
            Int(button("S Generator", false)),
            Float(amount("Noise Level", 0.7)),
            Int(choice("Noise Gate", 0, GATE)),
            Float(amount("Osc Level", 0.7)),
            Int(choice("Osc Gate", 2, GATE)),
            Float(FloatParam::new("Osc Pitch", if INSERT { IN_TUNE / 2.0 } else { IN_TUNE }, FloatRange::Skewed { min: 30.0, max: 940.0, factor: 0.5 })
                .with_unit(" Hz").with_value_to_string(formatters::v2s_f32_rounded(2))),
            Int(choice("Pitch Mode", 0, &["Constant", "Varying"])),
            Float(amount("Slew Rate", 1.0)),
            Int(choice("Slew Mode", 1, &["Frozen", "Run"])),
            Int(choice("Time Symmetry", 0, &["Symmetrical", "Asymmetrical"])),
            Int(button("Pause Stuffing", false)),
            Int(choice("Stuffing Signal", 0, &["Excitation", "Speech"])),
            Int(choice("Stuffing Release", 1, &["Slow", "Fast"])),
            Int(choice("Output Select", 1, &["Speech", "Vocoder", "Excitation"])),
            Int(choice("Swell Signal", 1, &["Excitation", "Speech"])),
            Int(choice("Oscillator Plays", INSERT as i32, &["Keys", "Drone"])),
            Int(choice("Wave", 0, &["Pulse", "Saw"])),
            Float(FloatParam::new("Detune", 0.0, FloatRange::Linear { min: 0.0, max: 40.0 }).with_unit(" ct").with_value_to_string(formatters::v2s_f32_rounded(1))),
            Float(time("Glide", 0.0, 0.0, 2.0, 2.0)),
            Float(amount("Volume", 0.7)),
        ];
        p.extend((0..BANDS).map(|b| Float(amount(&format!("Level {}", b + 1), 0.7))));
        p.extend((0..BANDS).map(|b| Int(pin(b))));
        Self(p)
    }
}

fn front() -> Panel {
    use Kind::{Knob, Pins, Rotary, Slide, Tuning};
    let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
    let cap = |r, g, b| Color32::from_rgb(r, g, b);
    let (green, white, blue, red, yellow) = (cap(0x1f, 0x7a, 0x4c), cap(0xd6, 0xd8, 0xd4), cap(0x1d, 0x62, 0xae), cap(0xd8, 0x20, 0x2a), cap(0xf0, 0xc8, 0x14));
    const GATE: Kind = Slide(&[("V/UV", 0), ("Off", 1), ("On", 2)]);
    // the two lines of controls on the front, and the small one between them
    const Y: f32 = 88.0;
    const LOW: f32 = 156.0;
    let mut levels = Section::new("", white, vec![]).at(62.0, 282.0, 752.0, 238.0);
    for b in 0..BANDS {
        let (x, y) = (100.0 + 45.0 * b as f32, if b % 2 == 0 { 352.0 } else { 444.0 });
        levels = levels.place(x, y, Control { index: LEVELS + b, label: "", kind: Tuning }).print(x, y + 25.0, HZ[b]);
    }
    let mut pins = Section::new("", red, vec![]).at(824.0, 282.0, 306.0, 238.0);
    for b in 0..BANDS {
        pins = pins.place(890.0 + Kind::PIN * (b as f32 + 0.5), 291.0 + Kind::PIN * BANDS as f32 / 2.0, Control { index: PINS + b, label: "", kind: Pins(BANDS as u8) });
    }
    Panel {
        name: "Talk-E77",
        tagline: "Vocoder",
        size: (1360, 680),
        style: FASCIA,
        rows: vec![vec![
            Section::new("", green, vec![]).at(62.0, 28.0, 408.0, 220.0)
                .place(126.0, Y, c(Ix::speech, "Speech level", Knob)).place(406.0, Y, c(Ix::excitation, "Excitation level", Knob))
                .place(266.0, LOW, c(Ix::meter, "Meter", Slide(&[("Speech", 0), ("Excit'n", 1)])))
                .place(406.0, LOW, c(Ix::s_generator, "'S' generator", Slide(&[("Off", 0), ("On", 1)]))),
            Section::new("", white, vec![]).at(480.0, 28.0, 316.0, 164.0)
                .place(540.0, Y, c(Ix::noise, "Noise level", Knob)).place(642.0, Y, c(Ix::osc, "Osc. level", Knob))
                .place(540.0, LOW, c(Ix::noise_gate, "Gate", GATE)).place(642.0, LOW, c(Ix::osc_gate, "Gate", GATE)),
            Section::new("", blue, vec![]).at(0.0, 0.0, 0.0, 0.0)
                .place(742.0, Y, c(Ix::pitch, "Osc. pitch", Knob)).place(742.0, LOW, c(Ix::vary, "Pitch", Slide(&[("Const", 0), ("Varying", 1)]))),
            Section::new("", red, vec![]).at(806.0, 28.0, 492.0, 164.0)
                .place(868.0, Y, c(Ix::slew, "Slew rate", Knob)).place(868.0, LOW, c(Ix::run, "Mode", Slide(&[("Frozen", 0), ("Run", 1)])))
                .place(988.0, 78.0, c(Ix::stuffing, "Stuffing", Slide(&[("Off", 0), ("On", 1)])))
                .place(1106.0, 78.0, c(Ix::stuff_signal, "Signal", Slide(&[("Excit'n", 0), ("Speech", 1)])))
                .place(988.0, LOW, c(Ix::symmetry, "Time symmetry", Slide(&[("~even", 0), ("~quick", 1)])))
                .place(1047.0, 114.0, c(Ix::stuff_release, "Release", Slide(&[("Slow", 0), ("Fast", 1)]))),
            Section::new("", yellow, vec![]).at(0.0, 0.0, 0.0, 0.0)
                .place(1228.0, Y, c(Ix::output, "Output select", Rotary(&["Speech", "Vocoder", "Excit'n"])))
                .place(1228.0, LOW, c(Ix::swell, "Swell (mod wheel)", Slide(&[("Excit'n", 0), ("Speech", 1)]))),
            levels,
            pins,
            Section::new("", blue, vec![]).at(1140.0, 282.0, 158.0, 238.0)
                .place(1178.0, 320.0, c(Ix::keys, "Osc. plays", Slide(&[("Keys", 0), ("Drone", 1)]))).place(1260.0, 320.0, c(Ix::wave, "Wave", Slide(&[("Pulse", 0), ("Saw", 1)])))
                .place(1178.0, 392.0, c(Ix::detune, "Detune", Tuning)).place(1260.0, 392.0, c(Ix::glide, "Glide", Tuning))
                .place(1219.0, 474.0, c(Ix::volume, "Volume", Tuning)),
        ]],
    }
}

fn settings(read: &mut dyn FnMut(usize) -> f32) -> Patch {
    let mut v = |i: Ix| read(i as usize);
    macro_rules! on { ($i:ident) => { v(Ix::$i) > 0.5 }; }
    let gate = |x: f32| match x.round() as u8 { 0 => Gate::Voice, 1 => Gate::Off, _ => Gate::On };
    Patch {
        speech: v(Ix::speech),
        meter_excitation: on!(meter),
        excitation: v(Ix::excitation),
        s_generator: on!(s_generator),
        noise: v(Ix::noise),
        noise_gate: gate(v(Ix::noise_gate)),
        osc: v(Ix::osc),
        osc_gate: gate(v(Ix::osc_gate)),
        pitch_hz: v(Ix::pitch),
        vary: on!(vary),
        motion: Motion { speed: v(Ix::slew), quick_rise: on!(symmetry), freeze: !on!(run) },
        stuff: on!(stuffing),
        stuff_speech: on!(stuff_signal),
        stuff_fast: on!(stuff_release),
        output: match v(Ix::output).round() as u8 { 0 => Select::Speech, 1 => Select::Vocoder, _ => Select::Excitation },
        swell_speech: on!(swell),
        drone: on!(keys),
        saw: on!(wave),
        detune_cents: v(Ix::detune),
        glide_s: v(Ix::glide),
        volume: v(Ix::volume),
        levels: std::array::from_fn(|b| read(LEVELS + b)),
        pins: std::array::from_fn(|b| read(PINS + b).round() as u8),
    }
}

/// `INSERT`: the one for the voice's own track.
struct Unit<const INSERT: bool>;
type TalkE77 = Unit<false>;
#[cfg_attr(not(any(test, feature = "plugin")), allow(dead_code))]
type TalkE77Insert = Unit<true>;

impl<const INSERT: bool> Instrument for Unit<INSERT> {
    const NAME: &'static str = if INSERT { "Talk-E77 Insert" } else { "Talk-E77" };
    const CLAP_ID: &'static str = if INSERT { "dev.dpvy.talk77.insert" } else { "dev.dpvy.talk77" };
    const DESCRIPTION: &'static str = "Vocoder based on the EMS Vocoder 2000";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    // every other band's level and the volume; the front's own knobs
    const FADERS: &'static [usize] = &[
        LEVELS, LEVELS + 2, LEVELS + 4, LEVELS + 6, LEVELS + 8, LEVELS + 10, LEVELS + 12, LEVELS + 14, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::speech as usize, Ix::excitation as usize, Ix::noise as usize, Ix::osc as usize,
        Ix::pitch as usize, Ix::slew as usize, Ix::detune as usize, Ix::glide as usize,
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

synth_plugin::export!(TalkE77, TalkE77Insert);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_prints_the_bands_real_frequencies() {
        for (b, t) in HZ.iter().enumerate() {
            let hz: f32 = t.strip_suffix('k').map_or_else(|| t.parse().unwrap(), |t| 1000.0 * t.parse::<f32>().unwrap());
            assert!((hz / synth_dsp::vocoder::centre_hz(b) - 1.0).abs() < 0.04, "band {}", b + 1);
        }
    }

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<TalkE77>::check_panel_and_presets();
        synth_plugin::Synth::<TalkE77Insert>::check_panel_and_presets();
    }
}
