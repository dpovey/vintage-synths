//! An envelope that goes through several levels in turn, holds the last but one while the key is down, and then goes to the last.

#[derive(Clone, Copy, Debug)]
pub struct Stages<const N: usize> {
    level: f32,
    from: f32,
    stage: usize,
    /// How far into the stage, in seconds.
    gone: f32,
}

/// Neighbouring levels that are this close, as a share of the range, are reached sooner.
const NEAR: f32 = 0.1;

impl<const N: usize> Stages<N> {
    /// At rest: its last stage is over.
    pub fn new(level: f32) -> Self {
        Self { level, from: level, stage: N, gone: 0.0 }
    }
    /// The key goes down. `from`: where to start; none goes on from where it is.
    pub fn start(&mut self, from: Option<f32>) {
        self.level = from.unwrap_or(self.level);
        self.enter(0);
    }
    /// The key goes up, whatever stage it is in.
    pub fn release(&mut self) {
        if self.stage < N - 1 { self.enter(N - 1) }
    }
    fn enter(&mut self, stage: usize) {
        (self.stage, self.from, self.gone) = (stage, self.level, 0.0);
    }
    pub fn level(&self) -> f32 {
        self.level
    }
    /// The last stage is over.
    pub fn done(&self) -> bool {
        self.stage >= N
    }
    pub fn released(&self) -> bool {
        self.stage >= N - 1
    }

    /// `dt` seconds on. `times` in seconds, for a move over the whole range of 1 or a good part of it.
    pub fn next(&mut self, dt: f32, times: &[f32; N], levels: &[f32; N]) -> f32 {
        self.next_by(dt, times, levels, |time, from, to| time * ((to - from).abs() / NEAR).min(1.0))
    }
    /// The same, with `lasts` to say how long a move from one level to another takes at a set time.
    pub fn next_by(&mut self, dt: f32, times: &[f32; N], levels: &[f32; N], lasts: impl Fn(f32, f32, f32) -> f32) -> f32 {
        let mut dt = dt;
        while self.stage < N {
            let to = levels[self.stage];
            let length = lasts(times[self.stage], self.from, to);
            self.gone += dt;
            if self.gone < length {
                self.level = self.from + (to - self.from) * self.gone / length;
                return self.level;
            }
            dt = self.gone - length;
            self.level = to;
            // it waits for the key at the last level but one, and follows it if that is moved
            if self.stage == N - 2 {
                (self.from, self.gone) = (to, 0.0);
                return self.level;
            }
            self.enter(self.stage + 1);
        }
        self.level = levels[N - 1];
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_visits_every_level_in_time_and_holds_the_last_but_one() {
        let (times, levels) = ([0.1, 0.2, 0.1, 0.3, 0.5], [1.0, 0.4, 0.8, 0.5, 0.0]);
        let mut e = Stages::<5>::new(0.0);
        e.start(Some(0.0));
        let y: Vec<f32> = (0..1000).map(|_| e.next(0.001, &times, &levels)).collect();
        for (at, want) in [(49, 0.5), (99, 1.0), (199, 0.7), (299, 0.4), (349, 0.6), (399, 0.8), (549, 0.65), (699, 0.5), (999, 0.5)] {
            assert!((y[at] - want).abs() < 0.02, "at {at} ms: {} not {want}", y[at]);
        }
        assert!(!e.released());
        e.release();
        let y: Vec<f32> = (0..600).map(|_| e.next(0.001, &times, &levels)).collect();
        assert!((y[249] - 0.25).abs() < 0.01 && y[520] == 0.0 && e.done());
    }

    #[test]
    fn a_key_that_comes_up_early_goes_straight_to_the_end() {
        let mut e = Stages::<5>::new(0.0);
        e.start(Some(0.0));
        for _ in 0..50 { e.next(0.001, &[0.1; 5], &[1.0, 1.0, 1.0, 1.0, 0.0]); }
        e.release();
        for _ in 0..50 { e.next(0.001, &[0.1; 5], &[1.0, 1.0, 1.0, 1.0, 0.0]); }
        assert!((e.level() - 0.25).abs() < 0.02, "{}", e.level());
    }

    #[test]
    fn levels_that_are_alike_take_no_time() {
        let mut e = Stages::<5>::new(0.0);
        e.start(Some(0.0));
        // to 1, twice the same, then down
        let y: Vec<f32> = (0..30).map(|_| e.next(0.01, &[0.1, 5.0, 5.0, 0.1, 1.0], &[1.0, 1.0, 1.0, 0.0, 0.0])).collect();
        assert!(y[9] > 0.99 && y[14] < 0.6 && y[25] == 0.0, "{y:?}");
    }

    #[test]
    fn no_time_at_all_and_an_end_that_stays_up() {
        let mut e = Stages::<5>::new(0.0);
        e.start(Some(0.0));
        assert_eq!(e.next(0.001, &[0.0; 5], &[1.0, 0.2, 0.9, 0.6, 1.0]), 0.6);
        e.release();
        assert_eq!(e.next(0.001, &[0.0; 5], &[1.0, 0.2, 0.9, 0.6, 1.0]), 1.0);
        assert!(e.done());
    }
}
