//! A machine of circuits that is solved in steps of a chosen size: two for each of the host's samples as it plays live, four on request, and eight
//! while the host renders ahead of time and can wait. Smaller steps come closer to what the circuits do; the delay stays the same.

use crate::oversample::Decimate;

/// Something with circuits, of which `N` sounds come out.
pub trait Machine {
    /// `sr`: the rate it is solved at.
    fn new(sr: f32) -> Self;
    /// Nothing that has sounded may be heard any more. This must not take memory.
    fn settle(&mut self);
}

/// The highest rates worth solving at, live and ahead of time. A host whose own rate is high needs fewer steps to a sample.
const FINE_HZ: f32 = 200e3;
const FINEST_HZ: f32 = 400e3;
/// Once the size of the steps changes, what still rang fades to a third in this time.
const GONE_S: f32 = 0.005;

struct Stage<M, const N: usize> {
    machine: M,
    down: [Decimate; N],
}
impl<M: Machine, const N: usize> Stage<M, N> {
    fn new(sr: f32, steps: usize) -> Self {
        Self { machine: M::new(steps as f32 * sr), down: std::array::from_fn(|_| Decimate::new(steps)) }
    }
}

pub struct Stepped<M, const N: usize> {
    sr: f32,
    /// For 2, 4 and 8 steps. The last is made when it is first needed. Each in memory of its own: a machine has tens of kilobytes, and whatever holds three of them is moved over the stack several
    /// times as a plug-in is made.
    stages: [Option<Box<Stage<M, N>>>; 3],
    now: usize,
    ahead: bool,
    /// What came out last, and what is left of it after a change of steps.
    last: [f32; N],
    rest: [f32; N],
    keep: f32,
}

impl<M: Machine, const N: usize> Stepped<M, N> {
    pub fn new(sr: f32) -> Self {
        let mut all = Self { sr, stages: [const { None }; 3], now: 0, ahead: false, last: [0.0; N], rest: [0.0; N], keep: (-1.0 / (GONE_S * sr)).exp() };
        all.make(0);
        // also what the panel may ask for as it plays, when there is no time to make it
        all.make(all.wanted(true));
        all
    }
    fn make(&mut self, i: usize) {
        if self.stages[i].is_none() { self.stages[i] = Some(Box::new(Stage::new(self.sr, 2 << i))) }
    }
    fn wanted(&self, fine: bool) -> usize {
        let most = if self.ahead { FINEST_HZ } else if fine { FINE_HZ } else { 0.0 };
        [2, 1].into_iter().find(|i| (2 << i) as f32 * self.sr <= most && (self.ahead || *i == 1)).unwrap_or(0)
    }
    /// The host renders ahead of time from now on, or live again.
    pub fn ahead(&mut self, on: bool) { self.ahead = on }
    /// Before the samples it is for: whether to play live in fine steps. What rings when the steps change is cut short.
    pub fn fine(&mut self, fine: bool) {
        let i = self.wanted(fine);
        if i == self.now { return }
        self.make(i);
        self.now = i;
        let last = self.last;
        self.settle();
        self.rest = last;
    }
    /// How many times a second the circuits are solved while somebody waits for it, and nothing if the host renders ahead of time.
    pub fn live_hz(&self) -> f32 { if self.ahead { 0.0 } else { self.steps() as f32 * self.sr } }
    /// How many steps there are to a sample of the host's.
    pub fn steps(&self) -> usize { 2 << self.now }
    fn stage(&mut self) -> &mut Stage<M, N> { self.stages[self.now].as_mut().expect("made before it is chosen") }
    pub fn machine(&mut self) -> &mut M { &mut self.stage().machine }
    pub fn settle(&mut self) {
        let s = self.stage();
        s.machine.settle();
        s.down.iter_mut().for_each(Decimate::reset);
        (self.last, self.rest) = ([0.0; N], [0.0; N]);
    }
    /// One that has fallen silent, and is not asked for until it sounds again.
    pub fn quiet(&mut self, i: usize) {
        self.stage().down[i].reset();
        (self.last[i], self.rest[i]) = (0.0, 0.0);
    }
    /// One sample of each of the sounds that are `awake`; `next` gives one step of them all.
    #[inline]
    pub fn next(&mut self, awake: &[bool; N], mut next: impl FnMut(&mut M) -> [f32; N]) -> [f32; N] {
        let steps = self.steps();
        let Self { stages, now, last, rest, keep, .. } = self;
        let Some(s) = &mut stages[*now] else { return [0.0; N] };
        for _ in 0..steps {
            let y = next(&mut s.machine);
            for i in 0..N { if awake[i] { s.down[i].push(y[i]) } }
        }
        for i in 0..N {
            if !awake[i] { continue }
            last[i] = s.down[i].value() + rest[i];
            rest[i] *= *keep;
        }
        *last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ringing tone that stops at `settle`.
    struct Tone { turn: f32, at: f32, on: bool }
    impl Machine for Tone {
        fn new(sr: f32) -> Self { Self { turn: 1000.0 / sr, at: 0.0, on: false } }
        fn settle(&mut self) { (self.at, self.on) = (0.0, false) }
    }
    impl Tone {
        fn next(&mut self) -> [f32; 1] {
            if !self.on { return [0.0] }
            let y = (std::f32::consts::TAU * self.at).sin();
            self.at = (self.at + self.turn).fract();
            [y]
        }
    }

    /// However large a machine is, what holds its stages is small.
    #[test]
    fn a_large_machine_is_not_moved_over_the_stack() {
        struct Large { _all: [f64; 5000] }
        impl Machine for Large {
            fn new(_: f32) -> Self { Self { _all: [0.0; 5000] } }
            fn settle(&mut self) {}
        }
        assert!(size_of::<Stepped<Large, 7>>() < 200);
    }
    #[test]
    fn the_steps_go_by_the_host_and_the_switch() {
        for (sr, live, fine, ahead) in [(44100.0, 2, 4, 8), (48000.0, 2, 4, 8), (96000.0, 2, 2, 4), (192000.0, 2, 2, 2), (384000.0, 2, 2, 2)] {
            let mut s = Stepped::<Tone, 1>::new(sr);
            let mut got = [0; 4];
            for (g, (a, f)) in got.iter_mut().zip([(false, false), (false, true), (true, false), (true, true)]) {
                s.ahead(a);
                s.fine(f);
                *g = s.steps();
                assert_eq!(s.live_hz(), if a { 0.0 } else { *g as f32 * sr });
            }
            assert_eq!(got, [live, fine, ahead, ahead], "{sr}");
        }
    }
    #[test]
    fn a_sound_comes_at_the_same_time_whatever_the_steps() {
        let play = |fine, ahead| {
            let mut s = Stepped::<Tone, 1>::new(48000.0);
            s.ahead(ahead);
            s.fine(fine);
            s.machine().on = true;
            (0..4800).map(|_| s.next(&[true], Tone::next)[0]).collect::<Vec<_>>()
        };
        let coarse = play(false, false);
        for other in [play(true, false), play(false, true)] {
            let off = coarse[100..].iter().zip(&other[100..]).fold(0.0, |m: f32, (a, b)| m.max((a - b).abs()));
            // a quarter of a sample would make 0.03
            assert!(off < 3e-3, "{off}");
        }
    }
    #[test]
    fn a_change_of_steps_dies_away_without_a_jump() {
        let mut s = Stepped::<Tone, 1>::new(48000.0);
        s.machine().on = true;
        let mut y: Vec<f32> = (0..1012).map(|_| s.next(&[true], Tone::next)[0]).collect();
        assert!(y[1011].abs() > 0.5, "the change is to come while it is loud: {}", y[1011]);
        s.fine(true);
        y.extend((0..4800).map(|_| s.next(&[true], Tone::next)[0]));
        let jump = y[1000..].windows(2).fold(0.0, |m: f32, w| m.max((w[1] - w[0]).abs()));
        // a tone of 1 kHz moves by 0.13 a sample
        assert!(jump < 0.14 && y[3000].abs() < 1e-3, "{jump}, {}", y[3000]);
    }
}
