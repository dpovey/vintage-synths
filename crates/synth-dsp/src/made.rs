//! Parts that take long to make, because their circuits have to come to rest first: made once for a sample rate, and copied for every other voice,
//! plug-in and loaded project.

use std::sync::Mutex;

/// One for each kind of part, as a `static` beside whatever makes it: all that the part depends on, apart from the rate, has to be fixed there. A copy goes its
/// own way, so the part may hold nothing that its copies share and change; `bench::copies_are_fresh` shows that for a part.
///
/// What is kept stays until the program ends: one part for each of the last `RATES` rates, however many copies there are.
pub struct Made<T>(Mutex<Vec<(u32, T)>>);

/// A host's rate with two sizes of step, and the same for one more rate.
const RATES: usize = 4;

impl<T: Clone> Made<T> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self { Self(Mutex::new(Vec::new())) }
    /// The part as `make` makes it at this rate. It takes memory and may have to wait for another thread, as `make` itself would take long: not for the audio
    /// thread.
    pub fn at(&self, rate: f32, make: impl FnOnce() -> T) -> T {
        #[cfg(debug_assertions)]
        ASKED.set(ASKED.get() + 1);
        // one that panicked while it was made isn't in the list
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, part)) = all.iter().find(|(r, _)| *r == rate.to_bits()) { return part.clone() }
        let part = make();
        if all.len() == RATES { all.remove(0); }
        all.push((rate.to_bits(), part.clone()));
        part
    }
}

#[cfg(debug_assertions)]
thread_local!(static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
/// How often this thread has asked for a part of any kind, for a test that the audio thread doesn't.
#[cfg(debug_assertions)]
pub fn asked() -> usize { ASKED.get() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_rate_has_its_own_and_is_made_once() {
        static MADE: Made<Vec<f32>> = Made::new();
        let (mut times, before) = (0, asked());
        for rate in [44100.0, 48000.0, 44100.0, 48000.0, 96000.0] {
            let mut part = MADE.at(rate, || { times += 1; vec![rate] });
            assert_eq!(part, [rate]);
            // what becomes of one is nothing to the next
            part[0] = 0.0;
        }
        assert_eq!((times, asked() - before), (3, 5));
        for rate in 0..100 { MADE.at(rate as f32, || vec![rate as f32]); }
        assert_eq!(MADE.0.lock().unwrap().len(), RATES);
    }
}
