//! Keeps an input in step with an output that runs by another clock, or at another rate. macOS does this for two devices that it has joined; Windows has nothing
//! like it, and there even the two sides of one interface are two streams (`windows.rs`). The input is read a little quicker or slower than it comes, by as
//! much as the clocks differ: a few millionths, which nobody hears.
//!
//! Times are seconds of any steady clock, the same for both calls.

/// Steps between two samples of the input for which the filter is worked out; between those it is a straight line.
const STEPS: usize = 256;
/// Samples of the input on each side that make one of the output, at equal rates.
const HALF: usize = 16;
/// The most that it reads quicker or slower, as a share: 5 cents, and only until it has settled.
const MOST: f64 = 0.003;
/// How quickly it settles, in radians a second: slow, so that the pitch doesn't tremble with the times of the calls.
const PACE: f64 = 0.5;
/// For so many seconds at the start it learns quicker, or clocks far apart would use up what is in hand.
const LEARNS: (f64, f64) = (8.0, 2.0);
/// What is kept in hand for calls that come late, in seconds: at first, and how it grows each time that wasn't enough.
const SPARE: (f64, f64, f64) = (0.0005, 0.0005, 0.012);
/// From the first of these seconds to the second it only watches, silent, how unevenly the calls come, and takes as much in hand as that needs. Without this
/// the first notes had gaps. Before that, the devices are still starting.
const WATCHES: (f64, f64) = (0.1, 1.0);
/// This far and half a block from where it should be, evened out, it jumps: to catch up would take seconds, out of tune.
const FAR: f64 = 0.003;

/// Trial only: what happened when, with a figure or two.
pub type Said = Vec<(f64, &'static str, f64, f64)>;

pub struct Follower {
    pub said: Said,
    far: f64,
    channels: usize,
    /// Samples a second of the input, and how many of them go into one of the output.
    rate: f64,
    base: f64,
    half: usize,
    filter: Vec<f32>,
    /// The latest samples of every channel, and how many have come since the start.
    ring: Vec<f32>,
    room: usize,
    written: u64,
    /// The largest block that has come.
    block: f64,
    /// When the last one came, by a clock that evens out how punctual the calls are.
    came: Option<f64>,
    /// The input has had a gap, so that its clock begins anew with the next block.
    anew: bool,
    /// Blocks in a row that came late by most of a block: two are no accident, the input has lost something.
    tardy: u32,
    /// Where the output is in the input.
    read: f64,
    runs: bool,
    /// How far it is behind where it should be, evened out, and the sum of that.
    off: f64,
    sum: f64,
    /// Seconds since it began.
    age: f64,
    spare: f64,
    /// Goes up from 0 to 1 after a gap.
    fade: f32,
    lost: u32,
    /// Whether the input was away for longer than it is uneven, at the start.
    bursts: bool,
    /// When the last block came, and the spare then, if it only watched.
    last: (f64, Option<f64>),
}

impl Follower {
    /// `block`: the samples in which the input is expected to come.
    pub fn new(channels: usize, input: f64, output: f64, block: usize) -> Self {
        let base = input / output;
        let wide = base.max(1.0);
        let half = (HALF as f64 * wide).ceil() as usize;
        // a sinc under a Kaiser window, from -half to half; a lower output rate takes off what it can't hold
        let bessel = |x: f64| (1..30).fold((1.0, 1.0), |(sum, t): (f64, f64), k| { let t = t * (x / 2.0 / k as f64).powi(2); (sum + t, t) }).0;
        let edge = 0.94 / wide;
        let at = |x: f64| {
            let (w, p) = (x / half as f64, std::f64::consts::PI * edge * x);
            if w.abs() >= 1.0 { 0.0 } else { edge * if p == 0.0 { 1.0 } else { p.sin() / p } * bessel(8.0 * (1.0 - w * w).sqrt()) / bessel(8.0) }
        };
        let mut filter = Vec::with_capacity((STEPS + 1) * 2 * half);
        for s in 0..=STEPS {
            let row: Vec<f64> = (0..2 * half).map(|k| at(k as f64 - (half - 1) as f64 - s as f64 / STEPS as f64)).collect();
            // every row passes a constant as it is
            let all: f64 = row.iter().sum();
            filter.extend(row.iter().map(|x| (x / all) as f32));
        }
        let room = ((input as usize).max(8 * block) + 4 * half).next_power_of_two();
        Self {
            far: std::env::var("TRIAL_FAR").ok().and_then(|x| x.parse().ok()).unwrap_or(FAR), said: Said::with_capacity(4000), channels, rate: input, base, half, filter, ring: vec![0.0; room * channels], room, written: 0, block: block as f64, came: None, anew: false, tardy: 0, read: 0.0, runs: false, off: 0.0, sum: 0.0, age: 0.0,
            spare: std::env::var("TRIAL_SPARE").ok().and_then(|x| x.parse().ok()).unwrap_or(SPARE.0), fade: 0.0, lost: 0, bursts: false, last: (f64::MAX, None),
        }
    }

    /// Times that the input wasn't there when it was needed, or far too much of it was. Each is a gap.
    pub fn lost(&self) -> u32 {
        self.lost
    }

    /// Samples of the input that are in hand after each block, if all goes well: a block that may be under way, the filter's half, and the spare.
    pub fn behind(&self) -> f64 {
        self.block + self.half as f64 + self.spare * self.rate
    }

    /// How far it is behind now, in samples of the input.
    pub fn distance(&self) -> f64 {
        self.behind() + self.off.max(0.0)
    }

    /// The input says that it has lost something.
    pub fn broke(&mut self) {
        self.anew = true;
    }

    /// `frames` more have come, just now: `sample(frame, channel)` gives them.
    pub fn push(&mut self, frames: usize, now: f64, sample: impl Fn(usize, usize) -> f32) {
        if frames == 0 { return }
        for f in 0..frames {
            let at = ((self.written + f as u64) as usize & (self.room - 1)) * self.channels;
            for c in 0..self.channels { self.ring[at + c] = sample(f, c) }
        }
        self.written += frames as u64;
        // away for so long it wasn't uneven, it has lost something: what that took in hand while it watched isn't needed. A second time, that is its way
        if now - self.last.0 > 2.0 * self.block / self.rate + 0.003 && let Some(s) = self.last.1 { (self.spare, self.runs, self.bursts) = (s, false, true) }
        self.last = (now, (self.age < WATCHES.1 && !self.bursts).then_some(self.spare));
        self.block = self.block.max((frames as f64).min(self.room as f64 / 8.0));
        let long = frames as f64 / self.rate;
        let tardy = self.came.is_some_and(|t| now - t - long > (0.8 * self.block / self.rate).max(0.0015));
        self.tardy = if tardy { self.tardy + 1 } else { 0 };
        if self.tardy == 2 { (self.anew, self.tardy) = (true, 0) }
        self.came = Some(match self.came.map(|t| t + long) {
            Some(due) if !std::mem::take(&mut self.anew) && (now - due).abs() < 4.0 * self.block / self.rate + 0.05 => due + 0.05 * (now - due),
            _ => now,
        });
    }

    /// Whether `pull` for `n` samples would find too little, so that it is better asked a little later.
    pub fn short(&self, n: usize) -> bool {
        self.runs && !self.has(n as f64 * self.base)
    }

    /// Fills `out`, all channels of a sample together, or leaves it silent as long as too little has come. False if that is a gap.
    pub fn pull(&mut self, out: &mut [f32], now: f64) -> bool {
        out.fill(0.0);
        let n = out.len() / self.channels.max(1);
        let Some(came) = self.came else { return true };
        if n == 0 { return true }
        // as if the input came sample by sample: it would be here. One that has stopped doesn't go on for ever
        let here = self.written as f64 + ((now - came) * self.rate).clamp(-self.block, 2.0 * self.block);
        let need = n as f64 * self.base;
        // what is still in the ring is old
        if !self.runs && now - came > 1.5 * self.block / self.rate + self.spare { return true }
        if !self.runs {
            self.read = here - self.behind() - need;
            if self.read < self.half as f64 || !self.has(need) { return true }
            (self.runs, self.off, self.fade) = (true, 0.0, 0.0);
        }
        let mut off = here - self.read - need - self.behind();
        let mut whole = true;
        let watches0 = self.age < WATCHES.1;
        if off > self.block + 0.02 * self.rate || self.off.abs() > self.far * self.rate + 0.5 * self.block {
            // one side has missed some
            if !watches0 { self.said.push((now, "far", 1000.0 * off / self.rate, 1000.0 * self.off / self.rate)) }
            self.read += off;
            (off, self.off, self.fade, whole) = (0.0, 0.0, 0.0, false);
            self.lost += 1;
        }
        let watches = self.age < WATCHES.1;
        if watches && self.age > WATCHES.0 {
            let short = self.end(need) - self.written as f64;
            let more = (short / self.rate + SPARE.1).min(SPARE.2 - self.spare);
            if short > 0.0 && more > 0.0 {
                self.spare += more;
                self.read -= more * self.rate;
            }
        }
        if !self.has(need) {
            if watches { self.age += need / self.rate } else { self.spare = (self.spare + SPARE.1).min(SPARE.2) }
            (self.runs, self.anew) = (false, true);
            if !watches { self.said.push((now, "short", 1000.0 * (self.end(need) - self.written as f64) / self.rate, 1000.0 * self.spare)) }
            if whole && !watches { self.lost += 1 }
            return false;
        }
        let time = need / self.rate;
        self.off += (off - self.off) * (time / 0.25).min(1.0);
        self.age += time;
        let pace = if self.age < LEARNS.0 { LEARNS.1 } else { PACE };
        let pull = 2.0 * pace / self.rate * self.off + self.sum;
        // it learns nothing while it can't do what it wants
        if pull.abs() < MOST { self.sum = (self.sum + pace * pace / self.rate * self.off * time).clamp(-MOST / 2.0, MOST / 2.0) }
        let step = self.base * (1.0 + pull.clamp(-MOST, MOST));
        for f in out.chunks_exact_mut(self.channels) {
            let at = self.read.floor();
            let part = (self.read - at) * STEPS as f64;
            let row = (part as usize).min(STEPS - 1);
            let t = (part - row as f64) as f32;
            let (a, b) = self.filter[row * 2 * self.half..(row + 2) * 2 * self.half].split_at(2 * self.half);
            let first = at as usize + 1 - self.half;
            for (k, (a, b)) in a.iter().zip(b).enumerate() {
                let (w, at) = (a + t * (b - a), (first + k & (self.room - 1)) * self.channels);
                for (o, x) in f.iter_mut().zip(&self.ring[at..at + self.channels]) { *o += w * x }
            }
            if self.fade < 1.0 {
                self.fade = (self.fade + 1.0 / 128.0).min(1.0);
                for o in f { *o *= self.fade }
            }
            self.read += step;
        }
        if watches {
            out.fill(0.0);
            (self.fade, self.lost) = (0.0, 0);
        }
        whole
    }

    /// The last sample of the input that so many more need.
    fn end(&self, need: f64) -> f64 {
        self.read + need * (1.0 + MOST) + self.half as f64 + 1.0
    }

    /// Whether the samples for so many more are in the ring.
    fn has(&self, need: f64) -> bool {
        self.end(need) <= self.written as f64 && self.written as f64 - self.read + (self.half as f64) < self.room as f64
    }
}

/// Counts the blocks that a system's mixer had to do without: it has taken fewer than the clock says. Its signals don't tell, they come unevenly.
pub struct Mixer {
    period: f64,
    rate: f64,
    /// Samples that it has had.
    given: f64,
    /// How far it was behind the clock with them at best, and the same for the last quarter of a second only, with the end of that.
    usual: Option<f64>,
    best: f64,
    until: Option<f64>,
}

impl Mixer {
    pub fn new(period: u32, rate: u32) -> Self {
        Self { period: period as f64, rate: rate as f64, given: 0.0, usual: None, best: f64::MAX, until: None }
    }

    /// It has room for `n` more. How many blocks it turns out to have missed.
    pub fn took(&mut self, n: u32, now: f64) -> u32 {
        const WINDOW: f64 = 0.25;
        self.best = self.best.min(now * self.rate - self.given);
        self.given += n as f64;
        // a device may take a while to start: the first quarter of a second says nothing
        let Some(until) = self.until else {
            (self.best, self.until) = (f64::MAX, Some(now + WINDOW));
            return 0;
        };
        if now < until { return 0 }
        let mut missed = 0.0;
        self.usual = Some(match self.usual {
            None => f64::MAX,
            Some(f64::MAX) => self.best,
            // the clocks may differ by two thousandths, or less with the shortest blocks
            Some(u) => {
                let usual = u + (0.002 * WINDOW * self.rate).min(0.2 * self.period);
                missed = ((self.best - usual) / self.period - 0.1).round().max(0.0);
                (usual + missed * self.period).min(self.best)
            }
        });
        (self.best, self.until) = (f64::MAX, Some(now + WINDOW));
        missed as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// Two devices with clocks of their own and calls that come late by chance. `input` and `output`: rate as they say, error in millionths, and block.
    struct Bench { input: (f64, f64, usize), output: (f64, f64, usize), jitter: f64, hz: f64 }

    impl Bench {
        /// What comes out from `skip` seconds on, and the follower.
        fn run(&self, seconds: f64, skip: f64) -> (Vec<f32>, Follower) {
            let Bench { input: (ri, ei, bi), output: (ro, eo, bo), jitter, hz } = *self;
            let mut f = Follower::new(2, ri, ro, bi);
            let (true_in, true_out) = (ri * (1.0 + ei * 1e-6), ro * (1.0 + eo * 1e-6));
            let mut seed = 1_u32;
            let mut late = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); jitter * (seed >> 8) as f64 / (1 << 24) as f64 };
            let (mut i, mut o, mut all, mut out) = (1_usize, 0_usize, Vec::new(), vec![0.0; 2 * bo]);
            let (mut ti, mut to) = ((bi as f64) / true_in + late(), 0.0003 + late());
            while to < seconds {
                if ti <= to {
                    let from = (i - 1) * bi;
                    f.push(bi, ti, |k, c| if c == 0 { (TAU * hz * (from + k) as f64 / true_in).sin() as f32 } else { 0.25 });
                    i += 1;
                    ti = (i * bi) as f64 / true_in + late();
                } else {
                    f.pull(&mut out, to);
                    if to > skip { all.extend(&out) }
                    o += 1;
                    to = 0.0003 + (o * bo) as f64 / true_out + late();
                }
            }
            (all, f)
        }
    }

    /// How far below a sine of any frequency near `hz` the rest is, in dB, in pieces of a tenth of a second.
    fn rest(x: &[f32], rate: f64, hz: f64) -> f64 {
        let n = (rate / 10.0) as usize;
        let left = |piece: &[f32], off: f64| {
            let w = TAU * hz * (1.0 + off) / rate;
            let (mut ss, mut cc, mut sc, mut xs, mut xc, mut xx) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            for (i, x) in piece.iter().enumerate() {
                let ((s, c), x) = ((w * i as f64).sin_cos(), *x as f64);
                (ss, cc, sc, xs, xc, xx) = (ss + s * s, cc + c * c, sc + s * c, xs + x * s, xc + x * c, xx + x * x);
            }
            let d = ss * cc - sc * sc;
            let (a, b) = ((xs * cc - xc * sc) / d, (xc * ss - xs * sc) / d);
            (xx - a * xs - b * xc).max(1e-30) / xx
        };
        // every tenth piece; the frequency in ever finer steps
        x.chunks_exact(n).step_by(10).map(|piece| {
            let (mut best, mut step) = ((0.0, 1.0), 2e-4);
            for _ in 0..5 {
                best = (-4..=4).map(|k| best.0 + k as f64 * step).map(|at| (at, left(piece, at))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                step /= 5.0;
            }
            10.0 * best.1.log10()
        }).fold(-200.0, f64::max)
    }

    #[test]
    fn clocks_that_differ_leave_no_gap_and_no_tremble() {
        let cases = [
            ((48000.0, 0.0, 144), (48000.0, 0.0, 144)), ((48000.0, 150.0, 144), (48000.0, -150.0, 144)), ((48000.0, -300.0, 480), (48000.0, 200.0, 128)),
            ((44100.0, 80.0, 441), (48000.0, 0.0, 144)), ((96000.0, -50.0, 288), (44100.0, 90.0, 132)),
        ];
        let check = |input: (f64, f64, usize), output: (f64, f64, usize)| {
            let (out, f) = Bench { input, output, jitter: 0.0003, hz: 1000.0 }.run(24.0, 14.0);
            let (left, right): (Vec<f32>, Vec<f32>) = out.chunks(2).map(|f| (f[0], f[1])).unzip();
            let r = rest(&left, output.0 * (1.0 + output.1 * 1e-6), 1000.0);
            assert_eq!(f.lost(), 0, "{input:?} to {output:?}");
            assert!(r < -66.0, "{input:?} to {output:?}: the rest is at {r:.1} dB");
            assert!(right.iter().all(|x| (x - 0.25).abs() < 1e-5), "the channels stay apart, and a constant stays as it is");
        };
        std::thread::scope(|s| for (i, o) in cases { s.spawn(move || check(i, o)); });
    }

    #[test]
    fn it_stays_as_far_behind_as_it_says() {
        // a step in the input comes out when `behind` says
        let (rate, block) = (48000.0, 128);
        let mut f = Follower::new(1, rate, rate, block);
        let (mut out, mut at) = (vec![0.0; block], None);
        for k in 1..2000 {
            let now = (k * block) as f64 / rate;
            f.push(block, now, |i, _| if (k - 1) * block + i >= 100_000 { 1.0 } else { 0.0 });
            f.pull(&mut out, now);
            if at.is_none() { at = out.iter().position(|x| *x > 0.5).map(|i| k * block + i) }
        }
        // the block that is pulled is over by then
        let late = at.unwrap() as f64 - 100_000.0 - block as f64;
        assert!((late - f.behind()).abs() < 2.0, "{late} samples, not {}", f.behind());
    }

    #[test]
    fn calls_that_come_late_give_it_more_in_hand() {
        let (_, f) = Bench { input: (48000.0, 0.0, 144), output: (48000.0, 20.0, 144), jitter: 0.004, hz: 440.0 }.run(30.0, 0.0);
        assert!(f.lost() <= 6, "{} gaps", f.lost());
        let before = f.lost();
        let (_, f) = Bench { input: (48000.0, 0.0, 144), output: (48000.0, 20.0, 144), jitter: 0.004, hz: 440.0 }.run(120.0, 0.0);
        assert!(f.lost() <= before + 2, "it learns: {before} in the first half minute, {} in two", f.lost());
    }

    /// 0.5 all along, with one side away from 900 blocks on for so many seconds. How many samples were silent, and how far off the pitch was 0.8 s later and after.
    fn gap(block: usize, input: bool, long: f64) -> (usize, f64, Follower) {
        let (rate, mut f, mut out) = (48000.0, Follower::new(1, 48000.0, 48000.0, block), vec![0.0; block]);
        let (mut silent, mut off, from) = (0, 0.0_f64, 900.0 * block as f64 / 48000.0);
        for k in 1..2000 {
            let now = (k * block) as f64 / rate;
            let away = now > from && now <= from + long;
            if !(away && input) { f.push(block, now, |_, _| 0.5) }
            if away && !input { continue }
            let was = f.read;
            f.pull(&mut out, now + 0.0001);
            if k > 800 { silent += out.iter().filter(|x| **x < 0.25).count() }
            if now > from + long + 0.8 { off = off.max(((f.read - was) / block as f64 - 1.0).abs()) }
        }
        (silent, off, f)
    }

    #[test]
    fn a_short_gap_at_either_side_stays_short_and_in_tune() {
        for block in [144, 480] {
            for long in [0.01, 0.015, 0.03, 0.06, 0.1] {
                let (silent, off, f) = gap(block, true, long);
                let most = (long * 48000.0) as usize + 4 * block + 200;
                assert!(silent <= most, "{block}, input away for {long} s: {silent} samples are silent, more than {most}");
                assert!(off < 1e-3 && f.lost() <= 2, "{block}, input, {long} s: {off} off pitch, {} gaps", f.lost());
                let (silent, off, f) = gap(block, false, long);
                assert!(silent <= 2 * block + 200 && off < 1e-3 && f.lost() <= 2, "{block}, output, {long} s: {silent} silent, {off} off pitch, {} gaps", f.lost());
            }
        }
    }

    #[test]
    fn it_goes_on_after_the_input_has_stopped_for_a_while() {
        let mut f = Follower::new(1, 48000.0, 48000.0, 128);
        let mut out = vec![0.0; 128];
        let mut heard = [0; 3];
        for k in 1..3000 {
            let (now, part) = (k as f64 * 128.0 / 48000.0, k / 1000);
            if part != 1 { f.push(128, now, |_, _| 0.5) }
            f.pull(&mut out, now);
            heard[part] += out.iter().filter(|x| **x > 0.49).count();
        }
        assert!(heard[0] > 70_000 && heard[1] < 1000 && heard[2] > 120_000, "{heard:?}");
        assert!(f.lost() <= 2, "{} gaps", f.lost());
    }

    /// Calls as they came on a Windows computer: `TRACE` names files with a line for each, its second, i or o, and its samples.
    #[test]
    #[ignore = "needs files"]
    fn replay() {
        for name in std::env::var("TRACE").unwrap().split_whitespace() {
            let text = std::fs::read_to_string(name).unwrap();
            let calls: Vec<(f64, bool, usize)> = text.lines().map(|l| { let mut p = l.split(','); (p.next().unwrap().parse().unwrap(), p.next() == Some("i"), p.next().unwrap().parse().unwrap()) }).collect();
            let block = calls.iter().find(|c| c.1).unwrap().2;
            let (mut f, mut at, mut lost, mut when) = (Follower::new(1, 48000.0, 48000.0, block), 0, 0, Vec::new());
            for (t, input, n) in calls {
                if input { f.push(n, t, |k, _| (TAU * 997.0 * (at + k) as f64 / 48000.0).sin() as f32); at += n } else { f.pull(&mut vec![0.0; n], t); }
                if f.lost() != lost { lost = f.lost(); when.push((t * 100.0).round() / 100.0) }
            }
            println!("{name}: {} gaps {when:?}, {:.1} ms spare", f.lost(), f.spare * 1000.0);
        }
    }

    #[test]
    fn old_samples_are_not_played_again_when_the_input_stops() {
        for block in [128, 144, 480] {
            let (mut f, mut out, mut sound) = (Follower::new(1, 48000.0, 48000.0, block), vec![0.0; block], 0);
            f.spare = SPARE.2;
            for k in 1..6 * 48000 / block {
                let now = (k * block) as f64 / 48000.0;
                if now < 3.0 { f.push(block, now, |_, _| 0.5) }
                f.pull(&mut out, now + 0.0001);
                if now > 3.1 { sound += out.iter().filter(|x| x.abs() > 1e-6).count() }
            }
            assert!(sound == 0 && f.lost() <= 1, "{block}: {sound} samples, {} gaps", f.lost());
        }
    }

    #[test]
    fn a_gap_while_it_watches_costs_no_delay() {
        for (from, long) in [(0.5, 0.012), (0.5, 0.03), (0.5, 0.1), (1.0, 0.03), (1.09, 0.03)] {
            let (mut f, mut out) = (Follower::new(1, 48000.0, 48000.0, 144), vec![0.0; 144]);
            for k in 1..1000 {
                let now = k as f64 * 0.003;
                if !(from..from + long).contains(&now) { f.push(144, now, |_, _| 0.5) }
                f.pull(&mut out, now + 0.0001);
            }
            assert!(f.spare < 0.002 && out.iter().all(|x| *x > 0.49), "{from}, {long}: {} s", f.spare);
        }
    }

    #[test]
    fn an_input_that_always_comes_in_bursts_is_learned_while_it_watches() {
        for block in [128, 144] {
            let (mut f, mut out) = (Follower::new(1, 48000.0, 48000.0, block), vec![0.0; block]);
            for k in 1..3000 {
                let now = (k * block) as f64 / 48000.0;
                if k % 4 == 0 { for _ in 0..4 { f.push(block, now, |_, _| 0.5) } }
                f.pull(&mut out, now + 0.0001);
            }
            assert_eq!(f.lost(), 0, "{block}: {} s in hand", f.spare);
        }
    }

    #[test]
    fn a_little_patience_spares_a_gap_when_the_input_comes_late() {
        // as Windows' mixer does it: blocks of 10 ms, and from the fourth second on every second one comes late
        let run = |patience: f64| {
            let (mut f, mut out, mut came, mut off) = (Follower::new(1, 48000.0, 48000.0, 480), vec![0.0; 480], 1, 0.0_f64);
            let due = |k: usize| k as f64 * 0.01 + if k > 400 && k.is_multiple_of(2) { 0.0045 } else { 0.0 };
            for k in 1..3000 {
                let asked = k as f64 * 0.01 + 0.002;
                let mut now = asked;
                loop {
                    while due(came) <= now { f.push(480, due(came), |_, _| 0.5); came += 1 }
                    if !f.short(480) || now - asked >= patience { break }
                    now += 0.0005;
                }
                let was = f.read;
                f.pull(&mut out, asked);
                if k > 1000 { off = off.max(((f.read - was) / 480.0 - 1.0).abs()) }
            }
            (f.lost(), f.spare, off)
        };
        let (gaps, _, _) = run(0.0);
        assert!(gaps > 0, "the case is no case");
        let (gaps, spare, off) = run(0.005);
        assert!(gaps == 0 && spare <= SPARE.0 && off < 1e-3, "{gaps} gaps, {spare} s in hand, {off} off pitch");
    }

    #[test]
    fn a_device_that_starts_slowly_has_missed_nothing() {
        for pause in [0.05, 0.15] {
            let mut m = Mixer::new(144, 48000);
            let all: u32 = (0..1000).map(|k| m.took(144, k as f64 * 0.003 + if k > 0 { pause } else { 0.0 })).sum();
            assert_eq!(all, 0, "{pause}");
        }
    }

    #[test]
    fn it_sees_that_the_mixer_missed_a_block() {
        for (period, jitter) in [(48_u32, 0.001), (128, 0.004), (480, 0.004), (480, 0.0)] {
            let (mut m, mut seed, mut missed) = (Mixer::new(period, 48000), 1_u32, Vec::new());
            for k in 0..6000 {
                // one is left out after a third, and two after two thirds; the clocks differ
                let gone = if k > 4000 { 3 } else if k > 2000 { 1 } else { 0 };
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let now = (k + gone) as f64 * period as f64 / 48005.0 + jitter * (seed >> 8) as f64 / (1 << 24) as f64;
                let n = m.took(period, now);
                if n > 0 { missed.push(n) }
            }
            assert_eq!(missed.iter().sum::<u32>(), 3, "{period}, {jitter}: {missed:?}");
        }
    }
}
