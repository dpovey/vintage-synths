//! Talk-E77, a vocoder based on the EMS Vocoder 2000: parameters and the panel's layout. It is two plug-ins with one sound: `TalkE77` is
//! played from the keys and hears the voice as its input, `TalkE77Insert` goes on the voice's own track and hears another one at the side.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{unit::{Cents, Hz, Secs}, vocoder::{BANDS, Motion}};
use synth_panel::{Color32, Control, FASCIA, Kind, Panel, Section};
use synth_plugin::{Inputs, Instrument, settings::*};
use voice::{Gate, Patch, Select, Vocoder};

/// What is printed under each band's knob: its frequency.
const HZ: [&str; BANDS] = ["129", "203", "256", "323", "407", "512", "646", "814", "1.0k", "1.3k", "1.6k", "2.1k", "2.6k", "3.3k", "4.1k", "6.0k"];
const LEVELS: usize = Ix::level1 as usize;
const PINS: usize = Ix::pin1 as usize;
/// The PITCH knob's pitch when a key is to play its own note.
const IN_TUNE: f32 = 261.625_58;

/// Which band of the voice opens this one of the excitation, or none.
fn pin(band: u8) -> Setting<u8> {
    IntParam::new(format!("Pin {band}"), band as i32, IntRange::Linear { min: 0, max: BANDS as i32 })
        .with_value_to_string(Arc::new(|v| if v == 0 { "None".into() } else { format!("Band {v}") }))
        .with_string_to_value(Arc::new(|s| {
            let s = s.trim();
            if s.eq_ignore_ascii_case("none") { Some(0) } else { s.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().ok() }
        }))
        .into()
}

impl Position for Gate {
    const ALL: &'static [Self] = &[Self::Voice, Self::Off, Self::On];
}
impl Position for Select {
    const ALL: &'static [Self] = &[Self::Speech, Self::Vocoder, Self::Excitation];
}
const GATE: &[&str] = &["V/UV", "Off", "On"];

fn level(band: usize) -> Setting<f32> {
    amount(&format!("Level {band}"), 0.7)
}

synth_plugin::settings! {
    // the bands' levels and pins are in the two lists
    #[allow(dead_code)]
    struct Controls<INSERT> {
        speech: f32 = amount("Speech Level", 0.7),
        meter: bool = either("Meter", false, &["Speech", "Excitation"]),
        excitation: f32 = amount("Excitation Level", 0.7),
        s_generator: bool = button("S Generator", false),
        noise: f32 = amount("Noise Level", 0.7),
        noise_gate: Gate = choice("Noise Gate", Gate::Voice, GATE),
        osc: f32 = amount("Osc Level", 0.7),
        osc_gate: Gate = choice("Osc Gate", Gate::On, GATE),
        pitch: Hz = FloatParam::new("Osc Pitch", if INSERT { IN_TUNE / 2.0 } else { IN_TUNE }, FloatRange::Skewed { min: 30.0, max: 940.0, factor: 0.5 })
                .with_unit(" Hz").with_value_to_string(formatters::v2s_f32_rounded(2)).into(),
        vary: bool = either("Pitch Mode", false, &["Constant", "Varying"]),
        slew: f32 = amount("Slew Rate", 1.0),
        run: bool = either("Slew Mode", true, &["Frozen", "Run"]),
        symmetry: bool = either("Time Symmetry", false, &["Symmetrical", "Asymmetrical"]),
        stuffing: bool = button("Pause Stuffing", false),
        stuff_signal: bool = either("Stuffing Signal", false, &["Excitation", "Speech"]),
        stuff_release: bool = either("Stuffing Release", true, &["Slow", "Fast"]),
        output: Select = choice("Output Select", Select::Vocoder, &["Speech", "Vocoder", "Excitation"]),
        swell: bool = either("Swell Signal", true, &["Excitation", "Speech"]),
        keys: bool = either("Oscillator Plays", INSERT, &["Keys", "Drone"]),
        wave: bool = either("Wave", false, &["Pulse", "Saw"]),
        detune: Cents = FloatParam::new("Detune", 0.0, FloatRange::Linear { min: 0.0, max: 40.0 }).with_unit(" ct").with_value_to_string(formatters::v2s_f32_rounded(1)).into(),
        glide: Secs = time("Glide", 0.0, 0.0, 2.0, 2.0),
        volume: f32 = amount("Volume", 0.7),
        level1: f32 = level(1), level2: f32 = level(2), level3: f32 = level(3), level4: f32 = level(4), level5: f32 = level(5),
        level6: f32 = level(6), level7: f32 = level(7), level8: f32 = level(8), level9: f32 = level(9), level10: f32 = level(10),
        level11: f32 = level(11), level12: f32 = level(12), level13: f32 = level(13), level14: f32 = level(14), level15: f32 = level(15),
        level16: f32 = level(16),
        pin1: u8 = pin(1), pin2: u8 = pin(2), pin3: u8 = pin(3), pin4: u8 = pin(4), pin5: u8 = pin(5),
        pin6: u8 = pin(6), pin7: u8 = pin(7), pin8: u8 = pin(8), pin9: u8 = pin(9), pin10: u8 = pin(10),
        pin11: u8 = pin(11), pin12: u8 = pin(12), pin13: u8 = pin(13), pin14: u8 = pin(14), pin15: u8 = pin(15),
        pin16: u8 = pin(16),
    }
    with { levels: [f32; BANDS] = levels, pins: [u8; BANDS] = pins }
}
fn levels(read: &mut dyn FnMut(usize) -> f32) -> [f32; BANDS] {
    std::array::from_fn(|b| read(LEVELS + b))
}
fn pins(read: &mut dyn FnMut(usize) -> f32) -> [u8; BANDS] {
    std::array::from_fn(|b| read(PINS + b) as u8)
}
const _: () = assert!(PINS - LEVELS == BANDS && Ix::pin16 as usize + 1 - PINS == BANDS);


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
    type Params = SynthParams<INSERT>;
    type Engine = Vocoder;

    fn panel() -> Panel {
        front()
    }
    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        Patch {
            speech: c.speech,
            meter_excitation: c.meter,
            excitation: c.excitation,
            s_generator: c.s_generator,
            noise: c.noise,
            noise_gate: c.noise_gate,
            osc: c.osc,
            osc_gate: c.osc_gate,
            pitch: c.pitch,
            vary: c.vary,
            motion: Motion { speed: c.slew, quick_rise: c.symmetry, freeze: !c.run },
            stuff: c.stuffing,
            stuff_speech: c.stuff_signal,
            stuff_fast: c.stuff_release,
            output: c.output,
            swell_speech: c.swell,
            drone: c.keys,
            saw: c.wave,
            detune: c.detune,
            glide: c.glide,
            volume: c.volume,
            levels: c.levels,
            pins: c.pins,
        }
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
