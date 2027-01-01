//! Listens for our own sound coming back at the input: a microphone that hears the loudspeaker, or a mixer that sends its mix, with us in it, to the
//! computer. Either howls, louder each time round.
//!
//! A held note can look the same from here, so suspicion alone changes nothing. The guard then makes the output silent for a moment. If the input falls away
//! with it, the input was ours, and the sound stays off. If not, somebody is playing, and the guard doesn't ask again for a while, each time a longer one.

/// Seconds: one look at the level; how long the test keeps the output silent; how long it then believes the player.
const LOOK: f32 = 0.02;
const TEST: f32 = 0.12;
const TRUST: f32 = 30.0;
/// How many times longer after each test that the player passed.
const MORE: u32 = 4;
/// Looks: that the level has to rise one after the other, and that it has to stay up without falling.
const RISES: usize = 10;
const HOLDS: usize = 100;
/// dB: how far it has to rise in those looks, and how far to fall in the test.
const RISE: f32 = 6.0;
const FALL: f32 = 10.0;
/// dB of full scale: below this at the input, or at the output, nobody is hurt.
const QUIET: f32 = -50.0;
const LOUD: f32 = -1.0;

enum State {
    Listening,
    /// Samples left, the level before it, and the lowest since.
    Testing { left: u32, before: f32, lowest: f32 },
    Trusting(u32),
    /// Until it is told to listen again.
    Shut,
}

pub struct Guard {
    state: State,
    look: u32,
    n: u32,
    sum: f32,
    out: f32,
    gain: f32,
    by: f32,
    test: u32,
    trust: u32,
    /// The last look, the first of those that rose, how many did, and how many it has stayed up.
    last: f32,
    from: f32,
    rises: usize,
    holds: usize,
    top: f32,
    clipped: usize,
}

fn db(x: f32) -> f32 {
    10.0 * x.max(1e-12).log10()
}

impl Guard {
    pub fn new(rate: f32) -> Self {
        Self {
            state: State::Listening, look: (LOOK * rate) as u32, n: 0, sum: 0.0, out: 0.0, gain: 1.0, by: 1.0 / (0.005 * rate), test: (TEST * rate) as u32,
            trust: (TRUST * rate) as u32, last: -120.0, from: -120.0, rises: 0, holds: 0, top: -120.0, clipped: 0,
        }
    }

    pub fn is_shut(&self) -> bool {
        matches!(self.state, State::Shut)
    }

    /// What the output is to be multiplied by now.
    pub fn gain(&mut self) -> f32 {
        let silent = matches!(self.state, State::Testing { .. } | State::Shut);
        self.gain = if silent { (self.gain - self.by).max(0.0) } else { (self.gain + self.by).min(1.0) };
        self.gain
    }

    /// One sample of the input, and how loud the output is at the same time. True once, when the sound has to stay off.
    pub fn hear(&mut self, x: f32, out: f32) -> bool {
        self.sum += if x.is_finite() { x * x } else { 0.0 };
        self.out = self.out.max(out);
        self.n += 1;
        match &mut self.state {
            State::Testing { left, .. } => *left = left.saturating_sub(1),
            State::Trusting(left) => {
                *left -= 1;
                if *left == 0 { self.state = State::Listening }
            }
            _ => {}
        }
        if self.n < self.look { return false }
        let (level, out) = (db(self.sum / self.n as f32), 2.0 * db(self.out));
        (self.n, self.sum, self.out) = (0, 0.0, 0.0);
        self.weigh(level, out)
    }

    fn weigh(&mut self, level: f32, out: f32) -> bool {
        if let State::Testing { left, before, lowest } = &mut self.state {
            *lowest = lowest.min(level);
            if *before - *lowest > FALL {
                self.state = State::Shut;
                return true;
            }
            if *left == 0 {
                self.state = State::Trusting(self.trust);
                self.trust = self.trust.saturating_mul(MORE);
            }
            return false;
        }
        let heard = level > QUIET && out > QUIET;
        // up all the time
        if level > self.last { self.rises += 1 } else { (self.rises, self.from) = (0, level) }
        // or up and never down again
        if heard && level > self.top - 1.0 { self.holds += 1 } else { self.holds = 0; self.top = level }
        self.top = self.top.max(level);
        // or as loud as it goes: a sine at full scale is 3 dB below it on average
        self.clipped = if heard && level > LOUD - 3.0 { self.clipped + 1 } else { 0 };
        self.last = level;
        let odd = heard && (self.rises >= RISES && level - self.from > RISE || self.holds >= HOLDS || self.clipped >= RISES / 2);
        if odd && matches!(self.state, State::Listening) {
            self.state = State::Testing { left: self.test, before: level, lowest: level };
            (self.rises, self.holds, self.clipped) = (0, 0, 0);
        }
        false
    }
}
