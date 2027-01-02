//! Comp-Ur70: a fast limiter, based on the UREI 1176LN. The sound is `synth_dsp::fx::shunt`.

use synth_dsp::fx::{Slot, shunt};
use synth_dsp::tape::Song;
use synth_panel::{BLACKFACE, Color32, Control, Kind, Panel, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

const RATIO: &[&str] = &["4:1", "8:1", "12:1", "20:1", "All buttons"];
const METER: &[&str] = &["Gain Reduction", "Output +8", "Output +4"];

synth_plugin::settings! {
    struct Controls {
        input: f32 = percent("Input", shunt::INFO.knobs[0].default),
        output: f32 = percent("Output", shunt::INFO.knobs[1].default),
        attack: f32 = percent("Attack", shunt::INFO.knobs[2].default),
        release: f32 = percent("Release", shunt::INFO.knobs[3].default),
        ratio: usize = pick("Ratio", shunt::INFO.knobs[4].default as usize, RATIO),
        meter: usize = pick("Meter", shunt::INFO.knobs[5].default as usize, METER),
        link: bool = button("Link", shunt::INFO.knobs[6].default > 0.5),
        on: bool = button("On", true),
    }
}

/// What is printed round the knobs: how many dB INPUT and OUTPUT take away, and figures without a unit.
const AWAY: &[(f32, &str)] = &[(0.0, "∞"), (0.125, "48"), (0.25, "36"), (0.375, "30"), (0.5, "24"), (0.625, "18"), (0.75, "12"), (0.875, "6"), (1.0, "0")];
const FASTER: &[(f32, &str)] = &[(0.0, "OFF"), (0.2, ""), (0.36, "3"), (0.52, ""), (0.68, "5"), (0.84, ""), (1.0, "7")];
const SOONER: &[(f32, &str)] = &[(0.0, "1"), (1.0 / 6.0, ""), (1.0 / 3.0, "3"), (0.5, ""), (2.0 / 3.0, "5"), (5.0 / 6.0, ""), (1.0, "7")];

struct CompUr70;

impl Unit for CompUr70 {
    const NAME: &'static str = "Comp-Ur70";
    const CLAP_ID: &'static str = "dev.dpvy.compur70";
    const DESCRIPTION: &'static str = "Fast limiter, based on the UREI 1176LN";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Comp-Ur70",
            tagline: "Limiting amplifier",
            size: (940, 236),
            style: BLACKFACE,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 940.0, 236.0)
                    .place(118.0, 106.0, c(Ix::input, "INPUT", Kind::BigDial(AWAY)))
                    .place(268.0, 106.0, c(Ix::output, "OUTPUT", Kind::BigDial(AWAY)))
                    .place(385.0, 66.0, c(Ix::attack, "ATTACK", Kind::Dial(FASTER)))
                    .place(385.0, 162.0, c(Ix::release, "RELEASE", Kind::Dial(SOONER)))
                    .place(490.0, 117.0, c(Ix::ratio, "RATIO", Kind::Choice(&[("20", 3), ("12", 2), ("8", 1), ("4", 0), ("ALL", 4)])))
                    .place(818.0, 87.0, c(Ix::meter, "METER", Kind::Choice(&[("GR", 0), ("+8", 1), ("+4", 2)])))
                    .place(818.0, 147.0, c(Ix::on, "OFF", Kind::Button))
                    .place(874.0, 72.0, c(Ix::link, "STEREO", Kind::Switch(&["APART", "LINK"]))),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&shunt::INFO, sample_rate)
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        slot.process(c.on, &[c.input, c.output, c.attack, c.release, c.ratio as f32, c.meter as f32, c.link as u8 as f32], left, right);
        // to a third of a needle's width, so that a still one costs no drawing
        shared.show_readings([(slot.needle() * 300.0).round() / 300.0, 0.0, 0.0, 0.0]);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(shunt::TAIL_S)
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        let c = Controls::read(&mut |i| read(i));
        assert!(c.on && c.link && c.ratio == 0 && c.meter == 0 && RATIO.len() == shunt::INFO.knobs[4].max as usize + 1);
    }
}

synth_plugin::export_effect!(CompUr70);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<CompUr70>::check_panel();
}
