//! Parameters with the scales and texts the panels use.
use nih_plug::prelude::*;
use std::sync::Arc;

/// With its sign, and nothing as "+0.0": never "-0.0", which would come back as the other when typed in.
pub fn signed(v: f32, digits: usize) -> String {
    let text = format!("{v:+.digits$}");
    if text.bytes().any(|c| matches!(c, b'1'..=b'9')) { text } else { text.replace('-', "+") }
}
/// Without a plus, and nothing as "0", never "-0".
pub fn rounded(digits: usize) -> Arc<dyn Fn(f32) -> String + Send + Sync> {
    Arc::new(move |v| {
        let text = format!("{v:.digits$}");
        if text.bytes().any(|c| matches!(c, b'1'..=b'9')) { text } else { text.replace('-', "") }
    })
}

/// 0..1, shown as 0 to 10 like a panel's markings.
pub fn amount(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.1}", v * 10.0)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
}

/// 0..1, shown as 0 to 100 %.
pub fn percent(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} %", v * 100.0)))
        .with_string_to_value(Arc::new(|s| s.trim_end_matches(['%', ' ']).trim().parse::<f32>().ok().map(|v| v / 100.0)))
}

/// Seconds. `max * travel^power` over the control's travel, from `min`.
pub fn time(name: &str, default: f32, min: f32, max: f32, power: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor: 1.0 / power })
        // here and wherever a text changes unit: at the value that rounds up to the next one, or 0.9999 would be "1000 ms"
        .with_value_to_string(Arc::new(|v| if v < 0.9995 { format!("{:.0} ms", v * 1e3) } else { format!("{v:.2} s") }))
        .with_string_to_value(Arc::new(|s| {
            let n = s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse::<f32>().ok()?;
            Some(if s.contains("ms") { n / 1e3 } else { n })
        }))
}

pub fn hertz(name: &str, default: f32, min: f32, max: f32, power: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor: 1.0 / power })
        .with_unit(" Hz")
        .with_value_to_string(Arc::new(|v| if v < 0.995 { format!("{v:.2}") } else { format!("{v:.1}") }))
}

pub fn cents(name: &str, max: f32) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -max, max })
        .with_unit(" ct")
        .with_value_to_string(rounded(0))
}

/// Gives a parameter in cents its texts: "+14.0 ct" near the middle, where that much can be told, and "-700 ct" farther out.
pub fn as_cents(p: FloatParam) -> FloatParam {
    // no "-0.0"
    p.with_value_to_string(Arc::new(|v| if v.abs() < 0.05 { "0 ct".into() } else if v.abs() < 99.95 { format!("{v:+.1} ct") } else { format!("{v:+.0} ct") }))
        .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse().ok()))
}

pub fn semitones(name: &str, default: i32, min: i32, max: i32) -> IntParam {
    IntParam::new(name, default, IntRange::Linear { min, max }).with_unit(" st")
}

/// A switch; `names` in the order of its positions.
pub fn choice(name: &str, default: i32, names: &'static [&'static str]) -> IntParam {
    IntParam::new(name, default, IntRange::Linear { min: 0, max: names.len() as i32 - 1 })
        .with_value_to_string(Arc::new(move |v| names.get(v as usize).copied().unwrap_or("?").to_string()))
        .with_string_to_value(Arc::new(move |s| names.iter().position(|n| n.eq_ignore_ascii_case(s.trim())).map(|i| i as i32)))
}

/// An on/off button.
pub fn button(name: &str, on: bool) -> IntParam {
    choice(name, on as i32, &["Off", "On"])
}
