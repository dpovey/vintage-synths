//! An envelope that rises, stays, falls and stays down for times of their own, and then starts again by itself unless told not to.
//! Its slopes are straight lines; as loudness they are straight in decibels.

/// Seconds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Times {
    pub attack_s: f32,
    pub on_s: f32,
    pub decay_s: f32,
    /// Down before the next round; `None` waits for a trigger.
    pub off_s: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Part {
    /// Nothing until it is triggered.
    #[default]
    Rest,
    Attack,
    On,
    Decay,
    Off,
}

#[derive(Clone, Default)]
pub struct Trapezoid {
    part: Part,
    v: f32,
    /// Seconds spent on or off.
    spent: f64,
    /// This round was started from outside, or held.
    pressed: bool,
}

/// How much longer it stays on after a key or a button than when it starts itself: in the VCS3 a capacitor runs down from the supply then, and otherwise from where the switch
/// turned over. ngspice has 1.8 to 2.0, EMS's service manual 5 s for 2.5.
const LONGER: f64 = 2.0;

/// What the slopes cover as loudness.
const RANGE_DB: f32 = 60.0;

/// The gain for a height of 0..1: 60 dB in a straight line, and silence at the foot.
#[inline]
pub fn loudness(v: f32) -> f32 {
    const FLOOR: f32 = 1e-3;
    ((std::f32::consts::LN_10 * RANGE_DB / 20.0 * (v - 1.0)).exp() - FLOOR) / (1.0 - FLOOR)
}

impl Trapezoid {
    /// A new round, from where it is.
    pub fn trigger(&mut self) {
        (self.part, self.spent, self.pressed) = (Part::Attack, 0.0, true);
    }
    /// Down at once, and not starting again.
    pub fn rest(&mut self) {
        *self = Self::default();
    }
    pub fn part(&self) -> Part {
        self.part
    }
    /// Rising or up: the lamp.
    pub fn lit(&self) -> bool {
        matches!(self.part, Part::Attack | Part::On)
    }
    /// The height, 0..1. `hold` keeps it up for as long as it is true, and then for the time on.
    #[inline]
    pub fn next(&mut self, t: &Times, hold: bool, sr: f32) -> f32 {
        let step = 1.0 / sr;
        match self.part {
            Part::Rest => {}
            Part::Attack => {
                self.v += step / t.attack_s.max(step);
                if self.v >= 1.0 { (self.v, self.part, self.spent) = (1.0, Part::On, 0.0) }
            }
            Part::On => {
                self.spent += step as f64;
                if hold { (self.spent, self.pressed) = (0.0, true) }
                if self.spent >= t.on_s as f64 * if self.pressed { LONGER } else { 1.0 } && !hold { self.part = Part::Decay }
            }
            Part::Decay => {
                self.v -= step / t.decay_s.max(step);
                if self.v <= 0.0 { (self.v, self.part, self.spent) = (0.0, Part::Off, 0.0) }
            }
            Part::Off => {
                self.spent += step as f64;
                if t.off_s.is_some_and(|s| self.spent >= s as f64) {
                    self.trigger();
                    self.pressed = false;
                }
            }
        }
        self.v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    const T: Times = Times { attack_s: 0.1, on_s: 0.2, decay_s: 0.3, off_s: Some(0.4) };

    fn run(e: &mut Trapezoid, t: &Times, hold: bool, secs: f32) -> Vec<f32> {
        (0..(secs * SR) as usize).map(|_| e.next(t, hold, SR)).collect()
    }

    #[test]
    fn goes_round_by_itself_in_the_sum_of_its_times() {
        let mut e = Trapezoid::default();
        assert!(run(&mut e, &T, false, 1.0).iter().all(|v| *v == 0.0), "it waits for the first trigger");
        e.trigger();
        let x = run(&mut e, &T, false, 3.0);
        let at = |s: f32| x[(s * SR) as usize];
        // the first time on is the longer one: 0.4 s
        for (s, want) in [(0.05, 0.5), (0.4, 1.0), (0.65, 0.5), (1.0, 0.0), (1.25, 0.5), (2.25, 0.5), (2.35, 1.0)] {
            assert!((at(s) - want).abs() < 0.01, "{} at {s} for {want}", at(s));
        }
    }

    #[test]
    fn without_a_time_off_it_stays_down_until_triggered() {
        let mut e = Trapezoid::default();
        let once = Times { off_s: None, ..T };
        e.trigger();
        let x = run(&mut e, &once, false, 10.0);
        assert!(x[(0.82 * SR) as usize..].iter().all(|v| *v == 0.0) && e.part() == Part::Off && !e.lit());
        e.trigger();
        assert!(e.lit());
        assert!(run(&mut e, &once, true, 5.0).last() == Some(&1.0), "held up");
        assert!((run(&mut e, &once, false, 0.55).last().unwrap() - 0.5).abs() < 0.01, "and falls once let go and the time on is over");
        e.trigger();
        assert!((e.next(&once, false, SR) - 0.5).abs() < 0.01, "a new round starts from where it is, so it doesn't click");
        e.rest();
        assert_eq!((e.next(&once, false, SR), e.part()), (0.0, Part::Rest));
    }

    #[test]
    fn follows_times_too_short_to_step_through() {
        let mut e = Trapezoid::default();
        e.trigger();
        let x = run(&mut e, &Times { attack_s: 0.0, on_s: 0.0, decay_s: 0.0, off_s: Some(0.0) }, false, 0.01);
        assert!(x.iter().all(|v| (0.0..=1.0).contains(v)) && x.contains(&1.0) && x.contains(&0.0));
    }

    #[test]
    fn loudness_is_straight_in_decibels_and_ends_in_silence() {
        assert!(loudness(0.0).abs() < 1e-7 && (loudness(1.0) - 1.0).abs() < 1e-6);
        let db = 20.0 * loudness(0.5).log10();
        assert!((db + 30.0).abs() < 0.3, "{db}");
    }
}
