//! An envelope of four times, delay, attack, on and decay, that gives two trapezoids: the second goes through the same shape one stage later, so what
//! is the first one's time on is the second one's attack. notes/findings.md has the specification it follows.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Stage {
    #[default]
    Rest,
    Delay,
    Attack,
    On,
    Decay,
}

/// What a key does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Round and round without one.
    Free,
    /// It starts a round, which waits at the top until the key comes up.
    Hold,
    /// It starts one round, however long it is held.
    Single,
    /// Rounds for as long as it is held; the last one goes on to its end.
    Multi,
}

#[derive(Clone)]
pub struct Stages {
    stage: Stage,
    /// How much of the stage has passed, 0..1; as f64, because a step of a long one is too small for f32.
    spent: f64,
    first: f64,
    second: f64,
    key: bool,
}
impl Default for Stages {
    fn default() -> Self {
        Self { stage: Stage::Rest, spent: 0.0, first: 0.0, second: 1.0, key: false }
    }
}

impl Stages {
    /// A new round, from the heights it is at.
    pub fn trigger(&mut self) {
        (self.stage, self.spent) = (Stage::Delay, 0.0);
    }
    pub fn stage(&self) -> Stage {
        self.stage
    }
    /// Rising or up: the lamp.
    pub fn lit(&self) -> bool {
        matches!(self.stage, Stage::Attack | Stage::On)
    }
    /// The heights of both, 0..1. At rest the first is down and the second up. `times`: seconds of delay, attack, on and decay.
    #[inline]
    pub fn next(&mut self, mode: Mode, key: bool, times: [f32; 4], sr: f32) -> [f32; 2] {
        let pressed = !std::mem::replace(&mut self.key, key) && key;
        if (pressed && mode != Mode::Free) || (mode == Mode::Free && self.stage == Stage::Rest) { self.trigger() }
        let [delay, attack, on, decay] = times.map(|s| 1.0 / (s as f64 * sr as f64).max(1.0));
        let up = |x: &mut f64, by: f64| *x = (*x + by).min(1.0);
        let down = |x: &mut f64, by: f64| *x = (*x - by).max(0.0);
        match self.stage {
            Stage::Rest => {}
            Stage::Delay => {
                self.spent += delay;
                // what was still up goes down as in the decay
                down(&mut self.first, decay);
                down(&mut self.second, delay);
                if self.spent >= 1.0 { (self.stage, self.spent) = (Stage::Attack, 0.0) }
            }
            Stage::Attack => {
                up(&mut self.first, attack);
                self.second = 0.0;
                if self.first >= 1.0 { (self.stage, self.spent) = (Stage::On, 0.0) }
            }
            Stage::On => {
                self.spent += on;
                up(&mut self.second, on);
                if self.spent >= 1.0 && !(mode == Mode::Hold && key) { (self.stage, self.spent) = (Stage::Decay, 0.0) }
            }
            Stage::Decay => {
                down(&mut self.first, decay);
                self.second = 1.0;
                if self.first <= 0.0 {
                    self.stage = Stage::Rest;
                    if mode == Mode::Free || (mode == Mode::Multi && key) { self.trigger() }
                }
            }
        }
        [self.first as f32, self.second as f32]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    const TIMES: [f32; 4] = [0.1, 0.2, 0.3, 0.4];
    fn run(mode: Mode, held: f32, secs: f32) -> Vec<[f32; 2]> {
        let mut s = Stages::default();
        (0..(secs * SR) as usize).map(|i| s.next(mode, (i as f32) < held * SR, TIMES, SR)).collect()
    }
    fn at(x: &[[f32; 2]], s: f32) -> [f32; 2] {
        x[(s * SR) as usize]
    }

    #[test]
    fn the_second_trapezoid_is_a_stage_behind_the_first() {
        let x = run(Mode::Single, 0.01, 1.2);
        for (s, want) in [(0.05, [0.0, 0.5]), (0.2, [0.5, 0.0]), (0.45, [1.0, 0.5]), (0.8, [0.5, 1.0]), (1.1, [0.0, 1.0])] {
            let got = at(&x, s);
            assert!((got[0] - want[0]).abs() < 0.01 && (got[1] - want[1]).abs() < 0.01, "{got:?} at {s} for {want:?}");
        }
    }

    #[test]
    fn each_mode_does_with_a_key_what_it_says() {
        let rounds = |mode, held| run(mode, held, 4.5).windows(2).filter(|w| w[0][0] < 1.0 && w[1][0] >= 1.0).count();
        assert_eq!((rounds(Mode::Free, 0.0), rounds(Mode::Free, 9.0)), (5, 5), "a round is a second");
        assert_eq!((rounds(Mode::Single, 9.0), rounds(Mode::Multi, 2.5), rounds(Mode::Multi, 0.0)), (1, 3, 0));
        // a second press starts another
        let mut s = Stages::default();
        let twice = (0..96_000).map(|i| s.next(Mode::Single, i % 48_000 < 100, [0.01; 4], SR)[0]).collect::<Vec<_>>();
        assert_eq!(twice.windows(2).filter(|w| w[0] < 1.0 && w[1] >= 1.0).count(), 2);
        let held = run(Mode::Hold, 2.0, 3.0);
        assert_eq!((at(&held, 1.9)[0], at(&held, 2.5)[0]), (1.0, 0.0));
        assert!((at(&held, 2.2)[0] - 0.5).abs() < 0.01);
    }

    #[test]
    fn the_shortest_and_longest_times_are_kept() {
        for s in [0.002f32, 20.0] {
            let mut e = Stages::default();
            let n = (0..).take_while(|i| { e.next(Mode::Single, *i == 0, [s; 4], SR); *i == 0 || e.stage() != Stage::Rest }).count() as f32 / SR;
            assert!((n / (4.0 * s) - 1.0).abs() < 0.02, "{n} for {s}");
        }
    }
}
