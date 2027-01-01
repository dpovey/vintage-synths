//! Comp-Te62: a leveling amplifier, based on the Teletronix LA-2A. The sound is `synth_dsp::fx::leveler`.

use synth_dsp::fx::{Slot, leveler};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, FACEPLATE, Kind, Panel, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

const METER: &[&str] = &["Output +10", "Gain Reduction", "Output +4"];

synth_plugin::settings! {
    struct Controls {
        reduction: f32 = percent("Peak Reduction", leveler::INFO.knobs[0].default),
        gain: f32 = percent("Gain", leveler::INFO.knobs[1].default),
        limit: bool = either("Mode", false, &["Compress", "Limit"]),
        emphasis: f32 = percent("Emphasis", leveler::INFO.knobs[3].default),
        link: bool = button("Link", true),
        meter: usize = pick("Meter", 1, METER),
        on: bool = button("On", true),
    }
}

struct CompTe62;

impl Unit for CompTe62 {
    const NAME: &'static str = "Comp-Te62";
    const CLAP_ID: &'static str = "dev.dpvy.compte62";
    const DESCRIPTION: &'static str = "Leveling amplifier, based on the Teletronix LA-2A";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Comp-Te62",
            tagline: "Leveling amplifier",
            size: (940, 250),
            style: FACEPLATE,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 940.0, 250.0)
                    .place(92.0, 78.0, c(Ix::limit, "", Kind::Switch(&["COMPRESS", "LIMIT"])))
                    .place(92.0, 192.0, c(Ix::emphasis, "EMPHASIS", Kind::Tuning))
                    .place(245.0, 112.0, c(Ix::gain, "GAIN", Kind::Silver(false)))
                    .place(695.0, 112.0, c(Ix::reduction, "PEAK REDUCTION", Kind::Silver(false)))
                    .place(844.0, 76.0, c(Ix::meter, "METER", Kind::Rotary(&["+10", "GAIN RED.", "+4"])))
                    .place(816.0, 186.0, c(Ix::link, "LINK", Kind::Switch(&["SEPARATE", "LINK"])))
                    .place(874.0, 190.0, c(Ix::on, "ON", Kind::Button)),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&leveler::INFO, sample_rate)
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        slot.process(c.on, &[c.reduction, c.gain, c.limit as u8 as f32, c.emphasis, c.link as u8 as f32, c.meter as f32], left, right);
        // to a third of a needle's width, so that a still one costs no drawing
        shared.show_readings([(slot.needle() * 300.0).round() / 300.0, 0.0, 0.0, 0.0]);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(leveler::TAIL_S)
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        let c = Controls::read(&mut |i| read(i));
        assert!(c.on && c.link && !c.limit && c.meter == 1);
    }
}

synth_plugin::export_effect!(CompTe62);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<CompTe62>::check_panel();
}
