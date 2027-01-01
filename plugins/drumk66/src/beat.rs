//! The rhythm section: the rhythms of rhythms.txt, what a measure of one or two of them is, and where in it the clock is.
//!
//! A measure has 48 clocks, a waltz 36, and a beat 12. Measure and clock come from the song's position while it plays, so wherever that starts, jumps or repeats, the same beat plays the same.

use crate::kit::{DRUMS, Drum};
use std::sync::OnceLock;
use synth_dsp::arp::{Clock, Transport};

pub const CLOCKS: usize = 48;
const WALTZ: usize = 36;
/// How many beats a clock lasts.
pub const CLOCK: f64 = 1.0 / 12.0;
/// What each drum does at each clock, bit 0 the first. The guiro's bits last as long as it scrapes.
pub type Rows = [u64; DRUMS];
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Measure { pub clocks: usize, pub rows: Rows }

/// Ten keys, each with a rhythm for either place of the switch.
pub const KEYS: usize = 10;
pub struct Rhythm { pub name: &'static str, pub measure: Measure }
pub fn book() -> &'static [Rhythm] {
    static ALL: OnceLock<Vec<Rhythm>> = OnceLock::new();
    ALL.get_or_init(|| read(include_str!("rhythms.txt")).expect("rhythms.txt"))
}

const NAMES: [(&str, Drum); DRUMS] = {
    use Drum::*;
    [
        ("BD", Bass), ("S1", Snare1), ("S2", Snare2), ("RS", Rim), ("HH", Hat), ("C1", Cymbal1), ("C2", Cymbal2), ("CB", CowBell), ("CO", Conga), ("LB", LargeBongo), ("SB", SmallBongo), ("CL", Claves),
        ("QU", Quijada), ("GU", Guiro), ("TB", Tambourine),
    ]
};
fn read(text: &'static str) -> Result<Vec<Rhythm>, String> {
    let mut all = Vec::<Rhythm>::new();
    for (n, line) in text.lines().enumerate() {
        let wrong = |what: &str| format!("line {}: {what}: {line}", n + 1);
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue }
        let (key, rest) = line.split_once(' ').ok_or_else(|| wrong("two words are needed"))?;
        let rest = rest.trim();
        if key == "rhythm" {
            all.push(Rhythm { name: rest, measure: Measure { clocks: CLOCKS, rows: [0; DRUMS] } });
            continue;
        }
        let measure = &mut all.last_mut().ok_or_else(|| wrong("whose row?"))?.measure;
        if key == "clocks" {
            measure.clocks = rest.parse().ok().filter(|n| [CLOCKS, WALTZ].contains(n)).ok_or_else(|| wrong("48 or 36"))?;
            continue;
        }
        let row = NAMES.iter().find(|k| k.0 == key).ok_or_else(|| wrong("no such drum"))?.1;
        if rest.is_empty() || measure.clocks % rest.len() != 0 { return Err(wrong("doesn't divide a measure")) }
        let wide = measure.clocks / rest.len();
        for (i, sign) in rest.bytes().enumerate() {
            match sign { b'.' => continue, b'x' => {} _ => return Err(wrong("x or a dot")) }
            // a scrape ends a clock before the next place, unless it goes on there
            let on = if row != Drum::Guiro { 1 } else if rest.as_bytes().get(i + 1) == Some(&b'x') { wide } else { wide - 1 };
            measure.rows[row as usize] |= ((1u64 << on) - 1) << (i * wide);
        }
    }
    if all.len() != 2 * KEYS { return Err(format!("{} rhythms", all.len())) }
    Ok(all)
}

/// What the switch and the keys say, as it is read at the start of each measure.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Score {
    /// One of the keys, and one that is pushed with it.
    pub key: usize,
    pub and: Option<usize>,
    /// The switch is at the lower row of names.
    pub lower: bool,
}
impl Score {
    fn rhythm(&self, key: usize) -> &'static Rhythm { &book()[key.min(KEYS - 1) + if self.lower { KEYS } else { 0 }] }
    pub fn clocks(&self) -> usize { self.rhythm(self.key).measure.clocks }
    pub fn measure(&self) -> Measure {
        let Measure { clocks, mut rows } = self.rhythm(self.key).measure;
        if let Some(k) = self.and { for (r, more) in rows.iter_mut().zip(self.rhythm(k).measure.rows) { *r |= more & ((1 << clocks) - 1) } }
        Measure { clocks, rows }
    }
}
/// How many clocks from `at` on a row goes on.
pub fn lasts(row: u64, at: usize) -> u32 { (row >> at).trailing_ones() }
/// Whether a stroke begins there.
pub fn begins(row: u64, at: usize) -> bool { row >> at & 1 == 1 && (at == 0 || row >> (at - 1) & 1 == 0) }

/// Started in a playing song at most this far into a clock, it still plays that.
const LATE: f64 = 0.5;

#[derive(Clone)]
pub struct Leader {
    clock: Clock,
    tempo: f64,
    on: bool,
    /// Just started: the first clock may be due though no line was passed.
    fresh: bool,
    /// The line, counted from the song's or its own start, that the measure numbered 0 begins at.
    from: i64,
    /// What plays since the measure began, and its number.
    score: Option<Score>,
    now: Measure,
    number: i64,
    at: usize,
}
impl Default for Leader {
    fn default() -> Self { Self { clock: Clock::default(), tempo: 120.0, on: false, fresh: false, from: 0, score: None, now: Measure { clocks: CLOCKS, rows: [0; DRUMS] }, number: -1, at: 0 } }
}
impl Leader {
    /// Call it before each run of samples, with where the song is; without a beat, it keeps its own time at that tempo.
    pub fn follow(&mut self, t: &Transport) {
        self.tempo = t.tempo;
        self.clock.follow(t);
    }
    /// Seconds from one clock to the next.
    pub fn clock_seconds(&self) -> f64 { CLOCK * 60.0 / self.tempo.max(1.0) }
    /// From measure 1, or in a playing song from where that is.
    pub fn start(&mut self) {
        if self.on { return }
        (self.on, self.fresh, self.from, self.score) = (true, true, 0, None);
        if self.clock.playing() { self.clock.join() } else { self.clock.restart(CLOCK) }
    }
    pub fn stop(&mut self) { self.on = false }
    pub fn running(&self) -> bool { self.on }
    /// The clock in the measure, while it runs.
    pub fn place(&self) -> Option<usize> { self.on.then_some(self.at) }

    /// One sample on, also while it is stopped. What the drums do, if a clock begins here, and which that is.
    #[inline]
    pub fn next(&mut self, s: &Score, sr: f32) -> Option<(&Rows, usize)> {
        let tick = self.clock.next(CLOCK, sr);
        if !self.on { return None }
        // a song's measures count from its start
        if self.clock.playing() { self.from = 0 }
        let fresh = std::mem::take(&mut self.fresh);
        if !(tick || fresh && self.clock.progress() < LATE) { return None }
        let line = self.clock.line() - self.from;
        let was = self.score.map_or(s.clocks(), |s| s.clocks()) as i64;
        let (mut number, mut at) = (line.div_euclid(was), line.rem_euclid(was));
        if at == 0 || self.score.is_none() || number != self.number {
            // a measure begins, or the song has jumped into another: now the keys count
            let long = s.clocks() as i64;
            if long != was {
                if self.clock.playing() { (number, at) = (line.div_euclid(long), line.rem_euclid(long)) } else { self.from += line - at - number * long }
            }
            (self.score, self.number, self.now) = (Some(*s), number, s.measure());
        }
        self.at = at as usize;
        Some((&self.now.rows, self.at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    const PLAIN: Score = Score { key: 6, and: None, lower: false };
    /// Where snare 1 and the bass drum strike, as clocks from the start, over so many clocks of 2000 samples at 120 beats a minute, in blocks as a host sends them.
    fn run(l: &mut Leader, s: &Score, clocks: std::ops::Range<usize>, song: Option<f64>) -> Vec<(usize, usize, usize)> {
        let mut out = vec![];
        for from in (clocks.start * 2000..clocks.end * 2000).step_by(100) {
            l.follow(&Transport { tempo: 120.0, beat: song.map(|b| b + from as f64 / 24000.0) });
            if !l.running() { l.start() }
            for i in from..from + 100 {
                if let Some((rows, at)) = l.next(s, SR) { for d in 0..2 { if begins(rows[d], at) { out.push(((i + 50) / 2000, d, at)) } } }
            }
        }
        out
    }

    #[test]
    fn the_book_is_whole() {
        let b = book();
        for r in b {
            assert!(r.measure.rows[0] & 1 == 1, "{} has no first beat", r.name);
            assert!(r.measure.rows.iter().all(|x| x >> r.measure.clocks == 0), "{}", r.name);
        }
        let mut all: Vec<_> = b.iter().map(|r| r.measure.rows).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 2 * KEYS);
        for d in Drum::ALL { assert!(b.iter().any(|r| r.measure.rows[d as usize] != 0), "no rhythm has {d:?}") }
        for bad in ["BD x...", "rhythm X\nBD x.x.x", "rhythm X\nclocks 40", "rhythm X\nBD o...", "rhythm X\nZZ x", "rhythm X"] { assert!(read(bad).is_err(), "{bad}") }
    }
    #[test]
    fn it_goes_round_and_the_song_says_where_it_is() {
        let bar = |n: usize| [(0, 0), (12, 1), (24, 0), (30, 0), (36, 1)].map(|(c, d)| (48 * n + c, d, c));
        assert_eq!(run(&mut Leader::default(), &PLAIN, 0..96, None), [bar(0), bar(1)].concat());
        // from the middle of a song's measure it is what playing up to there gives, and at the same places
        assert_eq!(run(&mut Leader::default(), &PLAIN, 0..36, Some(5.0)), [(0, 1, 12), (12, 0, 24), (18, 0, 30), (24, 1, 36)]);
    }
    #[test]
    fn keys_are_read_at_the_start_of_a_measure() {
        let (a, b) = (PLAIN, Score { key: 0, ..PLAIN });
        let mut l = Leader::default();
        run(&mut l, &a, 0..10, None);
        let got: Vec<_> = run(&mut l, &b, 10..120, None).into_iter().filter(|x| x.1 == 0).collect();
        // rock goes on to the end, then a waltz of 36 clocks and another
        assert_eq!(got, [(24, 0, 24), (30, 0, 30), (48, 0, 0), (84, 0, 0)]);
    }
    #[test]
    fn two_keys_sound_together() {
        for lower in [false, true] {
            let of = |key: usize| Score { key, lower, and: None }.measure();
            for (a, b) in [(1, 7), (0, 3), (5, 0)] {
                let (both, x, y) = (Score { key: a, and: Some(b), lower }.measure(), of(a), of(b));
                assert_eq!(both.clocks, x.clocks);
                for i in 0..DRUMS { assert_eq!(both.rows[i], x.rows[i] | y.rows[i] & ((1 << x.clocks) - 1)) }
            }
        }
    }
    #[test]
    fn a_scrape_lasts() {
        let m = read(&"rhythm X\nGU xx.x\n".repeat(20).leak()[..]).unwrap();
        let g = m[0].measure.rows[Drum::Guiro as usize];
        assert!(begins(g, 0) && !begins(g, 12) && lasts(g, 0) == 23 && begins(g, 36) && lasts(g, 36) == 11, "{g:b}");
    }
    #[test]
    fn whatever_is_changed_while_it_plays_it_stays_in_the_measure() {
        let mut rng = synth_dsp::Noise::new(5);
        let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
        let (mut l, mut at) = (Leader::default(), 0.0);
        for _ in 0..20000 {
            let s = Score { key: dice(KEYS), and: [None, Some(0), Some(4)][dice(3)], lower: dice(2) == 0 };
            match dice(20) { 0 => at = dice(1000) as f64 * 0.1, 1 => l.stop(), _ => {} }
            let tempo = 34.0 + dice(376) as f64;
            l.follow(&Transport { tempo, beat: (dice(30) != 0).then_some(at) });
            l.start();
            let mut n = 0;
            for _ in 0..64 {
                if let Some((_, c)) = l.next(&s, SR) { n += 1; assert!(c < CLOCKS) }
                at += tempo / 60.0 / SR as f64;
            }
            assert!(n <= 1);
        }
    }
}
