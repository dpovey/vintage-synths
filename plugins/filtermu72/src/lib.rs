//! Filter-Mu72: a filter that how hard you play sweeps up or down, based on the Musitronics Mu-Tron III. The sound is `synth_dsp::fx::touch`.

use nih_plug::prelude::*;
use synth_dsp::fx::{MAX_KNOBS, Slot, touch};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, SLOPED, Section};
use synth_plugin::{settings::*, outboard::Unit};
use synth_surface::Shared;

const LEVEL: &synth_dsp::fx::Knob = &touch::INFO.knobs[6];
const MODES: &[&str] = &["Low Pass", "Band Pass", "High Pass"];
const RANGES: &[&str] = &["Low", "High"];
const DRIVES: &[&str] = &["Down", "Up"];

synth_plugin::settings! {
    struct Controls {
        gain: f32 = percent("Gain", touch::INFO.knobs[0].default),
        peak: f32 = percent("Peak", touch::INFO.knobs[1].default),
        mode: usize = pick("Mode", 1, MODES),
        range: usize = pick("Range", 0, RANGES),
        drive: usize = pick("Drive", 1, DRIVES),
        on: bool = button("On", true),
        sweep: f32 = percent("Sweep", touch::INFO.knobs[5].default),
        level: f32 = FloatParam::new("Level", LEVEL.default, FloatRange::Linear { min: LEVEL.min, max: LEVEL.max })
            .with_unit(" dB").with_value_to_string(formatters::v2s_f32_rounded(1)).into(),
    }
}

struct FilterMu72;

impl Unit for FilterMu72 {
    const NAME: &'static str = "Filter-Mu72";
    const CLAP_ID: &'static str = "dev.dpvy.filtermu72";
    const DESCRIPTION: &'static str = "Filter that how hard you play sweeps, based on the Musitronics Mu-Tron III";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Filter-Mu72",
            tagline: "Envelope filter",
            size: (560, 680),
            style: SLOPED,
            rows: vec![vec![
                Section::new("", Color32::from_rgb(0x22, 0x46, 0xb4), vec![]).at(100.0, 24.0, 360.0, 520.0)
                    .place(218.0, 92.0, c(Ix::mode, "MODE", Kind::Rotary(&["LP", "BP", "HP"])))
                    .place(218.0, 188.0, c(Ix::peak, "PEAK", Kind::Knob))
                    .place(218.0, 280.0, c(Ix::gain, "GAIN", Kind::Knob))
                    .place(373.0, 186.0, c(Ix::range, "RANGE", Kind::Slide(&[("LOW", 0), ("HIGH", 1)])))
                    .place(373.0, 272.0, c(Ix::drive, "DRIVE", Kind::Slide(&[("DOWN", 0), ("UP", 1)])))
                    .place(280.0, 466.0, c(Ix::on, "ON", Kind::Button)),
                Section::new("INSIDE, AND OURS", Color32::GRAY, vec![]).at(100.0, 566.0, 360.0, 110.0)
                    .place(210.0, 616.0, c(Ix::sweep, "SWEEP", Kind::Tuning))
                    .place(350.0, 616.0, c(Ix::level, "LEVEL", Kind::Tuning)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&touch::INFO, sample_rate)
    }
    fn clear(s: &mut Slot) {
        s.clear();
    }
    fn run(s: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, _: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        let mut knobs = [0.0; MAX_KNOBS];
        knobs[..touch::INFO.knobs.len()].copy_from_slice(&[c.gain, c.peak, c.mode as f32, c.range as f32, c.drive as f32, c.sweep, c.level]);
        s.process(c.on, &knobs, left, right);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(touch::TAIL_S)
    }
}

synth_plugin::export_effect!(FilterMu72);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<FilterMu72>::check_panel();
}
