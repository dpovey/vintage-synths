//! Soft strokes for a drum machine whose circuits know none. Its transistors open or they don't, so a stroke is as loud as the machine plays it or isn't there at all, and a level behind a circuit
//! turns down what still rings in it along with the new stroke. So each loudness has a copy of the circuit for itself: a stroke that is as loud as what rings goes into the same copy, as in
//! the machine, and any other into one at rest. What comes out is then always the stroke by itself, with what rings beside it.

/// So many copies there are. While all ring, each with a loudness of its own, the weakest gives way to the next stroke. With three a low drum that still rings loses it to the fourth stroke
/// within some 60 ms, which can be heard; with six a dense pattern by hand can take more than one core (F-2046).
pub const COPIES: usize = 4;
/// As loud as what rings: within half a decibel. Played by hand, hardly two strokes are alike.
const ALIKE: f64 = 0.5;
/// How fast a sound goes that has been told to end, and the share at which it has.
const ENDS_S: f64 = 0.001;
const ENDED: f64 = 1e-4;
/// How fast the last of a copy that had to give way goes.
const GONE_S: f64 = 0.003;
/// How long a loud moment counts for what is the weakest.
const HEARD_S: f64 = 0.01;
/// So long a stroke has just begun. Some swell for several milliseconds, so how strong they are can't be told yet.
const BEGINS_S: f64 = 0.01;

const THERMAL_V: f64 = 0.02585;

/// The speeds of all that, at a sample rate.
#[derive(Clone, Copy)]
pub struct Pace { ends: f64, gone: f64, heard: f64, begins: f64 }
impl Pace {
    pub fn new(sr: f64) -> Self {
        let keeps = |s: f64| (-1.0 / (s * sr)).exp();
        Self { ends: keeps(ENDS_S), gone: keeps(GONE_S), heard: keeps(HEARD_S), begins: 1.0 / (BEGINS_S * sr) }
    }
}

/// What sounds in one copy of one circuit.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub awake: bool,
    /// 1: as the machine plays it.
    loud: f64,
    /// What counts when it is asked whether it can still be heard, and the volts of a junction for it.
    weighs: f64,
    sooner: f64,
    /// 1 as it is struck, and nothing once it no longer has just begun.
    fresh: f64,
    /// Where it goes, if a machine has more than one way out: strokes of two ways share no copy.
    pub way: usize,
    /// It has been told to end, and how much of it is left.
    ending: bool,
    left: f64,
    /// What it gave last, and about how much that has been lately.
    last: f64,
    size: f64,
}
impl Ring {
    pub const STILL: Self = Self { awake: false, loud: 1.0, weighs: 1.0, sooner: 0.0, fresh: 0.0, way: 0, ending: false, left: 1.0, last: 0.0, size: 0.0 };
    pub fn end(&mut self) { self.ending = self.awake }
    pub fn ending(&self) -> bool { self.ending }
    pub fn ended(&self) -> bool { self.ending && self.left < ENDED }
    /// Whether a stroke so loud can go into the same copy.
    fn takes(&self, loud: f64, way: usize) -> bool {
        !self.ending && self.way == way && (self.loud == loud || self.loud.min(loud) > 0.0 && (20.0 * (self.loud / loud).log10()).abs() < ALIKE)
    }
    /// By so many volts sooner than one of the machine's own loudness can a softer stroke rest, where a junction that is shut ends the sound: its current falls to a third with every 26 mV.
    pub fn sooner(&self) -> f64 { self.sooner }
    /// What to weigh the circuit's own sound by before it is told whether that can still be heard: 1 as the machine plays it.
    pub fn weighs(&self) -> f64 { self.weighs }
    /// The one of the least account goes first: what sounds, by how strong it is, and only then what has just begun, by its loudness.
    fn counts(&self) -> (bool, f64) { if self.fresh > 0.0 && !self.ending { (true, self.loud) } else { (false, self.size) } }
    /// What it is multiplied by; nothing if it is silent.
    pub fn share(&self) -> f64 { if self.awake { self.loud * self.left } else { 0.0 } }
    /// What the circuit gives, as loud as its strokes are.
    #[inline]
    pub fn heard(&mut self, y: f64, pace: &Pace) -> f64 {
        if self.ending { self.left *= pace.ends }
        if self.fresh > 0.0 { self.fresh -= pace.begins }
        self.last = y * self.loud * self.left;
        self.size = self.last.abs().max(self.size * pace.heard);
        self.last
    }
}

/// The copy for a stroke so loud, of those there are of its circuit, and what was still to be heard there, and in which way out, if it had to give way: then the circuit has to be settled first. That
/// copy is awake from here on.
pub fn take<T>(copies: &mut [T], ring: impl Fn(&mut T) -> &mut Ring, loud: f64, way: usize) -> (usize, Option<(f64, usize)>) {
    let (mut rests, mut weakest) = (None, (0, (true, f64::INFINITY)));
    for (i, c) in copies.iter_mut().enumerate() {
        let r = ring(c);
        if !r.awake { rests = rests.or(Some(i)) } else if r.takes(loud, way) { r.fresh = 1.0; return (i, None) } else if r.counts() < weakest.1 { weakest = (i, r.counts()) }
    }
    let i = rests.unwrap_or(weakest.0);
    let r = ring(&mut copies[i]);
    let gone = r.awake.then_some((r.last, r.way));
    // nobody strikes softer than a millionth but a test that wants the noise to run on, so that one rests no sooner
    let weighs = if loud < 1e-6 { 1.0 } else { loud.min(1.0) };
    *r = Ring { awake: true, loud, weighs, sooner: -THERMAL_V * weighs.ln(), fresh: 1.0, way, ..Ring::STILL };
    (i, gone)
}

/// The last of what had to give way, which goes within a few milliseconds and not in one step.
#[derive(Clone, Copy, Default)]
pub struct Gone(f64);
impl Gone {
    pub fn add(&mut self, last: f64) { self.0 += last }
    pub fn join(&mut self, other: Self) { self.0 += other.0 }
    #[inline]
    pub fn next(&mut self, pace: &Pace) -> f64 {
        if self.0 == 0.0 { return 0.0 }
        self.0 = if self.0.abs() < 1e-15 { 0.0 } else { self.0 * pace.gone };
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_goes_where_it_moves_nothing() {
        let (pace, mut r) = (Pace::new(1000.0), [Ring::STILL; 3]);
        let hit = |r: &mut [Ring; 3], loud: f64| take(r, |r| r, loud, 0);
        assert_eq!(hit(&mut r, 1.0), (0, None));
        assert_eq!(r[0].heard(0.7, &pace), 0.7);
        // as loud, or nearly
        assert_eq!((hit(&mut r, 1.0), hit(&mut r, 0.96)), ((0, None), (0, None)));
        assert_eq!(r[0].heard(0.7, &pace), 0.7);
        assert_eq!(take(&mut r.clone(), |r| r, 1.0, 1), (1, None));
        assert_eq!(hit(&mut r, 0.5), (1, None));
        assert_eq!(r[1].heard(0.8, &pace), 0.4);
        assert_eq!(hit(&mut r, 0.0), (2, None));
        assert_eq!(r[2].heard(0.8, &pace), 0.0);
        // all ring, and the last is the weakest, once none has just begun
        for r in &mut r { for _ in 0..12 { let y = r.last / r.loud.max(1e-9); r.heard(y, &pace); } }
        assert_eq!(hit(&mut r, 0.2), (2, Some((0.0, 0))));
        r[2].heard(1.0, &pace);
        for _ in 0..100 { r[1].heard(0.01, &pace); }
        assert_eq!(hit(&mut r, 0.1), (1, Some((0.005, 0))));
    }
    #[test]
    fn what_ends_takes_no_stroke_and_goes() {
        let (pace, mut r) = (Pace::new(1000.0), [Ring::STILL; 3]);
        take(&mut r, |r| r, 1.0, 0);
        for r in &mut r { r.end() }
        assert!(r[0].ending() && !r[1].ending());
        assert_eq!(take(&mut r, |r| r, 1.0, 0), (1, None));
        for _ in 0..8 { assert!(!r[0].ended()); r[0].heard(1.0, &pace); }
        for _ in 0..2 { r[0].heard(1.0, &pace); }
        assert!(r[0].ended() && !r[1].ending());
    }
    #[test]
    fn what_gave_way_goes_without_a_step() {
        let (pace, mut gone) = (Pace::new(96e3), Gone::default());
        assert_eq!(gone.next(&pace), 0.0);
        gone.add(1.0);
        let y: Vec<f64> = (0..20000).map(|_| gone.next(&pace)).collect();
        assert!(y[0] > 0.99 && y.windows(2).all(|y| y[1] <= y[0]) && y[2880] < 1e-4 && y[19999] == 0.0);
    }
}
