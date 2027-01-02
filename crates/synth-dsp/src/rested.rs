//! Circuits at rest, or otherwise as they start, kept for the next that is the same. To find where one rests takes hundreds of steps of its solver, and a
//! plug-in makes all of its voices anew whenever the host gives it settings.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

/// So many at most, as a sample rate that is gone may never come back. A drum machine has about thirty.
const MOST: usize = 256;
type All = HashMap<String, Box<dyn Any + Send>>;
static ALL: Mutex<Option<All>> = Mutex::new(None);

/// What `make` makes, or a copy of what it made before for the same `key`: everything that it goes by has to be in there. Floats in `{:?}` are exact.
pub fn kept<T: Clone + Send + 'static>(key: String, make: impl FnOnce() -> Option<T>) -> Option<T> {
    let all = || ALL.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(s) = all().as_ref().and_then(|all| all.get(&key)?.downcast_ref::<T>().cloned()) { return Some(s) }
    // not under the lock: this takes long
    let made = make()?;
    let mut all = all();
    let all = all.get_or_insert_default();
    if all.len() >= MOST { all.clear() }
    all.insert(key, Box::new(made.clone()));
    Some(made)
}

#[cfg(test)]
mod tests {
    use crate::circuit::{Circuit, GROUND};
    use crate::solver::{In, Out};
    use crate::steps::Steps;

    fn made(ohms: f64, rate: f64, volts: f64) -> Steps<1> {
        let mut c = Circuit::default();
        let (top, out) = (c.source(), c.node());
        c.resistor(top, out, ohms);
        c.capacitor(out, GROUND, 1e-8);
        c.diode(out, GROUND, 1e-14, 0.026);
        Steps::at_rest(None, &c, &[In::Volts(top)], &[Out::Volts(out, GROUND)], rate, &[volts]).unwrap()
    }
    fn played(mut s: Steps<1>) -> Vec<u64> {
        (0..200).map(|i| { s.input(0, 0, 5.0 + (i as f64 * 0.1).sin()); s.process(); s.output(0)[0].to_bits() }).collect()
    }

    #[test]
    fn a_second_one_is_the_first_as_it_was_new() {
        let first = made(4.7e3, 48e3, 5.0);
        let copy = first.clone();
        let sound = played(first);
        assert!(played(made(4.7e3, 48e3, 5.0)) == sound && played(copy) == sound, "what the first played isn't in the second");
        // whatever differs, however little, is another circuit
        for other in [made(4.7e3 * (1.0 + f64::EPSILON * 2.0), 48e3, 5.0), made(4.7e3, 44.1e3, 5.0), made(4.7e3, 48e3, 9.0)] {
            assert!(played(other) != sound);
        }
    }
}
