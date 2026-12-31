//! Sounds of a sampler of the early 1980s: 16,384 samples of 8 bits in 128 segments of 128. Reads audio files (`file`), converts them (`convert`),
//! makes and changes sounds from harmonics or by hand (`make`), has some of its own (`factory`), and shares eight of them with an engine that
//! never waits (`bank`). Nothing here but `Bank`'s reading is for the audio thread.

pub mod bank;
pub mod convert;
pub mod factory;
pub mod file;
pub mod make;
mod text;

pub use bank::Bank;

/// Samples of a segment. One cycle of the note in a segment is in tune.
pub const SEGMENT: usize = 128;
pub const SEGMENTS: usize = 128;
pub const LENGTH: usize = SEGMENT * SEGMENTS;
/// Points in time at which harmonics are drawn, each for 4 segments, and how many harmonics.
pub const TIMES: usize = 32;
pub const HARMONICS: usize = 32;
pub const SLOTS: usize = 8;
/// Longest name of a sound.
pub const NAME: usize = 12;
/// The converter's code for no sound.
pub const ZERO: u8 = 128;
/// Most cycles of the note a segment can have. More would leave a cycle two samples.
pub const CYCLES: u8 = 32;

#[derive(Clone, PartialEq, Debug)]
pub struct Sound {
    pub name: String,
    /// Cycles of the note in a segment.
    pub cycles: u8,
    pub wave: Box<[u8; LENGTH]>,
    /// The wave is made from the harmonics: drawing them makes it again.
    pub drawn: bool,
    /// How loud it is at each point in time, on top of the wave.
    pub energy: [u8; TIMES],
    /// By time, then harmonic.
    pub harmonics: [[u8; HARMONICS]; TIMES],
}

impl Default for Sound {
    fn default() -> Self {
        Self { name: String::new(), cycles: 1, wave: Box::new([ZERO; LENGTH]), drawn: false, energy: [255; TIMES], harmonics: [[0; HARMONICS]; TIMES] }
    }
}

/// A name as a sound may have it: capitals, digits and a few signs.
pub fn tidy_name(name: &str) -> String {
    let ok = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || " -+.#&'".contains(c);
    name.trim().to_ascii_uppercase().chars().map(|c| if ok(c) { c } else { ' ' }).take(NAME).collect::<String>().trim().into()
}

/// One of 255 steps either side of nothing, from -1..1.
pub fn code(x: f32) -> u8 {
    debug_assert!(x.is_finite());
    (ZERO as f32 + (x * 127.0).round().clamp(-127.0, 127.0)) as u8
}
pub fn level(code: u8) -> f32 {
    (code as f32 - ZERO as f32) / 127.0
}

/// The seconds of processor time that something takes on this thread, at the least of three goes: a busy computer makes everything late, but hardly dearer.
#[cfg(all(test, unix))]
fn processor_time<T>(mut f: impl FnMut() -> T) -> f64 {
    let now = || {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }, 0);
        t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9
    };
    (0..3).map(|_| { let from = now(); std::hint::black_box(f()); now() - from }).fold(f64::MAX, f64::min)
}
