//! Poly-S78, a five-voice synth plug-in based on the Prophet-5: parameters and the panel's layout.

mod voice;

use synth_dsp::{env::Adsr, unit::{Cents, Hz, Secs, Semis}};
use synth_panel::{BLACK, Color32, Control, Kind, Panel, Section, Wave};
use synth_plugin::{Instrument, settings::*};
use voice::{Count, Poly, Track};

const TRACKS: &[&str] = &["Off", "Half", "Full"];
const COUNTS: &[&str] = &["5", "10"];
impl Position for Track {
    const ALL: &'static [Self] = &[Self::Off, Self::Half, Self::Full];
}
impl Position for Count {
    const ALL: &'static [Self] = &[Self::Five, Self::Ten];
}

/// The service manual's test has attack and decay at about 1 s with the knob at 6, which this scale gives.
fn stage(name: &str, default: f32) -> Setting<Secs> {
    time(name, default, 0.0015, 20.0, 5.87)
}

synth_plugin::settings! {
    /// Everything the panel sets. Amounts without a unit are 0..1.
    pub struct Patch {
        pm_env: f32 = amount("Poly-Mod Filt Env", 0.0),
        pm_b: f32 = amount("Poly-Mod Osc B", 0.0),
        pm_freq: bool = button("Poly-Mod > Freq A", false),
        pm_width: bool = button("Poly-Mod > PW A", false),
        pm_filter: bool = button("Poly-Mod > Filter", false),
        a_freq: Semis = semitones("Osc A Freq", 0, -24, 24),
        a_saw: bool = button("Osc A Saw", true),
        a_pulse: bool = button("Osc A Pulse", false),
        a_width: f32 = amount("Osc A Width", 0.5),
        sync: bool = button("Osc A Sync", false),
        b_freq: Semis = semitones("Osc B Freq", 0, -24, 24),
        /// Semitones, 0..1.
        b_fine: f32 = amount("Osc B Fine", 0.06),
        b_saw: bool = button("Osc B Saw", true),
        b_tri: bool = button("Osc B Triangle", false),
        b_pulse: bool = button("Osc B Pulse", false),
        b_width: f32 = amount("Osc B Width", 0.5),
        b_low: bool = button("Osc B Lo Freq", false),
        b_key: bool = button("Osc B Keyboard", true),
        mix_a: f32 = amount("Mix Osc A", 0.8),
        mix_b: f32 = amount("Mix Osc B", 0.8),
        mix_noise: f32 = amount("Mix Noise", 0.0),
        lfo_rate: Hz = hertz("LFO Rate", 5.5, 0.05, 50.0, 6.0),
        lfo_amt: f32 = amount("LFO Initial Amount", 0.0),
        lfo_saw: bool = button("LFO Saw", false),
        lfo_tri: bool = button("LFO Triangle", true),
        lfo_square: bool = button("LFO Square", false),
        /// The LFO at 0, pink noise at 1.
        wheel_mix: f32 = amount("Wheel-Mod Source Mix", 0.0),
        wheel_a: bool = button("Wheel-Mod > Freq A", true),
        wheel_b: bool = button("Wheel-Mod > Freq B", true),
        wheel_width_a: bool = button("Wheel-Mod > PW A", false),
        wheel_width_b: bool = button("Wheel-Mod > PW B", false),
        wheel_filter: bool = button("Wheel-Mod > Filter", false),
        cutoff: f32 = amount("Cutoff", 0.5),
        resonance: f32 = amount("Resonance", 0.1),
        env_amt: f32 = amount("Filter Env Amount", 0.35),
        track: Track = choice("Filter Keyboard", Track::Half, TRACKS),
        vel_filter: bool = button("Velocity > Filter", false),
        f_attack: Secs = stage("Filter Attack", 0.003),
        f_decay: Secs = stage("Filter Decay", 0.8),
        f_sustain: f32 = amount("Filter Sustain", 0.4),
        f_release: Secs = stage("Filter Release", 0.5),
        attack: Secs = stage("Amp Attack", 0.003),
        decay: Secs = stage("Amp Decay", 0.8),
        sustain: f32 = amount("Amp Sustain", 0.8),
        release: Secs = stage("Amp Release", 0.4),
        vel_amp: bool = button("Velocity > Amp", true),
        glide: Secs = time("Glide", 0.0, 0.0, 5.0, 4.0),
        unison: bool = button("Unison", false),
        detune: f32 = amount("Unison Detune", 0.3),
        /// Off: both envelopes release fast, whatever their knobs say.
        release_on: bool = button("Release Switch", true),
        voices: Count = choice("Voices", Count::Five, COUNTS),
        vintage: f32 = amount("Vintage", 0.25),
        spread: f32 = amount("Spread", 0.0),
        bend_range: Semis = semitones("Bend Range", 2, 0, 12),
        tune: Cents = cents("Master Tune", 100.0),
        volume: f32 = amount("Volume", 0.8),
    }
}
impl Patch {
    fn filter_env(&self) -> Adsr {
        Adsr { attack_s: self.f_attack.0, decay_s: self.f_decay.0, sustain: self.f_sustain, release_s: self.f_release.0 }
    }
    fn amp_env(&self) -> Adsr {
        Adsr { attack_s: self.attack.0, decay_s: self.decay.0, sustain: self.sustain, release_s: self.release.0 }
    }
}

struct PolyS78;

impl Instrument for PolyS78 {
    const NAME: &'static str = "Poly-S78";
    const CLAP_ID: &'static str = "dev.dpvy.poly78";
    const DESCRIPTION: &'static str = "Poly synth based on the Prophet-5";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::f_attack as usize, Ix::f_decay as usize, Ix::f_sustain as usize, Ix::f_release as usize,
        Ix::attack as usize, Ix::decay as usize, Ix::sustain as usize, Ix::release as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::mix_a as usize,
        Ix::mix_b as usize, Ix::lfo_rate as usize, Ix::pm_env as usize, Ix::pm_b as usize,
    ];
    type Params = SynthParams;
    type Engine = Poly;

    fn panel() -> Panel {
        use Kind::{Button, Knob, Silver, Switch};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let wave = |ix: Ix, w| Control { index: ix as usize, label: "", kind: Kind::Wave(w) };
        let s = |title, controls| Section::new(title, Color32::from_rgb(0xf4, 0xf0, 0xe6), controls);
        // three lines of sections in four columns, placed as on the original
        const Y: [f32; 3] = [59.0, 187.0, 315.0];
        const H: f32 = 122.0;
        Panel {
            name: "Poly-S78",
            tagline: "polyphonic synthesizer",
            size: (1304, 600),
            style: BLACK,
            rows: vec![vec![
                s("POLY-MOD", vec![
                    c(Ix::pm_env, "Filter Env", Knob), c(Ix::pm_b, "Osc B", Knob),
                    c(Ix::pm_freq, "Freq A", Button), c(Ix::pm_width, "PW A", Button), c(Ix::pm_filter, "Filter", Button),
                ]).group(2, 4, "DESTINATION").at(30.0, Y[0], 270.0, H),
                s("LFO", vec![
                    c(Ix::lfo_rate, "Frequency", Knob), c(Ix::lfo_amt, "Initial", Knob),
                    wave(Ix::lfo_saw, Wave::Saw), wave(Ix::lfo_tri, Wave::Triangle), wave(Ix::lfo_square, Wave::Pulse),
                ]).group(2, 4, "SHAPE").at(30.0, Y[1], 270.0, H),
                s("WHEEL-MOD", vec![
                    c(Ix::wheel_mix, "LFO/Noise", Knob), c(Ix::wheel_a, "Freq A", Button), c(Ix::wheel_b, "Freq B", Button),
                    c(Ix::wheel_width_a, "PW A", Button), c(Ix::wheel_width_b, "PW B", Button), c(Ix::wheel_filter, "Filter", Button),
                ]).group(1, 5, "DESTINATION").at(30.0, Y[2], 270.0, H),
                s("OSCILLATOR A", vec![
                    c(Ix::a_freq, "Frequency", Knob), wave(Ix::a_saw, Wave::Saw), wave(Ix::a_pulse, Wave::Pulse),
                    c(Ix::a_width, "Pulse Width", Knob), c(Ix::sync, "Sync", Button),
                ]).group(1, 2, "SHAPE").at(316.0, Y[0], 252.0, H),
                s("MIXER", vec![c(Ix::mix_a, "Osc A", Knob), c(Ix::mix_b, "Osc B", Knob), c(Ix::mix_noise, "Noise", Knob)])
                    .at(576.0, Y[0], 188.0, H),
                s("OSCILLATOR B", vec![
                    c(Ix::b_freq, "Frequency", Knob), c(Ix::b_fine, "Fine", Knob), wave(Ix::b_saw, Wave::Saw),
                    wave(Ix::b_tri, Wave::Triangle), wave(Ix::b_pulse, Wave::Pulse), c(Ix::b_width, "Pulse Width", Knob),
                    c(Ix::b_low, "Lo Freq", Button), c(Ix::b_key, "Kbd", Button),
                ]).group(2, 4, "SHAPE").at(316.0, Y[1], 448.0, H),
                s("", vec![c(Ix::glide, "Glide", Knob), c(Ix::unison, "Unison", Button), c(Ix::detune, "Detune", Knob)])
                    .at(316.0, Y[2], 200.0, H),
                s("VOICES", vec![
                    c(Ix::voices, "Number", Switch(COUNTS)), c(Ix::vintage, "Vintage", Knob), c(Ix::spread, "Spread", Knob),
                ]).at(524.0, Y[2], 240.0, H),
                s("FILTER", vec![
                    c(Ix::cutoff, "Cutoff", Knob), c(Ix::resonance, "Resonance", Knob), c(Ix::env_amt, "Env Amt", Knob),
                    c(Ix::track, "Keyboard", Switch(TRACKS)),
                    c(Ix::f_attack, "Attack", Knob), c(Ix::f_decay, "Decay", Knob), c(Ix::f_sustain, "Sustain", Knob),
                    c(Ix::f_release, "Release", Knob),
                ]).lines(2).at(772.0, Y[0], 254.0, Y[1] + H - Y[0]),
                s("PLAYING", vec![
                    c(Ix::vel_filter, "Filter", Button), c(Ix::vel_amp, "Amp", Button), c(Ix::release_on, "Release", Button),
                    c(Ix::bend_range, "Bend Range", Knob),
                ]).group(0, 1, "VELOCITY").at(772.0, Y[2], 254.0, H),
                s("", vec![c(Ix::tune, "Master Tune", Silver(true)), c(Ix::volume, "Volume", Silver(false))])
                    .at(1034.0, Y[0], 240.0, H),
                s("AMPLIFIER", vec![
                    c(Ix::attack, "Attack", Knob), c(Ix::decay, "Decay", Knob),
                    c(Ix::sustain, "Sustain", Knob), c(Ix::release, "Release", Knob),
                ]).at(1034.0, Y[1], 240.0, H),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        Patch::read(read)
    }
}

synth_plugin::export!(PolyS78);

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    synth_plugin::Synth::<PolyS78>::check_panel_and_presets();
}
