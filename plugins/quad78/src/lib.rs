//! Quad-78, a four-voice synth plug-in with an arpeggiator and an ensemble, based on the Roland Jupiter-4: parameters and the
//! panel's layout.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{arp::Climb, env::Adsr, lfo::LfoShape, notes::Assign};
use synth_panel::{CONSOLE, CONSOLE_BOTTOM, CONSOLE_TOP, Color32, Control, Kind, Panel, SIGNAL, Section};
use synth_plugin::{Instrument, controls::*};
use voice::{Lever, Mode, Patch, Poly, Wave, attack_s, cutoff_hz, delay_s, fall_s, glide_s, hpf_hz, lfo_hz, trigger_hz};

synth_plugin::params!(
    ext_step, volume,
    trig_rate, arp_clock, vcf_trig, vcf_sh,
    lfo_delay, lfo_bend, lfo_wide, lfo_shape, lfo_rate,
    range, sub, vco_lfo, pw_mode, pw, wave, noise,
    hpf, cutoff, resonance, follow, vcf_lfo, env_amt, polarity,
    vcf_a, vcf_d, vcf_s, vcf_r, vca_a, vca_d, vca_s, vca_r, level,
    bend_sens, lfo_mod, bend_vco, bend_vcf, bend_vca, porta, porta_on, transpose,
    tune, ensemble, mode, hold,
);

#[derive(Params)]
struct SynthParams {
    #[id = "ext_step"] ext_step: IntParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "trig_rate"] trig_rate: FloatParam,
    #[id = "arp_clock"] arp_clock: IntParam,
    #[id = "vcf_trig"] vcf_trig: IntParam,
    #[id = "vcf_sh"] vcf_sh: FloatParam,
    #[id = "lfo_delay"] lfo_delay: FloatParam,
    #[id = "lfo_bend"] lfo_bend: FloatParam,
    #[id = "lfo_wide"] lfo_wide: IntParam,
    #[id = "lfo_shape"] lfo_shape: IntParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "range"] range: IntParam,
    #[id = "sub"] sub: IntParam,
    #[id = "vco_lfo"] vco_lfo: FloatParam,
    #[id = "pw_mode"] pw_mode: IntParam,
    #[id = "pw"] pw: IntParam,
    #[id = "wave"] wave: IntParam,
    #[id = "noise"] noise: IntParam,
    #[id = "hpf"] hpf: FloatParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "follow"] follow: IntParam,
    #[id = "vcf_lfo"] vcf_lfo: FloatParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "polarity"] polarity: IntParam,
    #[id = "vcf_a"] vcf_a: FloatParam,
    #[id = "vcf_d"] vcf_d: FloatParam,
    #[id = "vcf_s"] vcf_s: FloatParam,
    #[id = "vcf_r"] vcf_r: FloatParam,
    #[id = "vca_a"] vca_a: FloatParam,
    #[id = "vca_d"] vca_d: FloatParam,
    #[id = "vca_s"] vca_s: FloatParam,
    #[id = "vca_r"] vca_r: FloatParam,
    #[id = "level"] level: FloatParam,
    #[id = "bend_sens"] bend_sens: FloatParam,
    #[id = "lfo_mod"] lfo_mod: FloatParam,
    #[id = "bend_vco"] bend_vco: IntParam,
    #[id = "bend_vcf"] bend_vcf: IntParam,
    #[id = "bend_vca"] bend_vca: IntParam,
    #[id = "porta"] porta: FloatParam,
    #[id = "porta_on"] porta_on: IntParam,
    #[id = "transpose"] transpose: IntParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "ensemble"] ensemble: IntParam,
    #[id = "mode"] mode: IntParam,
    #[id = "hold"] hold: IntParam,
}

// switches count from the position at the top, or the left
const STEPS: &[&str] = &["1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
const CLOCKS: &[&str] = &["Ext", "Int"];
const WIDTHS: &[&str] = &["Norm", "Wide"];
const SHAPES: &[&str] = &["Sine", "Square", "Saw", "Rev Saw"];
const RANGES: &[&str] = &["16'", "8'", "4'"];
const PW_MODES: &[&str] = &["Manual", "Mod"];
const PULSES: &[&str] = &["10 %", "20 %", "40 %", "50 %"];
const WAVES: &[&str] = &["Off", "Saw", "Square", "Pulse"];
const FOLLOWS: &[&str] = &["100 %", "70 %", "40 %", "10 %"];
const POLARITIES: &[&str] = &["Normal", "Inverted"];
const LEVERS: &[&str] = &["LFO", "Off", "Bend"];
const TRANSPOSES: &[&str] = &["Normal", "1 Oct Down"];
const MODES: &[&str] = &["Arp Up", "Arp Down", "Arp Up & Down", "Arp Random", "Unison 1", "Unison 2", "Poly 1", "Poly 2"];

/// A slider that is kept as its travel, 0..1, but shown as the hertz or seconds it stands for.
fn law(name: &str, default: f32, to: fn(f32) -> f32, unit: &'static str) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(move |v| match (to(v), unit) {
            (x, "s") if x < 0.9995 => format!("{:.*} ms", (x < 0.00995) as usize, x * 1e3),
            (x, "Hz") if x >= 999.5 => format!("{:.2} kHz", x / 1e3),
            (x, u) if x < 9.995 => format!("{x:.2} {u}"),
            (x, u) => format!("{x:.0} {u}"),
        }))
        .with_string_to_value(Arc::new(move |s| {
            let s = s.trim().to_lowercase();
            let x = s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse::<f32>().ok()?;
            let x = if s.ends_with("ms") { x / 1e3 } else if s.ends_with("khz") { x * 1e3 } else { x };
            // every law rises, so halving the travel finds it
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if to(mid) < x { lo = mid } else { hi = mid }
            }
            Some(0.5 * (lo + hi))
        }))
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            ext_step: choice("Ext Clock", 3, STEPS),
            volume: amount("Volume", 0.65),
            trig_rate: law("Trigger Rate", 0.6, trigger_hz, "Hz"),
            arp_clock: choice("Arpeggio Clock", 1, CLOCKS),
            vcf_trig: choice("VCF Trigger Clock", 1, CLOCKS),
            vcf_sh: amount("VCF S&H Mod", 0.0),
            lfo_delay: law("LFO Delay Time", 0.0, delay_s, "s"),
            lfo_bend: FloatParam::new("LFO Rate Bend", 0.0, FloatRange::Linear { min: -1.0, max: 1.0 }).with_value_to_string(formatters::v2s_f32_rounded(2)),
            lfo_wide: choice("LFO Rate Bend Range", 0, WIDTHS),
            lfo_shape: choice("LFO Wave", 0, SHAPES),
            lfo_rate: law("LFO Rate", 0.61, lfo_hz, "Hz"),
            range: choice("VCO Range", 1, RANGES),
            sub: button("Sub Oscillator", false),
            vco_lfo: amount("VCO LFO", 0.0),
            pw_mode: choice("Pulse Width Mode", 0, PW_MODES),
            pw: choice("Pulse Width", 2, PULSES),
            wave: choice("VCO Wave", 1, WAVES),
            noise: choice("Noise", 0, &["Off", "On"]),
            hpf: law("HPF Cutoff", 0.0, hpf_hz, "Hz"),
            cutoff: law("LPF Cutoff", 0.6, cutoff_hz, "Hz"),
            resonance: amount("LPF Res", 0.0),
            follow: choice("Kybd Follow", 2, FOLLOWS),
            vcf_lfo: amount("VCF LFO", 0.0),
            env_amt: amount("VCF Envelope Mod", 0.2),
            polarity: choice("VCF Env Polarity", 0, POLARITIES),
            vcf_a: law("VCF Attack", 0.1, attack_s, "s"),
            vcf_d: law("VCF Decay", 0.6, fall_s, "s"),
            vcf_s: amount("VCF Sustain", 0.5),
            vcf_r: law("VCF Release", 0.5, fall_s, "s"),
            vca_a: law("VCA Attack", 0.1, attack_s, "s"),
            vca_d: law("VCA Decay", 0.6, fall_s, "s"),
            vca_s: amount("VCA Sustain", 0.8),
            vca_r: law("VCA Release", 0.5, fall_s, "s"),
            level: amount("VCA Level", 0.5),
            bend_sens: amount("Bend Sensitivity", 2.0 / 12.0),
            lfo_mod: amount("LFO Modulation", 0.5),
            bend_vco: choice("Bender VCO", 2, LEVERS),
            bend_vcf: choice("Bender VCF", 1, LEVERS),
            bend_vca: choice("Bender VCA", 1, LEVERS),
            porta: FloatParam::new("Portamento", 0.3, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 1e3)))
                .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok().map(|v| (v / 1e3).max(0.0).sqrt()))),
            porta_on: button("Portamento Switch", false),
            transpose: choice("Transpose", 0, TRANSPOSES),
            tune: cents("Tuning", 50.0),
            ensemble: button("Ensemble", false),
            mode: choice("Mode", 6, MODES),
            hold: button("Hold", false),
        }
    }
}

struct Quad78;

impl Instrument for Quad78 {
    const NAME: &'static str = "Quad-78";
    const CLAP_ID: &'static str = "dev.dpvy.quad78";
    const DESCRIPTION: &'static str = "Four-voice synth with an arpeggiator and an ensemble, based on the Roland Jupiter-4";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::vcf_a as usize, Ix::vcf_d as usize, Ix::vcf_s as usize, Ix::vcf_r as usize,
        Ix::vca_a as usize, Ix::vca_d as usize, Ix::vca_s as usize, Ix::vca_r as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::vcf_lfo as usize,
        Ix::trig_rate as usize, Ix::lfo_rate as usize, Ix::vco_lfo as usize, Ix::hpf as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        use Kind::{Cap, Choice, Fader, Knob, Rotary, Slide, Slider, Switch, Tuning};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let ink = Color32::from_rgb(0xe9, 0xe7, 0xd8);
        let (blue, grey) = (Color32::from_rgb(0x3c, 0x86, 0xd2), Color32::from_rgb(0xa8, 0xa6, 0x9e));
        const SPEED: Kind = Slider(SIGNAL, &[(1.0, "FAST"), (0.0, "SLOW")]);
        // the plate's sections, in the original's order and proportions
        let on_plate = |x: f32, to: f32, title, colour| Section::new(title, colour, vec![]).at(x, CONSOLE_TOP, to - x, CONSOLE_BOTTOM - CONSOLE_TOP);
        let own = |x: f32, y: f32, to: f32, foot: f32| Section::new("", ink, vec![]).at(x, y, to - x, foot - y);
        const Y: f32 = 206.0; // the middle of the sliders
        const F: f32 = 252.0; // the signal lines leave them here
        Panel {
            name: "Quad-78",
            tagline: "Four-voice synthesizer",
            size: (1360, 620),
            style: CONSOLE,
            rows: vec![vec![
                on_plate(64.0, 124.0, "", ink).place(86.0, 214.0, c(Ix::ext_step, "", Switch(STEPS)))
                    .print(94.0, 164.0, "Ext clock").rule(58.0, 98.0, 58.0, 290.0),
                on_plate(128.0, 192.0, "", ink).place(160.0, 212.0, c(Ix::volume, "", Knob)).print(160.0, 164.0, "Volume"),
                on_plate(206.0, 341.0, "TRIGGER", ink)
                    .place(238.0, Y, c(Ix::trig_rate, "Rate", SPEED))
                    .place(264.0, Y, c(Ix::arp_clock, "Arpeggio", Switch(CLOCKS)))
                    .place(290.0, Y, c(Ix::vcf_trig, "VCF", Switch(CLOCKS)))
                    .place(316.0, Y, c(Ix::vcf_sh, "VCF mod", Fader))
                    .rule(238.0, F, 238.0, 266.0).rule(238.0, 266.0, 287.0, 266.0).rule(264.0, 266.0, 264.0, 234.0).rule(287.0, 266.0, 287.0, 234.0)
                    .rule(293.0, 234.0, 293.0, 266.0).rule(293.0, 266.0, 316.0, 266.0).rule(316.0, 266.0, 316.0, F)
                    .rule(199.0, 86.0, 199.0, 290.0)
                    .print(325.0, 91.0, "Modifier").rule(273.0, 97.0, 273.0, 91.0).rule(273.0, 91.0, 300.0, 91.0).rule(350.0, 91.0, 394.0, 91.0).rule(394.0, 91.0, 394.0, 97.0),
                on_plate(347.0, 442.0, "DELAY/BEND", ink)
                    .place(372.0, Y, c(Ix::lfo_delay, "Delay\ntime", Slider(SIGNAL, &[(1.0, "10"), (0.0, "0")])))
                    .place(396.0, Y, c(Ix::lfo_bend, "", Slider(SIGNAL, &[(1.0, "+"), (0.5, "0"), (0.0, "-")])))
                    .place(425.0, Y, c(Ix::lfo_wide, "", Switch(WIDTHS)))
                    .print(410.0, 133.0, "LFO bend").rule(396.0, 139.0, 396.0, 146.0).rule(396.0, 139.0, 425.0, 139.0).rule(425.0, 139.0, 425.0, 146.0)
                    .rule(372.0, F, 372.0, 266.0).rule(396.0, F, 396.0, 266.0).rule(425.0, 234.0, 425.0, 266.0).rule(372.0, 266.0, 425.0, 266.0)
                    .rule(410.0, 266.0, 410.0, 279.0).rule(410.0, 279.0, 505.0, 279.0).rule(505.0, 279.0, 505.0, F)
                    .rule(449.0, 86.0, 449.0, 290.0),
                on_plate(456.0, 537.0, "LFO", SIGNAL)
                    .place(468.0, Y, c(Ix::lfo_shape, "Wave\nform", Switch(&["~sine", "~square", "~saw", "~fall"])))
                    .place(505.0, Y, c(Ix::lfo_rate, "Rate", SPEED))
                    .light(522.0, 127.0),
                on_plate(543.0, 757.0, "VCO", SIGNAL)
                    .place(577.0, 210.0, c(Ix::range, "Range", Rotary(RANGES)))
                    .place(577.0, 255.0, c(Ix::sub, "Sub", Slide(&[("ON", 1), ("OFF", 0)])))
                    .place(625.0, Y, c(Ix::vco_lfo, "Mod", Fader))
                    .place(654.0, Y, c(Ix::pw_mode, "", Switch(PW_MODES)))
                    .place(678.0, Y, c(Ix::pw, "", Switch(&["~pulse", "3", "2", "~square"])))
                    .place(725.0, 210.0, c(Ix::wave, "Wave form", Rotary(&["OFF", "~saw", "~square", "~pulse"])))
                    .print(666.0, 133.0, "PW").rule(654.0, 139.0, 654.0, 180.0).rule(654.0, 139.0, 678.0, 139.0).rule(678.0, 139.0, 678.0, 180.0)
                    .rule(625.0, F, 625.0, 266.0).rule(625.0, 266.0, 654.0, 266.0).rule(654.0, 266.0, 654.0, 236.0).rule(639.0, 266.0, 639.0, 274.0)
                    .block(627.0, 273.0, 24.0, 10.0, "LFO")
                    .rule(678.0, 232.0, 678.0, 266.0).rule(678.0, 266.0, 748.0, 266.0).rule(748.0, 266.0, 748.0, 214.0),
                on_plate(763.0, 807.0, "NOISE", SIGNAL).place(785.0, Y, c(Ix::noise, "", Switch(&["Off", "On"]))),
                on_plate(813.0, 1147.0, "VCF", SIGNAL)
                    .place(842.0, Y, c(Ix::hpf, "HPF\ncutoff\nfreq", Slider(SIGNAL, &[(1.0, "HIGH"), (0.0, "LOW")])))
                    .place(874.0, Y, c(Ix::cutoff, "Cutoff\nfreq", Fader))
                    .place(896.0, Y, c(Ix::resonance, "Res", Fader))
                    .place(930.0, Y, c(Ix::follow, "Kybd\nfollow", Switch(&["3", "2", "1", "0"])))
                    .place(970.0, Y, c(Ix::vcf_lfo, "Mod", Fader))
                    .place(992.0, Y, c(Ix::env_amt, "Envelope\nmod", Fader))
                    .place(1027.0, Y, c(Ix::polarity, "Polarity", Switch(&["~env", "~dip"])))
                    .place(1058.0, Y, c(Ix::vcf_a, "A", Fader)).place(1080.0, Y, c(Ix::vcf_d, "D", Fader))
                    .place(1102.0, Y, c(Ix::vcf_s, "S", Fader)).place(1124.0, Y, c(Ix::vcf_r, "R", Fader))
                    .print(885.0, 127.0, "LPF").rule(874.0, 131.0, 874.0, 127.0).rule(874.0, 127.0, 878.0, 127.0).rule(892.0, 127.0, 896.0, 127.0).rule(896.0, 127.0, 896.0, 136.0)
                    .print(1091.0, 129.0, "Envelope").rule(1058.0, 135.0, 1058.0, 129.0).rule(1058.0, 129.0, 1072.0, 129.0).rule(1110.0, 129.0, 1124.0, 129.0).rule(1124.0, 129.0, 1124.0, 135.0)
                    .rule(874.0, F, 874.0, 279.0).rule(874.0, 279.0, 1010.0, 279.0).rule(930.0, 232.0, 930.0, 279.0).rule(1010.0, 279.0, 1010.0, 266.0)
                    .rule(970.0, F, 970.0, 262.0).rule(970.0, 262.0, 981.0, 262.0).block(969.0, 260.0, 24.0, 10.0, "LFO")
                    .rule(992.0, F, 992.0, 258.0).rule(992.0, 258.0, 1010.0, 258.0).rule(1010.0, 258.0, 1010.0, 266.0).rule(1010.0, 266.0, 1027.0, 266.0).rule(1027.0, 266.0, 1027.0, 240.0)
                    .rule(1027.0, 266.0, 1124.0, 266.0).rule(1058.0, F, 1058.0, 266.0).rule(1080.0, F, 1080.0, 266.0).rule(1102.0, F, 1102.0, 266.0).rule(1124.0, F, 1124.0, 266.0)
                    .print(850.0, 91.0, "Programmable").rule(496.0, 97.0, 496.0, 91.0).rule(496.0, 91.0, 815.0, 91.0).rule(885.0, 91.0, 1230.0, 91.0).rule(1230.0, 91.0, 1230.0, 97.0),
                on_plate(1153.0, 1296.0, "VCA", SIGNAL)
                    .place(1177.0, Y, c(Ix::vca_a, "A", Fader)).place(1199.0, Y, c(Ix::vca_d, "D", Fader))
                    .place(1221.0, Y, c(Ix::vca_s, "S", Fader)).place(1243.0, Y, c(Ix::vca_r, "R", Fader))
                    .place(1269.0, Y, c(Ix::level, "Level", Slider(SIGNAL, &[(1.0, "MAX"), (0.0, "MIN")])))
                    .print(1210.0, 129.0, "Envelope").rule(1177.0, 135.0, 1177.0, 129.0).rule(1177.0, 129.0, 1191.0, 129.0).rule(1229.0, 129.0, 1243.0, 129.0).rule(1243.0, 129.0, 1243.0, 135.0)
                    .rule(1177.0, F, 1177.0, 266.0).rule(1199.0, F, 1199.0, 266.0).rule(1221.0, F, 1221.0, 266.0).rule(1243.0, F, 1243.0, 266.0)
                    .rule(1177.0, 266.0, 1269.0, 266.0).rule(1269.0, 266.0, 1269.0, F)
                    .rule(1302.0, 86.0, 1302.0, 290.0),
                // the playing controls, left of the keys
                own(56.0, 322.0, 178.0, 460.0)
                    .place(86.0, 354.0, c(Ix::bend_sens, "Bend\nsensitivity", Knob)).place(146.0, 354.0, c(Ix::lfo_mod, "LFO\nmodulation", Knob))
                    .place(88.0, 412.0, c(Ix::bend_vco, "VCO", Switch(LEVERS))).place(117.0, 412.0, c(Ix::bend_vcf, "VCF", Switch(LEVERS)))
                    .place(146.0, 412.0, c(Ix::bend_vca, "VCA", Switch(LEVERS)))
                    .rule(88.0, 437.0, 88.0, 445.0).rule(88.0, 445.0, 146.0, 445.0).rule(146.0, 445.0, 146.0, 437.0).rule(117.0, 437.0, 117.0, 463.0),
                own(182.0, 322.0, 258.0, 460.0)
                    .place(220.0, 354.0, c(Ix::porta, "Portamento", Knob)).place(200.0, 414.0, c(Ix::porta_on, "", Switch(&["Off", "On"]))),
                own(215.0, 389.0, 255.0, 457.0).place(235.0, 414.0, c(Ix::transpose, "", Switch(&["Normal", "1 oct\ndown"]))).print(235.0, 451.0, "Transpose"),
                // the rail
                Section::new("", ink, vec![]).at(0.0, 0.0, 0.0, 0.0)
                    .place(92.0, 584.0, c(Ix::tune, "Tuning", Tuning))
                    .place(166.0, 583.0, c(Ix::ensemble, "Ensemble", Cap(blue)))
                    .place(314.0, 583.0, c(Ix::mode, "", Choice(&[("Up", 0), ("Down", 1), ("Up &\ndown", 2), ("Ran-\ndom", 3), ("1", 4), ("2", 5), ("1", 6), ("2", 7)])))
                    .place(446.0, 583.0, c(Ix::hold, "Hold", Cap(grey)))
                    .print(266.0, 542.0, "Arpeggio").rule(230.0, 542.0, 246.0, 542.0).rule(286.0, 542.0, 302.0, 542.0).rule(230.0, 542.0, 230.0, 547.0).rule(302.0, 542.0, 302.0, 547.0)
                    .print(338.0, 548.0, "Unison").rule(326.0, 552.0, 350.0, 552.0).print(386.0, 548.0, "Poly").rule(374.0, 552.0, 398.0, 552.0),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! at { ($i:ident) => { v(Ix::$i) as usize }; }
        let lever = |x: usize| [Lever::Lfo, Lever::Off, Lever::Bend][x.min(2)];
        let env = |a, d, s, r| Adsr { attack_s: attack_s(a), decay_s: fall_s(d), sustain: s, release_s: fall_s(r) };
        Patch {
            ext_step: BEATS[at!(ext_step).min(5)],
            volume: v(Ix::volume),
            trig_rate: v(Ix::trig_rate),
            arp_ext: at!(arp_clock) == 0,
            sh_ext: at!(vcf_trig) == 0,
            sh_depth: v(Ix::vcf_sh),
            lfo_delay: v(Ix::lfo_delay),
            lfo_bend: v(Ix::lfo_bend),
            lfo_wide: at!(lfo_wide) == 1,
            lfo_shape: [LfoShape::Sine, LfoShape::Square, LfoShape::Saw, LfoShape::Fall][at!(lfo_shape) & 3],
            lfo_rate: v(Ix::lfo_rate),
            range: v(Ix::range) - 1.0,
            sub: at!(sub) == 1,
            vco_lfo: v(Ix::vco_lfo),
            pw_mod: at!(pw_mode) == 1,
            pw: 4 - at!(pw).min(3),
            wave: [Wave::Off, Wave::Saw, Wave::Square, Wave::Pulse][at!(wave) & 3],
            noise: at!(noise) == 1,
            hpf: v(Ix::hpf),
            cutoff: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            follow: [1.0, 0.7, 0.4, 0.1][at!(follow) & 3],
            vcf_lfo: v(Ix::vcf_lfo),
            env_amt: v(Ix::env_amt),
            invert: at!(polarity) == 1,
            vcf: env(v(Ix::vcf_a), v(Ix::vcf_d), v(Ix::vcf_s), v(Ix::vcf_r)),
            vca: env(v(Ix::vca_a), v(Ix::vca_d), v(Ix::vca_s), v(Ix::vca_r)),
            level: v(Ix::level),
            bend_sens: v(Ix::bend_sens),
            lfo_mod: v(Ix::lfo_mod),
            bend_vco: lever(at!(bend_vco)),
            bend_vcf: lever(at!(bend_vcf)),
            bend_vca: lever(at!(bend_vca)),
            porta: v(Ix::porta),
            porta_on: at!(porta_on) == 1,
            down: at!(transpose) == 1,
            tune_cents: v(Ix::tune),
            ensemble: at!(ensemble) == 1,
            mode: [
                Mode::Arp(Climb::Up), Mode::Arp(Climb::Down), Mode::Arp(Climb::UpDown), Mode::Arp(Climb::Random),
                Mode::Keys(Assign::Lowest), Mode::Keys(Assign::Spread), Mode::Keys(Assign::Rotate), Mode::Keys(Assign::First),
            ][at!(mode) & 7],
            hold: at!(hold) == 1,
        }
    }
}

synth_plugin::export!(Quad78);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<Quad78>::check_panel_and_presets();
    }

    #[test]
    fn sliders_read_back_what_they_show() {
        let p = SynthParams::default();
        for q in [&p.cutoff, &p.hpf, &p.lfo_rate, &p.trig_rate, &p.vca_a, &p.vcf_d, &p.lfo_delay, &p.porta] {
            for v in [0.2, 0.55, 0.9] {
                let text = q.normalized_value_to_string(v, true);
                let back = q.string_to_normalized_value(&text).unwrap();
                assert!((back - v).abs() < 0.02, "{}: {text} came back as {back}, not {v}", q.name());
            }
        }
    }
}
