//! Mono-82, a mono synth plug-in: parameters, the panel's layout, and the glue between host, hardware and voice.

mod presets;
mod voice;

use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::num::NonZeroU32;
use std::sync::{Arc, RwLock, atomic::Ordering::Relaxed};
use synth_dsp::{env::Adsr, lfo::LfoShape, osc::Sub};
use synth_panel::{Bindings, Color32, Control, Editor as PanelEditor, Kind, Panel, Section};
use synth_surface::{LAUNCHKEY_61, Shared, Surface};
use voice::{Glide, Patch, PwmSource, Trigger, Voice};

/// Numbers the parameters in the order `Synth::ptrs` and the panel use.
macro_rules! params {
    ($($id:ident),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[derive(Clone, Copy)]
        enum Ix { $($id),* }
        const IDS: &[&str] = &[$(stringify!($id)),*];
    };
}
params!(
    lfo_rate, lfo_shape, range, tune, pitch_mod, width, pwm, pulse, saw, sub, noise, sub_mode, cutoff, resonance,
    env_amt, filter_mod, key_follow, vca_mode, velocity, trigger, attack, decay, sustain, release, glide_time,
    glide_mode, bend_range, volume,
);
const N: usize = IDS.len();

#[derive(Params)]
struct SynthParams {
    #[persist = "editor"]
    size: Arc<EguiState>,
    #[persist = "bindings"]
    bindings: Arc<RwLock<Bindings>>,
    #[persist = "preset"]
    preset: Arc<RwLock<String>>,

    #[id = "lfo_rate"] lfo_rate: FloatParam,
    #[id = "lfo_shape"] lfo_shape: IntParam,
    #[id = "range"] range: IntParam,
    #[id = "tune"] tune: FloatParam,
    #[id = "pitch_mod"] pitch_mod: FloatParam,
    #[id = "width"] width: FloatParam,
    #[id = "pwm"] pwm: IntParam,
    #[id = "pulse"] pulse: FloatParam,
    #[id = "saw"] saw: FloatParam,
    #[id = "sub"] sub: FloatParam,
    #[id = "noise"] noise: FloatParam,
    #[id = "sub_mode"] sub_mode: IntParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_amt"] env_amt: FloatParam,
    #[id = "filter_mod"] filter_mod: FloatParam,
    #[id = "key_follow"] key_follow: FloatParam,
    #[id = "vca_mode"] vca_mode: IntParam,
    #[id = "velocity"] velocity: FloatParam,
    #[id = "trigger"] trigger: IntParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "sustain"] sustain: FloatParam,
    #[id = "release"] release: FloatParam,
    #[id = "glide_time"] glide_time: FloatParam,
    #[id = "glide_mode"] glide_mode: IntParam,
    #[id = "bend_range"] bend_range: IntParam,
    #[id = "volume"] volume: FloatParam,
}

const SHAPES: &[&str] = &["Tri", "Sqr", "Rnd", "Noise"];
const RANGES: &[&str] = &["16'", "8'", "4'", "2'"];
const PWMS: &[&str] = &["LFO", "Man", "Env"];
const SUBS: &[&str] = &["-1 oct", "-2 oct", "-2 pls"];
const VCAS: &[&str] = &["Env", "Gate"];
const TRIGGERS: &[&str] = &["G+Trig", "Gate", "LFO"];
const GLIDES: &[&str] = &["Off", "Auto", "On"];

fn amount(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| format!("{:.1}", v * 10.0)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
}
fn time(name: &str, default: f32, min: f32, max: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Skewed { min, max, factor: FloatRange::skew_factor(-2.2) })
        .with_value_to_string(Arc::new(|v| if v < 1.0 { format!("{:.0} ms", v * 1e3) } else { format!("{v:.2} s") }))
        .with_string_to_value(Arc::new(|s| {
            let n = s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').parse::<f32>().ok()?;
            Some(if s.contains("ms") { n / 1e3 } else { n })
        }))
}
fn choice(name: &str, default: i32, names: &'static [&'static str]) -> IntParam {
    IntParam::new(name, default, IntRange::Linear { min: 0, max: names.len() as i32 - 1 })
        .with_value_to_string(Arc::new(move |v| names.get(v as usize).copied().unwrap_or("?").to_string()))
        .with_string_to_value(Arc::new(move |s| names.iter().position(|n| n.eq_ignore_ascii_case(s.trim())).map(|i| i as i32)))
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            size: EguiState::from_size(synth_panel::SIZE.0, synth_panel::SIZE.1),
            bindings: Default::default(),
            preset: Default::default(),
            lfo_rate: FloatParam::new("LFO Rate", 5.0, FloatRange::Skewed { min: 0.1, max: 30.0, factor: FloatRange::skew_factor(-1.6) })
                .with_unit(" Hz").with_value_to_string(formatters::v2s_f32_rounded(1)),
            lfo_shape: choice("LFO Shape", 0, SHAPES),
            range: choice("Range", 1, RANGES),
            tune: FloatParam::new("Tune", 0.0, FloatRange::Linear { min: -100.0, max: 100.0 })
                .with_unit(" ct").with_value_to_string(formatters::v2s_f32_rounded(0)),
            pitch_mod: amount("Pitch Mod", 0.0),
            width: amount("Pulse Width", 0.0),
            pwm: choice("PWM Source", 1, PWMS),
            pulse: amount("Pulse", 0.0),
            saw: amount("Saw", 0.8),
            sub: amount("Sub Osc", 0.0),
            noise: amount("Noise", 0.0),
            sub_mode: choice("Sub Mode", 0, SUBS),
            cutoff: amount("Cutoff", 0.6),
            resonance: amount("Resonance", 0.1),
            env_amt: amount("Filter Env", 0.2),
            filter_mod: amount("Filter Mod", 0.0),
            key_follow: amount("Key Follow", 0.5),
            vca_mode: choice("VCA Mode", 0, VCAS),
            velocity: amount("Velocity", 0.3),
            trigger: choice("Trigger", 0, TRIGGERS),
            attack: time("Attack", 0.002, 0.0015, 4.0),
            decay: time("Decay", 0.4, 0.002, 10.0),
            sustain: amount("Sustain", 0.6),
            release: time("Release", 0.12, 0.002, 10.0),
            glide_time: time("Glide Time", 0.08, 0.0, 3.0),
            glide_mode: choice("Glide Mode", 0, GLIDES),
            bend_range: IntParam::new("Bend Range", 2, IntRange::Linear { min: 0, max: 12 }).with_unit(" st"),
            volume: amount("Volume", 0.8),
        }
    }
}

/// What the Launchkey's nine faders and eight knobs move, left to right. The ninth fader is the volume.
const FADERS: &[usize] = &[
    Ix::pulse as usize, Ix::saw as usize, Ix::sub as usize, Ix::noise as usize,
    Ix::attack as usize, Ix::decay as usize, Ix::sustain as usize, Ix::release as usize, Ix::volume as usize,
];
const KNOBS: &[usize] = &[
    Ix::cutoff as usize, Ix::resonance as usize, Ix::env_amt as usize, Ix::filter_mod as usize,
    Ix::lfo_rate as usize, Ix::pitch_mod as usize, Ix::width as usize, Ix::glide_time as usize,
];

fn panel() -> Panel {
    use Kind::{Fader, Knob, Switch};
    let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
    let s = |title, (r, g, b), controls| Section { title, accent: Color32::from_rgb(r, g, b), controls };
    let (blue, rust, olive, plum) = ((0x2f, 0x5d, 0x7c), (0xb4, 0x4a, 0x26), (0x5f, 0x6b, 0x35), (0x6d, 0x3f, 0x5b));
    Panel {
        name: "Mono-82",
        tagline: "monophonic synthesizer",
        rows: vec![
            vec![
                s("MODULATOR", plum, vec![c(Ix::lfo_rate, "Rate", Fader), c(Ix::lfo_shape, "Shape", Switch(SHAPES))]),
                s("OSCILLATOR", blue, vec![
                    c(Ix::tune, "Tune", Knob), c(Ix::range, "Range", Switch(RANGES)), c(Ix::pitch_mod, "Mod", Fader),
                    c(Ix::width, "Width", Fader), c(Ix::pwm, "PWM", Switch(PWMS)),
                ]),
                s("MIXER", olive, vec![
                    c(Ix::pulse, "Pulse", Fader), c(Ix::saw, "Saw", Fader), c(Ix::sub, "Sub", Fader),
                    c(Ix::noise, "Noise", Fader), c(Ix::sub_mode, "Sub osc", Switch(SUBS)),
                ]),
            ],
            vec![
                s("FILTER", rust, vec![
                    c(Ix::cutoff, "Freq", Fader), c(Ix::resonance, "Res", Fader), c(Ix::env_amt, "Env", Fader),
                    c(Ix::filter_mod, "Mod", Fader), c(Ix::key_follow, "Key", Fader),
                ]),
                s("ENVELOPE", blue, vec![
                    c(Ix::trigger, "Trigger", Switch(TRIGGERS)), c(Ix::attack, "A", Fader), c(Ix::decay, "D", Fader),
                    c(Ix::sustain, "S", Fader), c(Ix::release, "R", Fader),
                ]),
                s("AMP", olive, vec![c(Ix::vca_mode, "Source", Switch(VCAS)), c(Ix::velocity, "Velo", Fader)]),
                s("PERFORM", plum, vec![
                    c(Ix::glide_mode, "Glide", Switch(GLIDES)), c(Ix::glide_time, "Time", Fader),
                    c(Ix::bend_range, "Bend", Knob), c(Ix::volume, "Volume", Knob),
                ]),
            ],
        ],
        presets: presets::PRESETS,
    }
}

struct Synth {
    params: Arc<SynthParams>,
    /// Same order as `Ix`.
    ptrs: Vec<ParamPtr>,
    shared: Arc<Shared>,
    surface: Surface,
    voice: Voice,
    panel_note: u8,
}

// `ParamPtr`s point into `params`, which this struct keeps alive.
unsafe impl Send for Synth {}

impl Default for Synth {
    fn default() -> Self {
        let params = Arc::new(SynthParams::default());
        let map = params.param_map();
        assert!(map.iter().map(|m| m.0.as_str()).eq(IDS.iter().copied()), "Ix and SynthParams differ in order");
        let ptrs = map.into_iter().map(|m| m.1).collect();
        Self { params, ptrs, shared: Default::default(), surface: Default::default(), voice: Voice::new(48000.0), panel_note: 0xff }
    }
}

impl Synth {
    /// A parameter's playing value in plain units, hardware moves included.
    fn plain(&mut self, i: Ix) -> f32 {
        let i = i as usize;
        // Safety: see `Send` above
        unsafe {
            let v = self.surface.value(&self.shared, i, self.ptrs[i].unmodulated_normalized_value());
            self.ptrs[i].preview_plain(v)
        }
    }

    fn patch(&mut self) -> Patch {
        Patch {
            lfo_hz: self.plain(Ix::lfo_rate),
            lfo_shape: [LfoShape::Triangle, LfoShape::Square, LfoShape::Random, LfoShape::Noise][self.plain(Ix::lfo_shape) as usize & 3],
            range: self.plain(Ix::range) - 1.0,
            tune_cents: self.plain(Ix::tune),
            pitch_mod: self.plain(Ix::pitch_mod),
            width: self.plain(Ix::width),
            pwm: [PwmSource::Lfo, PwmSource::Manual, PwmSource::Env][(self.plain(Ix::pwm) as usize).min(2)],
            pulse: self.plain(Ix::pulse),
            saw: self.plain(Ix::saw),
            sub: self.plain(Ix::sub),
            noise: self.plain(Ix::noise),
            sub_mode: [Sub::Oct1, Sub::Oct2, Sub::Oct2Pulse][(self.plain(Ix::sub_mode) as usize).min(2)],
            cutoff: self.plain(Ix::cutoff),
            resonance: self.plain(Ix::resonance),
            env_amt: self.plain(Ix::env_amt),
            filter_mod: self.plain(Ix::filter_mod),
            key_follow: self.plain(Ix::key_follow),
            vca_gate: self.plain(Ix::vca_mode) > 0.5,
            velocity: self.plain(Ix::velocity),
            trigger: [Trigger::GateTrig, Trigger::Gate, Trigger::Lfo][(self.plain(Ix::trigger) as usize).min(2)],
            env: Adsr {
                attack_s: self.plain(Ix::attack),
                decay_s: self.plain(Ix::decay),
                sustain: self.plain(Ix::sustain),
                release_s: self.plain(Ix::release),
            },
            glide_s: self.plain(Ix::glide_time),
            glide: [Glide::Off, Glide::Auto, Glide::On][(self.plain(Ix::glide_mode) as usize).min(2)],
            bend_range: self.plain(Ix::bend_range),
            volume: self.plain(Ix::volume),
        }
    }

    fn event(&mut self, e: NoteEvent<()>, p: &Patch) {
        match e {
            NoteEvent::NoteOn { note, velocity, .. } => self.voice.note_on(note, velocity, p),
            NoteEvent::NoteOff { note, .. } | NoteEvent::Choke { note, .. } => self.voice.note_off(note, p),
            NoteEvent::MidiPitchBend { value, .. } => self.voice.bend(value * 2.0 - 1.0),
            NoteEvent::MidiCC { channel, cc, value, .. } => {
                let ptrs = &self.ptrs;
                let bound = self.surface.cc(
                    &self.shared, channel, cc, value,
                    |i| unsafe { ptrs[i].unmodulated_normalized_value() },
                    |i| unsafe { ptrs[i].step_count().is_some() },
                );
                match cc {
                    _ if bound => {}
                    1 => self.voice.wheel(value),
                    64 => self.voice.pedal(value >= 0.5, p),
                    120 | 123 => self.voice.all_off(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Default bindings, then the project's own on top.
    fn load_bindings(&self) {
        self.shared.clear_bindings();
        self.shared.bind_profile(&LAUNCHKEY_61, FADERS, KNOBS);
        if let Ok(b) = self.params.bindings.read() {
            for (ch, cc, id) in b.iter() {
                if let Some(i) = IDS.iter().position(|x| x == id) {
                    self.shared.unbind(i);
                    self.shared.bind(*ch, *cc, i); // 0xff ("none") is not bindable, so it stays unbound
                }
            }
        }
    }
}

impl Plugin for Synth {
    const NAME: &'static str = "Mono-82";
    const VENDOR: &'static str = "Dpvy";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout { main_input_channels: None, main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
        AudioIOLayout { main_input_channels: None, main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
    ];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        synth_panel::create(PanelEditor {
            panel: panel(),
            params: self.params.clone(),
            size: self.params.size.clone(),
            bindings: self.params.bindings.clone(),
            preset: self.params.preset.clone(),
            surface: self.shared.clone(),
        })
    }

    fn initialize(&mut self, _: &AudioIOLayout, config: &BufferConfig, ctx: &mut impl InitContext<Self>) -> bool {
        const { assert!(N <= synth_surface::MAX_PARAMS) };
        self.voice = Voice::new(config.sample_rate);
        self.load_bindings();
        ctx.set_latency_samples(synth_dsp::oversample::Decimate2::DELAY.round() as u32);
        true
    }

    fn reset(&mut self) {
        self.voice.all_off();
    }

    fn process(&mut self, buffer: &mut Buffer, _: &mut AuxiliaryBuffers, ctx: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let n = buffer.samples();
        let mut patch = self.patch();

        let key = self.shared.panel_note.load(Relaxed);
        if key != self.panel_note {
            // the new key first, so sliding along the panel's keyboard is legato
            if key != 0xff { self.voice.note_on(key, 0.8, &patch) }
            if self.panel_note != 0xff { self.voice.note_off(self.panel_note, &patch) }
            self.panel_note = key;
        }

        let mut next = ctx.next_event();
        let mut at = 0;
        let out = buffer.as_slice();
        while at < n {
            while let Some(e) = next {
                if e.timing() as usize > at { break }
                self.event(e, &patch);
                patch = self.patch();
                next = ctx.next_event();
            }
            let mut end = (at + 32).min(n);
            if let Some(e) = &next { end = end.min((e.timing() as usize).max(at + 1)) }
            if let Some((first, rest)) = out.split_first_mut() {
                self.voice.render(&patch, &mut first[at..end]);
                for ch in rest { ch[at..end].copy_from_slice(&first[at..end]) }
            }
            at = end;
        }
        self.shared.sounding.store(self.voice.sounding_note().unwrap_or(0xff), Relaxed);
        if self.voice.silent() { ProcessStatus::Normal } else { ProcessStatus::KeepAlive }
    }
}

impl ClapPlugin for Synth {
    const CLAP_ID: &'static str = "dev.dpvy.mono82";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Mono synth in the early-80s style");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}

nih_export_clap!(Synth);
clap_wrapper::export_auv2!();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        let s = Synth::default();
        let mut on_panel: Vec<usize> = panel().rows.iter().flatten().flat_map(|s| &s.controls).map(|c| c.index).collect();
        on_panel.sort();
        assert_eq!(on_panel, (0..N).collect::<Vec<_>>(), "every parameter is on the panel once");
        for p in presets::PRESETS {
            for (id, plain) in p.values {
                let i = IDS.iter().position(|x| x == id).unwrap_or_else(|| panic!("{}: {id}", p.name));
                let back = unsafe { s.ptrs[i].preview_plain(s.ptrs[i].preview_normalized(*plain)) };
                assert!((back - plain).abs() < 1e-2, "{}: {id} {plain} is out of range", p.name);
            }
        }
    }
}
