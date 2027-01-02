//! Circuits at rest, or otherwise as they start, kept for the next that is the same. To find where one rests takes hundreds of steps of its solver, and a
//! plug-in makes all of its voices anew whenever the host gives it settings. `made` keeps whole parts that go by the rate alone; this is for a circuit whatever
//! it was made from.
//!
//! What is kept is never freed, but for what makes room: about 10 MB when it is full. Where a host unloads the plug-in's library and loads it again, that is left
//! behind once more for each time.

use std::any::Any;
use std::cell::Cell;
use std::sync::{Mutex, PoisonError};

/// So many at most, and then the oldest goes, as a sample rate that is gone may never come back. Three rates of Drum-R78 make 136, of Drum-K66 106.
const MOST: usize = 256;
type Kept = (String, Box<dyn Any + Send>);
static ALL: Mutex<Vec<Kept>> = Mutex::new(vec![]);
thread_local!(static ANEW: Cell<bool> = const { Cell::new(false) });
#[cfg(test)]
thread_local!(static TIMES: Cell<usize> = const { Cell::new(0) });

/// What `make` makes, or a copy of what it made before for the same `key`: everything that it goes by has to be in there. Floats in `{:?}` are exact.
/// It takes memory and a lock: not for the audio thread.
pub fn kept<T: Clone + Send + 'static>(key: String, make: impl FnOnce() -> Option<T>) -> Option<T> {
    crate::made::ask();
    kept_in(&ALL, key, make)
}
fn kept_in<T: Clone + Send + 'static>(all: &Mutex<Vec<Kept>>, key: String, make: impl FnOnce() -> Option<T>) -> Option<T> {
    #[cfg(test)]
    let make = || { TIMES.set(TIMES.get() + 1); make() };
    if ANEW.get() { return make() }
    let all = || all.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(it) = all().iter().find(|(k, _)| *k == key).and_then(|(_, it)| it.downcast_ref::<T>().cloned()) { return Some(it) }
    // not under the lock: this takes long
    let made = make()?;
    let mut all = all();
    // another thread may have made it meanwhile
    all.retain(|(k, _)| *k != key);
    if all.len() >= MOST { all.remove(0); }
    all.push((key, Box::new(made.clone())));
    Some(made)
}

/// `make` with nothing taken from what is kept, and nothing added: for a test that compares copies with one that came to rest by itself.
pub fn anew<T>(make: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back { fn drop(&mut self) { ANEW.set(self.0) } }
    let _back = Back(ANEW.replace(true));
    make()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::circuit::{Circuit, GROUND};
    use crate::solver::{In, Out};
    use crate::steps::{Shape, Steps, Written};

    /// Code that no circuit has, so that it goes by the lists; `mark` tells one from another.
    fn code<const N: usize>(mark: u64) -> Written<N> {
        Written { mark, order: &[], lists: [|_| {}; 4], shape: Shape::default(), play: |_| {} }
    }
    fn played<const N: usize>(s: &mut Steps<N>) -> Vec<u64> {
        (0..200).map(|i| { s.input(0, 0, 5.0 + (i as f64 * 0.1).sin()); s.process(); s.output(0)[0].to_bits() }).collect()
    }
    /// Each is made once however often it is asked for, whichever came between, and what it gives plays as one that was never kept.
    #[track_caller]
    fn each_is_its_own(all: &[(&str, &dyn Fn() -> Vec<u64>)]) {
        let times = |f: &dyn Fn() -> Vec<u64>| { let before = TIMES.get(); (f(), TIMES.get() - before) };
        for (what, make) in all {
            let (sound, n) = times(make);
            assert!(n == 1, "another {what} is taken for the same");
            assert!(sound == anew(make), "{what}: not its own");
        }
        for (what, make) in all {
            let (sound, n) = times(make);
            assert!(n == 0, "{what} is made again");
            assert!(sound == anew(make), "{what}: a copy plays something else");
        }
    }

    #[derive(Clone, Copy)]
    struct Is { ohms: f64, farads: f64, volts: f64, amps: bool, across: bool, rate: f64, given: f64, mark: Option<u64>, swept: f64 }
    const IS: Is = Is { ohms: 4.7123e3, farads: 1e-8, volts: 0.026, amps: false, across: false, rate: 48e3, given: 5.0, mark: None, swept: 1e5 };
    fn steps<const N: usize>(is: Is) -> Vec<u64> {
        let mut c = Circuit::default();
        let (top, out) = (c.source(), c.node());
        c.resistor(top, out, is.ohms);
        c.capacitor(out, GROUND, is.farads);
        c.diode(out, GROUND, 1e-14, is.volts);
        c.swept(out, GROUND, is.swept);
        let way = if is.amps { In::Amps(out) } else { In::Volts(top) };
        played(&mut Steps::<N>::at_rest(is.mark.map(code), &c, &[way], &[Out::Volts(out, if is.across { top } else { GROUND })], is.rate, &[is.given]).unwrap())
    }
    #[test]
    fn whatever_differs_is_another_circuit() {
        each_is_its_own(&[
            ("first", &|| steps::<1>(IS)),
            ("number of voices", &|| steps::<2>(IS)),
            ("resistor, by the last bits", &|| steps::<1>(Is { ohms: IS.ohms * (1.0 + 2.0 * f64::EPSILON), ..IS })),
            ("capacitor", &|| steps::<1>(Is { farads: 2e-8, ..IS })),
            ("diode", &|| steps::<1>(Is { volts: 0.052, ..IS })),
            // which is in no netlist, so that only the bends have it
            ("moving resistor", &|| steps::<1>(Is { swept: 2e3, ..IS })),
            ("input", &|| steps::<1>(Is { amps: true, ..IS })),
            ("output", &|| steps::<1>(Is { across: true, ..IS })),
            ("rate", &|| steps::<1>(Is { rate: 44.1e3, ..IS })),
            ("input at rest", &|| steps::<1>(Is { given: 9.0, ..IS })),
            ("code", &|| steps::<1>(Is { mark: Some(1), ..IS })),
            ("mark of the code", &|| steps::<1>(Is { mark: Some(2), ..IS })),
        ]);
    }

    #[derive(Clone, Copy)]
    struct Drawn { supply: f64, swapped: bool, ohms: f64, amps: bool, given: f64, across: bool, which: usize, size: f64, stands: f64, rate: f64, mark: u64 }
    const DRAWN: Drawn = Drawn { supply: 9.0, swapped: false, ohms: 4.7321e3, amps: false, given: 0.0, across: false, which: 0, size: 1e-3, stands: 1e-4, rate: 48e3, mark: 1 };
    fn board(d: Drawn) -> Vec<u64> {
        // the same circuit, but that the first supply is called after the other source
        let names = if d.swapped { ["minus", "plus"] } else { ["plus", "minus"] };
        let mut b = Board::new(&[(names[0], d.supply), (names[1], -3.0)]);
        let input = b.source("in");
        b.r("plus", "out", 1e4);
        b.r("minus", "out", 3e4);
        b.r("in", "out", d.ohms);
        b.c("out", "gnd", 1e-8);
        let moving = [b.moving("out", "gnd"), b.moving("in", "out")];
        b.d("out", "gnd");
        b.stands(moving[1], d.stands);
        let (out, top) = (b.at("out"), b.at("plus"));
        let way = if d.amps { In::Amps(out) } else { In::Volts(input) };
        let mut s = b.rested(code(d.mark), &[(way, d.given)], &[Out::Volts(out, if d.across { top } else { GROUND })], &[(moving[d.which], d.size)], d.rate);
        // the supplies stay as they were given, and the input moves
        (0..200).map(|i| { s.input(2, 0, (i as f64 * 0.1).sin()); s.process(); s.output(0)[0].to_bits() }).collect()
    }
    #[test]
    fn whatever_differs_is_another_board() {
        each_is_its_own(&[
            ("first", &|| board(DRAWN)),
            ("supply's volts", &|| board(Drawn { supply: 12.0, ..DRAWN })),
            ("order of the supplies", &|| board(Drawn { swapped: true, ..DRAWN })),
            ("resistor", &|| board(Drawn { ohms: 5e3, ..DRAWN })),
            ("input", &|| board(Drawn { amps: true, ..DRAWN })),
            ("input at rest", &|| board(Drawn { given: 1.0, ..DRAWN })),
            ("output", &|| board(Drawn { across: true, ..DRAWN })),
            ("part that moves", &|| board(Drawn { which: 1, ..DRAWN })),
            ("size", &|| board(Drawn { size: 2e-3, ..DRAWN })),
            ("size that it was drawn with", &|| board(Drawn { stands: 1e-3, ..DRAWN })),
            ("rate", &|| board(Drawn { rate: 96e3, ..DRAWN })),
            ("code", &|| board(Drawn { mark: 2, ..DRAWN })),
        ]);
    }

    /// For a test that the audio thread doesn't.
    #[test]
    #[cfg(debug_assertions)]
    fn asking_is_counted() {
        let before = crate::made::asked();
        for _ in 0..3 { kept("asking is counted".into(), || Some(1)); }
        assert_eq!(crate::made::asked() - before, 3);
    }
    #[test]
    fn there_is_an_end_to_it() {
        // a table of its own, or it would push out what other tests look for
        let all = Mutex::new(vec![]);
        for i in 0..MOST + 9 { assert_eq!(kept_in(&all, i.to_string(), || Some(i)), Some(i)) }
        assert_eq!(all.lock().unwrap().len(), MOST);
        for i in [9, MOST + 8] { assert_eq!(kept_in(&all, i.to_string(), || None), Some(i), "only the oldest went") }
        assert_eq!(kept_in(&all, "8".into(), || None::<usize>), None);
    }
}
