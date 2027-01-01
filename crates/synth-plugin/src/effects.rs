//! The effects after a synth's engine: their parameters, their chain and their pedals. Everything comes from the list in
//! `synth_dsp::fx`, so an effect added there appears in every synth.
//!
//! The echo has one more parameter than the effect itself: the note it lasts, which with the song's tempo gives its time.
//!
//! Parameter ids are `fx_chorus` for the switch and `fx_chorus_mix` for a knob; they follow the instrument's own.

use crate::controls::{as_cents as cents, button, choice};
use nih_plug::prelude::*;
use std::sync::Arc;
use std::sync::LazyLock;
use synth_dsp::fx::{ALL, Knob, ORDER, Slot, Unit, echo};
use synth_panel::{Color32, Pedal};

enum Param1 {
    Switch(IntParam),
    Knob(FloatParam),
}
pub struct FxParams(Box<[(String, Param1)]>);

/// The parameters in their order, which is for good: new ones go at the end, whichever effect they are for.
#[derive(Clone, Copy)]
enum Block {
    /// The switch and the knobs of an effect in `ALL`.
    Effect(usize),
    /// What note the echo lasts; `FREE` leaves it to its time knob.
    EchoNote,
}
const BLOCKS: &[Block] = &[
    Block::Effect(0), Block::Effect(1), Block::Effect(2), Block::Effect(3), Block::Effect(4), Block::Effect(5), Block::Effect(6), Block::EchoNote,
    Block::Effect(7),
];
/// Those that came after a release, in the order they came: an Audio Unit lists them last (`ClapPlugin::ADDED_PARAMETERS`).
pub const ADDED: &[&str] = &["fx_pitch", "fx_pitch_left", "fx_pitch_right", "fx_pitch_delay", "fx_pitch_repeats", "fx_pitch_mix"];
impl Block {
    const fn len(self) -> usize {
        match self { Block::Effect(e) => 1 + ALL[e].knobs.len(), Block::EchoNote => 1 }
    }
}
/// Where the echo is in `ALL`.
const ECHO: usize = 2;
const FREE: &str = "Free";
static NOTES: LazyLock<Vec<&str>> = LazyLock::new(|| std::iter::once(FREE).chain(echo::NOTES.iter().map(|n| n.0)).collect());

/// "4:1" for the share a compressor takes off.
fn ratio(share: f32) -> String {
    let r = 1.0 / (1.0 - share).max(1e-9);
    if r < 9.95 { format!("{r:.1}:1") } else if r < 100.0 { format!("{r:.0}:1") } else { "∞:1".into() }
}
/// The same back, from "4", "4:1" or "∞:1".
fn share(text: &str) -> Option<f32> {
    let r = text.split(':').next()?.trim();
    if r == "∞" || r.eq_ignore_ascii_case("inf") { return Some(1.0) }
    r.parse::<f32>().ok().filter(|r| *r >= 1.0).map(|r| 1.0 - 1.0 / r)
}

fn knob(effect: &str, k: &Knob) -> FloatParam {
    let range = if k.unit == Unit::Cents {
        FloatRange::SymmetricalSkewed { min: k.min, max: k.max, factor: 1.0 / k.power, center: 0.0 }
    } else if k.power == 1.0 {
        FloatRange::Linear { min: k.min, max: k.max }
    } else {
        FloatRange::Skewed { min: k.min, max: k.max, factor: 1.0 / k.power }
    };
    // "350 ms" or "1.2 s"; "40 %"
    let number = |s: &str| s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ' || c == '%').trim().parse::<f32>().ok();
    let p = FloatParam::new(format!("FX {effect} {}", k.name), k.default, range);
    match k.unit {
        Unit::Share => p
            .with_value_to_string(Arc::new(|v| format!("{:.0} %", v * 100.0)))
            .with_string_to_value(Arc::new(move |s| number(s).map(|v| v / 100.0))),
        Unit::Step => p.with_step_size(1.0),
        Unit::Hertz => p.with_unit(" Hz").with_value_to_string(formatters::v2s_f32_rounded(2)),
        Unit::Seconds => p
            .with_value_to_string(Arc::new(|v| if v < 0.9995 { format!("{:.*} ms", (v < 0.00995) as usize, v * 1e3) } else { format!("{v:.1} s") }))
            .with_string_to_value(Arc::new(move |s| number(s).map(|v| if s.contains("ms") { v / 1e3 } else { v }))),
        Unit::Ratio => p.with_value_to_string(Arc::new(ratio)).with_string_to_value(Arc::new(share)),
        Unit::Cents => cents(p),
        Unit::Decibels => p.with_unit(" dB").with_value_to_string(Arc::new(|v| if v.abs() < 0.05 { "0.0".into() } else { format!("{v:+.1}") })),
    }
}

impl Default for FxParams {
    fn default() -> Self {
        Self(BLOCKS.iter().flat_map(|b| match b {
            Block::Effect(e) => {
                let e = ALL[*e];
                let switch = (format!("fx_{}", e.id), Param1::Switch(button(&format!("FX {}", e.name), false)));
                std::iter::once(switch).chain(e.knobs.iter().map(|k| (format!("fx_{}_{}", e.id, k.id), Param1::Knob(knob(e.name, k))))).collect()
            }
            Block::EchoNote => vec![("fx_echo_note".to_string(), Param1::Switch(choice("FX Echo Note", 0, &NOTES)))],
        }).collect())
    }
}

// Safety: the parameters are on the heap and never move or go before `self`.
unsafe impl Params for FxParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.0.iter().map(|(id, p)| (id.clone(), match p { Param1::Switch(p) => p.as_ptr(), Param1::Knob(p) => p.as_ptr() }, String::new())).collect()
    }
}

/// How many parameters they have.
pub const COUNT: usize = {
    let (mut n, mut i) = (0, 0);
    while i < BLOCKS.len() {
        n += BLOCKS[i].len();
        i += 1;
    }
    n
};
/// Plain values, in the parameters' order.
pub type Values = [f32; COUNT];

/// The number of each effect's switch; its knobs follow. Then that of the echo's note.
const STARTS: ([usize; ALL.len()], usize) = {
    let (mut starts, mut note, mut n, mut i) = ([usize::MAX; ALL.len()], 0, 0, 0);
    while i < BLOCKS.len() {
        match BLOCKS[i] { Block::Effect(e) => starts[e] = n, Block::EchoNote => note = n }
        n += BLOCKS[i].len();
        i += 1;
    }
    (starts, note)
};
fn first(effect: usize) -> usize {
    STARTS.0[effect]
}

/// Up to here, 12 dB over full scale, a sound passes unchanged, to the bit: no patch of ours gets there, with eight keys struck as hard as they go.
const CLEAN: f32 = 4.0;
/// Nothing comes out louder, as from a unit whose supply ends: 15.6 dB over full scale. Both levels are our choice.
const SUPPLY: f32 = 6.0;

/// The EQ and the compressor can add 36 dB and more between them.
fn bound(x: &mut f32) {
    let over = x.abs() - CLEAN;
    if over > 0.0 { *x = (CLEAN + (SUPPLY - CLEAN) * (over / (SUPPLY - CLEAN)).tanh()).copysign(*x) }
}

/// The effects in `ALL`'s order, and how long the echo's delay is now.
pub struct Chain(Vec<Slot>, f32);

impl Chain {
    pub fn new(sample_rate: f32) -> Self {
        Self(ALL.iter().map(|e| Slot::new(e, sample_rate)).collect(), 0.0)
    }
    /// `tempo`: beats a minute, for an echo that lasts a note.
    pub fn process(&mut self, values: &Values, tempo: f64, left: &mut [f32], right: &mut [f32]) {
        let mut values = *values;
        let note = (values[STARTS.1] as usize).checked_sub(1).and_then(|n| echo::NOTES.get(n));
        if let Some((_, beats)) = note { values[first(ECHO) + 1] = echo::note_s(*beats, tempo) }
        self.0[ECHO].follow(note.is_some());
        self.1 = values[first(ECHO) + 1];
        for e in ORDER {
            let own = &values[first(e)..];
            self.0[e].process(own[0] > 0.5, &own[1..], left, right);
        }
        // a synth without effects is left as it is
        if self.sounding() { left.iter_mut().chain(right).for_each(bound) }
    }
    /// For the board: by how many dB the compressor turns the sound down, and the echo's time in seconds.
    pub fn shows(&self) -> [f32; 2] {
        [self.0.iter().map(Slot::reduction).fold(0.0, f32::max), self.1]
    }
    /// Ends the tails, for a panic button.
    pub fn cut(&mut self) {
        self.0.iter_mut().for_each(|s| s.cut());
    }
    pub fn clear(&mut self) {
        self.0.iter_mut().for_each(Slot::clear);
    }
    pub fn sounding(&self) -> bool {
        self.0.iter().any(Slot::sounding)
    }
}

/// Their pedals, left to right as the sound goes, for parameters numbered from `start`.
pub fn pedals(start: usize) -> Vec<Pedal> {
    ORDER.iter().map(|i| {
        let (e, at) = (ALL[*i], start + first(*i));
        let colour = match e.id {
            "eq" => Color32::from_rgb(0xc9, 0xc4, 0xb4),
            "chorus" => Color32::from_rgb(0x4f, 0x9c, 0xc4),
            "echo" => Color32::from_rgb(0xd9, 0x8a, 0x2b),
            "reverb" => Color32::from_rgb(0x5f, 0x8f, 0x5c),
            "drive" => Color32::from_rgb(0xc8, 0x4c, 0x3a),
            "comp" => Color32::from_rgb(0xb3, 0x9d, 0xc6),
            "pitch" => Color32::from_rgb(0xd8, 0xc2, 0x5a),
            "phase" => Color32::from_rgb(0xa9, 0xb0, 0xb8),
            _ => Color32::from_rgb(0x9a, 0x7c, 0xb0),
        };
        Pedal { name: e.name, colour, switch: at, knobs: e.knobs.iter().enumerate().map(|(i, k)| (at + 1 + i, k.name)).collect(), note: (*i == ECHO).then_some(start + STARTS.1), meter: e.id == "comp" }
    }).collect()
}

#[cfg(test)]
mod tests;
