// What the LinnDrum holds: its sounds, and for each which channel, tuning, output and key are its own. (Not a `//!`, because synth-kit's tests include
// this file.)

use synth_kit::{Fade, Filter, Machine, Sound};

macro_rules! memory {
    ($name:literal) => { include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugins/druml82/sounds/", $name, ".bin")) };
}
/// The clock that eight of the sounds share, and its tuning control, a trimmer inside.
const SHARED: f32 = 24_920.0;
pub const TRIMMER: usize = 6;
const KICK: Filter = Filter::Sweep(1_400.0, 100_000.0);
const TOM: Filter = Filter::Sweep(650.0, 46_000.0);
const SNARE: Filter = Filter::Pole(23_700.0);
/// The output stage's pole.
const STAGE: f32 = 15_900.0;

/// `circuit`: the ones with the same number stop each other.
#[allow(clippy::too_many_arguments)]
const fn on(strip: usize, name: &'static str, codes: &'static [u8], clock: f32, filter: Filter, tune: usize, circuit: u8, out: usize, key: u8) -> Sound {
    Sound { name, codes, clock, filter, fade: Fade::None, strip, tune, circuit, out, key }
}
const fn fading(s: Sound, fade: Fade) -> Sound {
    Sound { fade, ..s }
}

/// The key of each row's drum, after the accents.
pub const ROWS: [u8; 16] = [36, 38, 37, 39, 42, 46, 43, 47, 50, 51, 49, 56, 70, 54, 64, 62];
/// The two hi-hats share a memory, as do the three toms.
pub static MACHINE: Machine = Machine::new(&[
    on(0, "Bass", memory!("kick"), 25_600.0, KICK, TRIMMER, 0, 0, 36),
    on(1, "Snare", memory!("snare"), 23_290.0, SNARE, 0, 1, 1, 38),
    on(1, "Snare, chip 2", memory!("snare-2"), 23_290.0, SNARE, 0, 1, 1, 38),
    on(2, "Sidestick", memory!("sidestick"), 20_790.0, SNARE, 0, 1, 2, 37),
    fading(on(3, "Closed Hihat", memory!("hat"), SHARED, Filter::None, TRIMMER, 2, 3, 42), Fade::Knob),
    fading(on(3, "Open Hihat", memory!("hat"), SHARED, Filter::None, TRIMMER, 2, 3, 46), Fade::Slow),
    on(4, "Hi Tom", memory!("tom"), 30_890.0, TOM, 1, 3, 4, 50),
    on(5, "Mid Tom", memory!("tom"), 22_420.0, TOM, 2, 3, 5, 47),
    on(6, "Lo Tom", memory!("tom"), 14_715.0, TOM, 3, 3, 6, 43),
    on(7, "Ride", memory!("ride"), SHARED, Filter::None, TRIMMER, 4, 7, 51),
    on(8, "Crash", memory!("crash"), SHARED, Filter::None, TRIMMER, 5, 8, 49),
    on(9, "Cabasa", memory!("cabasa"), SHARED, Filter::None, TRIMMER, 6, 10, 70),
    on(10, "Tambourine", memory!("tambourine"), SHARED, Filter::None, TRIMMER, 7, 11, 54),
    on(11, "Hi Conga", memory!("conga-high"), 41_990.0, TOM, 4, 3, 13, 62),
    on(12, "Lo Conga", memory!("conga-low"), 25_860.0, TOM, 5, 3, 13, 64),
    on(13, "Cowbell", memory!("cowbell"), SHARED, Filter::None, TRIMMER, 8, 12, 56),
    on(14, "Claps", memory!("clap"), SHARED, Filter::None, TRIMMER, 9, 9, 39),
], &ROWS, Some(STAGE));
