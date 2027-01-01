//! Comp-Ad72: a compressor, a peak limiter and an expander or gate, based on the Audio & Design F760. The sound is `synth_dsp::fx::threefold`.

use synth_dsp::fx::{Slot, threefold};
use synth_dsp::tape::Song;
use synth_panel::{Color32, Control, Kind, Panel, RACKED, Section};
use synth_plugin::{outboard::Unit, settings::*};
use synth_surface::Shared;

const RATIO: &[&str] = &["1:1", "2:1", "3:1", "5:1", "10:1", "20:1"];
const THRESHOLD: &[&str] = &["0 dB", "-2 dB", "-4 dB", "-6 dB", "-8 dB", "-10 dB", "-12 dB", "-14 dB", "-16 dB", "-18 dB", "-20 dB"];
const ATTACK: &[&str] = &["25 ms", "2.5 ms", "0.25 ms"];
const RELEASE: &[&str] = &["25 ms", "50 ms", "0.1 s", "0.2 s", "0.4 s", "0.8 s", "1.6 s", "3.2 s", "Auto"];
const EXPAND: &[&str] = &["Expander", "Off", "Gate"];
const EXPAND_ATTACK: &[&str] = &["40 ms", "2 ms", "0.02 ms"];
const LINK: &[&str] = &["None", "Compressor", "Expander", "Both"];

synth_plugin::settings! {
    struct Controls {
        input: f32 = percent("Input", threefold::INFO.knobs[0].default),
        output: f32 = percent("Output", threefold::INFO.knobs[1].default),
        ratio: usize = pick("Ratio", threefold::INFO.knobs[2].default as usize, RATIO),
        threshold: usize = pick("Threshold", threefold::INFO.knobs[3].default as usize, THRESHOLD),
        attack: usize = pick("Attack", threefold::INFO.knobs[4].default as usize, ATTACK),
        release: usize = pick("Release", threefold::INFO.knobs[5].default as usize, RELEASE),
        limit: bool = button("Peak Limit", threefold::INFO.knobs[6].default > 0.5),
        expand: usize = pick("Expander", threefold::INFO.knobs[7].default as usize, EXPAND),
        expand_threshold: f32 = percent("Expander Threshold", threefold::INFO.knobs[8].default),
        expand_attack: usize = pick("Expander Attack", threefold::INFO.knobs[9].default as usize, EXPAND_ATTACK),
        expand_release: f32 = percent("Expander Release", threefold::INFO.knobs[10].default),
        range: f32 = percent("Range", threefold::INFO.knobs[11].default),
        link: usize = pick("Stereo Coupling", threefold::INFO.knobs[12].default as usize, LINK),
        on: bool = button("On", true),
    }
}

/// What is printed round the knobs.
const FIVE: &[(f32, &str)] = &[(0.0, "0"), (0.2, "1"), (0.4, "2"), (0.6, "3"), (0.8, "4"), (1.0, "5")];
const SLOWER: &[(f32, &str)] = &[(0.0, "F"), (1.0, "S")];
const LOWER: &[(f32, &str)] = &[(0.0, "HI"), (1.0, "LO")];
const DOWN: &[(f32, &str)] = &[(0.0, "0"), (1.0, "20")];
const TIMES: &[(f32, &str)] = &[(0.0, ".025"), (0.125, ".05"), (0.25, ".1"), (0.375, ".2"), (0.5, ".4"), (0.625, ".8"), (0.75, "1.6"), (0.875, "3.2"), (1.0, "AUTO")];
const LEVELS: &[(f32, &str)] = &[(0.0, "0"), (0.2, "-4"), (0.4, "-8"), (0.6, "-12"), (0.8, "-16"), (1.0, "-20")];
const RATIOS: &[(f32, &str)] = &[(0.0, "1"), (0.2, "2"), (0.4, "3"), (0.6, "5"), (0.8, "10"), (1.0, "20")];

struct CompAd72;

impl Unit for CompAd72 {
    const NAME: &'static str = "Comp-Ad72";
    const CLAP_ID: &'static str = "dev.dpvy.compad72";
    const DESCRIPTION: &'static str = "Compressor, limiter and expander, based on the Audio & Design F760";
    const IDS: &'static [&'static str] = IDS;
    type Params = SynthParams;
    type Sound = Slot;

    fn panel() -> Panel {
        let c = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        Panel {
            name: "Comp-Ad72",
            tagline: "Compressor, limiter and expander",
            size: (940, 310),
            style: RACKED,
            rows: vec![vec![
                Section::new("", Color32::BLACK, vec![]).at(0.0, 0.0, 940.0, 310.0)
                    .place(95.0, 68.0, c(Ix::input, "INPUT", Kind::Dial(FIVE)))
                    .place(215.0, 68.0, c(Ix::expand_release, "RELEASE", Kind::Dial(SLOWER)))
                    .place(350.0, 68.0, c(Ix::expand_threshold, "THRESHOLD", Kind::Dial(LOWER)))
                    .place(485.0, 68.0, c(Ix::range, "RANGE", Kind::Dial(DOWN)))
                    .place(85.0, 152.0, c(Ix::on, "SYSTEM", Kind::Button))
                    .place(188.0, 152.0, c(Ix::attack, "COMP ATTACK", Kind::Switch(&["25 mS", "2.5", ".25"])))
                    .place(293.0, 152.0, c(Ix::limit, "PEAK LIMIT", Kind::Switch(&["OUT", "IN"])))
                    .place(393.0, 152.0, c(Ix::expand, "EXPANDER", Kind::Switch(&["EXP", "OFF", "GATE"])))
                    .place(495.0, 152.0, c(Ix::expand_attack, "EXP ATTACK", Kind::Switch(&["40 mS", "2", ".02"])))
                    .place(95.0, 236.0, c(Ix::output, "OUTPUT", Kind::Dial(FIVE)))
                    .place(215.0, 236.0, c(Ix::release, "RELEASE", Kind::Dial(TIMES)))
                    .place(350.0, 236.0, c(Ix::threshold, "THRESHOLD", Kind::Dial(LEVELS)))
                    .place(485.0, 236.0, c(Ix::ratio, "RATIO", Kind::Dial(RATIOS)))
                    .place(835.0, 236.0, c(Ix::link, "STEREO COUPLING", Kind::Rotary(&["NONE", "COMP", "EXP", "BOTH"]))),
            ]],
        }
    }

    fn make(sample_rate: f32) -> Slot {
        Slot::new(&threefold::INFO, sample_rate)
    }
    fn clear(slot: &mut Slot) {
        slot.clear();
    }
    fn run(slot: &mut Slot, read: &dyn Fn(usize) -> f32, _: &Song, shared: &Shared, left: &mut [f32], right: &mut [f32]) {
        let c = Controls::read(&mut |i| read(i));
        let step = |i: usize| i as f32;
        slot.process(c.on, &[
            c.input, c.output, step(c.ratio), step(c.threshold), step(c.attack), step(c.release), c.limit as u8 as f32, step(c.expand), c.expand_threshold, step(c.expand_attack), c.expand_release,
            c.range, step(c.link),
        ], left, right);
        // to a third of a needle's width, so that a still one costs no drawing
        let [limit, expand] = slot.lamps();
        shared.show_readings([(slot.needle() * 300.0).round() / 300.0, limit.round(), expand.round(), 0.0]);
    }
    fn tail_s(_: &Slot) -> Option<f32> {
        Some(threefold::TAIL_S)
    }
    fn check(read: &dyn Fn(usize) -> f32) {
        let c = Controls::read(&mut |i| read(i));
        assert!(c.on && c.link == 3 && c.expand == 1 && c.attack == 1 && RATIO.len() == threefold::RATIOS.len());
    }
}

synth_plugin::export_effect!(CompAd72);

#[cfg(test)]
#[test]
fn the_panel_shows_every_parameter() {
    synth_plugin::outboard::Outboard::<CompAd72>::check_panel();
}
