//! The rhythm section: the rhythms of rhythms.txt, and where in them it is. A rhythm is two bars long, with an intro and a fill of a bar each. Bar and
//! step come from the song's position while it plays, so wherever it starts, jumps or repeats, the same beat plays the same step.

use crate::kit::{DRUMS, Drum};
use std::sync::OnceLock;
use synth_dsp::arp::{Clock, Transport};

/// The accents, then the drums in their order. Bit 0 is step 1.
pub const ROWS: usize = DRUMS + 1;
pub type Bar = [u32; ROWS];
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Part {
    #[default]
    First,
    Second,
    Intro,
    Fill,
}
pub const PARTS: usize = 4;
#[cfg(test)]
pub const GROUPS: usize = 16;
pub const VARIATIONS: usize = 3;

/// What the beat plays from: how long a bar is, how long a step in beats, and the four bars.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Score {
    pub len: usize,
    pub beats: f64,
    pub bars: [Bar; PARTS],
}
impl Score {
    /// How many steps a beat has.
    pub fn per_beat(&self) -> f64 {
        1.0 / self.beats
    }
    /// How many steps swing together: a beat's, so that the beat stays where it is. A beat of three can't be halved.
    fn swings(&self) -> Option<u32> {
        let n = self.per_beat().round() as u32;
        (n > 1 && n.is_power_of_two()).then_some(n)
    }
}

/// One button of the original's sixteen.
#[derive(Debug)]
pub struct Group {
    pub name: &'static str,
    len: usize,
    per_beat: usize,
    /// What the two tom circuits play.
    pub congas: bool,
    pub names: [&'static str; VARIATIONS],
    bars: [[Bar; 2]; VARIATIONS],
    intro: Bar,
    fill: Bar,
}

/// The TIME switch. Pressing two of the original's buttons at once gives the same: a waltz or a ballad takes beat 3 from another rhythm.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Time {
    #[default]
    Own,
    Waltz,
    Ballad,
    Five,
}

impl Group {
    pub fn score(&self, variation: usize, time: Time) -> Score {
        let [first, second] = self.bars[variation];
        let whole = Score { len: self.len, beats: 1.0 / self.per_beat as f64, bars: [first, second, self.intro, self.fill] };
        match time {
            Time::Own => whole,
            Time::Waltz | Time::Ballad => {
                let three = |b: Bar| if self.len == 12 { b } else { b.map(|r| r & 0xff | (r >> 12 & 0xf) << 8) };
                Score { len: 12, beats: if time == Time::Waltz { 0.25 } else { 1.0 / 3.0 }, bars: whole.bars.map(three) }
            }
            Time::Five => {
                let and = |a: Bar, b: Bar| -> Bar { std::array::from_fn(|i| if self.len == 20 { a[i] } else { (a[i] | b[i] << self.len) & 0xfffff }) };
                let both = and(first, second);
                Score { len: 20, beats: 0.25, bars: [both, both, and(self.intro, self.intro), and(self.fill, self.fill)] }
            }
        }
    }
}

const KEYS: [&str; ROWS] = ["AC", "BD", "SD", "LT", "HT", "RS", "CB", "CL", "CY", "OH", "CH"];

/// All of them, in the order of the buttons.
pub fn groups() -> &'static [Group] {
    static ALL: OnceLock<Vec<Group>> = OnceLock::new();
    ALL.get_or_init(|| read(include_str!("rhythms.txt")).expect("rhythms.txt"))
}

fn read(text: &'static str) -> Result<Vec<Group>, String> {
    let mut all: Vec<Group> = Vec::new();
    // which bars the next rows go to: a rhythm's, the intro or the fill
    let mut at = None;
    for (n, line) in text.lines().enumerate() {
        let wrong = |what: &str| format!("line {}: {what}: {line}", n + 1);
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue }
        if let Some(head) = line.strip_prefix("group ") {
            let mut words = head.rsplitn(4, ' ');
            let (toms, per_beat, len, name) = (words.next(), words.next(), words.next(), words.next());
            let number = |x: Option<&str>| x.and_then(|x| x.parse().ok()).ok_or_else(|| wrong("a number is missing"));
            let congas = match toms { Some("toms") => false, Some("congas") => true, _ => return Err(wrong("toms or congas?")) };
            all.push(Group {
                name: name.ok_or_else(|| wrong("no name"))?, len: number(len)?, per_beat: number(per_beat)?, congas,
                names: [""; VARIATIONS], bars: Default::default(), intro: Bar::default(), fill: Bar::default(),
            });
            at = None;
            continue;
        }
        let g = all.last_mut().ok_or_else(|| wrong("no group yet"))?;
        if let Some(head) = line.strip_prefix("rhythm ") {
            let (button, name) = head.split_once(' ').ok_or_else(|| wrong("no name"))?;
            let i = ["A", "B", "C"].iter().position(|b| *b == button).ok_or_else(|| wrong("A, B or C?"))?;
            g.names[i] = name;
            at = Some(i);
            continue;
        }
        if line == "intro" || line == "fill" {
            at = Some(VARIATIONS + (line == "fill") as usize);
            continue;
        }
        let (key, steps) = line.split_once(' ').ok_or_else(|| wrong("a row is a drum and its strokes"))?;
        let row = KEYS.iter().position(|k| *k == key).ok_or_else(|| wrong("no such drum"))?;
        let mut bars = steps.split('|').map(|b| {
            let good = b.len() == g.len && b.bytes().all(|c| c == b'x' || c == b'.');
            good.then(|| b.bytes().enumerate().map(|(i, c)| ((c == b'x') as u32) << i).sum::<u32>()).ok_or_else(|| wrong("not a bar long"))
        });
        let first = bars.next().unwrap()?;
        let second = bars.next().transpose()?.unwrap_or(first);
        match at {
            Some(i) if i < VARIATIONS => (g.bars[i][0][row], g.bars[i][1][row]) = (first, second),
            Some(VARIATIONS) => {
                g.intro[row] = first;
                // where a bar has 20 steps, one pattern is both
                if g.len == 20 { g.fill[row] = first }
            }
            Some(_) => {
                g.fill[row] = first;
                if g.len == 20 { g.intro[row] = first }
            }
            None => return Err(wrong("whose row?")),
        }
    }
    Ok(all)
}

/// Started in a playing song at most this far into a step, it still plays that step.
const LATE: f64 = 0.25;

#[derive(Clone, Default)]
pub struct Leader {
    clock: Clock,
    tempo: f64,
    /// How long its steps were at the last sample, in beats, and how many samples ago one began.
    beats: f64,
    since: u32,
    on: bool,
    /// Just started: the first step may be due though no line was passed.
    fresh: bool,
    /// The step, counted from the song's or its own start, that bar 1 begins at.
    from: i64,
    bar: i64,
    step: usize,
    part: Part,
    /// The intro or fill is asked for, and plays until its bar is over.
    asked: bool,
    filling: Option<Part>,
}

impl Leader {
    /// Call it before each run of samples, with where the song is; without a beat, it keeps its own time at that tempo.
    pub fn follow(&mut self, t: &Transport) {
        self.tempo = t.tempo;
        self.clock.follow(t);
    }
    /// `share`: of a beat's time, what the first half of its steps get.
    pub fn swing(&mut self, share: f64, s: &Score) {
        let n = s.swings();
        self.clock.swing(if n.is_some() { share - 0.5 } else { 0.0 }, n.unwrap_or(2));
    }
    /// Seconds from the step it is at to the next one.
    pub fn step_seconds(&self) -> f64 {
        self.clock.length() * 60.0 / self.tempo.max(1.0)
    }
    /// From bar 1, or in a playing song from where that is.
    pub fn start(&mut self, s: &Score) {
        if self.on { return }
        (self.on, self.fresh, self.filling, self.from) = (true, true, None, 0);
        if self.clock.playing() { self.clock.join() } else { self.clock.restart(s.beats) }
    }
    pub fn stop(&mut self) {
        (self.on, self.asked) = (false, false);
    }
    pub fn running(&self) -> bool {
        self.on
    }
    /// Asks for the intro, before the start, or for a fill, which takes over at once.
    pub fn fill(&mut self) {
        self.asked = true;
    }
    /// The intro is to come, or an intro or a fill plays.
    pub fn filling(&self) -> bool {
        self.asked || self.on && matches!(self.part, Part::Intro | Part::Fill)
    }
    /// What it is at while it runs, steps from 0.
    pub fn place(&self) -> Option<(Part, usize)> {
        self.on.then_some((self.part, self.step))
    }

    /// One sample on, also while it is stopped. What to play, if a step begins here. `every`: the last of so many bars is a fill; 0 is never.
    #[inline]
    pub fn next(&mut self, s: &Score, every: u32, sr: f32) -> Option<(Part, usize)> {
        let mut tick = self.clock.next(s.beats, sr);
        let was = std::mem::replace(&mut self.beats, s.beats);
        self.since = self.since.saturating_add(1);
        if !self.on { return None }
        if was != s.beats && was > 0.0 {
            // the bar goes on from the same beat, and a step that begins right here is still to be played
            self.from = (self.from as f64 * was / s.beats).round() as i64;
            let past = self.clock.progress() * self.clock.length();
            tick |= self.since > 2 && past < 2.0 * self.tempo / 60.0 / sr as f64;
        }
        // a song's bars count from its start
        if self.clock.playing() { self.from = 0 }
        let len = s.len.max(1) as i64;
        let mut line = self.clock.line() - self.from;
        let fresh = std::mem::take(&mut self.fresh);
        let due = tick || fresh && self.clock.progress() < LATE;
        if self.filling.is_some() && (line.div_euclid(len) != self.bar || due && line.rem_euclid(len) == 0) && !fresh {
            self.filling = None;
            // by itself it goes on with bar 1
            if !self.clock.playing() {
                self.from += line - line.rem_euclid(len);
                line = line.rem_euclid(len);
            }
        }
        let (bar, step) = (line.div_euclid(len), line.rem_euclid(len) as usize);
        if std::mem::take(&mut self.asked) {
            // in the last two beats of bar 2 the original still gives its intro
            let late = bar.rem_euclid(2) == 1 && (len - step as i64) as f64 * s.beats < 2.0 + 1e-6 && step > 0;
            self.filling = Some(if fresh || late { Part::Intro } else { Part::Fill });
        }
        (self.bar, self.step) = (bar, step);
        let every = every as i64;
        self.part = match self.filling {
            Some(part) => part,
            None if every > 0 && bar.rem_euclid(every) == every - 1 => Part::Fill,
            None => if bar.rem_euclid(2) == 0 { Part::First } else { Part::Second },
        };
        if due { self.since = 0 }
        due.then_some((self.part, step))
    }
}

/// Whether a bar has a stroke of a drum on a step.
pub fn has(bar: &Bar, drum: Option<Drum>, step: usize) -> bool {
    bar[drum.map_or(0, |d| d as usize + 1)] >> step & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use Part::*;

    const SR: f32 = 48000.0;
    fn score(len: usize) -> Score { Score { len, beats: 0.25, bars: Default::default() } }
    /// What plays over some samples at 120 beats a minute, in blocks as a host sends them; 6000 to a sixteenth.
    fn run(l: &mut Leader, s: &Score, every: u32, samples: std::ops::Range<usize>, song: Option<f64>) -> Vec<(usize, Part, usize)> {
        let mut out = Vec::new();
        for from in samples.clone().step_by(100) {
            l.follow(&Transport { tempo: 120.0, beat: song.map(|b| b + from as f64 / 24000.0) });
            if !l.running() { l.start(s) }
            for i in from..(from + 100).min(samples.end) { out.extend(l.next(s, every, SR).map(|(p, s)| (i, p, s))) }
        }
        out
    }
    fn parts(p: &[(usize, Part, usize)]) -> Vec<(Part, usize)> { p.iter().map(|x| (x.1, x.2)).collect() }

    #[test]
    fn every_rhythm_is_there_and_whole() {
        let all = groups();
        assert_eq!(all.len(), GROUPS);
        for g in all {
            assert!([12, 16, 20].contains(&g.len) && [3, 4].contains(&g.per_beat), "{}", g.name);
            for v in 0..VARIATIONS {
                assert!(!g.names[v].is_empty(), "{} {v}", g.name);
                for time in [Time::Own, Time::Waltz, Time::Ballad, Time::Five] {
                    let s = g.score(v, time);
                    for (i, bar) in s.bars.iter().enumerate() {
                        assert!(bar.iter().any(|r| *r != 0), "{} {v} {time:?} {i}", g.name);
                        assert!(bar.iter().all(|r| r >> s.len == 0), "{} {v} {time:?} {i}", g.name);
                    }
                }
            }
        }
        let mut names: Vec<_> = all.iter().flat_map(|g| g.names).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), GROUPS * VARIATIONS);
        for bad in ["BD x...", "group X 16 4 toms\nrhythm A Y\nBD x...", "group X 16 4 toms\nBD x...............", "group X 16 4 drums"] { assert!(read(bad).is_err(), "{bad}") }
    }

    #[test]
    fn a_waltz_beside_it_takes_beat_three_and_five_adds_one() {
        let g = Group { name: "", len: 16, per_beat: 4, congas: false, names: [""; 3], bars: [[[0xf321; ROWS], [0x000a; ROWS]]; 3], intro: [1; ROWS], fill: [2; ROWS] };
        let s = g.score(0, Time::Waltz);
        assert_eq!((s.len, s.bars[0][0], s.bars[1][0]), (12, 0xf21, 0x00a));
        let s = g.score(0, Time::Five);
        assert_eq!((s.len, s.bars[0][0], s.bars[1][0], s.bars[2][0]), (20, 0xaf321, 0xaf321, 0x10001));
    }

    #[test]
    fn by_itself_it_goes_round_two_bars_and_an_intro_comes_first() {
        let got = run(&mut Leader::default(), &score(4), 0, 0..59000, None);
        assert_eq!(parts(&got), [First, First, First, First, Second, Second, Second, Second, First, First].iter().zip((0..4).cycle()).map(|(p, s)| (*p, s)).collect::<Vec<_>>());
        for (i, x) in got.iter().enumerate() { assert!(x.0.abs_diff(6000 * i) <= 1, "{x:?}") }
        let mut l = Leader::default();
        l.fill();
        assert_eq!(parts(&run(&mut l, &score(2), 0, 0..36000, None)), [(Intro, 0), (Intro, 1), (First, 0), (First, 1), (Second, 0), (Second, 1)]);
    }

    #[test]
    fn a_fill_takes_over_at_once_and_bar_1_follows() {
        let s = score(16);
        // in the first bar's step 6: the rest of the bar
        let mut l = Leader::default();
        let mut got = run(&mut l, &s, 0, 0..34000, None);
        l.fill();
        got.extend(run(&mut l, &s, 0, 34000..6000 * 34, None));
        assert!(got[..6].iter().all(|x| x.1 == First) && got[6..16].iter().all(|x| x.1 == Fill) && got[16..32].iter().all(|x| x.1 == First), "{got:?}");
        assert!(got[32].1 == Second);
        for (i, x) in got.iter().enumerate() { assert!(x.0.abs_diff(6000 * i) <= 1 && x.2 == i % 16, "{x:?}") }
        // in the second bar's last two beats it is the intro's end
        let mut l = Leader::default();
        run(&mut l, &s, 0, 0..6000 * 25, None);
        l.fill();
        let got = run(&mut l, &s, 0, 6000 * 25..6000 * 34, None);
        assert_eq!(got.iter().map(|x| x.1).collect::<Vec<_>>(), [[Intro; 7].as_slice(), &[First; 2]].concat());
        // the song's bars stay where they are
        let mut l = Leader::default();
        run(&mut l, &s, 0, 0..6000 * 3, Some(0.0));
        l.fill();
        let got = run(&mut l, &s, 0, 6000 * 3..6000 * 18, Some(0.0));
        assert_eq!(got.iter().map(|x| x.1).collect::<Vec<_>>(), [[Fill; 13].as_slice(), &[Second; 2]].concat());
    }

    #[test]
    fn a_song_says_which_bar_it_is() {
        let s = score(4);
        let got = run(&mut Leader::default(), &s, 4, 0..6000 * 20, Some(0.0));
        assert_eq!(got.iter().map(|x| x.1).collect::<Vec<_>>(), [[First; 4], [Second; 4], [First; 4], [Fill; 4], [First; 4]].concat());
        assert_eq!(parts(&run(&mut Leader::default(), &s, 0, 0..9000, Some(5.26))), [(Second, 1), (Second, 2)]);
    }

    #[test]
    fn steps_of_another_length_go_on_from_the_same_beat() {
        // sixteen steps to a bar of four beats, and twelve; 24000 samples to a beat
        let (four, three) = (score(16), Score { beats: 1.0 / 3.0, ..score(12) });
        // after an intro, bar 1 starts at beat 4
        let mut l = Leader::default();
        l.fill();
        run(&mut l, &four, 0, 0..24000 * 6, None);
        let got = run(&mut l, &three, 0, 24000 * 6..24000 * 13, None);
        assert_eq!((got[0].1, got[0].2), (First, 6), "{got:?}");
        let bars: Vec<_> = got.iter().filter(|x| x.2 == 0).map(|x| (x.0, x.1)).collect();
        assert!(bars.len() == 2 && bars[0].0.abs_diff(24000 * 8) <= 1 && bars[1].0.abs_diff(24000 * 12) <= 1 && bars[0].1 == Second && bars[1].1 == First, "{bars:?}");
        // and in a song at a block that begins on the bar
        for (a, b) in [(&four, &three), (&three, &four)] {
            let mut l = Leader::default();
            run(&mut l, a, 0, 0..96000, Some(0.0));
            let got = run(&mut l, b, 0, 96000..96100, Some(0.0));
            assert_eq!(got, [(96000, Second, 0)]);
        }
    }

    #[test]
    fn swing_leaves_every_beat_where_it_is() {
        for beats in [0.25, 0.125, 1.0 / 3.0, 1.0 / 6.0] {
            let (s, n) = (Score { beats, ..score(24) }, (1.0 / beats).round() as usize);
            let mut l = Leader::default();
            l.swing(0.8, &s);
            let got = run(&mut l, &s, 0, 0..24000 * 3, None);
            assert_eq!(got.len(), 3 * n);
            for x in &got {
                let (beat, i) = (x.2 / n, x.2 % n);
                let share = if n % 3 == 0 { i as f64 / n as f64 } else if i < n / 2 { 1.6 * i as f64 / n as f64 } else { 0.8 + 0.4 * (i as f64 / n as f64 - 0.5) };
                assert!(x.0.abs_diff(((beat as f64 + share) * 24000.0) as usize) <= 2, "{beats}: {x:?}");
            }
        }
    }

    #[test]
    fn whatever_is_changed_while_it_plays_it_stays_in_the_pattern() {
        let mut rng = synth_dsp::Noise::new(5);
        let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
        let (mut l, mut at) = (Leader::default(), 0.0);
        for _ in 0..20000 {
            let s = Score { beats: [0.25, 1.0 / 3.0, 0.125][dice(3)], ..score([12, 16, 20, 1, 7][dice(5)]) };
            match dice(20) { 0 => at = dice(1000) as f64 * 0.1, 1 => l.stop(), 2 | 3 => l.fill(), 4 => l.swing(0.5 + 0.03 * dice(12) as f64, &s), _ => {} }
            let tempo = 40.0 + dice(260) as f64;
            l.follow(&Transport { tempo, beat: (dice(30) != 0).then_some(at) });
            l.start(&s);
            let mut n = 0;
            for _ in 0..64 {
                if let Some((_, step)) = l.next(&s, [0, 2, 16][dice(3)], SR) { n += 1; assert!(step < s.len) }
                at += tempo / 60.0 / SR as f64;
            }
            assert!(n <= 1);
        }
    }
}
