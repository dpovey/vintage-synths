// What the DMX holds: its sounds, and for each which card, output and key are its own. (Not a `//!`, because synth-kit's tests include this file.)

use synth_kit::{Fade, Filter, Machine, Sound, semis};

macro_rules! memory {
    ($name:literal) => { include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugins/drumob80/sounds/", $name, ".bin")) };
}
/// Values a second.
const CLOCK: f32 = 24_000.0;
/// Semitones that a tom card's second and third button are below its first, by the resistors on the card.
const SECOND: f32 = -2.81;
const THIRD: f32 = -5.27;

/// `card`: its fader, pan and tuning, and what it stops.
const fn on(card: usize, name: &'static str, codes: &'static [u8], clock: f32, filter: Filter, out: usize, key: u8) -> Sound {
    Sound { name, codes, clock, filter, fade: Fade::None, strip: card, tune: card, circuit: card as u8, out, key }
}

use Filter::{Bright, Dark};
/// The key of each row's drum, after the accents.
pub const ROWS: [u8; 18] = [36, 38, 37, 39, 42, 46, 43, 47, 50, 51, 49, 56, 70, 54, 64, 62, 75, 65];
pub static MACHINE: Machine = Machine::new(&[
    on(0, "Bass", memory!("kick"), CLOCK, Dark, 0, 36),
    on(1, "Snare", memory!("snare"), CLOCK, Bright, 1, 38),
    on(2, "Closed Hi-Hat", memory!("hat-closed"), CLOCK, Bright, 3, 42),
    on(2, "Accent Hi-Hat", memory!("hat-accent"), CLOCK, Bright, 3, 44),
    on(2, "Open Hi-Hat", memory!("hat-open"), CLOCK, Bright, 3, 46),
    on(3, "Tom 1", memory!("tom-high"), CLOCK, Dark, 4, 50),
    on(3, "Tom 2", memory!("tom-high"), CLOCK * semis(SECOND), Dark, 4, 48),
    on(3, "Tom 3", memory!("tom-high"), CLOCK * semis(THIRD), Dark, 5, 47),
    on(4, "Tom 4", memory!("tom-mid"), CLOCK, Dark, 5, 45),
    on(4, "Tom 5", memory!("tom-mid"), CLOCK * semis(SECOND), Dark, 6, 43),
    on(4, "Tom 6", memory!("tom-low"), CLOCK, Dark, 6, 41),
    on(5, "Ride", memory!("ride"), CLOCK, Bright, 7, 51),
    on(5, "Crash", memory!("crash"), CLOCK, Bright, 8, 49),
    on(6, "Tambourine", memory!("tambourine"), CLOCK, Bright, 11, 54),
    on(6, "Rimshot", memory!("rimshot"), CLOCK, Bright, 2, 37),
    on(7, "Shaker", memory!("shaker"), CLOCK, Bright, 10, 70),
    on(7, "Claps", memory!("clap"), CLOCK, Bright, 9, 39),
    on(8, "Cowbell", memory!("cowbell"), CLOCK, Bright, 12, 56),
    on(8, "Clave High", memory!("clave-high"), CLOCK, Bright, 13, 75),
    on(8, "Clave Low", memory!("clave-low"), CLOCK, Bright, 13, 77),
    on(9, "Conga High", memory!("conga-high"), CLOCK, Bright, 14, 62),
    on(9, "Conga Low", memory!("conga-low"), CLOCK, Bright, 14, 64),
    on(9, "Timbale", memory!("timbale"), CLOCK, Bright, 15, 65),
], &ROWS, None);
