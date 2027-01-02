//! Vintage Pedalboard: the effects on a board, to play a guitar through. `chain` is the audio thread's part, `rig` is the rest without a window, and
//! `window` shows it.
//! `notes/pedalboard.md` says why it is built this way.

#[cfg(any(windows, test))]
pub mod asio;
pub mod board;
pub mod cable;
pub mod chain;
pub mod follow;
mod guard;
pub mod io;
pub mod levels;
#[cfg(target_os = "macos")]
pub mod mac;
pub mod made_up;
#[cfg(any(windows, test))]
mod number;
pub mod pedals;
mod picture;
mod place;
pub mod rig;
pub mod store;
#[cfg(windows)]
pub mod windows;
pub mod window;
