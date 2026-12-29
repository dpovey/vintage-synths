//! Bass-R81, a bass synth with a step sequencer, based on the TB-303: parameters, the panel's layout, and the glue between host,
//! hardware and voice.

mod voice;

use nih_plug::prelude::*;
use synth_dsp::pattern::{Pattern, STEPS, Step, Time};
use synth_panel::{Color32, Control, Kind, Panel, Section, Writer, plated};
use synth_plugin::{Instrument, controls::*};
use voice::{Mode, Patch, Voice};

synth_plugin::params!(
    wave, tuning, cutoff, resonance, env_mod, decay, accent, volume, tempo, rate, mode, run, last,
    note_1, octave_1, accent_1, slide_1, time_1,
    note_2, octave_2, accent_2, slide_2, time_2,
    note_3, octave_3, accent_3, slide_3, time_3,
    note_4, octave_4, accent_4, slide_4, time_4,
    note_5, octave_5, accent_5, slide_5, time_5,
    note_6, octave_6, accent_6, slide_6, time_6,
    note_7, octave_7, accent_7, slide_7, time_7,
    note_8, octave_8, accent_8, slide_8, time_8,
    note_9, octave_9, accent_9, slide_9, time_9,
    note_10, octave_10, accent_10, slide_10, time_10,
    note_11, octave_11, accent_11, slide_11, time_11,
    note_12, octave_12, accent_12, slide_12, time_12,
    note_13, octave_13, accent_13, slide_13, time_13,
    note_14, octave_14, accent_14, slide_14, time_14,
    note_15, octave_15, accent_15, slide_15, time_15,
    note_16, octave_16, accent_16, slide_16, time_16,
);

#[derive(Params)]
struct SynthParams {
    #[id = "wave"] wave: IntParam,
    #[id = "tuning"] tuning: FloatParam,
    #[id = "cutoff"] cutoff: FloatParam,
    #[id = "resonance"] resonance: FloatParam,
    #[id = "env_mod"] env_mod: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "accent"] accent: FloatParam,
    #[id = "volume"] volume: FloatParam,
    #[id = "tempo"] tempo: FloatParam,
    #[id = "rate"] rate: IntParam,
    #[id = "mode"] mode: IntParam,
    #[id = "run"] run: IntParam,
    #[id = "last"] last: IntParam,
    #[nested(array, group = "Step")] steps: [StepParams; STEPS],
}
/// Ids get the step's number: `note_1`.
#[derive(Params)]
struct StepParams {
    #[id = "note"] note: IntParam,
    #[id = "octave"] octave: IntParam,
    #[id = "accent"] accent: IntParam,
    #[id = "slide"] slide: IntParam,
    #[id = "time"] time: IntParam,
}
/// How many parameters a step has.
const EACH: usize = 5;

const WAVES: &[&str] = &["Saw", "Square"];
/// How long a step is, as a note of the song and in beats.
const RATES: &[&str] = &["1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 5] = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
const MODES: &[&str] = &["Keys", "Held Key", "Song"];
const NOTES: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C'"];
/// The first is the default, so that pushing a lit button puts it out.
const OCTAVES: &[&str] = &["Middle", "Up", "Down"];
const TIMES: &[&str] = &["Rest", "Note", "Tie"];

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            wave: choice("Waveform", 0, WAVES),
            tuning: cents("Tuning", 700.0),
            cutoff: amount("Cut Off Freq", 0.4),
            resonance: amount("Resonance", 0.5),
            env_mod: amount("Env Mod", 0.5),
            decay: amount("Decay", 0.4),
            accent: amount("Accent", 0.5),
            volume: amount("Volume", 0.8),
            tempo: FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)),
            rate: choice("Step", 2, RATES),
            mode: choice("Mode", 0, MODES),
            run: button("Run", false),
            last: IntParam::new("Steps", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }),
            steps: std::array::from_fn(|i| {
                let name = |what: &str| format!("Step {} {what}", i + 1);
                StepParams {
                    note: choice(&name("Note"), 0, NOTES),
                    octave: choice(&name("Octave"), 0, OCTAVES),
                    accent: button(&name("Accent"), false),
                    slide: button(&name("Slide"), false),
                    time: choice(&name("Time"), 0, TIMES),
                }
            }),
        }
    }
}

/// How the panel's buttons and its step editor reach the pattern.
static WRITER: Writer = Writer {
    open: 862, steps: Ix::note_1 as usize, last: Ix::last as usize, run: Ix::run as usize, mode: Ix::mode as usize, names: NOTES,
};

struct BassR81;

impl Instrument for BassR81 {
    const NAME: &'static str = "Bass-R81";
    const CLAP_ID: &'static str = "dev.dpvy.bass81";
    const DESCRIPTION: &'static str = "Bass synth with a step sequencer, based on the Roland TB-303";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    // the original has eight knobs and no faders, so the first eight faders move the same things as the knobs
    const FADERS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_mod as usize, Ix::decay as usize, Ix::accent as usize,
        Ix::tuning as usize, Ix::tempo as usize, Ix::last as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_mod as usize, Ix::decay as usize, Ix::accent as usize,
        Ix::tuning as usize, Ix::tempo as usize, Ix::last as usize,
    ];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{Button, Cap, Choice, Column, Knob, Rotary, Silver, Slide, Value};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let red = Color32::from_rgb(0xe0, 0x2a, 0x20);
        let mut s = Section::new("", red, vec![]).at(0.0, 0.0, 1200.0, 590.0)
            .place(162.0, 62.0, c(Ix::wave, "Waveform", Slide(&[("~saw", 0), ("~square", 1)])))
            .place(359.0, 73.0, c(Ix::tuning, "Tuning", Knob))
            .place(447.0, 73.0, c(Ix::cutoff, "Cut off freq", Knob))
            .place(535.0, 73.0, c(Ix::resonance, "Resonance", Knob))
            .place(623.0, 73.0, c(Ix::env_mod, "Env mod", Knob))
            .place(711.0, 73.0, c(Ix::decay, "Decay", Knob))
            .place(799.0, 73.0, c(Ix::accent, "Accent", Knob))
            .place(181.0, 216.0, c(Ix::tempo, "Tempo", Silver(false)))
            .place(357.0, 216.0, c(Ix::rate, "Step", Rotary(RATES)))
            .place(535.0, 216.0, c(Ix::mode, "Mode", Rotary(&["Keys", "Held key", "Song"])))
            .place(1040.0, 216.0, c(Ix::volume, "Volume", Silver(true)))
            .place(90.0, 451.0, c(Ix::run, "Run/Stop", Cap(red)))
            .light(90.0, 411.0)
            .place(1132.0, 634.0, c(Ix::last, "Steps", Value));
        for i in 0..STEPS {
            let x = 110.0 + 60.0 * (i as f32 + 0.5);
            let c = |k: usize, label, kind| Control { index: Ix::note_1 as usize + EACH * i + k, label, kind };
            s = s.place(x, 688.0, c(0, "Note", Column(NOTES)))
                .place(x, 772.0, c(1, "Octave", Choice(&[("Up", 1), ("Down", 2)])))
                .place(x, 793.0, c(2, "Accent", Button))
                .place(x, 814.0, c(3, "Slide", Button))
                .place(x, 835.0, c(4, "Time", Choice(&[("~note", 1), ("~tie", 2), ("~rest", 0)])));
        }
        Panel { name: "Bass-R81", tagline: "bass line synthesizer", size: (1200, 590), style: plated(&WRITER), rows: vec![vec![s]] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let steps = std::array::from_fn(|i| {
            let mut v = |k: usize| read(Ix::note_1 as usize + EACH * i + k);
            Step {
                note: v(0).clamp(0.0, 12.0) as i8 + [0, 12, -12][(v(1) as usize).min(2)],
                accent: v(2) > 0.5,
                slide: v(3) > 0.5,
                time: [Time::Rest, Time::Note, Time::Tie][(v(4) as usize).min(2)],
            }
        });
        let mut v = |i: Ix| read(i as usize);
        Patch {
            tuning_cents: v(Ix::tuning),
            square: v(Ix::wave) > 0.5,
            cutoff: v(Ix::cutoff),
            resonance: v(Ix::resonance),
            env_mod: v(Ix::env_mod),
            decay: v(Ix::decay),
            accent: v(Ix::accent),
            volume: v(Ix::volume),
            tempo: v(Ix::tempo),
            mode: [Mode::Keys, Mode::HeldKey, Mode::Song][(v(Ix::mode) as usize).min(2)],
            run: v(Ix::run) > 0.5,
            pattern: Pattern { steps, len: (v(Ix::last) as usize).clamp(1, STEPS), beats: BEATS[(v(Ix::rate) as usize).min(4)] },
        }
    }
}

synth_plugin::export!(BassR81);

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    synth_plugin::Synth::<BassR81>::check_panel_and_presets();
}
