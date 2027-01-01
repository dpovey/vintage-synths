//! The distortion pedal's sound path, part by part, as `rat` plays it: a chip that is asked to amplify 2300 times, two diodes that clip what comes out, a filter
//! of one pot and one capacitor, and a transistor that follows. `notes/drive-pc79.md` says where each value is from.
use crate::{breadboard::List, parts::Parts};

#[path = "rat_written.rs"]
pub(crate) mod written;

/// The circuit that sounds is made from it, and so can a page or a modified one be. Its pots are DISTORTION and FILTER, in this order; what is left of them in ohms is what counts.
pub fn parts() -> List {
    List::of(&Parts::read(include_str!("../../../../circuits/drivepc79/sound.txt")), "IN", "OUT")
}
