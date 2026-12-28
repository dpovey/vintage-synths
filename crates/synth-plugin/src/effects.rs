//! The effects after a synth's engine: their parameters, their chain and their pedals. Everything comes from the list in
//! `synth_dsp::fx`, so an effect added there appears in every synth.
//!
//! Parameter ids are `fx_chorus` for the switch and `fx_chorus_mix` for a knob; they follow the instrument's own.

use crate::controls::button;
use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::fx::{ALL, Knob, ORDER, Slot, Unit};
use synth_panel::{Color32, Pedal};

enum Param1 {
    Switch(IntParam),
    Knob(FloatParam),
}
pub struct FxParams(Box<[(String, Param1)]>);

fn knob(effect: &str, k: &Knob) -> FloatParam {
    let range = if k.power == 1.0 {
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
        Unit::Decibels => p.with_unit(" dB").with_value_to_string(Arc::new(|v| if v.abs() < 0.05 { "0.0".into() } else { format!("{v:+.1}") })),
    }
}

impl Default for FxParams {
    fn default() -> Self {
        Self(ALL.iter().flat_map(|e| {
            let switch = (format!("fx_{}", e.id), Param1::Switch(button(&format!("FX {}", e.name), false)));
            std::iter::once(switch).chain(e.knobs.iter().map(|k| (format!("fx_{}_{}", e.id, k.id), Param1::Knob(knob(e.name, k)))))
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
    while i < ALL.len() {
        n += 1 + ALL[i].knobs.len();
        i += 1;
    }
    n
};
/// Plain values, in the parameters' order.
pub type Values = [f32; COUNT];

/// The number of an effect's switch; its knobs follow.
fn first(effect: usize) -> usize {
    ALL[..effect].iter().map(|e| 1 + e.knobs.len()).sum()
}

/// The effects in `ALL`'s order.
pub struct Chain(Vec<Slot>);

impl Chain {
    pub fn new(sample_rate: f32) -> Self {
        Self(ALL.iter().map(|e| Slot::new(e, sample_rate)).collect())
    }
    pub fn process(&mut self, values: &Values, left: &mut [f32], right: &mut [f32]) {
        for e in ORDER {
            let own = &values[first(e)..];
            self.0[e].process(own[0] > 0.5, &own[1..], left, right);
        }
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
            "phase" => Color32::from_rgb(0xa9, 0xb0, 0xb8),
            _ => Color32::from_rgb(0x9a, 0x7c, 0xb0),
        };
        Pedal { name: e.name, colour, switch: at, knobs: e.knobs.iter().enumerate().map(|(i, k)| (at + 1 + i, k.name)).collect() }
    }).collect()
}
