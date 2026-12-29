//! String-A74, a string machine based on the ARP Solina String Ensemble: parameters and the panel's layout.

mod voice;
mod voicing;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_panel::{CABINET, Color32, Control, Kind, Panel, Section};
use synth_plugin::{Instrument, controls::*};
use voice::{Patch, Strings, tail_s};

synth_plugin::params!(tune, contrabass, cello, bass, crescendo, sustain, volume, viola, violin, trumpet, horn, modulation, output);

#[derive(Params)]
struct SynthParams {
    #[id = "tune"] tune: FloatParam,
    #[id = "contrabass"] contrabass: IntParam,
    #[id = "cello"] cello: IntParam,
    #[id = "bass"] bass: FloatParam,
    #[id = "crescendo"] crescendo: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "viola"] viola: IntParam,
    #[id = "violin"] violin: IntParam,
    #[id = "trumpet"] trumpet: IntParam,
    #[id = "horn"] horn: IntParam,
    #[id = "modulation"] modulation: IntParam,
    #[id = "output"] output: IntParam,
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            tune: cents("Tuning", 100.0),
            contrabass: button("Contrabass", false),
            cello: button("Cello", false),
            bass: amount("Bass Volume", 0.7),
            crescendo: amount("Crescendo", 0.0),
            sustain: FloatParam::new("Sustain Length", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:.2} s", tail_s(v))))
                .with_string_to_value(Arc::new(|s| {
                    let want = s.trim().trim_end_matches('s').trim().parse::<f32>().ok()?;
                    // it rises, so halving the travel finds it
                    let (mut lo, mut hi) = (0.0f32, 1.0f32);
                    for _ in 0..24 {
                        let mid = 0.5 * (lo + hi);
                        if tail_s(mid) < want { lo = mid } else { hi = mid }
                    }
                    Some(0.5 * (lo + hi))
                })),
            volume: amount("Volume", 0.6),
            viola: button("Viola", true),
            violin: button("Violin", true),
            trumpet: button("Trumpet", false),
            horn: button("Horn", false),
            modulation: button("Modulation", true),
            output: choice("Output", 0, &["High", "Low"]),
        }
    }
}

struct StringA74;

impl Instrument for StringA74 {
    const NAME: &'static str = "String-A74";
    const CLAP_ID: &'static str = "dev.dpvy.string74";
    const DESCRIPTION: &'static str = "String machine based on the ARP Solina";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    // the sliders and then the buttons, both in the panel's order
    const FADERS: &'static [usize] = &[
        Ix::bass as usize, Ix::crescendo as usize, Ix::sustain as usize, Ix::contrabass as usize,
        Ix::cello as usize, Ix::viola as usize, Ix::violin as usize, Ix::trumpet as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[Ix::horn as usize, Ix::modulation as usize, Ix::output as usize, Ix::tune as usize];
    type Params = SynthParams;
    type Engine = Strings;

    fn panel() -> Panel {
        use Kind::{Across, Cap, Slide, Tuning};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let ink = Color32::from_rgb(0xe8, 0xe6, 0xde);
        const RED: Kind = Cap(Color32::from_rgb(0xea, 0x32, 0x1c));
        const Y: f32 = 164.0;
        Panel {
            name: "String-A74",
            tagline: "Ensemble",
            size: (1360, 440),
            style: CABINET,
            rows: vec![vec![
                Section::new("", ink, vec![]).at(46.0, 104.0, 1268.0, 132.0)
                    .place(376.0, Y, c(Ix::tune, "Tuning", Tuning))
                    .place(472.0, Y, c(Ix::contrabass, "Contra-\nbass", RED)).place(508.0, Y, c(Ix::cello, "Cello", RED))
                    .place(596.0, Y, c(Ix::bass, "Volume bass", Across)).place(708.0, Y, c(Ix::crescendo, "Crescendo", Across))
                    .place(820.0, Y, c(Ix::sustain, "Sustain length", Across)).place(932.0, Y, c(Ix::volume, "Volume", Across))
                    .place(1032.0, Y, c(Ix::viola, "Viola", RED)).place(1070.0, Y, c(Ix::violin, "Violin", RED))
                    .place(1108.0, Y, c(Ix::trumpet, "Trumpet", RED)).place(1146.0, Y, c(Ix::horn, "Horn", RED)),
                Section::new("", ink, vec![]).at(1221.0, 239.0, 93.0, 154.0)
                    .place(1267.0, 290.0, c(Ix::modulation, "Modulation", RED)).place(1267.0, 354.0, c(Ix::output, "Output", Slide(&[("High", 0), ("Low", 1)]))),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! on { ($i:ident) => { v(Ix::$i) > 0.5 }; }
        Patch {
            contrabass: on!(contrabass),
            cello: on!(cello),
            viola: on!(viola),
            violin: on!(violin),
            trumpet: on!(trumpet),
            horn: on!(horn),
            bass: v(Ix::bass),
            crescendo: v(Ix::crescendo),
            sustain: v(Ix::sustain),
            volume: v(Ix::volume),
            modulation: on!(modulation),
            low_output: on!(output),
            tune_cents: v(Ix::tune),
        }
    }
}

synth_plugin::export!(StringA74);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<StringA74>::check_panel_and_presets();
    }

    #[test]
    fn sustain_reads_back_what_it_shows() {
        let q = &SynthParams::default().sustain;
        for v in [0.1, 0.5, 0.9] {
            let back = q.string_to_normalized_value(&q.normalized_value_to_string(v, true)).unwrap();
            assert!((back - v).abs() < 0.02, "{v} {back}");
        }
    }
}
