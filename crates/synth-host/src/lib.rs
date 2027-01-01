//! What a program needs to play our plug-ins without a DAW: the app does it with the synths. `notes/app.md` says how and why.

pub mod clap;
pub mod embed;
pub mod files;
pub mod midi;
#[cfg(feature = "trials")]
pub mod trials;
