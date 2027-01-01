//! The rhythm section: the rhythms of rhythms.txt, what a measure of them is with variations, programs and added voices, and where in it the clock is.
//!
//! A measure has 48 clocks, a waltz 36, and a beat 12. Measure and clock come from the song's position while it plays, so wherever that starts, jumps or repeats, the same beat plays the same.

use crate::kit::{DRUMS, Drum};
use std::sync::OnceLock;
use synth_dsp::arp::{Clock, Transport};

pub const CLOCKS: usize = 48;
const WALTZ: usize = 36;
/// How many beats a clock lasts.
pub const CLOCK: f64 = 1.0 / 12.0;
/// What each drum does at each clock, bit 0 the first: the drums in their order, where the tambourine's is its loud stroke and the guiro's its slow scrape, then the tambourine's soft
/// stroke, the guiro's fast scrape, and the accents. The guiro's bits last as long as it scrapes.
pub const ROWS: usize = DRUMS + 3;
pub const SOFT: usize = DRUMS;
pub const FAST: usize = DRUMS + 1;
pub const ACCENT: usize = DRUMS + 2;
pub type Rows = [u64; ROWS];
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Measure { pub clocks: usize, pub rows: Rows }

pub const BUTTONS: usize = 17;
pub const FILLS: usize = 9;
pub struct Rhythm { pub names: [&'static str; 2], versions: [Measure; 2] }
pub struct Book { pub rhythms: Vec<Rhythm>, added: [Measure; 2], fills: [Measure; FILLS] }
pub fn book() -> &'static Book {
    static ALL: OnceLock<Book> = OnceLock::new();
    ALL.get_or_init(|| read(include_str!("rhythms.txt")).expect("rhythms.txt"))
}

const KEYS: [(&str, Drum); DRUMS - 1] = {
    use Drum::*;
    [("BD", Bass), ("SD", Snare), ("RS", Rim), ("HH", Hat), ("CY", Cymbal), ("M", Maracas), ("CL", Claves), ("CB", Bell), ("HB", HighBongo), ("LB", LowBongo), ("LC", Conga), ("TB", Tambourine), ("GU", Guiro)]
};
const FILL_NAMES: [&str; FILLS] = ["1", "2", "3", "4", "5", "6", "7", "HB", "SD"];

fn read(text: &'static str) -> Result<Book, String> {
    const EMPTY: Measure = Measure { clocks: CLOCKS, rows: [0; ROWS] };
    let (mut all, mut fills) = (Vec::<Rhythm>::new(), [EMPTY; FILLS]);
    enum At { Nowhere, Version(usize), Fill(usize) }
    let (mut at, mut clocks) = (At::Nowhere, CLOCKS);
    for (n, line) in text.lines().enumerate() {
        let wrong = |what: &str| format!("line {}: {what}: {line}", n + 1);
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue }
        let (key, rest) = line.split_once(' ').ok_or_else(|| wrong("two words are needed"))?;
        let rest = rest.trim();
        match key {
            "rhythm" => {
                let (a, b) = rest.split_once(" | ").unwrap_or((rest, rest));
                all.push(Rhythm { names: [a, b], versions: [EMPTY; 2] });
                (at, clocks) = (At::Nowhere, CLOCKS);
                continue;
            }
            "clocks" => {
                clocks = rest.parse().ok().filter(|n| [CLOCKS, WALTZ].contains(n)).ok_or_else(|| wrong("48 or 36"))?;
                continue;
            }
            "version" => { at = At::Version(["A", "B"].iter().position(|v| *v == rest).ok_or_else(|| wrong("A or B?"))?); continue }
            "fill" => { at = At::Fill(FILL_NAMES.iter().position(|v| *v == rest).ok_or_else(|| wrong("no such fill"))?); continue }
            _ => {}
        }
        let measure = match at {
            At::Nowhere => return Err(wrong("whose row?")),
            At::Version(v) => &mut all.last_mut().ok_or_else(|| wrong("whose version?"))?.versions[v],
            At::Fill(i) => &mut fills[i],
        };
        measure.clocks = clocks;
        if rest.is_empty() || clocks % rest.len() != 0 { return Err(wrong("doesn't divide a measure")) }
        let wide = clocks / rest.len();
        let holds = key == "GU";
        for (i, sign) in rest.bytes().enumerate() {
            let second = match sign { b'.' => continue, b'x' => false, b'o' => true, _ => return Err(wrong("x, o or a dot")) };
            let row = match (key, second) {
                ("AC", false) => ACCENT,
                ("TB", true) => SOFT,
                ("GU", true) => FAST,
                (_, true) => return Err(wrong("only TB and GU have an o")),
                _ => KEYS.iter().find(|k| k.0 == key).ok_or_else(|| wrong("no such drum"))?.1 as usize,
            };
            // a scrape ends a clock before the next place, unless it goes on there
            let on = if !holds { 1 } else if rest.as_bytes().get(i + 1) == Some(&sign) { wide } else { wide - 1 };
            measure.rows[row] |= ((1u64 << on) - 1) << (i * wide);
        }
    }
    let added = all.iter().position(|r| r.names[0] == "Added").map(|i| all.remove(i).versions).ok_or("nothing to add")?;
    all.retain(|r| r.names[0] != "Fills");
    if all.len() != BUTTONS { return Err(format!("{} rhythms", all.len())) }
    Ok(Book { rhythms: all, added, fills })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Variation {
    #[default]
    Off,
    /// The other version, A for B and B for A.
    Other,
    /// A measure of rest.
    Break,
    /// The seven fills and the two rolls.
    Fill(usize),
}
pub const TRACKS: usize = 4;
/// Two measures of four instruments: for each what it is, and its strokes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Program { pub rows: [(usize, [u64; 2]); TRACKS] }

/// What the switches and buttons say, as the original reads them at the start of each measure.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Score {
    /// One of the buttons, and one that is pushed with it.
    pub rhythm: usize,
    pub and: Option<usize>,
    pub version: usize,
    pub variation: Variation,
    /// The variation comes in the last of so many measures; 0 is only on demand.
    pub every: u32,
    /// In place of a rhythm.
    pub program: Option<Program>,
}
impl Score {
    pub fn clocks(&self) -> usize {
        if self.program.is_some() { CLOCKS } else { book().rhythms[self.rhythm].versions[0].clocks }
    }
    /// The measure of this number, counted from the start; `varied`: with the variation.
    pub fn measure(&self, number: i64, varied: bool) -> Measure {
        let (b, clocks) = (book(), self.clocks());
        let mask = (1u64 << clocks) - 1;
        let version = if varied && self.variation == Variation::Other { 1 - self.version } else { self.version };
        let mut rows = [0; ROWS];
        match (self.variation, self.program) {
            (Variation::Break, _) if varied => {}
            // in a waltz the last three beats
            (Variation::Fill(i), _) if varied => rows = b.fills[i.min(FILLS - 1)].rows.map(|r| r >> (CLOCKS - clocks)),
            (_, Some(p)) => for (row, measures) in p.rows { rows[row.min(ROWS - 1)] |= measures[number.rem_euclid(2) as usize] },
            _ => for i in [Some(self.rhythm), self.and].into_iter().flatten() {
                for (r, more) in rows.iter_mut().zip(b.rhythms[i.min(BUTTONS - 1)].versions[version].rows) { *r |= more & mask }
            },
        }
        // the added voices go their own way, but rest with the others
        if !(varied && self.variation == Variation::Break) {
            let added = &b.added[(clocks == WALTZ) as usize].rows;
            for row in [Drum::Tambourine as usize, Drum::Guiro as usize, SOFT, FAST] { rows[row] |= added[row] }
        }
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
    /// What plays since the measure began, its number, and whether that is the variation.
    score: Option<Score>,
    now: Measure,
    number: i64,
    at: usize,
    varied: bool,
    /// The variation is asked for, by MANUAL or from the next measure on.
    asked: bool,
}
impl Default for Leader {
    fn default() -> Self {
        Self { clock: Clock::default(), tempo: 120.0, on: false, fresh: false, from: 0, score: None, now: Measure { clocks: CLOCKS, rows: [0; ROWS] }, number: -1, at: 0, varied: false, asked: false }
    }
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
    pub fn stop(&mut self) { (self.on, self.asked, self.varied) = (false, false, false) }
    pub fn running(&self) -> bool { self.on }
    /// The variation is to come in the next measure.
    pub fn vary(&mut self) { self.asked = true }
    /// It is asked for, or plays.
    pub fn varies(&self) -> bool { self.asked || self.on && self.varied }
    /// The measure from the start, and the clock in it, while it runs.
    pub fn place(&self) -> Option<(i64, usize)> { self.on.then_some((self.number, self.at)) }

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
            // a measure begins, or the song has jumped into another: now the switches count
            let long = s.clocks() as i64;
            if long != was {
                if self.clock.playing() { (number, at) = (line.div_euclid(long), line.rem_euclid(long)) } else { self.from += line - at - number * long }
            }
            let every = s.every as i64;
            self.varied = s.variation != Variation::Off && (self.asked && !fresh || every > 0 && number.rem_euclid(every) == every - 1);
            if !fresh { self.asked = false }
            (self.score, self.number, self.now) = (Some(*s), number, s.measure(number, self.varied));
        }
        self.at = at as usize;
        Some((&self.now.rows, self.at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    const PLAIN: Score = Score { rhythm: 0, and: None, version: 0, variation: Variation::Off, every: 0, program: None };
    /// Where the snare and the bass drum strike, as clocks from the start, over so many clocks of 2000 samples at 120 beats a minute, in blocks as a host sends them.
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
        assert_eq!(b.rhythms.len(), BUTTONS);
        for r in &b.rhythms {
            for m in r.versions {
                assert!(m.rows[Drum::Bass as usize] & 1 == 1, "{:?} has no first beat", r.names);
                assert!(m.rows.iter().all(|r| r >> m.clocks == 0) && m.rows[ACCENT] != 0, "{:?}", r.names);
                for d in [Drum::Tambourine, Drum::Guiro, Drum::Metal] { assert_eq!(m.rows[d as usize], 0, "{:?}: {d:?} is for ADD VOICE", r.names) }
            }
            assert!(r.versions[0].clocks == r.versions[1].clocks && r.versions[0] != r.versions[1], "{:?}", r.names);
        }
        let mut all: Vec<_> = b.rhythms.iter().flat_map(|r| r.versions.map(|v| v.rows)).collect();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 2 * BUTTONS);
        assert!(b.added[0].clocks == CLOCKS && b.added[1].clocks == WALTZ && b.fills.iter().all(|f| f.rows[0] != 0));
        for bad in ["BD x...", "rhythm X\nversion A\nBD x.x.x", "rhythm X\nversion C", "rhythm X\nversion A\nBD o...", "rhythm X"] { assert!(read(bad).is_err(), "{bad}") }
    }
    #[test]
    fn it_goes_round_and_the_song_says_where_it_is() {
        let bar = |n: usize| [(0, 0), (12, 1), (24, 0), (30, 0), (36, 1)].map(|(c, d)| (48 * n + c, d, c));
        assert_eq!(run(&mut Leader::default(), &PLAIN, 0..96, None), [bar(0), bar(1)].concat());
        // from the middle of a song's measure it is what playing up to there gives, and at the same places
        let got = run(&mut Leader::default(), &PLAIN, 0..36, Some(5.0));
        assert_eq!(got, [(0, 1, 12), (12, 0, 24), (18, 0, 30), (24, 1, 36)]);
    }
    #[test]
    fn variations_come_in_their_measure_or_on_demand() {
        let s = Score { variation: Variation::Break, every: 2, ..PLAIN };
        let got = run(&mut Leader::default(), &s, 0..192, None);
        assert_eq!(got.iter().map(|x| x.0 / 48).collect::<Vec<_>>(), [0, 0, 0, 0, 0, 2, 2, 2, 2, 2]);
        let s = Score { every: 0, ..s };
        let mut l = Leader::default();
        run(&mut l, &s, 0..20, None);
        l.vary();
        assert!(l.varies());
        let got = run(&mut l, &s, 20..192, None);
        assert_eq!(got.iter().map(|x| x.0 / 48).collect::<Vec<_>>(), [0, 0, 0, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3]);
        assert!(!l.varies());
        // the other version, and a fill's snare roll in a waltz's last beats
        assert_eq!(Score { variation: Variation::Other, ..PLAIN }.measure(0, true), Score { version: 1, ..PLAIN }.measure(0, false));
        let waltz = Score { rhythm: 6, variation: Variation::Fill(0), ..PLAIN }.measure(0, true);
        assert_eq!((waltz.clocks, waltz.rows[1]), (36, 1 | (0..8).map(|i| 1 << (12 + 3 * i)).sum::<u64>()));
    }
    #[test]
    fn switches_are_read_at_the_start_of_a_measure() {
        let (a, b) = (PLAIN, Score { rhythm: 6, ..PLAIN });
        let mut l = Leader::default();
        run(&mut l, &a, 0..10, None);
        let got = run(&mut l, &b, 10..120, None);
        // rock goes on to the end, then a waltz of 36 clocks and another
        assert_eq!(got, [(12, 1, 12), (24, 0, 24), (30, 0, 30), (36, 1, 36), (48, 0, 0), (60, 1, 12), (72, 1, 24), (84, 0, 0), (96, 1, 12), (108, 1, 24)]);
    }
    #[test]
    fn two_rhythms_sound_together_and_a_program_takes_their_place() {
        let both = Score { and: Some(13), ..PLAIN }.measure(0, false).rows;
        let [a, b] = [0, 13].map(|rhythm| Score { rhythm, ..PLAIN }.measure(0, false).rows);
        for i in 0..ROWS { assert_eq!(both[i], a[i] | b[i]) }
        let program = Program { rows: [(0, [1, 2]), (0, [4, 0]), (7, [0, 8]), (ACCENT, [1, 1])] };
        let s = Score { program: Some(program), rhythm: 6, ..PLAIN };
        let [x, y] = [0, 1].map(|n| s.measure(n, false));
        assert_eq!((x.clocks, x.rows[0], x.rows[7], y.rows[0], y.rows[7], y.rows[ACCENT]), (48, 5, 0, 2, 8, 1));
    }
    #[test]
    fn a_waltz_has_added_voices_of_its_own() {
        let (b, waltz) = (book(), Score { rhythm: 6, ..PLAIN }.measure(0, false));
        let rows = [Drum::Tambourine as usize, Drum::Guiro as usize, SOFT, FAST];
        assert_eq!((waltz.clocks, rows.map(|r| waltz.rows[r])), (WALTZ, rows.map(|r| b.added[1].rows[r])));
        assert!(rows.iter().any(|r| b.added[0].rows[*r] & ((1 << WALTZ) - 1) != waltz.rows[*r]));
    }
    #[test]
    fn a_scrape_lasts() {
        let m = PLAIN.measure(0, false);
        let g = m.rows[Drum::Guiro as usize];
        assert!(begins(g, 0) && !begins(g, 3) && lasts(g, 0) == 11 && begins(m.rows[FAST], 15) && lasts(m.rows[FAST], 15) == 2, "{g:b}");
    }
    #[test]
    fn whatever_is_changed_while_it_plays_it_stays_in_the_measure() {
        let mut rng = synth_dsp::Noise::new(5);
        let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
        let (mut l, mut at) = (Leader::default(), 0.0);
        for _ in 0..20000 {
            let s = Score { rhythm: dice(BUTTONS), every: [0, 2, 4][dice(3)], variation: [Variation::Off, Variation::Break, Variation::Fill(3)][dice(3)], ..PLAIN };
            match dice(20) { 0 => at = dice(1000) as f64 * 0.1, 1 => l.stop(), 2 | 3 => l.vary(), _ => {} }
            let tempo = 40.0 + dice(260) as f64;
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
