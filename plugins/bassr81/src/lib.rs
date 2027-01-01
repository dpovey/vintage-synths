//! Bass-R81, a bass synth with a step sequencer, based on the TB-303: parameters, the panel's layout, and the glue between host,
//! hardware and voice.

mod circuits;
mod voice;

use nih_plug::prelude::*;
use synth_dsp::{pattern::{Pattern, STEPS, Step, Time}, unit::Cents};
use synth_panel::{Color32, Control, Kind, Panel, Section, Writer, plated};
use synth_plugin::{Instrument, settings::*};
use voice::{Mode, Patch, Voice};

/// How long a step is, as a note of the song and in beats.
const RATES: &[&str] = &["1/8", "1/8T", "1/16", "1/16T", "1/32"];
const BEATS: [f64; 5] = [0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125];
const NOTES: &[&str] = &["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B", "C'"];
/// The first is the default, so that pushing a lit button puts it out.
const OCTAVES: &[&str] = &["Middle", "Up", "Down"];

impl Position for Mode {
    const ALL: &'static [Self] = &[Self::Keys, Self::HeldKey, Self::Song];
}

synth_plugin::settings! {
    struct Controls {
        wave: bool = either("Waveform", false, &["Saw", "Square"]),
        tuning: Cents = cents("Tuning", 700.0),
        cutoff: f32 = amount("Cut Off Freq", 0.4),
        resonance: f32 = amount("Resonance", 0.5),
        env_mod: f32 = amount("Env Mod", 0.5),
        decay: f32 = amount("Decay", 0.4),
        accent: f32 = amount("Accent", 0.5),
        volume: f32 = amount("Volume", 0.8),
        tempo: f32 = FloatParam::new("Tempo", 120.0, FloatRange::Linear { min: 40.0, max: 300.0 }).with_unit(" BPM").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        rate: usize = pick("Step", 2, RATES),
        mode: Mode = choice("Mode", Mode::Keys, &["Keys", "Held Key", "Song"]),
        run: bool = button("Run", false),
        last: usize = IntParam::new("Steps", STEPS as i32, IntRange::Linear { min: 1, max: STEPS as i32 }).into(),
        /// Whether the host is told how late the circuit's notes start, and so plays them that much earlier.
        latency: bool = either("Report Latency", true, &["Off", "On"]),
    }
    with { steps: [Written; STEPS] = steps }
    for {
        1: "Step 1" in "Step 1", 2: "Step 2" in "Step 2", 3: "Step 3" in "Step 3", 4: "Step 4" in "Step 4",
        5: "Step 5" in "Step 5", 6: "Step 6" in "Step 6", 7: "Step 7" in "Step 7", 8: "Step 8" in "Step 8",
        9: "Step 9" in "Step 9", 10: "Step 10" in "Step 10", 11: "Step 11" in "Step 11", 12: "Step 12" in "Step 12",
        13: "Step 13" in "Step 13", 14: "Step 14" in "Step 14", 15: "Step 15" in "Step 15", 16: "Step 16" in "Step 16",
    }
    /// A step as the panel writes it.
    struct Written(step, Of) {
        note: usize = pick(&format!("{step} Note"), 0, NOTES),
        octave: usize = pick(&format!("{step} Octave"), 0, OCTAVES),
        accent: bool = button(&format!("{step} Accent"), false),
        slide: bool = button(&format!("{step} Slide"), false),
        time: Time = choice(&format!("{step} Time"), Time::Rest, &["Rest", "Note", "Tie"]),
    }
}

fn steps(read: &mut dyn FnMut(usize) -> f32) -> [Written; STEPS] {
    std::array::from_fn(|n| Written::of(|i| read(Written::at(n, i))))
}

/// How the panel's buttons and its step editor reach the pattern.
static WRITER: Writer = Writer {
    open: 862, steps: Written::at(0, Of::note as usize), last: Ix::last as usize, run: Ix::run as usize, mode: Ix::mode as usize, names: NOTES,
};

struct BassR81;

impl Instrument for BassR81 {
    const NAME: &'static str = "Bass-R81";
    const CLAP_ID: &'static str = "dev.dpvy.bass81";
    const DESCRIPTION: &'static str = "Bass synth with a step sequencer, based on the Roland TB-303";
    const IDS: &'static [&'static str] = IDS;
    const ADDED: &'static [&'static str] = &["fx_pitch", "fx_pitch_left", "fx_pitch_right", "fx_pitch_delay", "fx_pitch_repeats", "fx_pitch_mix", "latency"];
    const KEPT: &'static [usize] = &[Ix::latency as usize];
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    // the original has eight knobs and no faders, so the first eight faders move the same things as the knobs
    const FADERS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::env_mod as usize, Ix::decay as usize, Ix::accent as usize,
        Ix::tuning as usize, Ix::tempo as usize, Ix::last as usize, Ix::volume as usize,
    ];
    const RUN: Option<usize> = Some(Ix::run as usize);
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
            .place(250.0, 62.0, c(Ix::latency, "Report latency", Slide(&[("Off", 0), ("On", 1)])))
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
            let c = |of: Of, label, kind| Control { index: Written::at(i, of as usize), label, kind };
            s = s.place(x, 688.0, c(Of::note, "Note", Column(NOTES)))
                .place(x, 772.0, c(Of::octave, "Octave", Choice(&[("Up", 1), ("Down", 2)])))
                .place(x, 793.0, c(Of::accent, "Accent", Button))
                .place(x, 814.0, c(Of::slide, "Slide", Button))
                .place(x, 835.0, c(Of::time, "Time", Choice(&[("~note", 1), ("~tie", 2), ("~rest", 0)])));
        }
        Panel { name: "Bass-R81", tagline: "bass line synthesizer", size: (1200, 590), style: plated(&WRITER), rows: vec![vec![s]] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let steps = c.steps.map(|s| Step { note: s.note.min(12) as i8 + [0, 12, -12][s.octave.min(2)], accent: s.accent, slide: s.slide, time: s.time });
        Patch {
            tuning: c.tuning,
            square: c.wave,
            cutoff: c.cutoff,
            resonance: c.resonance,
            env_mod: c.env_mod,
            decay: c.decay,
            accent: c.accent,
            volume: c.volume,
            tempo: c.tempo,
            mode: c.mode,
            run: c.run,
            reported: c.latency,
            pattern: Pattern { steps, len: c.last.clamp(1, STEPS), beats: BEATS[c.rate.min(4)] },
        }
    }
}

synth_plugin::export!(BassR81);

#[cfg(test)]
#[test]
fn panel_and_presets_name_real_parameters() {
    synth_plugin::Synth::<BassR81>::check_panel_and_presets();
}
