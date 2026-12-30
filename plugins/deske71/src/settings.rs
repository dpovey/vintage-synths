//! The panel's settings: a table of the modules' parts, and a parameter for each. Every knob of a kind works alike, so each kind is
//! written down once.

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_plugin::controls::{amount, button, choice, signed, time};

/// What a knob or switch does with its travel, and where it stands at first.
#[derive(Clone, Copy)]
pub enum Scale {
    /// 0..1, shown as 0 to 10.
    Amount(f32),
    /// -1..1, shown as -5 to +5.
    Centred(f32),
    /// A dial of 0..10, and the hertz it stands for.
    Hertz(f32, fn(f32) -> f32),
    /// Seconds: at first, at least, at most.
    Seconds(f32, f32, f32),
    Choice(i32, &'static [&'static str]),
    Switch(bool),
    /// 0..1, shown as the keys that make an octave: 38 to 4, and 12 at first, in the middle.
    KeysAnOctave,
    /// A key of the keyboard.
    Key(i32),
}
use Scale::*;

pub struct Set {
    #[cfg_attr(not(test), allow(dead_code))]
    pub id: &'static str,
    pub name: &'static str,
    /// Numbered from this, or not if there is only one.
    pub from: usize,
    pub count: usize,
    pub each: &'static [(&'static str, &'static str, Scale)],
}
const fn set(id: &'static str, name: &'static str, from: usize, count: usize, each: &'static [(&'static str, &'static str, Scale)]) -> Set {
    Set { id, name, from, count, each }
}

/// Hertz of the dials: oscillators 1 to 9, 10 to 12, and the filters. An octave is a unit.
pub fn audio_hz(dial: f32) -> f32 {
    320.0 * (dial - 5.0).exp2()
}
pub fn slow_hz(dial: f32) -> f32 {
    audio_hz(dial) / 20.0
}
pub fn filter_hz(dial: f32) -> f32 {
    // 5 Hz to 20 kHz over the travel
    5.0 * (4000f32.log2() * dial / 10.0).exp2()
}
/// Times a second the sequencer's clock counts; backwards below 0. Nothing near the middle.
pub fn clock_hz(dial: f32) -> f32 {
    const DEAD: f32 = 0.04;
    let far = (dial.abs() - DEAD) / (1.0 - DEAD);
    if far < 0.0 { 0.0 } else { dial.signum() * 0.2 * 1000f32.powf(far) }
}

/// Counts of the sequencer's clock to a beat of the song.
pub const DIVISIONS: [f64; 8] = [1.0, 2.0, 4.0, 8.0, 16.0, 24.0, 48.0, 96.0];

pub const MODES: &[&str] = &["Free Run", "Hold On", "Single Cycle", "Multi Cycle"];
/// Where an oscillator's dial is at middle C.
const MIDDLE_C: f32 = 4.7094;
const ON_OFF: Scale = Switch(true);
const LEVEL: (&str, &str, Scale) = ("level", "Level", Amount(0.8));
const SHUT: Scale = Amount(0.0);

pub const SETS: &[Set] = &[
    set("osc", "Oscillator", 1, 6, &[("freq", "Frequency", Hertz(MIDDLE_C, audio_hz)), ("shape", "Shape", Amount(0.5)), ("sine", "Sine Level", SHUT), ("ramp", "Ramp Level", Amount(0.8))]),
    set("osc", "Oscillator", 7, 3, &[
        ("freq", "Frequency", Hertz(MIDDLE_C, audio_hz)), ("width", "Square Shape", Amount(0.5)), ("lean", "Triangle Shape", Amount(0.5)),
        ("square", "Square Level", Amount(0.8)), ("tri", "Triangle Level", Amount(0.8)),
    ]),
    set("osc", "Oscillator", 10, 3, &[
        ("freq", "Frequency", Hertz(3.5, slow_hz)), ("width", "Square Shape", Amount(0.5)), ("lean", "Triangle Shape", Amount(0.5)),
        ("square", "Square Level", Amount(0.8)), ("tri", "Triangle Level", Amount(0.8)),
    ]),
    set("noise", "Noise", 1, 2, &[("colour", "Colour", Amount(0.5)), ("level", "Level", Amount(0.7))]),
    set("random", "Random", 0, 1, &[
        ("mean", "Mean Time", Seconds(0.3, 0.01, 10.0)), ("variance", "Time Variance", Amount(0.3)), ("level1", "Voltage 1", Amount(0.5)),
        ("level2", "Voltage 2", Amount(0.5)), ("key", "Key", Amount(1.0)),
    ]),
    set("filter", "Filter", 1, 4, &[("freq", "Frequency", Hertz(7.0, filter_hz)), ("response", "Response", Amount(0.2)), LEVEL]),
    set("filter", "Filter", 5, 4, &[("freq", "Frequency", Hertz(3.0, filter_hz)), ("response", "Response", Amount(0.0)), LEVEL]),
    set("bank", "Filter Bank", 0, 1, &[
        ("62", "62.5 Hz", SHUT), ("125", "125 Hz", SHUT), ("250", "250 Hz", SHUT), ("500", "500 Hz", Amount(0.7)), ("1k", "1 kHz", SHUT),
        ("2k", "2 kHz", Amount(0.7)), ("4k", "4 kHz", SHUT), ("8k", "8 kHz", SHUT),
    ]),
    set("env", "Envelope", 1, 3, &[
        ("mode", "Mode", Choice(1, MODES)), ("delay", "Delay", Seconds(0.002, 0.002, 20.0)), ("attack", "Attack", Seconds(0.005, 0.002, 20.0)),
        ("on", "On", Seconds(0.05, 0.002, 20.0)), ("decay", "Decay", Seconds(0.5, 0.002, 20.0)), ("trap1", "Trapezoid I", Centred(0.6)),
        ("trap2", "Trapezoid II", Centred(0.0)), ("signal", "Signal Level", Amount(0.8)), ("button", "Button", Switch(false)),
    ]),
    set("ring", "Ring Modulator", 1, 3, &[LEVEL]),
    set("reverb", "Reverberation", 1, 2, &[("mix", "Mix", Amount(0.3)), LEVEL]),
    set("slew", "Slew Limiter", 1, 3, &[("time", "Time", Seconds(0.05, 0.001, 10.0))]),
    set("out", "Output", 1, 8, &[("tone", "Filter", Amount(0.5)), ("pan", "Pan", Amount(0.5)), ("on", "On", ON_OFF), ("level", "Level", Amount(0.8))]),
    set("left", "Left Joystick", 0, 1, &[("x", "Sideways", Centred(0.0)), ("y", "Up", Centred(0.0)), ("range_x", "Sideways Range", Amount(0.5)), ("range_y", "Up Range", Amount(0.5))]),
    set("right", "Right Joystick", 0, 1, &[("x", "Sideways", Centred(0.0)), ("y", "Up", Centred(0.0)), ("range_x", "Sideways Range", Amount(0.5)), ("range_y", "Up Range", Amount(0.5))]),
    set("upper", "Upper Keyboard", 0, 1, KEYBOARD),
    set("lower", "Lower Keyboard", 0, 1, KEYBOARD),
    set("keys", "Keyboards", 0, 1, &[("share", "Share", Choice(0, &["Both the Same", "Split", "Highest and Lowest"])), ("split", "Split", Key(60))]),
    set("follow", "Envelope Follower", 1, 2, &[("range", "Range", Centred(0.5))]),
    set("pitch", "Pitch to Voltage", 0, 1, &[("range", "Range", Centred(0.5))]),
    set("seq", "Sequencer", 0, 1, &[
        ("a", "A Range", Amount(0.5)), ("b", "B Range", Centred(0.5)), ("key1", "Key 1 Range", Centred(0.5)),
        ("c", "C Range", Amount(0.5)), ("d", "D Range", Centred(0.5)), ("key2", "Key 2 Range", Centred(0.5)),
        ("e", "E Range", Amount(0.5)), ("f", "F Range", Centred(0.5)), ("key3", "Key 3 Range", Centred(0.5)), ("key4", "Key 4 Range", Centred(0.5)),
        ("run", "Run", Choice(0, &["Stop", "Forward", "Reverse"])), ("record", "Record", Switch(false)), ("layer", "Layer", Choice(0, &["1", "2", "3", "4"])),
        ("rate", "Clock Rate", Centred(0.5)), ("clock", "Clock", Choice(1, &["Internal", "Song"])),
        ("division", "Counts to a Beat", Choice(2, &["1", "2", "4", "8", "16", "24", "48", "96"])),
        ("halt", "Stop at", Choice(0, &["Nothing", "Each Note", "End of Note"])),
        ("rewrite", "Record What", Choice(0, &["Notes", "Second Voltage"])), ("erase", "Erase Note", Switch(false)), ("reset", "Reset", Switch(false)),
    ]),
    set("meters", "Meters", 0, 1, &[("show", "Show", Choice(1, &["Voltages", "Levels"]))]),
];
const KEYBOARD: &[(&str, &str, Scale)] = &[
    ("pitch", "Pitch Range", KeysAnOctave), ("touch", "Velocity Range", Centred(0.5)), ("gate", "Key Range", Centred(1.0)),
    ("retrigger", "Retrigger", Choice(1, &["Key Release", "Or New Pitch"])),
];

/// Where a set starts, and how to find one of its settings: `at(OSC, 2, 1)` is the third oscillator's second.
pub const fn at(set: usize, n: usize, k: usize) -> usize {
    let (mut i, mut from) = (0, 0);
    while i < set {
        from += SETS[i].count * SETS[i].each.len();
        i += 1;
    }
    from + n * SETS[set].each.len() + k
}
pub const COUNT: usize = at(SETS.len() - 1, SETS[SETS.len() - 1].count, 0);
pub const OSC: usize = 0;
pub const OSC7: usize = 1;
pub const OSC10: usize = 2;
pub const NOISE: usize = 3;
pub const RANDOM: usize = 4;
pub const LOW: usize = 5;
pub const HIGH: usize = 6;
pub const BANK: usize = 7;
pub const ENV: usize = 8;
pub const RING: usize = 9;
pub const REVERB: usize = 10;
pub const SLEW: usize = 11;
pub const OUT: usize = 12;
pub const LEFT: usize = 13;
pub const RIGHT: usize = 14;
pub const UPPER: usize = 15;
pub const LOWER: usize = 16;
pub const KEYS: usize = 17;
pub const FOLLOW: usize = 18;
pub const PITCH: usize = 19;
pub const SEQ: usize = 20;
pub const METERS: usize = 21;
// the sequencer's, after its ten ranges
pub const RUN: usize = at(SEQ, 0, 10);
pub const RECORD: usize = RUN + 1;
pub const LAYER: usize = RUN + 2;
pub const RATE: usize = RUN + 3;
pub const CLOCK: usize = RUN + 4;
pub const DIVISION: usize = RUN + 5;
pub const HALT: usize = RUN + 6;
pub const REWRITE: usize = RUN + 7;
pub const ERASE: usize = RUN + 8;
pub const RESET: usize = RUN + 9;

/// A setting's set, which one of them, and its line there.
fn about(i: usize) -> (&'static Set, usize, &'static (&'static str, &'static str, Scale)) {
    let mut left = i;
    for s in SETS {
        let all = s.count * s.each.len();
        if left < all { return (s, left / s.each.len(), &s.each[left % s.each.len()]) }
        left -= all;
    }
    unreachable!("there are {COUNT} settings")
}

/// Their names in files and for hosts.
pub const IDS: &[&str] = &[
    "osc1_freq", "osc1_shape", "osc1_sine", "osc1_ramp", "osc2_freq", "osc2_shape", "osc2_sine", "osc2_ramp", "osc3_freq", "osc3_shape", "osc3_sine",
    "osc3_ramp", "osc4_freq", "osc4_shape", "osc4_sine", "osc4_ramp", "osc5_freq", "osc5_shape", "osc5_sine", "osc5_ramp", "osc6_freq", "osc6_shape",
    "osc6_sine", "osc6_ramp", "osc7_freq", "osc7_width", "osc7_lean", "osc7_square", "osc7_tri", "osc8_freq", "osc8_width", "osc8_lean",
    "osc8_square", "osc8_tri", "osc9_freq", "osc9_width", "osc9_lean", "osc9_square", "osc9_tri", "osc10_freq", "osc10_width", "osc10_lean",
    "osc10_square", "osc10_tri", "osc11_freq", "osc11_width", "osc11_lean", "osc11_square", "osc11_tri", "osc12_freq", "osc12_width", "osc12_lean",
    "osc12_square", "osc12_tri", "noise1_colour", "noise1_level", "noise2_colour", "noise2_level", "random_mean", "random_variance", "random_level1",
    "random_level2", "random_key", "filter1_freq", "filter1_response", "filter1_level", "filter2_freq", "filter2_response", "filter2_level",
    "filter3_freq", "filter3_response", "filter3_level", "filter4_freq", "filter4_response", "filter4_level", "filter5_freq", "filter5_response",
    "filter5_level", "filter6_freq", "filter6_response", "filter6_level", "filter7_freq", "filter7_response", "filter7_level", "filter8_freq",
    "filter8_response", "filter8_level", "bank_62", "bank_125", "bank_250", "bank_500", "bank_1k", "bank_2k", "bank_4k", "bank_8k", "env1_mode",
    "env1_delay", "env1_attack", "env1_on", "env1_decay", "env1_trap1", "env1_trap2", "env1_signal", "env1_button", "env2_mode", "env2_delay",
    "env2_attack", "env2_on", "env2_decay", "env2_trap1", "env2_trap2", "env2_signal", "env2_button", "env3_mode", "env3_delay", "env3_attack",
    "env3_on", "env3_decay", "env3_trap1", "env3_trap2", "env3_signal", "env3_button", "ring1_level", "ring2_level", "ring3_level", "reverb1_mix",
    "reverb1_level", "reverb2_mix", "reverb2_level", "slew1_time", "slew2_time", "slew3_time", "out1_tone", "out1_pan", "out1_on", "out1_level",
    "out2_tone", "out2_pan", "out2_on", "out2_level", "out3_tone", "out3_pan", "out3_on", "out3_level", "out4_tone", "out4_pan", "out4_on",
    "out4_level", "out5_tone", "out5_pan", "out5_on", "out5_level", "out6_tone", "out6_pan", "out6_on", "out6_level", "out7_tone", "out7_pan",
    "out7_on", "out7_level", "out8_tone", "out8_pan", "out8_on", "out8_level", "left_x", "left_y", "left_range_x", "left_range_y", "right_x",
    "right_y", "right_range_x", "right_range_y", "upper_pitch", "upper_touch", "upper_gate", "upper_retrigger", "lower_pitch", "lower_touch",
    "lower_gate", "lower_retrigger", "keys_share", "keys_split", "follow1_range", "follow2_range", "pitch_range", "seq_a", "seq_b", "seq_key1",
    "seq_c", "seq_d", "seq_key2", "seq_e", "seq_f", "seq_key3", "seq_key4", "seq_run", "seq_record", "seq_layer", "seq_rate", "seq_clock",
    "seq_division", "seq_halt", "seq_rewrite", "seq_erase", "seq_reset", "meters_show",
];

pub enum Setting {
    Whole(IntParam),
    Amount(FloatParam),
}
fn setting(i: usize) -> Setting {
    let (s, n, (_, what, scale)) = about(i);
    let name = if s.from > 0 { format!("{} {} {what}", s.name, s.from + n) } else { format!("{} {what}", s.name) };
    // A dial shows its number and what that number means, and takes either form of the number. The meaning is of the number as shown, so
    // that typing it in gives the same text back.
    let shown = |v: f32| format!("{v:.2}").parse().unwrap_or(v);
    let first = Arc::new(|s: &str| s.split_whitespace().next()?.parse().ok());
    Setting::Amount(match *scale {
        Amount(v) => amount(&name, v),
        Seconds(v, min, max) => time(&name, v, min, max, 4.0),
        Centred(v) if i == RATE => FloatParam::new(name, v, FloatRange::Linear { min: -1.0, max: 1.0 })
            .with_value_to_string(Arc::new(move |v| format!("{}  {:.2} Hz", signed(v * 5.0, 2), clock_hz(shown(v * 5.0) / 5.0))))
            .with_string_to_value(Arc::new(|s| s.split_whitespace().next()?.parse::<f32>().ok().map(|v| v / 5.0))),
        Centred(v) => FloatParam::new(name, v, FloatRange::Linear { min: -1.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| signed(v * 5.0, 1)))
            .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 5.0))),
        KeysAnOctave => FloatParam::new(name, 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| format!("{:.2} keys", 12.0 * 10f32.powf(0.5 - v))))
            .with_string_to_value(Arc::new(|s| Some(0.5 - (s.split_whitespace().next()?.parse::<f32>().ok().filter(|n| *n > 0.0)? / 12.0).log10()))),
        Hertz(v, hz) => FloatParam::new(name, v, FloatRange::Linear { min: 0.0, max: 10.0 })
            .with_value_to_string(Arc::new(move |v| {
                let f = hz(shown(v));
                if f < 10.0 { format!("{v:.2}  {f:.2} Hz") } else { format!("{v:.2}  {f:.0} Hz") }
            }))
            .with_string_to_value(first),
        Choice(v, names) => return Setting::Whole(choice(&name, v, names)),
        Switch(on) => return Setting::Whole(button(&name, on)),
        Key(v) => return Setting::Whole(IntParam::new(name, v, IntRange::Linear { min: 36, max: 96 })
            .with_value_to_string(formatters::v2s_i32_note_formatter()).with_string_to_value(formatters::s2v_i32_note_formatter())),
    })
}

/// A parameter for each setting.
pub struct Settings(Vec<Setting>);
impl Default for Settings {
    fn default() -> Self {
        Self((0..COUNT).map(setting).collect())
    }
}
// Safety: the list never changes after `default`, so the pointers stay good as long as it lives
unsafe impl Params for Settings {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.0.iter().enumerate().map(|(i, s)| (IDS[i].into(), match s { Setting::Whole(p) => p.as_ptr(), Setting::Amount(p) => p.as_ptr() }, about(i).0.name.into())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_in_files_are_those_of_the_table() {
        let all: Vec<String> = (0..COUNT).map(|i| {
            let (s, n, (what, ..)) = about(i);
            if s.from > 0 { format!("{}{}_{what}", s.id, s.from + n) } else { format!("{}_{what}", s.id) }
        }).collect();
        assert!(all.iter().map(String::as_str).eq(IDS.iter().copied()), "{all:?}");
    }

    #[test]
    fn dials_have_the_ranges_of_the_specification() {
        let near = |a: f32, b: f32| assert!((a / b - 1.0).abs() < 0.03, "{a} is not {b}");
        near(audio_hz(0.0), 10.0);
        near(audio_hz(10.0), 10_240.0);
        near(slow_hz(0.0), 0.5);
        near(filter_hz(0.0), 5.0);
        near(filter_hz(10.0), 20_000.0);
        near(clock_hz(1.0), 200.0);
        near(clock_hz(-1.0), -200.0);
        assert_eq!(clock_hz(0.03), 0.0);
    }
}
