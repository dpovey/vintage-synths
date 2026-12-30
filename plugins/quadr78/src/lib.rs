//! Quad-R78, a four-voice synth plug-in with an arpeggiator and an ensemble, based on the Roland Jupiter-4: parameters and the
//! panel's layout.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{arp::Climb, env::Adsr, lfo::LfoShape, notes::Assign, unit::Cents};
use synth_panel::{CONSOLE, CONSOLE_BOTTOM, CONSOLE_TOP, Color32, Control, Kind, Panel, SIGNAL, Section};
use synth_plugin::{Instrument, settings::*};
use voice::{Lever, Mode, Patch, Poly, Wave, attack_s, cutoff_hz, delay_s, fall_s, glide_s, hpf_hz, lfo_hz, trigger_hz};

impl Position for Wave {
    const ALL: &'static [Self] = &[Self::Off, Self::Saw, Self::Square, Self::Pulse];
}
impl Position for Lever {
    const ALL: &'static [Self] = &[Self::Lfo, Self::Off, Self::Bend];
}
impl Position for Mode {
    const ALL: &'static [Self] = &[
        Self::Arp(Climb::Up), Self::Arp(Climb::Down), Self::Arp(Climb::UpDown), Self::Arp(Climb::Random),
        Self::Keys(Assign::Lowest), Self::Keys(Assign::Spread), Self::Keys(Assign::Rotate), Self::Keys(Assign::First),
    ];
}

// switches count from the position at the top, or the left
const STEPS: &[&str] = &["1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 6] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
const CLOCKS: &[&str; 2] = &["Ext", "Int"];
const WIDTHS: &[&str; 2] = &["Norm", "Wide"];
const SHAPES: &[&str] = &["Sine", "Square", "Saw", "Rev Saw"];
const RANGES: &[&str] = &["16'", "8'", "4'"];
const PW_MODES: &[&str; 2] = &["Manual", "Mod"];
const PULSES: &[&str] = &["10 %", "20 %", "40 %", "50 %"];
const WAVES: &[&str] = &["Off", "Saw", "Square", "Pulse"];
const FOLLOWS: &[&str] = &["100 %", "70 %", "40 %", "10 %"];
const POLARITIES: &[&str; 2] = &["Normal", "Inverted"];
const LEVERS: &[&str] = &["LFO", "Off", "Bend"];
const TRANSPOSES: &[&str; 2] = &["Normal", "1 Oct Down"];
const MODES: &[&str] = &["Arp Up", "Arp Down", "Arp Up & Down", "Arp Random", "Unison 1", "Unison 2", "Poly 1", "Poly 2"];

synth_plugin::settings! {
    struct Controls {
        ext_step: usize = pick("Ext Clock", 3, STEPS),
        volume: f32 = amount("Volume", 0.65),
        trig_rate: f32 = law("Trigger Rate", 0.6, 1.0, trigger_hz, "Hz"),
        arp_clock: bool = either("Arpeggio Clock", true, CLOCKS),
        vcf_trig: bool = either("VCF Trigger Clock", true, CLOCKS),
        vcf_sh: f32 = amount("VCF S&H Mod", 0.0),
        lfo_delay: f32 = law("LFO Delay Time", 0.0, 1.0, delay_s, "s"),
        lfo_bend: f32 = FloatParam::new("LFO Rate Bend", 0.0, FloatRange::Linear { min: -1.0, max: 1.0 }).with_value_to_string(formatters::v2s_f32_rounded(2)).into(),
        lfo_wide: bool = either("LFO Rate Bend Range", false, WIDTHS),
        lfo_shape: usize = pick("LFO Wave", 0, SHAPES),
        lfo_rate: f32 = law("LFO Rate", 0.61, 1.0, lfo_hz, "Hz"),
        range: usize = pick("VCO Range", 1, RANGES),
        sub: bool = button("Sub Oscillator", false),
        vco_lfo: f32 = amount("VCO LFO", 0.0),
        pw_mode: bool = either("Pulse Width Mode", false, PW_MODES),
        pw: usize = pick("Pulse Width", 2, PULSES),
        wave: Wave = choice("VCO Wave", Wave::Saw, WAVES),
        noise: bool = button("Noise", false),
        hpf: f32 = law("HPF Cutoff", 0.0, 1.0, hpf_hz, "Hz"),
        cutoff: f32 = law("LPF Cutoff", 0.6, 1.0, cutoff_hz, "Hz"),
        resonance: f32 = amount("LPF Res", 0.0),
        follow: usize = pick("Kybd Follow", 2, FOLLOWS),
        vcf_lfo: f32 = amount("VCF LFO", 0.0),
        env_amt: f32 = amount("VCF Envelope Mod", 0.2),
        polarity: bool = either("VCF Env Polarity", false, POLARITIES),
        vcf_a: f32 = law("VCF Attack", 0.1, 1.0, attack_s, "s"),
        vcf_d: f32 = law("VCF Decay", 0.6, 1.0, fall_s, "s"),
        vcf_s: f32 = amount("VCF Sustain", 0.5),
        vcf_r: f32 = law("VCF Release", 0.5, 1.0, fall_s, "s"),
        vca_a: f32 = law("VCA Attack", 0.1, 1.0, attack_s, "s"),
        vca_d: f32 = law("VCA Decay", 0.6, 1.0, fall_s, "s"),
        vca_s: f32 = amount("VCA Sustain", 0.8),
        vca_r: f32 = law("VCA Release", 0.5, 1.0, fall_s, "s"),
        level: f32 = amount("VCA Level", 0.5),
        bend_sens: f32 = amount("Bend Sensitivity", 2.0 / 12.0),
        lfo_mod: f32 = amount("LFO Modulation", 0.5),
        bend_vco: Lever = choice("Bender VCO", Lever::Bend, LEVERS),
        bend_vcf: Lever = choice("Bender VCF", Lever::Off, LEVERS),
        bend_vca: Lever = choice("Bender VCA", Lever::Off, LEVERS),
        porta: f32 = FloatParam::new("Portamento", 0.3, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(|v| format!("{:.0} ms/oct", glide_s(v) * 1e3)))
            .with_string_to_value(Arc::new(|s| s.trim().trim_end_matches("/oct").trim_end_matches("ms").trim().parse::<f32>().ok().map(|v| (v / 1e3).max(0.0).sqrt()))).into(),
        porta_on: bool = button("Portamento Switch", false),
        transpose: bool = either("Transpose", false, TRANSPOSES),
        tune: Cents = cents("Tuning", 50.0),
        ensemble: bool = button("Ensemble", false),
        mode: Mode = choice("Mode", Mode::Keys(Assign::Rotate), MODES),
        hold: bool = button("Hold", false),
    }
}

struct QuadR78;

impl Instrument for QuadR78 {
    const NAME: &'static str = "Quad-R78";
    const CLAP_ID: &'static str = "dev.dpvy.quad78";
    const DESCRIPTION: &'static str = "Four voices and an arpeggiator, based on the Roland Jupiter-4";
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
            name: "Quad-R78",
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
        let c = Controls::read(read);
        let env = |a, d, s, r| Adsr { attack_s: attack_s(a), decay_s: fall_s(d), sustain: s, release_s: fall_s(r) };
        Patch {
            ext_step: BEATS[c.ext_step.min(5)],
            volume: c.volume,
            trig_rate: c.trig_rate,
            arp_ext: !c.arp_clock,
            sh_ext: !c.vcf_trig,
            sh_depth: c.vcf_sh,
            lfo_delay: c.lfo_delay,
            lfo_bend: c.lfo_bend,
            lfo_wide: c.lfo_wide,
            lfo_shape: [LfoShape::Sine, LfoShape::Square, LfoShape::Saw, LfoShape::Fall][c.lfo_shape & 3],
            lfo_rate: c.lfo_rate,
            range: c.range as f32 - 1.0,
            sub: c.sub,
            vco_lfo: c.vco_lfo,
            pw_mod: c.pw_mode,
            pw: 4 - c.pw.min(3),
            wave: c.wave,
            noise: c.noise,
            hpf: c.hpf,
            cutoff: c.cutoff,
            resonance: c.resonance,
            follow: [1.0, 0.7, 0.4, 0.1][c.follow & 3],
            vcf_lfo: c.vcf_lfo,
            env_amt: c.env_amt,
            invert: c.polarity,
            vcf: env(c.vcf_a, c.vcf_d, c.vcf_s, c.vcf_r),
            vca: env(c.vca_a, c.vca_d, c.vca_s, c.vca_r),
            level: c.level,
            bend_sens: c.bend_sens,
            lfo_mod: c.lfo_mod,
            bend_vco: c.bend_vco,
            bend_vcf: c.bend_vcf,
            bend_vca: c.bend_vca,
            porta: c.porta,
            porta_on: c.porta_on,
            down: c.transpose,
            tune: c.tune,
            ensemble: c.ensemble,
            mode: c.mode,
            hold: c.hold,
        }
    }
}

synth_plugin::export!(QuadR78);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<QuadR78>::check_panel_and_presets();
    }

    #[test]
    fn sliders_read_back_what_they_show() {
        let params = SynthParams::default();
        let map = params.param_map();
        for i in [Ix::cutoff, Ix::hpf, Ix::lfo_rate, Ix::trig_rate, Ix::vca_a, Ix::vcf_d, Ix::lfo_delay, Ix::porta] {
            let q = &map[i as usize].1;
            for v in [0.2, 0.55, 0.9] {
                // Safety: `params` lives
                let (text, name) = unsafe { (q.normalized_value_to_string(v, true), q.name()) };
                let back = unsafe { q.string_to_normalized_value(&text) }.unwrap();
                assert!((back - v).abs() < 0.02, "{}: {text} came back as {back}, not {v}", name);
            }
        }
    }
}
