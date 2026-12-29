//! Mistakes that don't compile. Each stands after the same code without it, because a test that must not compile would also pass for a
//! reason that has nothing to do with the mistake. Stable Rust reads the error codes here but doesn't compare them; nightly does.
//!
//! # Units, rates and the order of controls
//! A filter that runs twice as fast as the host, as it should:
//! ```
//! use synth_dsp::{oversample::Decimate2, unit::*};
//! use synth_parts::filter::MonoM70;
//! let (rate, mut filter, mut half) = (Rate::host(48000.0), MonoM70::default(), Decimate2::default());
//! let y: f32 = half.halve(rate.twice(|twice, _| filter.run(1.0, Hz(400.0), 0.5, twice)));
//! ```
//! The wrong unit, a cutoff in semitones:
//! ```compile_fail,E0308
//! use synth_dsp::{oversample::Decimate2, unit::*};
//! use synth_parts::filter::MonoM70;
//! let (rate, mut filter, mut half) = (Rate::host(48000.0), MonoM70::default(), Decimate2::default());
//! let y: f32 = half.halve(rate.twice(|twice, _| filter.run(1.0, Semis(400.0), 0.5, twice)));
//! ```
//! Cutoff and resonance swapped:
//! ```compile_fail,E0308
//! use synth_dsp::{oversample::Decimate2, unit::*};
//! use synth_parts::filter::MonoM70;
//! let (rate, mut filter, mut half) = (Rate::host(48000.0), MonoM70::default(), Decimate2::default());
//! let y: f32 = half.halve(rate.twice(|twice, _| filter.run(1.0, 0.5, Hz(400.0), twice)));
//! ```
//! The wrong rate, the host's:
//! ```compile_fail,E0308
//! use synth_dsp::{oversample::Decimate2, unit::*};
//! use synth_parts::filter::MonoM70;
//! let (rate, mut filter, mut half) = (Rate::host(48000.0), MonoM70::default(), Decimate2::default());
//! let y: f32 = half.halve(rate.twice(|twice, _| filter.run(1.0, Hz(400.0), 0.5, rate)));
//! ```
//! Its two samples taken for one of the host's:
//! ```compile_fail,E0308
//! use synth_dsp::{oversample::Decimate2, unit::*};
//! use synth_parts::filter::MonoM70;
//! let (rate, mut filter, mut half) = (Rate::host(48000.0), MonoM70::default(), Decimate2::default());
//! let y: f32 = rate.twice(|twice, _| filter.run(1.0, Hz(400.0), 0.5, twice));
//! ```
//!
//! An oscillator:
//! ```
//! use synth_dsp::{unit::*, vco::Vco};
//! let (rate, mut osc) = (Rate::host(48000.0), Vco::default());
//! rate.twice(|twice, _| osc.run(Hz(440.0) / twice, 0.5, None).saw);
//! ```
//! Its step worked out for the host's rate, which would play an octave high:
//! ```compile_fail,E0308
//! use synth_dsp::{unit::*, vco::Vco};
//! let (rate, mut osc) = (Rate::host(48000.0), Vco::default());
//! rate.twice(|twice, _| osc.run(Hz(440.0) / rate, 0.5, None).saw);
//! ```
//!
//! An interval added to a key:
//! ```
//! use synth_dsp::unit::*;
//! let third = Pitch(60.0) + Semis(4.0);
//! ```
//! A key added to a key:
//! ```compile_fail,E0277
//! use synth_dsp::unit::*;
//! let third = Pitch(60.0) + Pitch(4.0);
//! ```
//!
//! A parameter:
//! ```
//! use synth_dsp::unit::*;
//! use synth_plugin::settings::*;
//! let glide: Setting<Secs> = time("Glide", 0.0, 0.0, 5.0, 4.0);
//! ```
//! A time shown and saved as a frequency:
//! ```compile_fail,E0308
//! use synth_dsp::unit::*;
//! use synth_plugin::settings::*;
//! let glide: Setting<Secs> = hertz("Glide", 0.0, 0.0, 5.0, 4.0);
//! ```
//! As a switch:
//! ```compile_fail,E0277
//! use synth_dsp::unit::*;
//! use synth_plugin::settings::*;
//! let glide: Setting<Secs> = choice("Glide", Secs(0.0), &["Off"]);
//! ```
//!
//! Smoothed controls, which are named, so that their order doesn't matter:
//! ```
//! use synth_dsp::{smoothed, smoothed::Smoothed};
//! smoothed! { struct Knobs { cutoff: f32, emphasis: f32 } }
//! let k = Smoothed::new(48000.0).next(&Knobs { emphasis: 0.1, cutoff: 0.5 });
//! assert_eq!((k.cutoff, k.emphasis), (0.5, 0.1));
//! ```
//! One left out:
//! ```compile_fail,E0063
//! use synth_dsp::{smoothed, smoothed::Smoothed};
//! smoothed! { struct Knobs { cutoff: f32, emphasis: f32 } }
//! let k = Smoothed::new(48000.0).next(&Knobs { cutoff: 0.5 });
//! assert_eq!((k.cutoff, k.emphasis), (0.5, 0.1));
//! ```
