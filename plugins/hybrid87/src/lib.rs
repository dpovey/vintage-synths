//! Hybrid-87.
mod editor;
mod figures;
mod sysex;
mod values;
mod voice;
use nih_plug::prelude::*;
use std::sync::Arc;
use synth_panel::Panel;
use synth_plugin::{Instrument, controls::*};
use values::{COUNT, IDS, Pa, Patch, Pt, Show, To, about, partial, patch, start, tone};
use voice::Hybrid;

/// A parameter for each entry of the tables.
struct HybridParams(Vec<Setting>);
enum Setting {
    Whole(IntParam),
    Amount(FloatParam),
}
impl Default for HybridParams {
    fn default() -> Self {
        Self((0..COUNT).map(|i| {
            let (before, v) = about(i);
            let name = format!("{before}{}", v.name);
            if matches!(v.show, Show::Amount) { return Setting::Amount(amount(&name, start(i) / v.hi as f32)) }
            let p = IntParam::new(name, start(i) as i32, IntRange::Linear { min: v.lo, max: v.hi });
            Setting::Whole(match v.show {
                Show::Number => p,
                show => p.with_value_to_string(Arc::new(move |n| show.text(n)))
                    .with_string_to_value(Arc::new(move |s| (v.lo..=v.hi).find(|n| show.text(*n).eq_ignore_ascii_case(s.trim())))),
            })
        }).collect())
    }
}
// Safety: the list never changes after `default`, so the pointers stay good as long as it lives
unsafe impl Params for HybridParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        self.0.iter().enumerate().map(|(i, s)| {
            let group = about(i).0.trim();
            (IDS[i].into(), match s { Setting::Whole(p) => p.as_ptr(), Setting::Amount(p) => p.as_ptr() }, group.into())
        }).collect()
    }
}
struct Hybrid87;
impl Instrument for Hybrid87 {
    const NAME: &'static str = "Hybrid-87";
    const CLAP_ID: &'static str = "dev.dpvy.hybrid87";
    const DESCRIPTION: &'static str = "Short sounds joined to digital waves, in two tones, based on the Roland D-50";
    const IDS: &'static [&'static str] = &IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FILES: Option<&'static synth_panel::Files> = Some(&sysex::FILES);
    const FADERS: &'static [usize] = &[
        partial(0, Pa::level), partial(1, Pa::level), partial(2, Pa::level), partial(3, Pa::level),
        partial(0, Pa::cutoff), partial(1, Pa::cutoff), partial(2, Pa::cutoff), partial(3, Pa::cutoff), patch(Pt::volume),
    ];
    const KNOBS: &'static [usize] = &[
        patch(Pt::balance), tone(0, To::part_bal), tone(1, To::part_bal), partial(0, Pa::resonance), partial(2, Pa::resonance),
        tone(0, To::ch_bal), tone(1, To::ch_bal), patch(Pt::room_bal),
    ];
    type Params = HybridParams;
    type Engine = Hybrid;
    fn panel() -> Panel { editor::panel() }
    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch { Patch::from(read) }
}
synth_plugin::export!(Hybrid87);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Hybrid87>::check_panel_and_presets();
    }
}
