//! Plays any of the synths without a DAW: a window to pick one, sound out, MIDI in, and the settings kept between runs.
//! `notes/app.md` says how it hosts the synths and why.

pub mod audio;
pub mod keys;
pub mod menu;
pub mod rack;
pub mod settings;
pub mod synths;
pub mod window;

pub use synth_host::{clap, embed, midi};
