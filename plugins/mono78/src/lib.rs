//! Mono-78, a mono synth plug-in based on the Korg MS-20: parameters, a panel arranged like the original's, its patch panel
//! included, and the glue between host, hardware and voice. It is two plug-ins with one sound: `Mono78` is an instrument and takes no sound
//! in, so that projects made before it had an external signal processor see the plug-in they know; `Mono78Insert` goes on a track, whose
//! sound comes in at SIGNAL IN.

mod voice;

use nih_plug::prelude::*;
use synth_dsp::{env::Adsr, external::{Follow, Knobs}};
use synth_panel::{Color32, Control, Kind, PATCHBAY, Panel, Rocker, Section};
use synth_plugin::{Inputs, Instrument, Jack, controls::*};
use voice::{FilterKnobs, J, JACKS, Patch, Voice, Wave1, Wave2};

synth_plugin::params!(
    wave1, width, scale1, wave2, pitch2, scale2, portamento, tune, level1, level2, fm_mg, fm_eg, hp_cutoff, hp_peak, hp_mg, hp_eg,
    lp_cutoff, lp_peak, lp_mg, lp_eg, mg_wave, mg_freq, eg1_delay, eg1_attack, eg1_release, hold, attack, decay, sustain, release,
    volume, filter_type, button, esp_level, esp_low, esp_high, esp_adjust, esp_threshold, esp_follow,
);

#[derive(Params)]
struct SynthParams {
    #[id = "wave1"] wave1: IntParam,
    #[id = "width"] width: FloatParam,
    #[id = "scale1"] scale1: IntParam,
    #[id = "wave2"] wave2: IntParam,
    #[id = "pitch2"] pitch2: FloatParam,
    #[id = "scale2"] scale2: IntParam,
    #[id = "portamento"] portamento: FloatParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "level1"] level1: FloatParam,
    #[id = "level2"] level2: FloatParam,
    #[id = "fm_mg"] fm_mg: FloatParam,
    #[id = "fm_eg"] fm_eg: FloatParam,
    #[id = "hp_cutoff"] hp_cutoff: FloatParam,
    #[id = "hp_peak"] hp_peak: FloatParam,
    #[id = "hp_mg"] hp_mg: FloatParam,
    #[id = "hp_eg"] hp_eg: FloatParam,
    #[id = "lp_cutoff"] lp_cutoff: FloatParam,
    #[id = "lp_peak"] lp_peak: FloatParam,
    #[id = "lp_mg"] lp_mg: FloatParam,
    #[id = "lp_eg"] lp_eg: FloatParam,
    #[id = "mg_wave"] mg_wave: FloatParam,
    #[id = "mg_freq"] mg_freq: FloatParam,
    #[id = "eg1_delay"] eg1_delay: FloatParam,
    #[id = "eg1_attack"] eg1_attack: FloatParam,
    #[id = "eg1_release"] eg1_release: FloatParam,
    #[id = "hold"] hold: FloatParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "release"] release: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "filter_type"] filter_type: IntParam,
    #[id = "button"] button: IntParam,
    #[id = "esp_level"] esp_level: FloatParam,
    #[id = "esp_low"] esp_low: FloatParam,
    #[id = "esp_high"] esp_high: FloatParam,
    #[id = "esp_adjust"] esp_adjust: FloatParam,
    #[id = "esp_threshold"] esp_threshold: FloatParam,
    #[id = "esp_follow"] esp_follow: IntParam,
}

/// Semitones either way, in fractions.
fn detune(name: &str, max: f32) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -max, max }).with_unit(" st").with_value_to_string(formatters::v2s_f32_rounded(2))
}
/// The original's times go to 10 s, its hold to 20.
fn span(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    time(name, default, min, max, 3.0)
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            wave1: choice("VCO 1 Wave Form", 1, &["Triangle", "Saw", "Pulse", "White Noise"]),
            width: amount("VCO 1 Pulse Width", 0.0),
            scale1: choice("VCO 1 Scale", 2, &["32'", "16'", "8'", "4'"]),
            wave2: choice("VCO 2 Wave Form", 0, &["Saw", "Square", "Narrow Pulse", "Ring"]),
            pitch2: detune("VCO 2 Pitch", 12.0),
            scale2: choice("VCO 2 Scale", 1, &["16'", "8'", "4'", "2'"]),
            portamento: amount("Portamento", 0.0),
            tune: detune("Master Tune", 2.0),
            level1: amount("VCO 1 Level", 0.8),
            level2: amount("VCO 2 Level", 0.0),
            fm_mg: amount("Frequency Mod MG/T.EXT", 0.0),
            fm_eg: amount("Frequency Mod EG1/EXT", 0.0),
            hp_cutoff: amount("High-Pass Cutoff", 0.0),
            hp_peak: amount("High-Pass Peak", 0.0),
            hp_mg: amount("High-Pass Mod MG/T.EXT", 0.0),
            hp_eg: amount("High-Pass Mod EG2/EXT", 0.0),
            lp_cutoff: amount("Low-Pass Cutoff", 0.7),
            lp_peak: amount("Low-Pass Peak", 0.2),
            lp_mg: amount("Low-Pass Mod MG/T.EXT", 0.0),
            lp_eg: amount("Low-Pass Mod EG2/EXT", 0.4),
            mg_wave: amount("MG Wave Form", 0.5),
            mg_freq: hertz("MG Frequency", 4.0, 0.1, 20.0, 2.5),
            eg1_delay: span("EG 1 Delay", 0.0, 0.0, 10.0),
            eg1_attack: span("EG 1 Attack", 0.05, 0.001, 10.0),
            eg1_release: span("EG 1 Release", 0.05, 0.001, 10.0),
            hold: span("EG 2 Hold", 0.0, 0.0, 20.0),
            attack: span("EG 2 Attack", 0.002, 0.001, 10.0),
            decay: span("EG 2 Decay", 0.6, 0.002, 10.0),
            sustain: amount("EG 2 Sustain", 0.6),
            release: span("EG 2 Release", 0.15, 0.002, 10.0),
            volume: amount("Volume", 0.8),
            filter_type: choice("Filter Type", 0, &["Early", "Late"]),
            button: button("Momentary Switch", false),
            esp_level: amount("Signal Level", 0.7),
            esp_low: amount("Low Cut Freq", 0.0),
            esp_high: amount("High Cut Freq", 0.5),
            esp_adjust: amount("CV Adjust", 1.0),
            esp_threshold: amount("Threshold Level", 0.8),
            esp_follow: choice("Pitch Follow", 0, &["Count", "Hold"]),
        }
    }
}

/// `INSERT`: the one for a track.
struct Unit<const INSERT: bool>;
type Mono78 = Unit<false>;
#[cfg_attr(not(any(test, feature = "plugin")), allow(dead_code))]
type Mono78Insert = Unit<true>;

const TEN: &[(f32, &str)] = &[
    (0.0, "0"), (0.1, "1"), (0.2, "2"), (0.3, "3"), (0.4, "4"), (0.5, "5"), (0.6, "6"), (0.7, "7"), (0.8, "8"), (0.9, "9"), (1.0, "10"),
];
const FIVES: &[(f32, &str)] = &[
    (0.0, "-5"), (0.1, "-4"), (0.2, "-3"), (0.3, "-2"), (0.4, "-1"), (0.5, "0"), (0.6, "+1"), (0.7, "+2"), (0.8, "+3"), (0.9, "+4"), (1.0, "+5"),
];
const WIDTHS: &[(f32, &str)] = &[
    (0.0, "~square"), (0.1, ""), (0.2, ""), (0.3, ""), (0.4, ""), (0.5, ""), (0.6, ""), (0.7, ""), (0.8, ""), (0.9, ""), (1.0, "~narrow"),
];
const LEANS: &[(f32, &str)] = &[
    (0.0, "~fall"), (0.1, ""), (0.2, ""), (0.3, ""), (0.4, ""), (0.5, "~tri"), (0.6, ""), (0.7, ""), (0.8, ""), (0.9, ""), (1.0, "~saw"),
];
const WHITE: Color32 = Color32::from_rgb(0xe9, 0xe9, 0xe6);
const VERSIONS: &Rocker = &Rocker { colour: WHITE, upright: false, ends: ["EARLY", "LATE"], first_is_on: false };
const FOLLOWS: &Rocker = &Rocker { colour: WHITE, upright: false, ends: ["COUNT", "HOLD"], first_is_on: false };

/// The patch panel's artwork is laid out in the units of a picture of the original's; this is where a point of it goes.
const fn m(x: f32, y: f32) -> (f32, f32) {
    (862.0 + (x - 345.0) * 0.298, 62.0 + (y - 230.0) * 0.436)
}

/// The jacks between the boxes and lines of the signal's flow, as on the original.
fn patch_panel() -> Section {
    let mut s = Section::new("", WHITE, Vec::new()).at(850.0, 30.0, 486.0, 492.0);
    for (x, y, w, text) in [
        (433.0, 230.0, 145.0, "VOLTAGE\nCONTROLLED\nOSCILLATOR 1"), (620.0, 230.0, 145.0, "VOLTAGE\nCONTROLLED\nOSCILLATOR 2"), (780.0, 230.0, 80.0, "VCO\nMIXER"),
        (942.0, 230.0, 145.0, "VOLTAGE\nCONTROLLED\nHP FILTER"), (1127.0, 230.0, 145.0, "VOLTAGE\nCONTROLLED\nLP FILTER"), (1305.0, 230.0, 143.0, "VOLTAGE\nCONTROLLED\nAMPLIFIER"),
        (548.0, 583.0, 145.0, "MODULATION\nGENERATOR"), (1035.0, 583.0, 145.0, "ENVELOPE\nGENERATOR 1"), (1235.0, 583.0, 145.0, "ENVELOPE\nGENERATOR 2"),
        (1715.0, 655.0, 70.0, "KBD"), (548.0, 868.0, 145.0, "SAMPLE\n& HOLD"), (1343.0, 868.0, 145.0, "NOISE\nGENERATOR"),
    ] {
        let h = if text == "KBD" { 11.0 } else { 27.0 };
        let (at, w) = (m(x, y), w * 0.298);
        s = s.block(at.0 - w / 2.0, at.1 - h / 2.0, w, h, text);
    }
    let lines: &[(bool, &[(f32, f32)])] = &[
        // the signal
        (true, &[(505.0, 230.0), (522.0, 230.0), (522.0, 188.0), (712.0, 188.0), (712.0, 216.0), (740.0, 216.0)]),
        (true, &[(692.0, 246.0), (740.0, 246.0)]), (true, &[(820.0, 230.0), (869.0, 230.0)]), (true, &[(1015.0, 230.0), (1054.0, 230.0)]),
        (true, &[(1200.0, 230.0), (1233.0, 230.0)]), (true, &[(1377.0, 230.0), (1440.0, 230.0)]), (true, &[(1672.0, 230.0), (1732.0, 230.0)]),
        (true, &[(778.0, 322.0), (778.0, 302.0), (842.0, 302.0), (842.0, 250.0), (869.0, 250.0)]),
        // TOTAL to everything, FREQ to the oscillators, and each filter's own
        (true, &[(405.0, 322.0), (405.0, 284.0), (1140.0, 284.0), (1140.0, 263.0)]), (true, &[(960.0, 284.0), (960.0, 263.0)]),
        (true, &[(445.0, 302.0), (445.0, 263.0)]), (true, &[(615.0, 322.0), (615.0, 263.0)]), (false, &[(615.0, 302.0), (445.0, 302.0)]), (true, &[(942.0, 322.0), (942.0, 263.0)]),
        (true, &[(1122.0, 322.0), (1122.0, 263.0)]), (true, &[(1307.0, 322.0), (1307.0, 263.0)]),
        // what is connected inside
        (true, &[(475.0, 583.0), (464.0, 583.0), (464.0, 500.0), (405.0, 500.0), (405.0, 480.0)]), (false, &[(622.0, 583.0), (655.0, 583.0)]),
        (false, &[(962.0, 583.0), (880.0, 583.0)]), (true, &[(906.0, 583.0), (906.0, 500.0), (615.0, 500.0), (615.0, 480.0)]),
        (true, &[(906.0, 583.0), (906.0, 727.0), (936.0, 727.0)]),
        (true, &[(1162.0, 605.0), (1122.0, 605.0), (1122.0, 480.0)]), (true, &[(1122.0, 500.0), (942.0, 500.0), (942.0, 480.0)]),
        (false, &[(1162.0, 570.0), (1148.0, 570.0), (1148.0, 500.0), (1236.0, 500.0), (1236.0, 302.0), (1307.0, 302.0)]),
        (false, &[(1308.0, 583.0), (1345.0, 583.0)]),
        (true, &[(1600.0, 727.0), (1290.0, 727.0), (1290.0, 614.0)]), (true, &[(1155.0, 727.0), (1055.0, 727.0), (1055.0, 614.0)]), (false, &[(1290.0, 727.0), (1245.0, 727.0)]),
        (true, &[(1600.0, 583.0), (1576.0, 583.0), (1576.0, 545.0), (1540.0, 545.0)]), (false, &[(1576.0, 583.0), (1576.0, 655.0), (1550.0, 655.0)]),
        (true, &[(1465.0, 655.0), (1445.0, 655.0), (1445.0, 697.0), (1412.0, 697.0)]),
        (false, &[(1690.0, 583.0), (1742.0, 583.0)]), (false, &[(1715.0, 642.0), (1715.0, 583.0)]), (false, &[(1690.0, 727.0), (1742.0, 727.0)]), (false, &[(1715.0, 668.0), (1715.0, 727.0)]),
        // sample and hold, the modulation amplifier, and noise
        (true, &[(552.0, 772.0), (552.0, 836.0)]), (true, &[(450.0, 868.0), (475.0, 868.0)]), (false, &[(622.0, 868.0), (655.0, 868.0)]),
        (true, &[(878.0, 868.0), (914.0, 868.0)]), (false, &[(914.0, 834.0), (978.0, 868.0), (914.0, 902.0), (914.0, 834.0)]), (false, &[(978.0, 868.0), (1015.0, 868.0)]),
        (true, &[(980.0, 772.0), (980.0, 806.0), (943.0, 806.0), (943.0, 848.0)]), (false, &[(1243.0, 868.0), (1270.0, 868.0)]), (false, &[(1416.0, 868.0), (1447.0, 868.0)]),
    ];
    for (arrow, points) in lines {
        s = s.path(&points.iter().map(|(x, y)| m(*x, *y)).collect::<Vec<_>>(), *arrow);
    }
    for (jack, x, y, above, below) in [
        (J::total, 405.0, 398.0, "TOTAL", "-5V-+5V"), (J::freq, 615.0, 398.0, "FREQ", "-5V-+5V"), (J::ext, 778.0, 398.0, "EXT SIGNAL IN", "3VPP"),
        (J::hp_freq, 942.0, 398.0, "CUTOFF FREQ", "-5V-+5V"), (J::lp_freq, 1122.0, 398.0, "CUTOFF FREQ", "-5V-+5V"), (J::gain, 1307.0, 398.0, "INITIAL GAIN", "0V-+5V"),
        (J::mg_tri, 410.0, 583.0, "OUT", "~leans"), (J::mg_rect, 697.0, 583.0, "OUT", "~widths"), (J::eg1, 835.0, 583.0, "OUT", "~up"),
        (J::eg2_rev, 1385.0, 583.0, "REV OUT", "~dip"), (J::vco2_cv, 1507.0, 655.0, "VCO 2\nCV IN", ""), (J::vco_cv, 1645.0, 583.0, "VCO 1+2\nCV IN", ""),
        (J::kbd_cv, 1787.0, 583.0, "KBD\nCV OUT", ""), (J::clock, 552.0, 727.0, "CLOCK", "~gate"), (J::eg1_rev, 835.0, 727.0, "REV OUT", "~down"),
        (J::control, 980.0, 727.0, "CONTROL", ""), (J::eg1_trig, 1200.0, 727.0, "EG 1\nTRIG IN", "~gate"), (J::trig, 1645.0, 727.0, "TRIG IN", "~gate"),
        (J::kbd_trig, 1787.0, 727.0, "TRIG OUT", "~gate"), (J::sh_in, 407.0, 868.0, "IN", ""), (J::sh, 697.0, 868.0, "OUT", ""),
        (J::vca_in, 835.0, 868.0, "IN", ""), (J::vca, 1058.0, 868.0, "OUT", ""), (J::pink, 1200.0, 868.0, "PINK", ""), (J::white, 1490.0, 868.0, "WHITE", ""),
        (J::wheel, 1645.0, 868.0, "~wheel", "-5V-+5V"), (J::button, 1787.0, 868.0, "~button", "~gate"), (J::signal, 1777.0, 230.0, "SIGNAL OUT", ""),
    ] {
        let at = m(x, y);
        s = s.jack(at.0, at.1, jack as usize, above, below);
    }
    let one = m(1500.0, 545.0);
    let two = m(1378.0, 697.0);
    s.print(one.0, one.1, "VCO 1").print(two.0, two.1, "VCO 2")
}

/// Under it, as on the original: its jacks along the signal's way, and its knobs. The lamps are the third and fourth reading.
fn external() -> Section {
    const Y: f32 = 419.0;
    let mut s = Section::new("", WHITE, Vec::new()).at(850.0, 380.0, 480.0, 136.0)
        .print(948.0, 388.0, "EXTERNAL SIGNAL PROCESSOR")
        .block(987.0, Y - 9.0, 43.0, 18.0, "BAND PASS\nFILTER").block(1074.0, Y - 9.0, 43.0, 18.0, "F-V\nCONVERTER")
        .block(1174.0, Y - 9.0, 43.0, 18.0, "ENVELOPE\nFOLLOWER")
        .path(&[(910.0, Y - 10.0), (930.0, Y), (910.0, Y + 10.0), (910.0, Y - 10.0)], false)
        .light(1210.0, 401.0).print(1190.0, 401.0, "PEAK");
    for (arrow, points) in [
        (false, &[(893.0, Y), (910.0, Y)][..]), (false, &[(930.0, Y), (953.0, Y)]), (true, &[(979.0, Y), (987.0, Y)]), (false, &[(1030.0, Y), (1039.0, Y)]),
        (true, &[(1065.0, Y), (1074.0, Y)]), (false, &[(1117.0, Y), (1125.0, Y)]), (false, &[(1217.0, Y), (1238.0, Y)]), (true, &[(1264.0, Y), (1279.0, Y)]),
        // the follower hears the amplifier, not the band-pass
        (true, &[(941.0, Y), (941.0, Y + 18.0), (1163.0, Y + 18.0), (1163.0, Y), (1174.0, Y)]),
    ] {
        s = s.path(points, arrow);
    }
    for (jack, x, above, below) in [
        (J::esp_in, 880.0, "SIGNAL IN", ""), (J::esp_amp, 966.0, "OUT", ""), (J::esp_filter, 1052.0, "OUT", ""), (J::esp_cv, 1138.0, "CV OUT", ""),
        (J::esp_env, 1251.0, "ENV OUT", ""), (J::esp_trig, 1292.0, "TRIG OUT", "~gate"),
    ] {
        s = s.jack(x, Y, jack as usize, above, below);
    }
    for (i, (ix, label)) in [
        (Ix::esp_level, "SIGNAL LEVEL"), (Ix::esp_low, "LOW CUT FREQ"), (Ix::esp_high, "HIGH CUT FREQ"), (Ix::esp_adjust, "CV ADJUST"), (Ix::esp_threshold, "THRESHOLD LEVEL"),
    ].into_iter().enumerate() {
        s = s.place(891.0 + 66.0 * i as f32, 475.0, Control { index: ix as usize, label, kind: Kind::Dial(TEN) });
    }
    s
}

impl<const INSERT: bool> Instrument for Unit<INSERT> {
    const NAME: &'static str = if INSERT { "Mono-78 Insert" } else { "Mono-78" };
    const CLAP_ID: &'static str = if INSERT { "dev.dpvy.mono78.insert" } else { "dev.dpvy.mono78" };
    const DESCRIPTION: &'static str = "Mono synth based on the Korg MS-20";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::level1 as usize, Ix::level2 as usize, Ix::fm_mg as usize, Ix::fm_eg as usize,
        Ix::attack as usize, Ix::decay as usize, Ix::sustain as usize, Ix::release as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::hp_cutoff as usize, Ix::hp_peak as usize, Ix::lp_cutoff as usize, Ix::lp_peak as usize,
        Ix::lp_eg as usize, Ix::lp_mg as usize, Ix::mg_freq as usize, Ix::pitch2 as usize,
    ];
    const JACKS: &'static [Jack] = JACKS;
    const INPUTS: Inputs = if INSERT { Inputs::Main } else { Inputs::None };
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{BigDial, Dial, Rotary};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        // edges of the columns, and heights of the knobs
        const X: [f32; 9] = [24.0, 141.0, 257.0, 358.0, 459.0, 561.0, 660.0, 756.0, 850.0];
        let mid = |i: usize| (X[i] + X[i + 1]) / 2.0;
        let s = |title, i: usize, y: f32| Section::new(title, WHITE, Vec::new()).at(X[i], y, X[i + 1] - X[i], 40.0);
        const TOP: f32 = 34.0;
        const END: f32 = 516.0;
        const A: f32 = 112.0;
        const B: f32 = 204.0;
        const D: f32 = 358.0;
        const E: f32 = 454.0;
        const TIMES: [f32; 5] = [100.0, 190.0, 280.0, 370.0, 460.0];
        Panel {
            name: Self::NAME,
            tagline: "PATCHABLE SYNTHESIZER",
            size: (1360, 756),
            style: PATCHBAY,
            rows: vec![vec![
                s("VOLTAGE CONTROLLED\nOSCILLATOR 1", 0, TOP)
                    .place(mid(0), A, c(Ix::wave1, "WAVE FORM", Rotary(&["~tri", "~saw", "~narrow", "~noise"])))
                    .place(mid(0), B, c(Ix::width, "PW", Dial(WIDTHS)))
                    .place(mid(0), 304.0, c(Ix::scale1, "SCALE", Rotary(&["32'", "16'", "8'", "4'"])))
                    .rule(X[1], TOP, X[1], 358.0).rule(X[0] + 4.0, 366.0, X[2], 366.0).rule(X[1], 374.0, X[1], END),
                s("PORTAMENTO", 0, 370.0).place(mid(0), E, c(Ix::portamento, "", Dial(TEN))),
                s("VOLTAGE CONTROLLED\nOSCILLATOR 2", 1, TOP)
                    .place(mid(1), A, c(Ix::wave2, "WAVE FORM", Rotary(&["~saw", "~square", "~narrow", "RING"])))
                    .place(mid(1), B, c(Ix::pitch2, "PITCH", Dial(FIVES)))
                    .place(mid(1), 304.0, c(Ix::scale2, "SCALE", Rotary(&["16'", "8'", "4'", "2'"])))
                    .rule(X[2], TOP, X[2], 254.0).rule(X[2], 262.0, X[2], END),
                s("MASTER TUNE", 1, 370.0).place(mid(1), E, c(Ix::tune, "", Dial(FIVES))),
                s("VCO MIXER", 2, TOP)
                    .place(mid(2), A, c(Ix::level1, "VCO 1 LEVEL", Dial(TEN)))
                    .place(mid(2), B, c(Ix::level2, "VCO 2 LEVEL", Dial(TEN)))
                    .rule(X[2], 262.0, X[5], 262.0),
                s("FREQUENCY\nMODULATION", 2, 268.0)
                    .place(mid(2), D, c(Ix::fm_mg, "MG / T.EXT", Dial(TEN)))
                    .place(mid(2), E, c(Ix::fm_eg, "EG 1 / EXT", Dial(TEN))),
                s("VOLTAGE CONTROLLED\nHIGHPASS FILTER", 3, TOP)
                    .place(mid(3), A, c(Ix::hp_cutoff, "CUTOFF FREQUENCY", BigDial(TEN)))
                    .place(mid(3), B, c(Ix::hp_peak, "PEAK", Dial(TEN)))
                    .rule(X[3], TOP, X[3], 256.0),
                s("CUTOFF FREQUENCY\nMODULATION", 3, 268.0)
                    .place(mid(3), D, c(Ix::hp_mg, "MG / T.EXT", Dial(TEN)))
                    .place(mid(3), E, c(Ix::hp_eg, "EG 2 / EXT", Dial(TEN)))
                    .rule(X[3], 268.0, X[3], END),
                s("VOLTAGE CONTROLLED\nLOWPASS FILTER", 4, TOP)
                    .place(mid(4), A, c(Ix::lp_cutoff, "CUTOFF FREQUENCY", BigDial(TEN)))
                    .place(mid(4), B, c(Ix::lp_peak, "PEAK", Dial(TEN)))
                    .rule(X[4], TOP, X[4], 256.0),
                s("CUTOFF FREQUENCY\nMODULATION", 4, 268.0)
                    .place(mid(4), D, c(Ix::lp_mg, "MG / T.EXT", Dial(TEN)))
                    .place(mid(4), E, c(Ix::lp_eg, "EG 2 / EXT", Dial(TEN)))
                    .rule(X[4], 268.0, X[4], END),
                s("VOLTAGE CONTROLLED AMPLIFIER", 5, TOP)
                    .path(&[(640.0, 84.0), (640.0, 120.0), (676.0, 102.0), (640.0, 84.0)], false)
                    .path(&[(612.0, 102.0), (640.0, 102.0)], false).path(&[(676.0, 102.0), (704.0, 102.0)], false).path(&[(658.0, 138.0), (658.0, 112.0)], true)
                    .print(658.0, 146.0, "EG 2 & EXT")
                    .rule(X[5], TOP, X[5], END).rule(X[5], 170.0, X[7], 170.0),
                s("MODULATION\nGENERATOR", 5, 176.0)
                    .light(X[5] + 12.0, 212.0)
                    .place(mid(5), D, c(Ix::mg_wave, "WAVE FORM", Dial(LEANS)))
                    .place(mid(5), E, c(Ix::mg_freq, "FREQUENCY", Dial(TEN)))
                    .rule(X[6], 176.0, X[6], END),
                s("ENVELOPE\nGENERATOR 1", 6, 176.0)
                    .light(X[6] + 12.0, 212.0)
                    .place(mid(6), 262.0, c(Ix::eg1_delay, "DELAY TIME", Dial(TEN)))
                    .place(mid(6), D, c(Ix::eg1_attack, "ATTACK TIME", Dial(TEN)))
                    .place(mid(6), E, c(Ix::eg1_release, "RELEASE TIME", Dial(TEN)))
                    .rule(X[7], TOP, X[7], END),
                s("ENVELOPE\nGENERATOR 2", 7, TOP)
                    .place(mid(7), TIMES[0], c(Ix::hold, "HOLD TIME", Dial(TEN)))
                    .place(mid(7), TIMES[1], c(Ix::attack, "ATTACK TIME", Dial(TEN)))
                    .place(mid(7), TIMES[2], c(Ix::decay, "DECAY TIME", Dial(TEN)))
                    .place(mid(7), TIMES[3], c(Ix::sustain, "SUSTAIN LEVEL", Dial(TEN)))
                    .place(mid(7), TIMES[4], c(Ix::release, "RELEASE TIME", Dial(TEN)))
                    .rule(X[8], TOP, X[8], END),
                patch_panel()
                    .rule(X[8] + 6.0, 376.0, 1330.0, 376.0)
                    .place(1226.0, 108.0, c(Ix::volume, "VOLUME", BigDial(TEN)))
                    .place(150.0, 694.0, c(Ix::button, "", Kind::Pad(WHITE))),
                external(),
                Section::new("", WHITE, Vec::new()).at(1300.0, 400.0, 20.0, 40.0).light(1313.0, 419.0),
                // what the original has not
                Section::new("", WHITE, Vec::new()).at(24.0, 524.0, 600.0, 38.0)
                    .rule(28.0, 524.0, 1330.0, 524.0)
                    .print(66.0, 543.0, "FILTER TYPE").place(160.0, 543.0, c(Ix::filter_type, "", Kind::Rocker(VERSIONS)))
                    .print(290.0, 543.0, "PITCH FOLLOW").place(392.0, 543.0, c(Ix::esp_follow, "", Kind::Rocker(FOLLOWS))),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        let mut filter = |cutoff, peak, mg, eg| FilterKnobs { cutoff: v(cutoff), peak: v(peak), modulation: [v(mg), v(eg)] };
        let high = filter(Ix::hp_cutoff, Ix::hp_peak, Ix::hp_mg, Ix::hp_eg);
        let low = filter(Ix::lp_cutoff, Ix::lp_peak, Ix::lp_mg, Ix::lp_eg);
        Patch {
            wave1: [Wave1::Triangle, Wave1::Saw, Wave1::Pulse, Wave1::Noise][(v(Ix::wave1) as usize).min(3)],
            width: v(Ix::width),
            octave: [v(Ix::scale1) - 2.0, v(Ix::scale2) - 1.0],
            wave2: [Wave2::Saw, Wave2::Square, Wave2::Narrow, Wave2::Ring][(v(Ix::wave2) as usize).min(3)],
            pitch2: v(Ix::pitch2),
            portamento: v(Ix::portamento),
            tune: v(Ix::tune),
            level: [v(Ix::level1), v(Ix::level2)],
            fm: [v(Ix::fm_mg), v(Ix::fm_eg)],
            high,
            low,
            lean: v(Ix::mg_wave),
            mg_hz: v(Ix::mg_freq),
            eg1: [v(Ix::eg1_delay), v(Ix::eg1_attack), v(Ix::eg1_release)],
            hold_s: v(Ix::hold),
            eg2: Adsr { attack_s: v(Ix::attack), decay_s: v(Ix::decay), sustain: v(Ix::sustain), release_s: v(Ix::release) },
            volume: v(Ix::volume),
            late: v(Ix::filter_type) > 0.5,
            button: v(Ix::button) > 0.5,
            external: Knobs {
                level: v(Ix::esp_level),
                low_cut: v(Ix::esp_low),
                high_cut: v(Ix::esp_high),
                trim: v(Ix::esp_adjust),
                threshold: v(Ix::esp_threshold),
                follow: if v(Ix::esp_follow) > 0.5 { Follow::Hold } else { Follow::Count },
            },
        }
    }
}

synth_plugin::export!(Mono78, Mono78Insert);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Mono78>::check_panel_and_presets();
        synth_plugin::Synth::<Mono78Insert>::check_panel_and_presets();
    }
}
