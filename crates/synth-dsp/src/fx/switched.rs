//! Several circuits behind one switch, of which one is heard. Only that one runs, but for a moment after a change: then the other starts from rest, plays along unheard until it has
//! run in, and the two cross over.

use crate::oversample::Raised;

/// A circuit that can stand behind the switch, left and right.
pub(super) trait Plays {
    /// Where its knobs are.
    type Hands: Copy;
    fn turn(&mut self, hands: Self::Hands);
    /// Volts in, volts out.
    fn play(&mut self, volts: [f64; 2]) -> [f64; 2];
    /// As it is when nothing has played for long.
    fn clear(&mut self);
}

/// The circuit that comes plays along unheard for so long, and so long the two cross over.
pub(super) const ALONG_S: f32 = 0.06;
const CROSS_S: f32 = 0.03;

pub(super) struct Switched<P, const N: usize> {
    pub(super) paths: [P; N],
    pub(super) now: usize,
    /// The one that comes, and for how many of the host's samples it has run.
    pub(super) next: Option<(usize, usize)>,
    /// Those that it runs unheard, and that they cross over.
    along: usize,
    cross: usize,
}
impl<P: Plays, const N: usize> Switched<P, N> {
    pub(super) fn new(sr: f32, paths: [P; N]) -> Self {
        Self { paths, now: 0, next: None, along: (ALONG_S * sr) as usize, cross: (CROSS_S * sr) as usize }
    }
    /// Nothing sounds, so there is nothing to cross over from: this one plays at once.
    pub(super) fn begin(&mut self, circuit: usize, hands: P::Hands) {
        if circuit != self.now { self.paths[circuit].clear() }
        (self.now, self.next) = (circuit, None);
        self.paths[circuit].turn(hands);
    }
    /// The switch stands at this one. If that is another and no change is under way, one begins.
    pub(super) fn to(&mut self, circuit: usize, hands: P::Hands) {
        if self.next.is_none() && circuit != self.now {
            self.paths[circuit].clear();
            self.paths[circuit].turn(hands);
            self.next = Some((circuit, 0));
        }
    }
    /// The knobs of whichever run.
    pub(super) fn turn(&mut self, hands: P::Hands) {
        self.paths[self.now].turn(hands);
        if let Some((next, _)) = self.next { self.paths[next].turn(hands) }
    }
    /// One of the host's samples: as the circuits' volts, and back from them.
    pub(super) fn through(&mut self, rate: &mut Raised, x: [f32; 2], volts: impl Fn(f32) -> f64, back: impl Fn(f64) -> f32) -> [f32; 2] {
        let Some((next, ran)) = self.next else {
            let path = &mut self.paths[self.now];
            return rate.through(x, |x| path.play(x.map(&volts)).map(&back));
        };
        let [old, new] = self.paths.get_disjoint_mut([self.now, next]).expect("it changes to another one");
        let turn = (ran.saturating_sub(self.along) as f32 / self.cross as f32).min(1.0);
        // without a corner at either end
        let over = (turn * turn * (3.0 - 2.0 * turn)) as f64;
        let y = rate.through(x, |x| {
            let (a, b) = (old.play(x.map(&volts)), new.play(x.map(&volts)));
            [0, 1].map(|i| back(a[i] * (1.0 - over) + b[i] * over))
        });
        if turn == 1.0 { (self.now, self.next) = (next, None) } else { self.next = Some((next, ran + 1)) }
        y
    }
    pub(super) fn clear(&mut self) {
        for p in &mut self.paths { p.clear() }
        self.next = None;
    }
}
