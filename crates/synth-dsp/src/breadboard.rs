//! A circuit that is changed while it sounds. [`List`] is the circuit as data: named parts between named nets, from which the sound, a drawing and a page can all be
//! made. A [`Change`] gives a part another value or type, takes it out, bridges it, moves one of its ends or adds a new one. [`Board`] keeps the changes, and
//! builds and tries out what comes of them, away from the audio thread. [`Player`] has the sound, and goes over from one circuit to the next.
//! A plug-in has a [`Workbench`]: what its project keeps, what its window shows and undoes, and a thread for the board.
//!
//! What can't be played never reaches the sound: the last good circuit goes on, and a [`Fault`] names the part. `notes/live-circuits.md` has the design.

mod build;
mod list;
mod play;
mod types;
mod workbench;

pub use build::{CEILING, Fault, Report, Why};
pub use list::{Change, Changes, GROUND, Kind, Left, List, Part, part, read_changes, write_changes};
pub use play::{Board, Looked, Player};
pub use workbench::{Said, Shown, Turns, Workbench};
pub use types::{CHANNELS, CHIPS, Channel, Chip, DIODES, Diode, TRANSISTORS, Transistor};

#[cfg(test)]
mod tests;
