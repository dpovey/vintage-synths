//! Vintage Pedalboard: the effects on a board, to play a guitar through. `chain` is the audio thread's part, `rig` is the rest.
//! `notes/pedalboard.md` says why it is built this way.

pub mod chain;
mod guard;
pub mod io;
pub mod levels;
#[cfg(target_os = "macos")]
pub mod mac;
pub mod made_up;
pub mod pedals;
pub mod rig;
pub mod store;
