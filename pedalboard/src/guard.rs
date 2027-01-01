//! Listens for our own sound coming back at the input: a microphone that hears the loudspeaker, or a mixer that sends its mix, with us in it, to the
//! computer. Either howls, louder each time round.
//!
//! A held note can look the same from here, so suspicion alone changes nothing. The guard then makes the output silent for a moment. If the input stays up,
//! somebody is playing, and the guard believes them for a while: it then asks again only for a sound that stays as loud as it can get. If the input falls
//! away, it may have been ours, or the player has just muted the strings. So it stays silent a little longer: a player comes back by themselves. If nobody
//! does, the sound returns, and the guard listens for the same thing with less patience. The second time nobody comes back, the sound stays off.

/// Seconds: one look at the level; how long the test keeps the output silent; how long it then waits for a player who may only have muted.
const LOOK: f32 = 0.02;
const TEST: f32 = 0.12;
const WAIT: f32 = 0.8;
/// Seconds: how long after such a wait a second one shuts; how long a player is believed, and the longest that gets.
const DOUBT: f32 = 10.0;
const TRUST: f32 = 30.0;
const LONGEST: f32 = 120.0;
/// Looks that each sign takes, at first and when in doubt: the level rises one after the other; it stays up without falling; the input is full; the output
/// is at its loudest while the input stays up.
const RISES: [usize; 2] = [10, 5];
const HOLDS: [usize; 2] = [100, 40];
const FULL: [usize; 2] = [5, 3];
const LOUDEST: [usize; 2] = [15, 8];
/// The same while a player is believed: as loud as can be without falling, full all the time, and up without falling. Twice as many after the next test, and
/// then twice that.
const STEADY: usize = 50;
const ALWAYS_FULL: usize = 100;
const DRONE: usize = 500;
/// dB: how far it has to rise in those looks, and how far to fall in the test.
const RISE: f32 = 6.0;
const FALL: f32 = 10.0;
/// And how little it may fall while the output is at its loudest.
const EVEN: f32 = 0.5;
/// dB of full scale: below this at the input, or at the output, nobody is hurt.
const QUIET: f32 = -50.0;
const LOUD: f32 = -1.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Listening,
    /// Samples left, the level before it, and the lowest since.
    Testing { left: u32, before: f32, lowest: f32 },
    /// The input fell with our silence. Samples left, the level before, and whether this is the second time.
    Waiting { left: u32, before: f32, again: bool },
    Trusting(u32),
    /// Until somebody turns the sound on again.
    Shut,
}

pub struct Guard {
    state: State,
    rate: f32,
    look: u32,
    n: u32,
    sum: f32,
    out: f32,
    top_out: f32,
    gain: f32,
    /// Samples for which one fall in a test is remembered.
    doubt: u32,
    /// Tests that the player passed.
    passed: u32,
    /// The last look, the first of those that rose, how many did, and how many it has stayed up.
    last: f32,
    from: f32,
    rises: usize,
    holds: usize,
    top: f32,
    full: usize,
    /// Looks with the output at its loudest and an input that stays as it is; the level without its wobble, and the highest that has been.
    loudest: usize,
    smooth: f32,
    flat: f32,
}

fn db(x: f32) -> f32 {
    10.0 * x.max(1e-12).log10()
}

impl Guard {
    pub fn new(rate: f32) -> Self {
        Self {
            state: State::Listening, rate, look: (LOOK * rate) as u32, n: 0, sum: 0.0, out: 0.0, top_out: 0.0, gain: 1.0, doubt: 0, passed: 0,
            last: -120.0, from: -120.0, rises: 0, holds: 0, top: -120.0, full: 0, loudest: 0, smooth: -120.0, flat: -120.0,
        }
    }

    pub fn is_shut(&self) -> bool {
        self.state == State::Shut
    }

    /// Somebody has turned the sound on again: as new, but without a jump in what it does to the output.
    pub fn open(&mut self) {
        *self = Self { gain: self.gain, ..Self::new(self.rate) };
    }

    /// Something has changed between the output and the input, so whoever was believed is not any more. What it has seen so far still counts: a level that
    /// is being turned up must not hold it off.
    pub fn doubt(&mut self) {
        self.passed = 0;
        if matches!(self.state, State::Trusting(_)) { self.state = State::Listening }
    }

    /// What the output is to be multiplied by now.
    pub fn gain(&mut self) -> f32 {
        let silent = matches!(self.state, State::Testing { .. } | State::Waiting { .. } | State::Shut);
        let by = 1.0 / (0.005 * self.rate);
        self.gain = if silent { (self.gain - by).max(0.0) } else { (self.gain + by).min(1.0) };
        self.gain
    }

    /// One sample of the input; how loud the output is at the same time; and how near it is to the loudest it can be, 1 at that. True once, when the sound
    /// has to stay off.
    pub fn hear(&mut self, x: f32, out: f32, near: f32) -> bool {
        self.sum += if x.is_finite() { x * x } else { 0.0 };
        self.out = self.out.max(out);
        self.top_out = self.top_out.max(near);
        self.n += 1;
        self.doubt = self.doubt.saturating_sub(1);
        match &mut self.state {
            State::Testing { left, .. } | State::Waiting { left, .. } => *left = left.saturating_sub(1),
            State::Trusting(left) => {
                *left = left.saturating_sub(1);
                if *left == 0 { self.state = State::Listening }
            }
            _ => {}
        }
        if self.n < self.look { return false }
        let (level, out, near) = (db(self.sum / self.n as f32), 2.0 * db(self.out), 2.0 * db(self.top_out));
        (self.n, self.sum, self.out, self.top_out) = (0, 0.0, 0.0, 0.0);
        self.weigh(level, out, near)
    }

    fn samples(&self, seconds: f32) -> u32 {
        (seconds * self.rate) as u32
    }

    /// Somebody is playing.
    fn believe(&mut self) {
        self.state = State::Trusting(self.samples((TRUST * 4.0_f32.powi(self.passed.min(4) as i32)).min(LONGEST)));
        self.passed = self.passed.saturating_add(1);
        self.doubt = 0;
    }

    fn weigh(&mut self, level: f32, out: f32, near: f32) -> bool {
        match &mut self.state {
            State::Testing { left, before, lowest } => {
                *lowest = lowest.min(level);
                let (before, fell, over) = (*before, *before - *lowest > FALL, *left == 0);
                if fell { self.state = State::Waiting { left: self.samples(WAIT), before, again: self.doubt > 0 } } else if over { self.believe() }
                return false;
            }
            State::Waiting { left, before, again } => {
                // nothing of ours is in the air now
                let (back, over, again) = (level > QUIET && level > *before - FALL, *left == 0, *again);
                if back { self.believe() } else if over && again {
                    self.state = State::Shut;
                    return true;
                } else if over {
                    self.state = State::Listening;
                    self.doubt = self.samples(DOUBT);
                }
                self.last = level;
                return false;
            }
            State::Shut => return false,
            _ => {}
        }
        let heard = level > QUIET && out > QUIET;
        // up all the time
        if level > self.last { self.rises += 1 } else { (self.rises, self.from) = (0, level) }
        // or up and never down again
        if heard && level > self.top - 1.0 { self.holds += 1 } else { self.holds = 0; self.top = level }
        self.top = self.top.max(level);
        // or as loud as it goes: a sine at full scale is 3 dB below it on average
        self.full = if heard && level > LOUD - 3.0 { self.full + 1 } else { 0 };
        // a string loses 3 dB or more in a second, and our own sound nothing once it can't get louder, though it wobbles by 1 dB
        self.smooth = if level > self.smooth + 3.0 { level } else { self.smooth + (level - self.smooth) / 3.0 };
        self.flat = self.flat.max(self.smooth);
        if heard && near > LOUD && self.smooth > self.flat - EVEN { self.loudest += 1 } else { (self.loudest, self.smooth, self.flat) = (0, level, level) }
        self.last = level;
        let steady = self.holds.min(self.full).max(self.loudest);
        let odd = heard && if matches!(self.state, State::Trusting(_)) {
            let k = 1 << self.passed.saturating_sub(1).min(2);
            steady >= k * STEADY || self.full >= k * ALWAYS_FULL || self.holds >= k * DRONE
        } else {
            let d = (self.doubt > 0) as usize;
            self.rises >= RISES[d] && level - self.from > RISE || self.holds >= HOLDS[d] || self.full >= FULL[d] || self.loudest >= LOUDEST[d]
        };
        if odd {
            self.state = State::Testing { left: self.samples(TEST), before: level, lowest: level };
            (self.rises, self.holds, self.full, self.loudest) = (0, 0, 0, 0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48000.0;

    /// Hears a tone at `level(seconds)` for so long, with the output as `near` its loudest. When it first made the output silent, and whether it shut.
    fn hear(g: &mut Guard, seconds: f32, near: f32, level: impl Fn(f32) -> f32) -> (Option<f32>, bool) {
        let (mut asked, mut shut) = (None, false);
        for i in 0..(seconds * RATE) as usize {
            let t = i as f32 / RATE;
            g.gain();
            shut |= g.hear(level(t) * (std::f32::consts::TAU * 1000.0 * t).sin(), 0.1, near);
            if matches!(g.state, State::Testing { .. }) { asked.get_or_insert(t); }
        }
        (asked, shut)
    }
    /// A new one that hears this from the start.
    fn first(near: f32, level: impl Fn(f32) -> f32) -> f32 {
        hear(&mut Guard::new(RATE), 5.0, near, level).0.unwrap_or(f32::INFINITY)
    }
    fn held(_: f32) -> f32 {
        0.1
    }

    #[test]
    fn each_sign_alone_makes_it_ask() {
        let near = |x: f32, want: f32| assert!((x - want).abs() < 0.1, "after {x} s instead of {want}");
        near(first(0.1, held), 2.0);
        near(first(1.0, held), 0.3);
        near(first(0.1, |_| 1.0), 0.1);
        // 50 dB a second, and it is asked long before it is loud
        near(first(0.1, |t| 0.005 * 10.0_f32.powf(2.5 * t.min(0.6))), 0.25);
        // strings die away
        assert_eq!(first(1.0, |t| 0.5 * 10.0_f32.powf(-0.15 * t)), f32::INFINITY);
    }

    #[test]
    fn a_player_who_was_believed_is_asked_again_in_time_and_at_once_when_it_is_as_loud_as_can_be() {
        let believed = || {
            let mut g = Guard::new(RATE);
            assert!(hear(&mut g, 2.5, 0.1, held).0.is_some());
            assert!(matches!(g.state, State::Trusting(_)));
            g
        };
        assert_eq!(hear(&mut believed(), 5.0, 0.1, held).0, None);
        let asked = |g: &mut Guard, near: f32, level: f32| hear(g, 5.0, near, |_| level).0.unwrap_or(f32::INFINITY);
        assert!(asked(&mut believed(), 0.1, 1.0) < 1.1, "a full input");
        assert!(asked(&mut believed(), 1.0, 0.1) < 1.1, "an output at its loudest");
        let mut g = believed();
        g.doubt();
        assert!(asked(&mut g, 0.1, 1.0) < 0.15, "something has changed");
        let mut g = believed();
        hear(&mut g, TRUST, 0.1, |_| 0.0);
        assert!(asked(&mut g, 0.1, 0.1) < 2.1, "the time is over");
    }

    #[test]
    fn it_shuts_only_when_the_input_falls_with_it_twice_and_nobody_comes_back() {
        // it sounds while the output does
        let ours = |g: &mut Guard, seconds: f32| {
            let (mut shut, mut silent) = (0, 0);
            for i in 0..(seconds * RATE) as usize {
                let x = g.gain() * (i as f32 * 0.13).sin();
                shut += g.hear(x, x.abs(), x.abs()) as u32;
                silent += (x == 0.0) as u32;
            }
            (shut, silent as f32 / RATE)
        };
        let mut g = Guard::new(RATE);
        let (shut, silent) = ours(&mut g, 3.0);
        assert!(shut == 1 && g.is_shut() && silent > 2.5, "{shut} times, silent for {silent} s");
        g.open();
        assert!(!g.is_shut() && g.gain() < 0.01, "it opens without a jump");
        // somebody mutes the strings in the test, and plays on after a third of a second; every half second, for a minute
        let mut g = Guard::new(RATE);
        let (_, shut) = hear(&mut g, 60.0, 0.1, |t| if t % 0.5 < 0.18 { 1.0 } else { 0.0 });
        assert!(!shut);
        // and mutes long notes, with long rests
        let mut g = Guard::new(RATE);
        let (_, shut) = hear(&mut g, 60.0, 0.1, |t| if t % 3.5 < 2.08 { 0.1 } else { 0.0 });
        assert!(!shut);
    }
}
