//! Listens for our own sound coming back at the input: a microphone that hears the loudspeaker, or a mixer that sends its mix, with us in it, to the
//! computer. Either howls, louder each time round.
//!
//! A held note can look the same from here, so suspicion alone changes nothing. The guard then asks, softly: it turns the output down by 5 dB for a
//! moment. A guitar doesn't follow that, and its player is believed for a while. Our own sound does, a little later. What the pedals do to a loop's
//! level meanwhile doesn't hide it, because the guard knows what it has sent: it looks for a delay at which the input goes as the output went, and
//! not as the pedals alone did. Or the loop dies down with the dip, and comes back after it. If neither is clear, it asks again.
//!
//! If the input has followed, the output is silent for a moment. So it is every third time anyway, for a limiter outside or an input that is far beyond full
//! hides a dip. If the input then stays up, somebody is playing after all. If it falls
//! away, it may have been ours, or the player has just muted the strings. So it stays silent a little longer: a player comes back by themselves. If nobody
//! does, the sound returns, and the guard listens for the same thing with less patience, no longer asks, and then waits longer. The third time in a row
//! that nobody comes back, the sound stays off. Silence does no harm, so most of the time that this takes is spent in it.
//!
//! Pedals make a loop's level wobble, by 15 dB with a wah, a phaser and a chorus. What no pedal hides is that the output stays loud, for seconds.

/// Seconds: one look at the level. Everything else is counted in looks.
const LOOK: f32 = 0.02;
const fn looks(ms: usize) -> usize {
    ms / 20
}
/// How long the test keeps the output silent, besides what the devices take; how long it then waits for a player who may only have muted.
/// The second and the third time it waits longer, and every time for a note that is swelling.
const TEST: usize = looks(120);
const WAIT: [usize; 3] = [looks(800), looks(2000), looks(3000)];
const SWELL: usize = looks(3000);
/// How much sound after such a wait leaves it less patience; how long a player is believed, and the longest that gets.
const DOUBT: usize = looks(10_000);
const TRUST: usize = looks(30_000);
const LONGEST: usize = looks(120_000);
/// A question: how long each dip lasts and how deep it is. An input that is full hides 5 dB, so there it is deeper.
/// How long before and after are compared with it, and the latest that the answer comes.
const DIPS: [usize; 3] = [looks(120), looks(80), looks(160)];
const DIP: f32 = 0.56;
const DEEP: f32 = 0.12;
const BEFORE: usize = looks(120);
const AFTER: usize = looks(80);
const LATEST: usize = looks(500);
/// What is left of the input's ups and downs once the output's are taken out, as a part of what is left without the dips: below this it has followed,
/// after one dip, two and three. A player comes as low by chance, but not several times. And above this after the first dip it clearly has not.
const FOLLOWS: [f32; 3] = [0.35, 0.45, 0.55];
const IGNORES: f32 = 0.65;
/// Looks from the start of a dip in which a loop dies down, besides what the devices take.
const SOON: usize = 2;
/// dB: how far it falls then.
const COLLAPSE: f32 = 25.0;
/// A limiter on the way back hides a dip from us, whatever its depth, and so does an input that our sound drives far beyond full. So whoever has passed this
/// many soft questions gets the silent test for the next; one that left the input full counts twice.
const SOFTLY: usize = 2;
/// dB below the loudest of late: no lower when that test begins, or it would fall between two notes and last until the next.
const NEARLY: f32 = 3.0;
const PAST: usize = 192;

/// How long each sign takes: at first; when in doubt; and while a player is believed, where it doubles with each test passed after the second, up to the last.
struct Patience {
    first: usize,
    doubt: usize,
    believed: usize,
    most: usize,
}
const fn patience(first: usize, doubt: usize, believed: usize, most: usize) -> Patience {
    Patience { first: looks(first), doubt: looks(doubt), believed: looks(believed), most: looks(most) }
}
/// The level rises one look after the other. A player's does too, so it doesn't count while one is believed.
const RISES: Patience = patience(200, 100, usize::MAX, usize::MAX);
/// The input is full.
const FULL: Patience = patience(100, 60, 2000, 32_000);
/// The output is at its loudest and the input doesn't fall.
const LOUDEST: Patience = patience(300, 160, 1000, 32_000);
/// The input stays up without falling.
const HOLDS: Patience = patience(2000, 800, 10_000, 40_000);
/// The output is loud nearly all the time, and no new note begins.
const GOES_ON: Patience = patience(3000, 1000, 3000, 32_000);
/// The output is loud most of the time, whatever the input does.
const NO_REST: Patience = patience(4000, 2000, 6000, 32_000);

/// dB: how far it has to rise in those looks, and how far to fall in the test.
const RISE: f32 = 6.0;
const FALL: f32 = 10.0;
/// How much less than the look before is still on its way down. Whatever falls as fast all the time has fallen far enough when the test is over, so that a
/// player loses nothing by it; a room is given the time it needs.
const FALLING: f32 = 1.7;
/// And how little it may fall while the output is at its loudest.
const EVEN: f32 = 0.5;
/// A new note: how much louder than two looks before.
const ATTACK: f32 = 8.0;
/// dB of full scale: below this at the input, or at the output, nobody is hurt.
const QUIET: f32 = -50.0;
/// And below this nobody is playing.
const FLOOR: f32 = -70.0;
/// dB below the loudest that the output can be: at it; loud, for `GOES_ON`; and loud enough for `NO_REST`.
const LOUD: f32 = -1.0;
/// dB of full scale: the input is full. A sine is 3 dB below its peak.
const FILLED: f32 = -4.0;
const GO: f32 = -6.0;
const REST: f32 = -12.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Listening,
    /// Looks since the first dip began; where the last one begins and ends; how many; the best fit so far; and what the output is multiplied by.
    Asking { n: usize, start: usize, end: usize, dips: usize, best: f32, depth: f32 },
    /// Looks left, and the level before it.
    Testing { left: usize, before: f32 },
    /// The input fell with our silence. Looks left, and more for a note that swells; the level before, and the lowest and the highest since.
    Waiting { left: usize, more: usize, before: f32, low: f32, high: f32 },
    Trusting(usize),
    /// Until somebody turns the sound on again.
    Shut,
}

/// The input in dB, and the energies of what the pedals gave and of what was sent: left, right and both together, for any of them may come back.
#[derive(Clone, Copy)]
struct Look {
    level: f32,
    gave: [f32; 3],
    sent: [f32; 3],
}

pub struct Guard {
    state: State,
    rate: f32,
    look: u32,
    n: u32,
    sum: f32,
    /// The energy of what the pedals gave, left, right and both together, and of what was sent of it.
    gave: [f32; 3],
    sent: [f32; 3],
    top_out: f32,
    gain: f32,
    /// Looks that our sound takes to come back through the devices: by their own account, and what the next test goes by.
    told: usize,
    far: usize,
    /// The last looks. `at` is the next to be written.
    past: [Look; PAST],
    at: usize,
    /// Looks with a sound for which one fall in a test is remembered.
    doubt: usize,
    /// How often in a row nobody came back.
    fell: usize,
    /// Tests that the player passed.
    passed: u32,
    /// Soft questions passed since the last silence.
    softly: usize,
    /// The last look and the one before, the first of those that rose, how many did, and how many it has stayed up.
    last: [f32; 2],
    from: f32,
    rises: usize,
    holds: usize,
    top: f32,
    /// The loudest of late: a loop may be at its faintest just when a test begins.
    recent: f32,
    full: usize,
    /// Looks with the output at its loudest and an input that stays as it is; the level without its wobble, and the highest that has been.
    loudest: usize,
    smooth: f32,
    flat: f32,
    /// Looks with a loud output, less six for each other one, since the last new note; and with one that is still loud enough, less one.
    goes_on: usize,
    no_rest: usize,
}

/// What a straight line leaves of `x` over `y`, as the sum of squares. It doesn't fall, and it may be level.
fn left_by_a_line(x: &[f32], y: &[f32]) -> f32 {
    let (n, x1, y1) = (x.len() as f32, x.iter().sum::<f32>(), y.iter().take(x.len()).sum::<f32>());
    let (xx, yy, xy) = x.iter().zip(y).map(|(x, y)| (x - x1 / n, y - y1 / n)).fold((0.0, 0.0, 0.0), |(xx, yy, xy), (x, y)| (xx + x * x, yy + y * y, xy + x * y));
    let slope = (xy / yy.max(1e-6)).clamp(0.0, 1.2);
    xx - 2.0 * slope * xy + slope * slope * yy
}
fn db(x: f32) -> f32 {
    10.0 * x.max(1e-12).log10()
}

impl Guard {
    pub fn new(rate: f32) -> Self {
        Self {
            state: State::Listening, rate, look: (LOOK * rate) as u32, n: 0, sum: 0.0, gave: [0.0; 3], sent: [0.0; 3], top_out: 0.0, gain: 1.0, told: 0, far: 0, past: [Look { level: -120.0, gave: [0.0; 3], sent: [0.0; 3] }; PAST], at: 0, doubt: 0, fell: 0, passed: 0, softly: 0,
            last: [-120.0; 2], from: -120.0, rises: 0, holds: 0, top: -120.0, recent: -120.0, full: 0, loudest: 0, smooth: -120.0, flat: -120.0, goes_on: 0, no_rest: 0,
        }
    }

    /// How many samples the devices say that our sound takes to come back.
    pub fn delay(&mut self, samples: u32) {
        let told = samples.div_ceil(self.look.max(1)) as usize;
        if told != self.told { (self.told, self.far) = (told, told) }
    }

    pub fn is_shut(&self) -> bool {
        self.state == State::Shut
    }

    /// Somebody has turned the sound on again: as new, but without a jump in what it does to the output.
    pub fn open(&mut self) {
        *self = Self { gain: self.gain, told: self.told, far: self.told, ..Self::new(self.rate) };
    }

    /// Something has changed between the output and the input, so whoever was believed is not any more. What it has seen so far still counts: a level that
    /// is being turned up must not hold it off.
    pub fn doubt(&mut self) {
        self.passed = 0;
        if matches!(self.state, State::Trusting(_)) { self.state = State::Listening }
    }

    /// What the output is to be multiplied by now.
    pub fn gain(&mut self) -> f32 {
        let want = match self.state {
            State::Testing { .. } | State::Waiting { .. } | State::Shut => 0.0,
            State::Asking { n, start, end, depth, .. } if (start..end).contains(&n) => depth,
            _ => 1.0,
        };
        // a dip has softer edges, for somebody may hear it
        let by = 1.0 / (if want > 0.0 && self.gain > 0.0 { 0.02 } else { 0.005 } * self.rate);
        self.gain += (want - self.gain).clamp(-by, by);
        self.gain
    }

    /// One sample of the input; the two of the output at the same time, before `gain`; and how near it is to the loudest it can be, 1 at that. True
    /// once, when the sound has to stay off.
    pub fn hear(&mut self, x: f32, out: [f32; 2], near: f32) -> bool {
        self.sum += if x.is_finite() { x * x } else { 0.0 };
        for (i, y) in [out[0], out[1], 0.5 * (out[0] + out[1])].into_iter().enumerate() {
            self.gave[i] += y * y;
            self.sent[i] += y * y * self.gain * self.gain;
        }
        self.top_out = self.top_out.max(near);
        self.n += 1;
        if self.n < self.look { return false }
        let n = self.n as f32;
        let (now, near) = (Look { level: db(self.sum / n), gave: self.gave.map(|e| e / n), sent: self.sent.map(|e| e / n) }, 2.0 * db(self.top_out));
        (self.n, self.sum, self.gave, self.sent, self.top_out) = (0, 0.0, [0.0; 3], [0.0; 3], 0.0);
        self.weigh(now, near)
    }

    /// The look so many before the last one.
    fn was(&self, back: usize) -> &Look {
        &self.past[(self.at + 2 * PAST - 1 - back) % PAST]
    }

    /// How well the last `of` looks of the input follow what was sent `lag` looks before: what that leaves of their ups and downs, as a part of what
    /// the pedals' own leave, which is never more than those of a level that stays as it is.
    fn fit(&self, lag: usize, of: usize) -> f32 {
        let of = of.min(PAST - lag - 1);
        let (mut x, mut gave, mut sent) = ([0.0; PAST], [0.0; PAST], [0.0; PAST]);
        for k in 0..of { x[k] = self.was(k).level.max(FLOOR) }
        let x = &x[..of];
        // what a level is unsure by: where nothing moves, nothing follows
        let some = 0.1 * of as f32;
        let mut best = f32::INFINITY;
        for side in 0..3 {
            // it may come between two looks
            for part in [0.0, 0.25, 0.5, 0.75] {
                for k in 0..of {
                    let (a, b) = (self.was(k + lag), self.was(k + lag + 1));
                    gave[k] = db(a.gave[side] * (1.0 - part) + b.gave[side] * part).max(FLOOR);
                    sent[k] = db(a.sent[side] * (1.0 - part) + b.sent[side] * part).max(FLOOR);
                }
                best = best.min((left_by_a_line(x, &sent) + some) / (left_by_a_line(x, &gave) + some));
            }
        }
        best
    }

    /// How many looks after the last dip began the input has fallen, if that was as soon as the devices say, and it has risen again once the dip was over.
    /// A loop that only just keeps itself up dies down altogether, and with it what the pedals give, so that the two can't be told apart.
    fn fell_and_came_back(&self, n: usize, start: usize, end: usize) -> Option<usize> {
        let level = |look: usize| self.was(n - look).level.max(FLOOR);
        let before = (1..=3).map(|k| self.was(n - start + k).level).fold(FLOOR, f32::max);
        let fell = (start..=n.min(start + self.told + SOON)).find(|k| level(*k) < before - COLLAPSE)?;
        let low = (fell..=n).map(level).fold(before, f32::min);
        ((fell..=end).all(|k| level(k) < before - COLLAPSE) && level(n) > low + FALL).then_some(fell - start)
    }

    /// One look during a question, which ends with a player who is believed, or with the silent test: then this is true.
    fn ask(&mut self) -> bool {
        let State::Asking { n, start, end, dips, best, depth } = self.state else { return false };
        let n = n + 1;
        self.state = State::Asking { n, start, end, dips, best, depth };
        // each look shows one delay more
        let Some(late) = n.checked_sub(end + AFTER) else { return false };
        let filled = (0..BEFORE + n).filter(|k| self.was(*k).level > FILLED).count();
        if depth == DIP && filled > BEFORE {
            self.question(DEEP);
            return false;
        }
        let best = best.min(self.fit(late, BEFORE + end + AFTER));
        if let Some(late) = self.fell_and_came_back(n, start, end).or((best < FOLLOWS[dips - 1]).then_some(late)) {
            self.far = self.told.max(late + 1);
            return true;
        }
        if late < LATEST {
            self.state = State::Asking { n, start, end, dips, best, depth };
            return false;
        }
        // not even the deeper one has moved it
        let stuck = (0..n).all(|k| self.was(k).level > FILLED);
        if stuck && self.passed == 0 { return true }
        if stuck || dips == DIPS.len() || dips == 1 && best > IGNORES {
            self.softly += 1 + stuck as usize;
            self.believe();
        } else {
            self.state = State::Asking { n, start: n, end: n + DIPS[dips], dips: dips + 1, best: f32::INFINITY, depth };
        }
        false
    }

    fn question(&mut self, depth: f32) {
        self.state = State::Asking { n: 0, start: 0, end: DIPS[0], dips: 1, best: f32::INFINITY, depth };
        self.rest();
    }

    fn test(&mut self, before: f32) {
        (self.state, self.softly) = (State::Testing { left: TEST + self.far, before }, 0);
        self.rest();
    }

    fn rest(&mut self) {
        (self.rises, self.holds, self.full, self.loudest, self.goes_on, self.no_rest) = (0, 0, 0, 0, 0, 0);
    }

    /// Somebody is playing.
    fn believe(&mut self) {
        self.state = State::Trusting((TRUST << (2 * self.passed.min(4))).min(LONGEST));
        self.passed = self.passed.saturating_add(1);
        (self.doubt, self.fell, self.far) = (0, 0, self.told);
    }

    fn weigh(&mut self, now: Look, near: f32) -> bool {
        self.past[self.at] = now;
        self.at = (self.at + 1) % PAST;
        let (level, out) = (now.level, db(now.sent[0].max(now.sent[1])) + 3.0);
        match &mut self.state {
            State::Asking { .. } => {
                if self.ask() { self.test(self.recent) }
                self.recent = level.max(self.recent - 0.3);
                self.last = [level; 2];
                return false;
            }
            State::Testing { left, before } => {
                // an input that is just falling may have fallen with it
                if *left > 1 || level > self.last[0] - FALLING { *left -= 1 }
                let (before, over) = (*before, *left == 0);
                if over && level < before - FALL { self.state = State::Waiting { left: WAIT[self.fell], more: SWELL, before, low: level, high: -120.0 } } else if over { self.believe() }
                self.last = [level; 2];
                return false;
            }
            State::Waiting { left, more, before, low, high } => {
                // nothing of ours is in the air now, so what swells is somebody's: it gets time to be as loud as before
                if level < *low { (*low, *high) = (level, level) }
                *high = high.max(level);
                let swells = level > low.max(FLOOR) + FALL && level > *high - 1.0;
                if *left == 1 && swells && *more > 0 { *more -= 1 } else { *left -= 1 }
                let (back, over) = (level > *before - FALL, *left == 0);
                if back { self.believe() } else if over && self.fell + 1 == WAIT.len() {
                    self.state = State::Shut;
                    return true;
                } else if over {
                    (self.state, self.doubt) = (State::Listening, DOUBT);
                    self.fell += 1;
                }
                self.last = [level; 2];
                return false;
            }
            State::Trusting(left) => {
                *left -= 1;
                // it begins again with little patience, as after the first test
                if *left == 0 { (self.state, self.passed) = (State::Listening, self.passed.min(1)) }
            }
            State::Shut => return false,
            State::Listening => {}
        }
        // a faint sound counts too, if it is enough for a loud output
        let heard = (level > QUIET || near > GO) && out > QUIET;
        if heard { self.doubt = self.doubt.saturating_sub(1) }
        if self.doubt == 0 { self.fell = 0 }
        // up all the time
        if level > self.last[0] { self.rises += 1 } else { (self.rises, self.from) = (0, level) }
        // or up and never down again
        if heard && level > self.top - 1.0 { self.holds += 1 } else { (self.holds, self.top) = (0, level) }
        self.top = self.top.max(level);
        self.recent = level.max(self.recent - 0.3);
        // or as loud as it goes
        self.full = if heard && level > FILLED { self.full + 1 } else { 0 };
        // a string loses 3 dB or more in a second, and our own sound nothing once it can't get louder, though it wobbles by 1 dB
        self.smooth = if level > self.smooth + 3.0 { level } else { self.smooth + (level - self.smooth) / 3.0 };
        self.flat = self.flat.max(self.smooth);
        if heard && near > LOUD && self.smooth > self.flat - EVEN { self.loudest += 1 } else { (self.loudest, self.smooth, self.flat) = (0, level, level) }
        // or the output is loud and stays so, through whatever pedals
        let loud = |n: usize, than: f32, less: usize| if heard && near > than { n + 1 } else { n.saturating_sub(less) };
        (self.goes_on, self.no_rest) = (if level > self.last[1] + ATTACK { 0 } else { loud(self.goes_on, GO, 6) }, loud(self.no_rest, REST, 1));
        self.last = [level, self.last[0]];

        let (believed, doubt, twice) = (matches!(self.state, State::Trusting(_)), self.doubt > 0, self.passed.saturating_sub(2).min(8));
        let after = |p: &Patience| if believed { p.believed.saturating_mul(1 << twice).min(p.most) } else if doubt { p.doubt } else { p.first };
        let odd = self.rises >= after(&RISES) && level - self.from > RISE
            || self.full >= after(&FULL)
            || self.loudest >= after(&LOUDEST)
            || self.holds >= after(&HOLDS)
            || self.goes_on >= after(&GOES_ON)
            || self.no_rest >= after(&NO_REST);
        if heard && odd && (self.fell > 0 || self.softly >= SOFTLY && level > self.recent - NEARLY) {
            // it has fallen with a silence already, and nobody came back; or the soft questions may not have reached it
            self.test(self.recent);
        } else if heard && odd && self.softly < SOFTLY {
            self.question(if level > FILLED { DEEP } else { DIP });
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    const RATE: f32 = 48000.0;
    const NEVER: f32 = f32::INFINITY;

    fn is_silent(g: &Guard) -> bool {
        matches!(g.state, State::Testing { .. } | State::Waiting { .. } | State::Shut)
    }
    /// Hears a tone at `level(seconds)` for so long, with the output as `near` its loudest. When it first asked, and whether it shut.
    fn hear(g: &mut Guard, seconds: f32, near: f32, level: impl Fn(f32) -> f32) -> (f32, bool) {
        let (mut asked, mut shut) = (NEVER, false);
        for i in 0..(seconds * RATE) as usize {
            let t = i as f32 / RATE;
            g.gain();
            shut |= g.hear(level(t) * (TAU * 1000.0 * t).sin(), [0.1; 2], near);
            if is_silent(g) || matches!(g.state, State::Asking { .. }) { asked = asked.min(t) }
        }
        (asked, shut)
    }
    fn held(_: f32) -> f32 {
        0.1
    }
    /// By 5 dB, as through a phaser or a chorus, but without the start of a note.
    fn wobbles(t: f32) -> f32 {
        0.1 * 10.0_f32.powf(-0.12 + 0.12 * (TAU * 8.0 * t).sin())
    }

    #[test]
    fn each_sign_alone_makes_it_ask_and_in_doubt_sooner_and_while_a_player_is_believed_later() {
        // 50 dB a second, and it is asked long before it is loud
        let rises = |t: f32| 0.005 * 10.0_f32.powf(2.5 * t.min(0.6));
        // seconds at first, in doubt, believed once, and believed many times
        for (what, near, level, want) in [
            ("rises", 0.1, &rises as &dyn Fn(f32) -> f32, [0.25, 0.15, NEVER, NEVER]), ("full", 0.1, &|_| 1.0, [0.1, 0.06, 2.0, 32.0]),
            ("at its loudest", 1.0, &held, [0.3, 0.16, 1.0, 32.0]), ("holds", 0.1, &held, [2.0, 0.8, 10.0, 40.0]),
            ("goes on", 0.7, &wobbles, [3.0, 1.0, 3.0, 32.0]), ("has no rest", 0.35, &wobbles, [4.0, 2.0, 6.0, 32.0]),
            ("a faint one at its loudest", 1.0, &|_| 0.001, [0.3, 0.16, 1.0, 32.0]), ("a faint one that goes on", 0.7, &|t| 0.01 * wobbles(t), [3.0, 1.0, 3.0, 32.0]), ("a faint one that is not loud", 0.4, &|_| 0.001, [NEVER; 4]),
            ("softer and wobbling", 0.2, &wobbles, [NEVER; 4]), ("strings that die away", 0.2, &|t| 0.5 * 10.0_f32.powf(-0.15 * t), [NEVER; 4]),
        ] {
            for (i, want) in want.into_iter().enumerate() {
                let mut g = Guard::new(RATE);
                match i {
                    0 => {}
                    1 => g.doubt = DOUBT,
                    _ => (g.state, g.passed) = (State::Trusting(usize::MAX), [1, 20][i - 2]),
                }
                // as long as it is not too long
                let (asked, _) = hear(&mut g, if want == NEVER { 9.0 } else { want + 1.0 }, near, level);
                assert!(asked == want || (asked - want).abs() < 0.1 + 0.02 * want, "{what}, {i}: after {asked} s instead of {want}");
            }
        }
    }

    #[test]
    fn belief_lasts_its_time_or_until_something_changes() {
        let believed = || {
            let mut g = Guard::new(RATE);
            hear(&mut g, 3.0, 0.1, held);
            assert!(matches!(g.state, State::Trusting(_)) && g.passed == 1);
            g
        };
        let mut g = believed();
        assert_eq!(hear(&mut g, 5.0, 0.1, held).0, NEVER);
        g.doubt();
        assert!(hear(&mut g, 0.1, 0.1, held).0 < 0.1, "what it has heard meanwhile still counts");
        let mut g = believed();
        hear(&mut g, 30.0, 0.1, |_| 0.0);
        assert!(hear(&mut g, 2.2, 0.1, held).0 < 2.1, "the time is over");
    }

    /// What a question is asked about: the input from what was sent, left and right, so many milliseconds before; and what the pedals give meanwhile.
    type Input<'a> = &'a dyn Fn(f32, &dyn Fn(usize) -> [f32; 2]) -> f32;
    /// Asks, and says whether it got as far as the silent test, and every dip: how deep, and how many looks.
    fn asked(g: &mut Guard, depth: f32, gave: impl Fn(f32) -> [f32; 2], input: Input) -> (bool, Vec<(f32, usize)>) {
        let (mut sent, mut dips, mut lowest) = (vec![], vec![], (1.0_f32, 0));
        for i in 0..8000 {
            if i == 2000 { g.question(depth) }
            let t = i as f32 / 1000.0;
            let (out, gain) = (gave(t), g.gain());
            sent.push(out.map(|y| y * gain));
            g.hear(input(t, &|late| if late > i { [0.0; 2] } else { sent[i - late] }), out, 0.1);
            if gain < 0.99 { lowest = (lowest.0.min(gain), lowest.1 + 1) } else if lowest.1 > 0 { dips.push(std::mem::replace(&mut lowest, (1.0, 0))) }
            if i < 2000 { g.state = State::Trusting(1000) } else if !matches!(g.state, State::Asking { .. }) { return (is_silent(g), dips) }
        }
        panic!("it asks for ever")
    }
    fn slow() -> Guard {
        Guard::new(1000.0)
    }

    #[test]
    fn our_own_sound_follows_the_question_from_whichever_side_and_whenever_it_comes_back() {
        // the sides differ, and each wobbles by more than the dip is deep, and never twice alike
        let wobble = |t: f32, hz: f32| 10.0_f32.powf(0.15 * ((TAU * hz * t).sin() + (TAU * 1.618 * hz * t).sin()));
        let gave = |t: f32| [0.1 * wobble(t, 3.3), 0.1 * wobble(t, 2.3)];
        for late in [3, 40, 110, 205, 330, 470] {
            for (side, mix) in [("left", [1.0, 0.0]), ("right", [0.0, 1.0]), ("both", [0.5, 0.5])] {
                let mut g = slow();
                let (silent, dips) = asked(&mut g, DIP, gave, &|_, sent| sent(late).iter().zip(mix).map(|(y, m)| y * m).sum());
                assert!(silent && (late..late + 80).contains(&(g.far * 20 + 10)), "{late} ms, {side}: {dips:?}, {} looks", g.far);
            }
        }
        // later than the devices say, the test lasts for what it has found; and for what they say, if that is more
        let mut g = slow();
        g.delay(400);
        assert!(asked(&mut g, DIP, gave, &|_, sent| sent(40)[0]).0 && g.far == 20);
    }

    #[test]
    fn a_player_does_not_follow_it_and_is_believed_after_a_dip_or_three() {
        let steady = |_: f32| [0.3; 2];
        for (what, input) in [
            ("held", &(|_| 0.1_f32) as &dyn Fn(f32) -> f32), ("dies away", &|t| 0.1 * 10.0_f32.powf(-0.5 * t)), ("swells", &|t| 0.01 * 10.0_f32.powf(0.2 * t)),
            ("wobbles", &|t| 0.1 * 10.0_f32.powf(0.1 * (TAU * 1.3 * t).sin())), ("trembles", &|t| 0.1 * 10.0_f32.powf(0.2 * (TAU * 6.0 * t).sin())), ("chords", &|t| 0.3 * 10.0_f32.powf(-3.0 * (t % 0.4))),
        ] {
            let (silent, dips) = asked(&mut slow(), DIP, steady, &|t, _| input(t));
            println!("{what}: {dips:?}");
            assert!(!silent && !dips.is_empty() && dips.len() <= 3, "{what}: {dips:?}");
            // by 5 dB, for 0.12 s, 0.08 and 0.16, and the edges
            for ((deep, long), want) in dips.iter().zip(DIPS) { assert!((deep - 0.56).abs() < 0.001 && (want * 20..want * 20 + 30).contains(long), "{what}: {dips:?}") }
        }
        // a held note is clear at once
        assert_eq!(asked(&mut slow(), DIP, steady, &|_, _| 0.1).1.len(), 1);
        // the pedals' own ups and downs are in the input too, for they come from it
        let both = |t: f32| 0.1 * 10.0_f32.powf(-3.0 * (t % 0.4));
        assert!(!asked(&mut slow(), DIP, |t| [3.0 * both(t); 2], &|t, _| both(t)).0);
    }

    #[test]
    fn an_input_that_is_full_is_asked_more_deeply_and_if_it_stays_full_with_silence() {
        let steady = |_: f32| [0.3; 2];
        let deep = |dips: &[(f32, usize)]| dips.iter().map(|d| (100.0 * d.0).round() as i32).collect::<Vec<_>>();
        // as many dB beyond full as it comes back
        let ours = |beyond: f32| move |_: f32, sent: &dyn Fn(usize) -> [f32; 2]| (sent(30)[0] / 0.3 * 10.0_f32.powf(beyond / 20.0)).min(1.0);
        for beyond in [10.0, 30.0] {
            let (silent, dips) = asked(&mut slow(), DEEP, steady, &ours(beyond));
            assert!(silent && deep(&dips) == [12], "{beyond} dB beyond: {silent}, {dips:?}");
        }
        // full for as long as the question takes, and not only since before it; but somebody who has been believed gets one soft question more
        let full = |t: f32, _: &dyn Fn(usize) -> [f32; 2]| if t < 1.95 { 0.1 } else { 1.0 };
        for (passed, silent) in [(0, true), (1, false)] {
            let mut g = slow();
            g.passed = passed;
            let (is, dips) = asked(&mut g, DEEP, steady, &full);
            assert!(is == silent && deep(&dips) == [12] && (silent || g.softly == SOFTLY), "{passed}: {is}, {dips:?}, {}", g.softly);
        }
        let (silent, dips) = asked(&mut slow(), DEEP, steady, &|t, _| if (2.3..2.34).contains(&t) { 0.5 } else { 1.0 });
        assert!(!silent, "{dips:?}");
        // every dip is as deep
        let (_, dips) = asked(&mut slow(), DEEP, steady, &|t, _| 10.0_f32.powf(-3.0 * (t % 0.4)));
        assert!(dips.len() > 1 && deep(&dips).iter().all(|d| *d == 12), "{dips:?}");
        // a full input is asked deeply from the first
        let mut g = Guard::new(RATE);
        hear(&mut g, 0.13, 0.1, |_| 1.0);
        assert!(matches!(g.state, State::Asking { depth: DEEP, .. }), "{:?}", g.state);
        // it may be full only once it has been asked
        let (silent, dips) = asked(&mut slow(), DIP, steady, &|t, sent| if t < 2.05 { 0.1 } else { ours(10.0)(t, sent) });
        assert!(silent && deep(&dips) == [56, 12], "{dips:?}");
    }

    /// Listens for so many seconds to an input that comes from the time and from what the output was multiplied by 20 ms before. When it began each question and
    /// each silence, how long the output was up, and whether it shut.
    fn listens(g: &mut Guard, seconds: usize, near: f32, input: impl Fn(f32, f32) -> f32) -> (Vec<f32>, Vec<f32>, f32, bool) {
        let (mut asks, mut silences, mut up, mut way, mut was) = (vec![], vec![], 0, std::collections::VecDeque::from([1.0; 20]), (false, false));
        for i in 0..seconds * 1000 {
            let t = i as f32 / 1000.0;
            way.push_back(g.gain());
            // a tone that has the same level in every look
            let x = input(t, way.pop_front().unwrap()) * (TAU * 50.0 * t + 0.3).sin();
            if g.hear(x, [0.3; 2], near) { return (asks, silences, up as f32 / 1000.0, true) }
            let is = (matches!(g.state, State::Asking { .. }), is_silent(g));
            if is.0 && !was.0 { asks.push(t) }
            if is.1 && !was.1 { silences.push(t) }
            (was, up) = (is, up + !is.1 as u32);
        }
        (asks, silences, up as f32 / 1000.0, false)
    }

    #[test]
    fn a_loop_that_hides_every_dip_is_cut_by_the_silence_that_comes_after_them() {
        // a limiter outside holds it at one level unless there is nothing; and one that is far beyond full does the same by itself. Believed or not
        for (level, most) in [(0.1, 10.0), (1.0, 4.0)] {
            for passed in [0, 1, 2] {
                let mut g = slow();
                if passed > 0 { (g.state, g.passed) = (State::Trusting(TRUST), passed) }
                let (asks, silences, up, shut) = listens(&mut g, 30, 1.0, |_, gain| if gain > 0.003 { level } else { 0.0 });
                assert!(shut && up < most, "{level}, believed {passed}: shut {shut}, {up} s of sound; asked at {asks:?}, silent at {silences:?}");
            }
        }
    }

    #[test]
    fn whoever_plays_on_and_on_is_asked_seldomer_and_with_silence_every_third_time() {
        for (what, near, input) in [("held", 1.0, &(|_| 0.1_f32) as &dyn Fn(f32) -> f32), ("into a full input", 1.0, &|_| 1.0), ("chords", 0.7, &|t| 0.3 * 10.0_f32.powf(-3.0 * (t % 0.4)))] {
            let mut g = slow();
            let (asks, silences, up, shut) = listens(&mut g, 600, near, |t, _| input(t));
            println!("{what}: asked at {asks:.1?}, silent at {silences:.1?}, {:.2} s", 600.0 - up);
            let all = asks.len() + silences.len();
            let first = asks.iter().chain(&silences).filter(|t| **t < 60.0).count();
            assert!(!shut && (4..=8).contains(&first) && (all - first) as f32 <= 9.0 * 2.0, "{what}: {first} in the first minute and {} in nine more", all - first);
            assert!(silences.iter().filter(|t| **t < 60.0).count() <= 4 && silences.windows(2).filter(|w| w[0] > 60.0).all(|w| w[1] - w[0] > 50.0), "{what}: {silences:?}");
            // as short as it can be, for it doesn't begin between two chords
            assert!(600.0 - up < 0.15 * silences.len() as f32, "{what}: {} s in {}", 600.0 - up, silences.len());
        }
    }

    #[test]
    fn what_was_held_against_somebody_is_forgotten_once_they_play_on() {
        // after one fall: ten seconds of sound, and not of silence
        for (level, fell) in [(0.05, 0), (0.0, 1)] {
            let mut g = slow();
            (g.fell, g.doubt, g.far) = (1, DOUBT, 0);
            listens(&mut g, 11, 0.1, |t, _| level * 10.0_f32.powf(-1.5 * (t % 0.5)));
            assert_eq!(g.fell, fell, "{level}");
        }
        // and a later loop, which a question had found, doesn't make the next silence longer
        let mut g = slow();
        g.far = 20;
        g.test(-23.0);
        listens(&mut g, 1, 0.1, |_, _| 0.1);
        assert!(g.far == 0 && g.passed == 1);
        // whoever was believed many times and stops for the time that it lasts begins again with little patience, but not with none
        g.passed = 9;
        g.state = State::Trusting(10);
        listens(&mut g, 1, 0.1, |_, _| 0.0);
        assert!(g.passed == 1 && g.state == State::Listening);
        // something between the output and the input has changed: nobody is known to play
        (g.passed, g.state) = (9, State::Trusting(1000));
        g.doubt();
        assert!(g.passed == 0 && g.state == State::Listening);
        let (asks, ..) = listens(&mut g, 3, 1.0, |_, _| 0.1);
        assert!(asks[0] < 0.4 && asks.len() > 1, "{asks:?}");
    }

    #[test]
    fn a_loop_that_dies_down_with_a_dip_takes_what_the_pedals_give_with_it_and_is_still_seen() {
        // how loud it is from so many milliseconds after the dip began to so many; the pedals give what goes in, and the devices say how late it comes
        let down = |from: f32, to: f32| move |t: f32| if (2.0 + from / 1000.0..2.0 + to / 1000.0).contains(&t) { 0.0003 } else { 0.5 };
        for (from, to, told, want) in [(20.0, 170.0, 0, true), (20.0, 300.0, 0, true), (120.0, 270.0, 100, true), (120.0, 270.0, 0, false), (20.0, 90.0, 0, false), (20.0, 9000.0, 0, false)] {
            let (mut g, level) = (slow(), down(from, to));
            g.delay(told);
            let (silent, dips) = asked(&mut g, DIP, |t| [level(t); 2], &|t, _| level(t));
            assert!(silent == want && (!want || dips.len() == 1), "down from {from} to {to} ms, {told} told: {dips:?}");
        }
    }

    #[test]
    fn once_nobody_came_back_it_tests_without_asking() {
        for (fell, asks) in [(0, true), (1, false), (2, false)] {
            let mut g = Guard::new(RATE);
            (g.fell, g.doubt) = (fell, DOUBT);
            hear(&mut g, 0.85, 0.1, held);
            assert_eq!(matches!(g.state, State::Asking { .. }), asks, "{fell}: {:?}", g.state);
            assert_eq!(is_silent(&g), !asks);
        }
    }

    #[test]
    fn a_dip_has_soft_edges_and_so_has_the_way_back_from_one() {
        let mut g = Guard::new(RATE);
        g.question(DIP);
        let (mut was, mut lowest) = (1.0, 1.0_f32);
        for _ in 0..(0.5 * RATE) as usize {
            let gain = g.gain();
            assert!((gain - was).abs() <= 1.01 / (0.02 * RATE), "from {was} to {gain}");
            (was, lowest) = (gain, lowest.min(gain));
            g.hear(0.1, [0.1; 2], 0.1);
        }
        assert!((lowest - DIP).abs() < 1e-6 && was == 1.0);
    }

    /// Our own sound at full level, back after so many samples: how often it shut, and for how long the output was soft and loud.
    fn ours(g: &mut Guard, seconds: f32, late: usize) -> (u32, f32, f32) {
        let (mut shut, mut silent, mut way) = (0, 0, std::collections::VecDeque::from(vec![1.0; late]));
        let n = (seconds * RATE) as usize;
        for i in 0..n {
            // a little noise starts it again after any silence
            let x = way.pop_front().unwrap_or(0.0_f32).max(0.0001) * (i as f32 * 0.13).sin();
            let gave = (1.5 * way_back(x, i)).min(1.0);
            let y = gave * g.gain();
            way.push_back(y);
            shut += g.hear(x, [gave; 2], gave) as u32;
            silent += (y < 0.5) as u32;
        }
        (shut, silent as f32 / RATE, (n as u32 - silent) as f32 / RATE)
    }
    /// The level of a sine from its value at this sample.
    fn way_back(x: f32, i: usize) -> f32 {
        (x / (i as f32 * 0.13).sin()).abs().min(1.0)
    }

    #[test]
    fn it_shuts_when_the_input_falls_with_it_three_times_and_nobody_comes_back() {
        let mut g = Guard::new(RATE);
        let (shut, _, sound) = ours(&mut g, 10.0, 700);
        assert!(shut == 1 && g.is_shut() && sound < 1.5, "{shut} times, after {sound} s of sound");
        g.open();
        assert!(!g.is_shut() && g.gain() < 0.01, "it opens without a jump");
        // somebody mutes the strings in the test, and plays on after a third of a second; every half second, for a minute
        assert!(!hear(&mut Guard::new(RATE), 60.0, 0.1, |t| if t % 0.5 < 0.18 { 1.0 } else { 0.0 }).1);
        // mutes long notes, with long rests
        assert!(!hear(&mut Guard::new(RATE), 60.0, 0.1, |t| if t % 3.5 < 2.08 { 0.1 } else { 0.0 }).1);
        // or comes back so softly that it takes seconds to be as loud as before
        let mut g = Guard::new(RATE);
        assert!(!hear(&mut g, 60.0, 0.1, |t| if t % 6.0 < 2.08 { 0.1 } else { 0.0005 * 10.0_f32.powf(0.6 * (t % 6.0 - 2.08)) }).1);
        assert!(g.fell == 0);
    }

    #[test]
    fn a_loop_that_comes_back_late_is_found_whether_the_devices_say_so_or_not() {
        for (late, told) in [(4800, true), (9600, true), (4800, false), (5700, false), (6200, false), (6720, false), (7200, false), (8000, false), (9600, false), (19_200, false)] {
            for passed in [0, 1] {
                let mut g = Guard::new(RATE);
                g.delay(if told { late as u32 } else { 0 });
                if passed > 0 { (g.state, g.passed) = (State::Trusting(TRUST), passed) }
                let (shut, _, sound) = ours(&mut g, 30.0, late);
                assert!(shut == 1 && sound < 12.0, "{late} samples, told: {told}, believed: {passed}: {shut} times, after {sound} s of sound");
            }
        }
    }

    #[test]
    fn a_test_lasts_as_long_as_our_sound_is_on_its_way_and_while_the_input_falls() {
        for (samples, want) in [(0, 0.12), (960, 0.14), (9600, 0.32)] {
            let mut g = Guard::new(RATE);
            g.delay(samples);
            g.test(-23.0);
            let silent = (0..180).filter(|_| { hear(&mut g, 0.02, 0.1, held); is_silent(&g) }).count() as f32 * LOOK;
            assert!((silent - want).abs() < 0.021, "{samples} samples: {silent} s");
        }
        // it has only just begun to fall when the test would be over: at once, or by 2.5 dB a look as in a room
        for (begins, tenfold) in [(0.09, 15.0), (0.06, 6.25)] {
            let mut g = Guard::new(RATE);
            hear(&mut g, 0.1, 0.1, held);
            g.test(-23.0);
            hear(&mut g, 0.4, 0.1, |t| 0.1 * 10.0_f32.powf(-tenfold * (t - begins).clamp(0.0, 0.2)));
            assert!(matches!(g.state, State::Waiting { .. }), "{begins}: {:?}", g.state);
        }
    }

    #[test]
    fn a_soft_note_that_swells_gets_more_time_and_one_that_dies_away_does_not() {
        // dB a second, from 20 dB below the note that stopped; seconds of silence, until it is nearly as loud or the wait is over
        for (slope, want) in [(-10.0, 0.92), (8.0, 1.6)] {
            let mut g = Guard::new(RATE);
            g.test(-23.0);
            let mut looks = 0;
            while is_silent(&g) {
                let t = looks as f32 * LOOK;
                hear(&mut g, 0.02, 0.1, |_| if t < 0.3 { 0.0 } else { 0.01 * 10.0_f32.powf(slope * (t - 0.3) / 20.0) });
                looks += 1;
            }
            let silent = looks as f32 * LOOK;
            assert!((silent - want).abs() < 0.1, "{slope} dB/s: {silent} s");
        }
        // one that never gets as loud: three seconds more than it waits, the second time too
        for (fell, want) in [(0, 3.9), (1, 5.1)] {
            let mut g = slow();
            g.fell = fell;
            g.test(-23.0);
            let (.., up, _) = listens(&mut g, 8, 0.1, |t, _| if t < 0.2 { 0.0003 } else { 0.003 });
            assert!((8.0 - up - want).abs() < 0.1, "after {fell}: {} s", 8.0 - up);
        }
    }

    #[test]
    fn a_player_who_mutes_in_the_test_twice_and_rests_is_heard_and_after_the_third_time_it_is_over() {
        let mut g = Guard::new(RATE);
        for (fell, rest) in [(1, 1.0), (2, 2.2)] {
            g.test(-23.0);
            assert!(!hear(&mut g, rest, 0.1, |_| 0.0).1 && !is_silent(&g));
            assert_eq!(g.fell, fell);
        }
        g.test(-23.0);
        assert!(!hear(&mut g, 2.9, 0.1, |_| 0.0).1 && hear(&mut g, 0.4, 0.1, |_| 0.0).1);
    }
}
