//! Listens for our own sound coming back at the input: a microphone that hears the loudspeaker, or a mixer that sends its mix, with us in it, to the
//! computer. Either howls, louder each time round.
//!
//! A held note can look the same from here, so suspicion alone changes nothing. The guard then makes the output silent for a moment. If the input stays up,
//! somebody is playing, and the guard believes them for a while: it then asks again only for a sound that goes on as a loop would. If the input falls
//! away, it may have been ours, or the player has just muted the strings. So it stays silent a little longer: a player comes back by themselves. If nobody
//! does, the sound returns, and the guard listens for the same thing with less patience, and then waits longer. The third time in a row that nobody comes
//! back, the sound stays off. Silence does no harm, so most of the time that this takes is spent in it.
//!
//! Pedals make a loop's level wobble, by 15 dB with a wah, a phaser and a chorus. What no pedal hides is that the output stays loud, for seconds.
//!
//! What is silent here may still be on its way outside, for as long as the devices say. If they say too little, the silence comes back as a hole in
//! the input after the test: then the test is repeated, and lasts that much longer.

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
/// The latest that a hole comes back, and by how much it may be longer or shorter than the silence was.
const LATEST: usize = looks(500);
const ALIKE: usize = 2;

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
/// How much less than the look before is still on its way down.
const FALLING: f32 = 3.0;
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
const GO: f32 = -6.0;
const REST: f32 = -12.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Listening,
    /// Looks left, and the level before it.
    Testing { left: usize, before: f32 },
    /// The input fell with our silence. Looks left, and more for a note that swells; the level before, and the lowest and the highest since.
    Waiting { left: usize, more: usize, before: f32, low: f32, high: f32 },
    Trusting(usize),
    /// Until somebody turns the sound on again.
    Shut,
}

/// A test that the player seemed to pass, in case the silence comes back later: the level before it, looks since it began, how long it was,
/// and for how many looks the input has been down.
#[derive(Clone, Copy)]
struct Passed {
    before: f32,
    since: usize,
    long: usize,
    down: usize,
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
    /// Looks that our sound takes to come back through the devices: by their own account, and what the next test goes by.
    told: usize,
    far: usize,
    passed_last: Option<Passed>,
    /// Looks with a sound for which one fall in a test is remembered.
    doubt: usize,
    /// How often in a row nobody came back.
    fell: usize,
    /// Tests that the player passed.
    passed: u32,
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

fn db(x: f32) -> f32 {
    10.0 * x.max(1e-12).log10()
}

impl Guard {
    pub fn new(rate: f32) -> Self {
        Self {
            state: State::Listening, rate, look: (LOOK * rate) as u32, n: 0, sum: 0.0, out: 0.0, top_out: 0.0, gain: 1.0, told: 0, far: 0, passed_last: None, doubt: 0, fell: 0, passed: 0,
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
        if self.n < self.look { return false }
        let (level, out, near) = (db(self.sum / self.n as f32), 2.0 * db(self.out), 2.0 * db(self.top_out));
        (self.n, self.sum, self.out, self.top_out) = (0, 0.0, 0.0, 0.0);
        self.weigh(level, out, near)
    }

    fn test(&mut self, before: f32) {
        self.state = State::Testing { left: TEST + self.far, before };
        self.passed_last = None;
        (self.rises, self.holds, self.full, self.loudest, self.goes_on, self.no_rest) = (0, 0, 0, 0, 0, 0);
    }

    /// Somebody is playing.
    fn believe(&mut self) {
        self.state = State::Trusting((TRUST << (2 * self.passed.min(4))).min(LONGEST));
        self.passed = self.passed.saturating_add(1);
        (self.doubt, self.fell, self.far) = (0, 0, self.told);
    }

    /// Whether the silence of the last test has come back as a hole of the same length. Then the devices take longer than they said.
    fn hole(&mut self, level: f32) -> bool {
        let Some(mut p) = self.passed_last.take() else { return false };
        p.since += 1;
        let up = level > p.before - FALL;
        if up && p.down.abs_diff(p.long) <= ALIKE {
            self.far = (p.since - p.down).max(self.far);
            self.doubt = DOUBT;
            self.test(p.before);
            return true;
        }
        p.down = if up { 0 } else { p.down + 1 };
        if p.down > p.long + ALIKE && p.since - p.down <= p.long + ALIKE {
            // it fell just after the test, and was as long on its way as that: nothing is left of it, and it will grow again
            self.far = p.since - p.down;
            self.doubt();
            self.doubt = DOUBT;
            return false;
        }
        if p.since < LATEST + p.long { self.passed_last = Some(p) }
        false
    }

    fn weigh(&mut self, level: f32, out: f32, near: f32) -> bool {
        match &mut self.state {
            State::Testing { left, before } => {
                // an input that is just falling may have fallen with it
                if *left > 1 || level > self.last[0] - FALLING { *left -= 1 }
                let (before, over) = (*before, *left == 0);
                let long = TEST + self.far;
                if over && level < before - FALL { self.state = State::Waiting { left: WAIT[self.fell], more: SWELL, before, low: level, high: -120.0 } } else if over {
                    self.believe();
                    self.passed_last = Some(Passed { before, since: long, long, down: 0 });
                }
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
        if self.hole(level) { return false }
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
        // or as loud as it goes: a sine at full scale is 3 dB below it on average
        self.full = if heard && level > LOUD - 3.0 { self.full + 1 } else { 0 };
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
        if heard && odd { self.test(self.recent) }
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
    /// Hears a tone at `level(seconds)` for so long, with the output as `near` its loudest. When it first made the output silent, and whether it shut.
    fn hear(g: &mut Guard, seconds: f32, near: f32, level: impl Fn(f32) -> f32) -> (f32, bool) {
        let (mut asked, mut shut) = (NEVER, false);
        for i in 0..(seconds * RATE) as usize {
            let t = i as f32 / RATE;
            g.gain();
            shut |= g.hear(level(t) * (TAU * 1000.0 * t).sin(), 0.1, near);
            if is_silent(g) { asked = asked.min(t) }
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
            hear(&mut g, 2.5, 0.1, held);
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

    /// Our own sound at full level, back after so many samples: how often it shut, and for how long the output was silent and not.
    fn ours(g: &mut Guard, seconds: f32, late: usize) -> (u32, f32, f32) {
        let (mut shut, mut silent, mut way) = (0, 0, std::collections::VecDeque::from(vec![1.0; late]));
        let n = (seconds * RATE) as usize;
        for i in 0..n {
            // a little noise starts it again after any silence
            let x = way.pop_front().unwrap_or(0.0_f32).max(0.0001) * (i as f32 * 0.13).sin();
            let y = (1.5 * way_back(x, i)).min(1.0) * g.gain();
            way.push_back(y);
            shut += g.hear(x, y, y) as u32;
            silent += (y == 0.0) as u32;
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
            let silent = (0..180).filter(|_| { hear(&mut g, 0.02, 0.1, held); is_silent(&g) }).count() as f32 * LOOK;
            assert!((silent - want).abs() < 0.021, "{samples} samples: {silent} s");
        }
        // it has only just begun to fall when the test would be over
        let mut g = Guard::new(RATE);
        while !is_silent(&g) { hear(&mut g, 0.02, 0.1, held); }
        hear(&mut g, 0.3, 0.1, |t| 0.1 * 10.0_f32.powf(-15.0 * (t - 0.09).clamp(0.0, 0.1)));
        assert!(matches!(g.state, State::Waiting { .. }), "{:?}", g.state);
    }

    #[test]
    fn a_soft_note_that_swells_gets_more_time_and_one_that_dies_away_does_not() {
        // dB a second, from 20 dB below the note that stopped; seconds of silence, until it is nearly as loud or the wait is over
        for (slope, want) in [(-10.0, 0.92), (8.0, 1.6)] {
            let mut g = Guard::new(RATE);
            while !is_silent(&g) { hear(&mut g, 0.02, 0.1, held); }
            let mut looks = 0;
            while is_silent(&g) {
                let t = looks as f32 * LOOK;
                hear(&mut g, 0.02, 0.1, |_| if t < 0.3 { 0.0 } else { 0.01 * 10.0_f32.powf(slope * (t - 0.3) / 20.0) });
                looks += 1;
            }
            let silent = looks as f32 * LOOK;
            assert!((silent - want).abs() < 0.1, "{slope} dB/s: {silent} s");
        }
    }

    #[test]
    fn a_player_who_mutes_in_the_test_twice_and_rests_is_heard_and_after_the_third_time_it_is_over() {
        let mut g = Guard::new(RATE);
        for (fell, rest) in [(1, 1.0), (2, 2.2)] {
            while !is_silent(&g) { hear(&mut g, 0.02, 0.1, held); }
            assert!(!hear(&mut g, rest, 0.1, |_| 0.0).1 && !is_silent(&g));
            assert_eq!(g.fell, fell);
        }
        while !is_silent(&g) { hear(&mut g, 0.02, 0.1, held); }
        assert!(!hear(&mut g, 2.9, 0.1, |_| 0.0).1 && hear(&mut g, 0.4, 0.1, |_| 0.0).1);
    }
}
