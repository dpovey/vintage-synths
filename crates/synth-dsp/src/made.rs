//! Parts that take long to make, because their circuits have to come to rest first: made once for a sample rate, and copied for every other voice,
//! plug-in and loaded project.

use std::sync::Mutex;

/// One for each kind of part, as a `static` beside whatever makes it. What is kept goes by the rate alone, so all else that the part depends on has to be fixed as the
/// plug-in is compiled: its drawing, a list from `circuits` by `include_str!`. `at` takes a plain function of the rate, which can't bring anything else along:
/// ```
/// use synth_dsp::made::Made;
/// static MADE: Made<Vec<f32>> = Made::new();
/// let part = MADE.at(48000.0, |rate| vec![rate, 470e3]);
/// ```
/// A circuit that can have other parts while the plug-in runs, as one that is read from a list or a `breadboard::Board` has, must not be kept, and that doesn't compile:
/// ```compile_fail,E0308
/// use synth_dsp::made::Made;
/// static MADE: Made<Vec<f32>> = Made::new();
/// let ohms = 470e3;
/// let part = MADE.at(48000.0, |rate| vec![rate, ohms]);
/// ```
/// Nor may the function read a setting that changes from a `static`, which the compiler doesn't see.
///
/// A copy goes its own way, whatever its knobs or an edit make of it, so the part may hold nothing that its copies share and change; `bench::copies_are_fresh` shows
/// that for a part.
///
/// What is kept is never freed: one part for each of the last `RATES` rates, however many copies there are, and where a host unloads the plug-in's library and
/// loads it again, once more for each time.
pub struct Made<T>(Mutex<Vec<(u32, T)>>);

/// 48 kHz, at which every synth is made before the host gives it a rate, and one rate more, each with the steps of a drum machine: two, four, and eight for a bounce.
const RATES: usize = 6;

impl<T: Clone> Made<T> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self { Self(Mutex::new(Vec::new())) }
    /// The part as `make` makes it at this rate. It takes memory and may have to wait for another thread, as `make` itself would take long: not for the audio
    /// thread.
    pub fn at(&self, rate: f32, make: fn(f32) -> T) -> T {
        ask();
        // one that panicked while it was made isn't in the list
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, part)) = all.iter().find(|(r, _)| *r == rate.to_bits()) { return part.clone() }
        let part = make(rate);
        if all.len() == RATES { all.remove(0); }
        all.push((rate.to_bits(), part.clone()));
        part
    }
}

#[cfg(debug_assertions)]
thread_local!(static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
/// Counted by all that keep what takes long to make: a `Made`, and `rested`.
pub(crate) fn ask() {
    #[cfg(debug_assertions)]
    ASKED.set(ASKED.get() + 1);
}
/// How often this thread has asked a `Made` or `rested` for a part, for a test that the audio thread doesn't. It says nothing of other locks, such as the one on `resample`'s
/// filters, which is taken only as a synth is made.
#[cfg(debug_assertions)]
pub fn asked() -> usize { ASKED.get() }

// `asked` is only there in a debug build
#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    #[test]
    fn each_rate_has_its_own_and_is_made_once() {
        static MADE: Made<Vec<f32>> = Made::new();
        thread_local!(static TIMES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
        let before = asked();
        for rate in [44100.0, 48000.0, 44100.0, 48000.0, 96000.0] {
            let mut part = MADE.at(rate, |rate| { TIMES.set(TIMES.get() + 1); vec![rate] });
            assert_eq!(part, [rate]);
            // what becomes of one is nothing to the next
            part[0] = 0.0;
        }
        assert_eq!((TIMES.get(), asked() - before), (3, 5));
        for rate in 0..100 { MADE.at(rate as f32, |rate| vec![rate]); }
        assert_eq!(MADE.0.lock().unwrap().len(), RATES);
    }
    /// One that panics as it is made is made again when it is next asked for, and what was there before is still there.
    #[test]
    fn a_panic_spoils_nothing() {
        static MADE: Made<Vec<f32>> = Made::new();
        MADE.at(1.0, |rate| vec![rate]);
        assert!(std::thread::spawn(|| MADE.at(2.0, |_| panic!("on purpose"))).join().is_err());
        assert_eq!(MADE.at(1.0, |_| unreachable!()), [1.0]);
        assert_eq!(MADE.at(2.0, |rate| vec![rate]), [2.0]);
    }
    /// Threads that ask at once, for more rates than are kept, each get the part of their own rate; and for one rate it is made once.
    #[test]
    fn many_ask_at_once() {
        use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
        static MADE: Made<Vec<f32>> = Made::new();
        static TIMES: AtomicUsize = AtomicUsize::new(0);
        let slow = |rate: f32| { TIMES.fetch_add(1, Relaxed); std::thread::sleep(std::time::Duration::from_millis(2)); vec![rate; 100] };
        std::thread::scope(|s| for _ in 0..8 { s.spawn(|| assert_eq!(MADE.at(7.0, slow), [7.0; 100])); });
        assert_eq!(TIMES.load(Relaxed), 1);
        std::thread::scope(|s| for k in 0..8 {
            s.spawn(move || for i in 0..100 {
                let rate = ((i * (k + 1)) % 7) as f32;
                let mut part = MADE.at(rate, slow);
                assert_eq!(part, [rate; 100]);
                part.fill(-1.0);
            });
        });
        assert!(MADE.0.lock().unwrap().len() <= RATES);
    }
    /// A drum machine opens at 48 kHz, is given the host's 44.1 kHz and renders ahead once. The next to open finds all that it needs.
    #[test]
    fn a_bounce_leaves_what_the_next_one_needs() {
        use crate::stepped::{Machine, Stepped};
        use std::cell::Cell;
        thread_local!(static TIMES: Cell<usize> = const { Cell::new(0) });
        struct Kit;
        impl Machine for Kit {
            fn new(sr: f32) -> Self {
                static MADE: Made<()> = Made::new();
                MADE.at(sr, |_| TIMES.set(TIMES.get() + 1));
                Self
            }
            fn settle(&mut self) {}
        }
        let open = |bounce| {
            let _ = Stepped::<Kit, 1>::new(48000.0);
            let mut kit = Stepped::<Kit, 1>::new(44100.0);
            kit.ahead(bounce);
            kit.fine(false);
        };
        open(true);
        assert_eq!(TIMES.replace(0), 5);
        open(false);
        assert_eq!(TIMES.get(), 0, "made again for the second");
    }
}
