//! Duo-A78, a two-note synth plug-in based on the ARP Odyssey Mk III: parameters, a panel arranged like the original's,
//! and the glue between host, hardware and voice.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::env::Adsr;
use synth_panel::{Color32, Control, DIAGRAM, Kind, Panel, Section};
use synth_plugin::{Instrument, controls::*};
use voice::{Osc, Patch, Voice};

synth_plugin::params!(
    noise_type, portamento, transpose,
    coarse1, fine1, range1, fm1_lfo, fm1_lfo_from, fm1_sh, fm1_sh_from, width1, pwm1, pwm1_from,
    coarse2, fine2, sync, fm2_lfo, fm2_lfo_from, fm2_sh, fm2_sh_from, width2, pwm2, pwm2_from,
    lfo_rate, sh1, sh1_from, sh2, sh2_from, sh_trigger, sh_lag,
    cutoff, resonance, hpf, vca_gain, noise, noise_from, level1, wave1, level2, wave2,
    vcf_key, vcf_key_from, vcf_sh, vcf_sh_from, vcf_env, vcf_env_from, vca_env, vca_env_from,
    ar_attack, ar_release, attack, decay, sustain, release, adsr_gate, adsr_repeat, ar_gate, volume, bend,
);

#[derive(Params)]
struct SynthParams {
    #[id = "noise_type"] noise_type: IntParam,
    #[id = "portamento"] portamento: FloatParam,
    #[id = "transpose"] transpose: IntParam,
    #[id = "coarse1"] coarse1: IntParam,
    #[id = "fine1"] fine1: FloatParam,
    #[id = "range1"] range1: IntParam,
    #[id = "fm1_lfo"] fm1_lfo: FloatParam,
    #[id = "fm1_lfo_from"] fm1_lfo_from: IntParam,
    #[id = "fm1_sh"] fm1_sh: FloatParam,
    #[id = "fm1_sh_from"] fm1_sh_from: IntParam,
    #[id = "width1"] width1: FloatParam,
    #[id = "pwm1"] pwm1: FloatParam,
    #[id = "pwm1_from"] pwm1_from: IntParam,
    #[id = "coarse2"] coarse2: IntParam,
    #[id = "fine2"] fine2: FloatParam,
    #[id = "sync"] sync: IntParam,
    #[id = "fm2_lfo"] fm2_lfo: FloatParam,
    #[id = "fm2_lfo_from"] fm2_lfo_from: IntParam,
    #[id = "fm2_sh"] fm2_sh: FloatParam,
    #[id = "fm2_sh_from"] fm2_sh_from: IntParam,
    #[id = "width2"] width2: FloatParam,
    #[id = "pwm2"] pwm2: FloatParam,
    #[id = "pwm2_from"] pwm2_from: IntParam,
    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "sh1"] sh1: FloatParam,
    #[id = "sh1_from"] sh1_from: IntParam,
    #[id = "sh2"] sh2: FloatParam,
    #[id = "sh2_from"] sh2_from: IntParam,
    #[id = "sh_trigger"] sh_trigger: IntParam,
    #[id = "sh_lag"] sh_lag: FloatParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "hpf"] hpf: FloatParam,
    #[id = "vca_gain"] vca_gain: FloatParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "noise_from"] noise_from: IntParam,
    #[id = "level1"] level1: FloatParam,
    #[id = "wave1"] wave1: IntParam,
    #[id = "level2"] level2: FloatParam,
    #[id = "wave2"] wave2: IntParam,
    #[id = "vcf_key"] vcf_key: FloatParam,
    #[id = "vcf_key_from"] vcf_key_from: IntParam,
    #[id = "vcf_sh"] vcf_sh: FloatParam,
    #[id = "vcf_sh_from"] vcf_sh_from: IntParam,
    #[id = "vcf_env"] vcf_env: FloatParam,
    #[id = "vcf_env_from"] vcf_env_from: IntParam,
    #[id = "vca_env"] vca_env: FloatParam,
    #[id = "vca_env_from"] vca_env_from: IntParam,
    #[id = "ar_attack"] ar_attack: FloatParam,
    #[id = "ar_release"] ar_release: FloatParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "release"] release: FloatParam,
    #[id = "adsr_gate"] adsr_gate: IntParam,
    #[id = "adsr_repeat"] adsr_repeat: IntParam,
    #[id = "ar_gate"] ar_gate: IntParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "bend"] bend: IntParam,
}

/// A slider whose value is its travel, 0..1, and which covers `octaves` up from `min` hertz, evenly.
#[derive(Clone, Copy)]
struct Sweep {
    min: f32,
    octaves: f32,
}
impl Sweep {
    fn hz(self, travel: f32) -> f32 {
        self.min * (self.octaves * travel).exp2()
    }
    /// Its text is the frequency there; text may be "200", "200 Hz" or "2 kHz".
    fn param(self, name: &str, default: f32) -> FloatParam {
        FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
            .with_value_to_string(Arc::new(move |v| match self.hz(v) {
                f if f < 9.995 => format!("{f:.2} Hz"),
                f if f < 999.5 => format!("{f:.0} Hz"),
                f => format!("{:.2} kHz", f / 1e3),
            }))
            .with_string_to_value(Arc::new(move |s| {
                let s = s.trim().to_lowercase();
                let n = s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse::<f32>().ok().filter(|n| *n > 0.0)?;
                Some(((if s.contains('k') { 1e3 * n } else { n } / self.min).log2() / self.octaves).clamp(0.0, 1.0))
            }))
    }
}
const LFO: Sweep = Sweep { min: 0.1, octaves: 7.966 };
const VCF: Sweep = Sweep { min: 16.0, octaves: 10.0 };
/// The slider is marked up to 16 kHz, but its parts reach 4.4 kHz.
const HPF: Sweep = Sweep { min: 16.0, octaves: 8.1 };

/// 50 % with the slider down, 5 % with it up.
fn width(name: &str) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.0} %", 50.0 - 45.0 * v)))
        .with_string_to_value(Arc::new(|s| s.trim_end_matches([' ', '%']).parse::<f32>().ok().map(|v| ((50.0 - v) / 45.0).clamp(0.0, 1.0))))
}

const LFO_ADSR: &[&str] = &["LFO", "ADSR"];
const SH_ADSR: &[&str] = &["S/H", "ADSR"];
const WAVES: &[&str] = &["Saw", "Square"];

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            noise_type: choice("Noise Generator", 0, &["White", "Pink"]),
            portamento: time("Portamento", 0.0, 0.0, 1.5, 3.0),
            transpose: choice("Transpose", 1, &["2 octaves up", "Normal", "2 octaves down"]),
            coarse1: semitones("VCO 1 Coarse", 0, -32, 47),
            fine1: cents("VCO 1 Fine", 600.0),
            range1: choice("VCO 1 Range", 0, &["Audio, keyboard on", "LF, keyboard off"]),
            fm1_lfo: amount("VCO 1 FM from LFO", 0.0),
            fm1_lfo_from: choice("VCO 1 LFO Wave", 0, &["Sine", "Square"]),
            fm1_sh: amount("VCO 1 FM from S/H or ADSR", 0.0),
            fm1_sh_from: choice("VCO 1 FM Source", 0, SH_ADSR),
            width1: width("VCO 1 Pulse Width"),
            pwm1: amount("VCO 1 Pulse Width Modulation", 0.0),
            pwm1_from: choice("VCO 1 PWM Source", 0, LFO_ADSR),
            coarse2: semitones("VCO 2 Coarse", 0, -32, 47),
            fine2: cents("VCO 2 Fine", 600.0),
            sync: button("Sync", false),
            fm2_lfo: amount("VCO 2 FM from LFO or S/H Mixer", 0.0),
            fm2_lfo_from: choice("VCO 2 FM Source 1", 0, &["LFO", "S/H Mixer"]),
            fm2_sh: amount("VCO 2 FM from S/H or ADSR", 0.0),
            fm2_sh_from: choice("VCO 2 FM Source 2", 0, SH_ADSR),
            width2: width("VCO 2 Pulse Width"),
            pwm2: amount("VCO 2 Pulse Width Modulation", 0.0),
            pwm2_from: choice("VCO 2 PWM Source", 0, LFO_ADSR),
            lfo_rate: LFO.param("LFO Frequency", 0.7),
            sh1: amount("S/H Mixer VCO 1", 0.0),
            sh1_from: choice("S/H Mixer VCO 1 Wave", 0, WAVES),
            sh2: amount("S/H Mixer Noise or VCO 2", 1.0),
            sh2_from: choice("S/H Mixer Source 2", 0, &["Noise", "VCO 2 Square"]),
            sh_trigger: choice("S/H Trigger", 0, &["LFO", "Keyboard"]),
            sh_lag: time("S/H Output Lag", 0.0005, 0.0005, 0.047, 3.0),
            cutoff: VCF.param("VCF Frequency", 0.55),
            resonance: amount("VCF Resonance", 0.1),
            hpf: HPF.param("HPF Cutoff", 0.0),
            vca_gain: amount("VCA Gain", 0.0),
            noise: amount("Mixer Noise or Ring Mod", 0.0),
            noise_from: choice("Mixer Source 1", 0, &["Noise", "Ring Mod"]),
            level1: amount("Mixer VCO 1", 0.9),
            wave1: choice("Mixer VCO 1 Wave", 0, WAVES),
            level2: amount("Mixer VCO 2", 0.0),
            wave2: choice("Mixer VCO 2 Wave", 0, WAVES),
            vcf_key: amount("VCF from Keyboard or S/H Mixer", 0.5),
            vcf_key_from: choice("VCF Source 1", 0, &["Keyboard", "S/H Mixer"]),
            vcf_sh: amount("VCF from S/H or LFO", 0.0),
            vcf_sh_from: choice("VCF Source 2", 0, &["S/H", "LFO"]),
            vcf_env: amount("VCF from ADSR or AR", 0.3),
            vcf_env_from: choice("VCF Source 3", 0, &["ADSR", "AR"]),
            vca_env: amount("VCA from AR or ADSR", 1.0),
            vca_env_from: choice("VCA Source", 1, &["AR", "ADSR"]),
            ar_attack: time("AR Attack", 0.005, 0.005, 5.0, 3.0),
            ar_release: time("AR Release", 0.3, 0.01, 8.0, 3.0),
            attack: time("ADSR Attack", 0.005, 0.005, 5.0, 3.0),
            decay: time("ADSR Decay", 0.5, 0.01, 8.0, 3.0),
            sustain: amount("ADSR Sustain", 0.6),
            release: time("ADSR Release", 0.3, 0.015, 10.0, 3.0),
            adsr_gate: choice("ADSR Gate", 0, &["Keyboard", "LFO repeat"]),
            adsr_repeat: choice("ADSR Repeat", 0, &["Keyboard repeat", "Auto repeat"]),
            ar_gate: choice("AR Gate", 0, &["Keyboard", "Repeat"]),
            volume: amount("Volume", 0.8),
            bend: semitones("Bend Range", 5, 1, 12),
        }
    }
}

/// An audio-taper slider: a sixth of the amount at half way.
fn taper(v: f32) -> f32 {
    v * v * v.sqrt()
}

/// The service manual's times, turned into what the envelopes count. All its stages share a pot and a capacitor whose
/// longest time constant is 3.3 s, which it calls 5 s of attack, 8 s of decay and 10 s of release; ours are to within 1 %.
const LONGEST: f32 = 3.3 * 4.6;

struct DuoA78;

const PINK: Color32 = Color32::from_rgb(0xf0, 0x8c, 0x84);
const YELLOW: Color32 = Color32::from_rgb(0xf4, 0xb8, 0x1e);
const BLUE: Color32 = Color32::from_rgb(0x2c, 0x6c, 0xc0);
const GREEN: Color32 = Color32::from_rgb(0x1e, 0x8a, 0x62);
const WHITE: Color32 = Color32::from_rgb(0xec, 0xea, 0xe6);
const RED: Color32 = Color32::from_rgb(0xd8, 0x26, 0x2c);
const BLACK: Color32 = Color32::from_rgb(0x34, 0x34, 0x36);

impl Instrument for DuoA78 {
    const NAME: &'static str = "Duo-A78";
    const CLAP_ID: &'static str = "dev.dpvy.duo78";
    const DESCRIPTION: &'static str = "Two-note synth based on the ARP Odyssey Mk III";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::level1 as usize, Ix::level2 as usize, Ix::noise as usize, Ix::attack as usize, Ix::decay as usize,
        Ix::sustain as usize, Ix::release as usize, Ix::ar_release as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::vcf_env as usize, Ix::hpf as usize,
        Ix::vcf_sh as usize, Ix::lfo_rate as usize, Ix::fm2_sh as usize, Ix::portamento as usize,
    ];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{Slider, Switch};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        // the panel's upright lines
        const V1: f32 = 178.0;
        const V2: f32 = 368.0;
        const LF: f32 = 558.0;
        const VF: f32 = 742.0;
        const EG: f32 = 1104.0;
        // the middles of its rows, and the boxes between them
        const A: f32 = 104.0;
        const B: f32 = 288.0;
        const S: f32 = 408.0;
        const BOX: f32 = 168.0;
        const FOOT: f32 = 212.0;
        const HIGH: f32 = 230.0; // of the lower sliders
        const LOW: f32 = 345.0;
        const PRINT: f32 = 367.0; // of the switches
        const NONE: &[(f32, &str)] = &[];
        let s = |x0: f32, x1: f32| Section::new("", WHITE, Vec::new()).at(x0, 12.0, x1 - x0, 482.0);
        let vco = |x: f32, tip, name, i: usize| {
            let coarse: Kind = if i == 0 {
                Slider(BLUE, &[(1.0, "2 KHZ\n20 HZ"), (0.5, "200\n2 HZ"), (0.0, "20 HZ\n.2 HZ")])
            } else {
                Slider(GREEN, &[(1.0, "2 KHZ"), (0.5, "200 HZ"), (0.0, "20 HZ")])
            };
            let ix = |a: Ix, b: Ix| if i == 0 { a } else { b };
            s(x, x + 190.0)
                .rule(x, 12.0, x, 494.0)
                .print(x + 58.0, 24.0, "FREQUENCY")
                .place(x + 28.0, A, c(ix(Ix::coarse1, Ix::coarse2), "COARSE", coarse))
                .place(x + 86.0, A, c(ix(Ix::fine1, Ix::fine2), "FINE", Slider(tip, NONE)))
                .place(x + 146.0, 88.0, if i == 0 {
                    c(Ix::range1, "", Switch(&["AUDIO\nKYBD\nON", "L.F.\nKYBD\nOFF"]))
                } else {
                    c(Ix::sync, "", Switch(&["SYNC\nOFF", "ON"]))
                })
                .block(x + 12.0, BOX - 4.0, 92.0, 48.0, name)
                .rule(x + 104.0, 178.0, x + 122.0, 178.0).print(x + 136.0, 178.0, "~saw")
                .rule(x + 104.0, 200.0, x + 122.0, 200.0).print(x + 136.0, 200.0, "~square")
                .rule(x + 28.0, FOOT, x + 28.0, HIGH).rule(x + 72.0, FOOT, x + 72.0, HIGH)
                .print(x + 141.0, 215.0, "PULSE WIDTH")
                .place(x + 28.0, B, c(ix(Ix::fm1_lfo, Ix::fm2_lfo), "", Slider(PINK, NONE)))
                .place(x + 72.0, B, c(ix(Ix::fm1_sh, Ix::fm2_sh), "", Slider(YELLOW, NONE)))
                .place(x + 116.0, B, c(ix(Ix::width1, Ix::width2), "WIDTH", Slider(tip, &[(1.0, "MIN"), (0.0, "50 %")])))
                .place(x + 164.0, B, c(ix(Ix::pwm1, Ix::pwm2), "MOD", Slider(PINK, NONE)))
                .rule(x + 28.0, LOW, x + 28.0, 352.0).rule(x + 28.0, 352.0, x + 40.0, 352.0).print(x + 50.0, 352.0, "FM")
                .rule(x + 60.0, 352.0, x + 72.0, 352.0).rule(x + 72.0, 352.0, x + 72.0, LOW)
                .rule(x + 164.0, LOW, x + 164.0, PRINT)
                .place(x + 28.0, S, if i == 0 {
                    c(Ix::fm1_lfo_from, "", Switch(&["LFO\n~sine", "LFO\n~square"]))
                } else {
                    c(Ix::fm2_lfo_from, "", Switch(&["LFO\n~sine", "S/H\nMIXER"]))
                })
                .place(x + 72.0, S, c(ix(Ix::fm1_sh_from, Ix::fm2_sh_from), "", Switch(&["S/H", "ADSR\n~adsr"])))
                .place(x + 164.0, S, c(ix(Ix::pwm1_from, Ix::pwm2_from), "", Switch(&["LFO\n~sine", "ADSR\n~adsr"])))
        };
        Panel {
            name: "Duo-A78",
            tagline: "two-note synthesizer",
            size: (1320, 720),
            style: DIAGRAM,
            rows: vec![vec![
                s(12.0, V1)
                    .print(128.0, 38.0, "NOISE\nGENERATOR")
                    .place(128.0, 88.0, c(Ix::noise_type, "", Switch(&["WHITE", "PINK"])))
                    .place(52.0, B, c(Ix::portamento, "PORTAMENTO", Slider(BLACK, &[(1.0, "MAX"), (0.0, "MIN")])))
                    .place(128.0, 296.0, c(Ix::transpose, "", Switch(&["TRANSPOSE\n2 OCTAVES\nUP", "", "2 OCTAVES\nDOWN"])))
                    .print(98.0, 454.0, "PROPORTIONAL PITCH CONTROL"),
                vco(V1, BLUE, "VOLTAGE\nCONTROLLED\nOSCILLATOR 1", 0),
                vco(V2, GREEN, "VOLTAGE\nCONTROLLED\nOSCILLATOR 2", 1),
                s(LF, VF)
                    .rule(LF, 12.0, LF, 494.0)
                    .block(570.0, 80.0, 82.0, 48.0, "LOW\nFREQUENCY\nOSCILLATOR")
                    .rule(652.0, 94.0, 660.0, 94.0).print(672.0, 94.0, "~sine")
                    .rule(652.0, 114.0, 660.0, 114.0).print(672.0, 114.0, "~square")
                    .place(706.0, A, c(Ix::lfo_rate, "LFO\nFREQ", Slider(PINK, &[(0.96, "20\nHZ"), (0.542, "2\nHZ"), (0.125, ".2\nHZ")])))
                    .block(568.0, BOX, 72.0, 44.0, "S/H\nMIXER")
                    .rule(640.0, 190.0, 656.0, 190.0)
                    .block(656.0, BOX, 76.0, 44.0, "SAMPLE /\nHOLD")
                    .rule(582.0, FOOT, 582.0, HIGH).rule(626.0, FOOT, 626.0, HIGH)
                    .rule(670.0, FOOT, 670.0, PRINT)
                    .place(582.0, B, c(Ix::sh1, "", Slider(BLUE, NONE)))
                    .place(626.0, B, c(Ix::sh2, "", Slider(WHITE, NONE)))
                    .place(708.0, B, c(Ix::sh_lag, "OUTPUT LAG", Slider(YELLOW, &[(1.0, "MAX"), (0.0, "MIN")])))
                    .rule(582.0, LOW, 582.0, PRINT).rule(626.0, LOW, 626.0, PRINT)
                    .place(582.0, S, c(Ix::sh1_from, "", Switch(&["VCO-1\n~saw", "VCO-1\n~square"])))
                    .place(626.0, S, c(Ix::sh2_from, "", Switch(&["NOISE", "VCO-2\n~square"])))
                    .place(670.0, S, c(Ix::sh_trigger, "", Switch(&["LFO\nTRIG", "KYBD\nTRIG"]))),
                s(VF, EG)
                    .rule(VF, 12.0, VF, 494.0)
                    .place(772.0, A, c(Ix::cutoff, "VCF\nFREQ", Slider(BLACK, &[(1.0, "16\nKHZ"), (0.0, "16\nHZ")])))
                    .place(830.0, A, c(Ix::resonance, "VCF\nRESONANCE", Slider(BLACK, &[(1.0, "SELF\nOSC"), (0.0, "MIN")])))
                    .place(994.0, A, c(Ix::hpf, "HPF\nCUTOFF FREQ", Slider(BLACK, &[(1.0, "4.4\nKHZ"), (0.0, "16\nHZ")])))
                    .place(1064.0, A, c(Ix::vca_gain, "VCA\nGAIN", Slider(BLACK, NONE)))
                    .block(754.0, BOX, 116.0, 44.0, "AUDIO\nMIXER")
                    .rule(870.0, 190.0, 882.0, 190.0)
                    .block(882.0, BOX - 4.0, 80.0, 48.0, "VOLTAGE\nCONTROLLED\nFILTER")
                    .rule(962.0, 190.0, 972.0, 190.0)
                    .block(972.0, BOX - 4.0, 44.0, 48.0, "HIGH\nPASS\nFILTER")
                    .rule(1016.0, 190.0, 1024.0, 190.0)
                    .block(1024.0, BOX - 4.0, 74.0, 48.0, "VOLTAGE\nCONTROLLED\nAMPLIFIER")
                    .rule(770.0, FOOT, 770.0, HIGH).rule(814.0, FOOT, 814.0, HIGH).rule(858.0, FOOT, 858.0, HIGH)
                    .rule(902.0, FOOT, 902.0, HIGH)
                    .rule(928.0, FOOT, 928.0, 216.0).rule(928.0, 216.0, 946.0, 224.0).rule(946.0, 224.0, 946.0, HIGH)
                    .rule(950.0, FOOT, 950.0, 216.0).rule(950.0, 216.0, 990.0, 224.0).rule(990.0, 224.0, 990.0, HIGH)
                    .rule(1064.0, FOOT, 1064.0, HIGH)
                    .place(770.0, B, c(Ix::noise, "", Slider(WHITE, NONE)))
                    .place(814.0, B, c(Ix::level1, "", Slider(BLUE, NONE)))
                    .place(858.0, B, c(Ix::level2, "", Slider(GREEN, NONE)))
                    .place(902.0, B, c(Ix::vcf_key, "", Slider(BLACK, NONE)))
                    .place(946.0, B, c(Ix::vcf_sh, "", Slider(YELLOW, NONE)))
                    .place(990.0, B, c(Ix::vcf_env, "", Slider(RED, NONE)))
                    .place(1064.0, B, c(Ix::vca_env, "", Slider(RED, NONE)))
                    .rule(770.0, LOW, 770.0, PRINT).rule(814.0, LOW, 814.0, PRINT).rule(858.0, LOW, 858.0, PRINT)
                    .rule(902.0, LOW, 902.0, PRINT).rule(946.0, LOW, 946.0, PRINT).rule(990.0, LOW, 990.0, PRINT)
                    .rule(1064.0, LOW, 1064.0, PRINT)
                    .place(770.0, S, c(Ix::noise_from, "", Switch(&["NOISE", "RING\nMOD"])))
                    .place(814.0, S, c(Ix::wave1, "", Switch(&["VCO-1\n~saw", "VCO-1\n~square"])))
                    .place(858.0, S, c(Ix::wave2, "", Switch(&["VCO-2\n~saw", "VCO-2\n~square"])))
                    .place(902.0, S, c(Ix::vcf_key_from, "", Switch(&["KYBD\nCV", "S/H\nMIXER"])))
                    .place(946.0, S, c(Ix::vcf_sh_from, "", Switch(&["S/H", "LFO\n~sine"])))
                    .place(990.0, S, c(Ix::vcf_env_from, "", Switch(&["ADSR\n~adsr", "AR\n~ar"])))
                    .place(1064.0, S, c(Ix::vca_env_from, "", Switch(&["AR\n~ar", "ADSR\n~adsr"]))),
                s(EG, 1308.0)
                    .rule(EG, 12.0, EG, 494.0)
                    .print(1155.0, 22.0, "~ar\nAR ENVELOPE")
                    .place(1130.0, A, c(Ix::ar_attack, "ATTACK", Slider(RED, NONE)))
                    .place(1180.0, A, c(Ix::ar_release, "RELEASE", Slider(RED, NONE)))
                    .print(1202.0, 200.0, "~adsr\nADSR ENVELOPE GENERATOR")
                    .place(1130.0, B, c(Ix::attack, "ATTACK", Slider(RED, NONE)))
                    .place(1178.0, B, c(Ix::decay, "DECAY", Slider(RED, NONE)))
                    .place(1226.0, B, c(Ix::sustain, "SUSTAIN", Slider(RED, NONE)))
                    .place(1274.0, B, c(Ix::release, "RELEASE", Slider(RED, NONE)))
                    .print(1155.0, 361.0, "ADSR").print(1274.0, 361.0, "AR")
                    .place(1130.0, S, c(Ix::adsr_gate, "", Switch(&["KYBD\nGATE", "LFO\nREPEAT\n~square"])))
                    .place(1180.0, S, c(Ix::adsr_repeat, "", Switch(&["KYBD\nREPEAT", "AUTO\nREPEAT"])))
                    .place(1274.0, S, c(Ix::ar_gate, "", Switch(&["KYBD\nGATE", "REPEAT\n~square"])))
                    // the repeat switch serves both envelopes
                    .rule(1130.0, 457.0, 1130.0, 468.0).rule(1130.0, 468.0, 1155.0, 468.0).rule(1155.0, 468.0, 1155.0, S)
                    .rule(1155.0, S, 1171.0, S).rule(1189.0, S, 1214.0, S).rule(1214.0, S, 1214.0, 468.0)
                    .rule(1214.0, 468.0, 1274.0, 468.0).rule(1274.0, 468.0, 1274.0, 448.0),
                // beside the keys: ours, not the original's
                s(8.0, 102.0).place(55.0, 622.0, c(Ix::bend, "BEND RANGE", Slider(WHITE, &[(1.0, "12"), (0.0, "1")]))),
                s(1218.0, 1312.0).place(1265.0, 622.0, c(Ix::volume, "VOLUME", Slider(WHITE, &[(1.0, "10"), (0.0, "0")]))),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        macro_rules! second { ($i:ident) => { v(Ix::$i) > 0.5 }; }
        macro_rules! level { ($i:ident) => { taper(v(Ix::$i)) }; }
        macro_rules! osc { ($tune:ident $fine:ident $a:ident $af:ident $b:ident $bf:ident $w:ident $m:ident $mf:ident $l:ident $wave:ident) => {
            Osc {
                tune: v(Ix::$tune) + v(Ix::$fine) / 100.0,
                fm1: level!($a), fm1_other: second!($af), fm2: level!($b), fm2_env: second!($bf),
                width: v(Ix::$w), pwm: level!($m), pwm_env: second!($mf), level: level!($l), square: second!($wave),
            }
        }; }
        let resonance = v(Ix::resonance);
        let volume = v(Ix::volume);
        Patch {
            pink: second!(noise_type),
            // a time constant of 0.47 s is called a second and a half an octave
            glide_s: v(Ix::portamento) * 0.47 / 1.5,
            transpose: 2.0 * (1.0 - v(Ix::transpose).round()),
            osc: [
                osc!(coarse1 fine1 fm1_lfo fm1_lfo_from fm1_sh fm1_sh_from width1 pwm1 pwm1_from level1 wave1),
                osc!(coarse2 fine2 fm2_lfo fm2_lfo_from fm2_sh fm2_sh_from width2 pwm2 pwm2_from level2 wave2),
            ],
            low: second!(range1),
            sync: second!(sync),
            lfo_hz: LFO.hz(v(Ix::lfo_rate)),
            sh1: v(Ix::sh1),
            sh1_square: second!(sh1_from),
            sh2: v(Ix::sh2),
            sh2_square: second!(sh2_from),
            sh_by_key: second!(sh_trigger),
            lag_s: v(Ix::sh_lag),
            noise: level!(noise),
            ring: second!(noise_from),
            cutoff_hz: VCF.hz(v(Ix::cutoff)),
            // it starts to oscillate half way up
            feedback: if resonance < 0.5 { 8.0 * resonance } else { 4.0 + 3.0 * (resonance - 0.5) },
            hpf_hz: HPF.hz(v(Ix::hpf)),
            key_cv: v(Ix::vcf_key),
            key_cv_mixer: second!(vcf_key_from),
            sh_cv: v(Ix::vcf_sh),
            sh_cv_lfo: second!(vcf_sh_from),
            env_cv: v(Ix::vcf_env),
            env_cv_ar: second!(vcf_env_from),
            gain: v(Ix::vca_gain),
            vca_env: level!(vca_env),
            vca_adsr: second!(vca_env_from),
            ar_attack_s: v(Ix::ar_attack) / 5.0 * LONGEST,
            ar_release_s: v(Ix::ar_release) / 8.0 * LONGEST,
            adsr: Adsr {
                attack_s: v(Ix::attack),
                decay_s: v(Ix::decay) / 8.0 * LONGEST,
                sustain: v(Ix::sustain),
                release_s: v(Ix::release) / 10.0 * LONGEST,
            },
            adsr_repeat: second!(adsr_gate),
            auto_repeat: second!(adsr_repeat),
            ar_repeat: second!(ar_gate),
            volume: volume * volume,
            bend: v(Ix::bend),
        }
    }
}

synth_plugin::export!(DuoA78);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DuoA78>::check_panel_and_presets();
    }

    #[test]
    fn sliders_reach_the_frequencies_they_are_marked_with() {
        for (s, travel, hz) in [(VCF, 0.0, 16.0), (VCF, 1.0, 16384.0), (LFO, 0.125, 0.2), (LFO, 0.542, 2.0), (LFO, 0.96, 20.0), (LFO, 1.0, 25.0), (HPF, 1.0, 4400.0)] {
            assert!((s.hz(travel) / hz - 1.0).abs() < 0.01, "{travel}: {} for {hz}", s.hz(travel));
        }
        let p = VCF.param("x", 0.0);
        assert!((p.string_to_normalized_value("2 kHz").unwrap() - 0.6966).abs() < 1e-3);
        assert_eq!(p.normalized_value_to_string(1.0, true), "16.38 kHz");
    }
}
