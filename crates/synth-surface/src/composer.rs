//! What a composer of patterns has in its memory: up to 255 bars for eight voices of one note at a time, a song that says which bar comes when and how
//! often, and 26 sections, which are short songs that a song or another section can call. Shared like [`crate::score`]: every note and step is one atomic
//! number, so the audio thread, which plays and records, never waits for the panel, which edits.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU16, AtomicU32, Ordering::{Acquire, Relaxed, Release}};

pub const PATTERNS: usize = 255;
pub const TRACKS: usize = 8;
/// Places for a note in a bar.
pub const SLOTS: usize = 48;
pub const STEPS: usize = 255;
pub const SECTIONS: usize = 26;
pub const INNER: usize = 8;
/// The composer's smallest unit of time: this many to a beat (a quarter note).
pub const TICKS: u32 = 24;
/// The longest sequence as text.
pub const TEXT: usize = 2 << 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Note {
    pub key: u8,
    /// 1 to 8.
    pub vel: u8,
    /// In slots, up to 48; 0 is as short as it gets.
    pub dur: u8,
}
/// No note has this for its length.
const EMPTY: u16 = u16::MAX;
impl Note {
    fn pack(self) -> u16 {
        (self.key.min(127) as u16) << 9 | (self.vel.clamp(1, 8) as u16 - 1) << 6 | self.dur.min(SLOTS as u8) as u16
    }
    fn unpack(v: u16) -> Option<Self> {
        (v != EMPTY).then_some(Self { key: (v >> 9) as u8, vel: (v >> 6 & 7) as u8 + 1, dur: ((v & 63) as u8).min(SLOTS as u8) })
    }
}

/// How long a bar is: so many of these parts of a whole note.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Time {
    pub beats: u8,
    pub unit: u8,
}
impl Default for Time {
    fn default() -> Self { Self { beats: 4, unit: 4 } }
}
impl Time {
    /// One the original takes: up to two whole notes, in halves to sixteenths.
    pub fn checked(self) -> Option<Self> {
        (matches!(self.unit, 2 | 4 | 8 | 16) && (1..=2 * self.unit).contains(&self.beats)).then_some(self)
    }
    pub fn ticks(self) -> u32 {
        self.beats as u32 * 4 * TICKS / self.unit as u32
    }
    /// Ticks in a slot: a bar up to a half note has them twice as fine as one up to a whole note, and a longer one half as fine.
    pub fn slot(self) -> u32 {
        match self.ticks() { 0..=48 => 1, 49..=96 => 2, _ => 4 }
    }
    pub fn slots(self) -> usize {
        self.ticks().div_ceil(self.slot()) as usize
    }
    fn pack(self) -> u16 { (self.beats as u16) << 8 | self.unit as u16 }
    fn unpack(v: u16) -> Self { Self { beats: (v >> 8) as u8, unit: v as u8 }.checked().unwrap_or_default() }
}

/// What a step plays.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Play {
    #[default]
    End,
    /// From 1.
    Pattern(u8),
    /// From 0, which is A.
    Section(u8),
}
impl Play {
    /// End, the patterns, then the sections.
    pub const ALL: u16 = 1 + (PATTERNS + SECTIONS) as u16;
    pub fn number(self) -> u16 {
        match self { Play::End => 0, Play::Pattern(n) => n as u16, Play::Section(n) => 1 + PATTERNS as u16 + n as u16 }
    }
    pub fn from(n: u16) -> Self {
        match n { 0 => Play::End, 1..=255 => Play::Pattern(n as u8), _ => Play::Section(((n - 256) as u8).min(SECTIONS as u8 - 1)) }
    }
    pub fn text(self) -> String {
        match self { Play::End => "END".into(), Play::Pattern(n) => n.to_string(), Play::Section(n) => ((b'A' + n) as char).into() }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    pub play: Play,
    /// How often, 1 to 127; 0 is for ever.
    pub times: u8,
}
impl Default for Step {
    fn default() -> Self { Self { play: Play::End, times: 1 } }
}
impl Step {
    fn pack(self) -> u16 { self.play.number() << 7 | self.times.min(127) as u16 }
    fn unpack(v: u16) -> Self { Self { play: Play::from(v >> 7), times: (v & 127) as u8 } }
}

/// A list of steps: the song, or a section from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum List {
    Song,
    Section(u8),
}

/// Where in the song a tick is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    /// From 1.
    pub pattern: u8,
    /// Ticks into the bar.
    pub tick: u32,
    /// The step of the song, from 0.
    pub step: u8,
    /// The innermost section and the step in it.
    pub inner: Option<(u8, u8)>,
}

/// All of it, as a patch or an undo keeps it: only what isn't empty.
#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    song: Vec<Step>,
    sections: Vec<(u8, Vec<Step>)>,
    /// Each with its number from 1, its time, and its notes with their track and slot.
    patterns: Vec<(u8, Time, Vec<(u8, u8, Note)>)>,
}
impl Default for Plan {
    /// Pattern 1, for ever, and no notes.
    fn default() -> Self {
        Self { song: vec![Step { play: Play::Pattern(1), times: 0 }], sections: Vec::new(), patterns: Vec::new() }
    }
}

const FOREVER: u64 = u64::MAX / 4;

pub struct Composer {
    notes: Box<[[[AtomicU16; SLOTS]; TRACKS]; PATTERNS]>,
    times: [AtomicU16; PATTERNS],
    song: [AtomicU16; STEPS],
    sections: [[AtomicU16; INNER]; SECTIONS],
    /// The tracks with notes, a bit for each, by pattern.
    lines: [AtomicU8; PATTERNS],
    version: AtomicU32,
    /// Keys that are played go into the pattern that plays. Not saved.
    pub record: AtomicBool,
    /// Slots that recorded and drawn notes are lined up with. Not saved.
    pub grid: AtomicU8,
}
impl Default for Composer {
    fn default() -> Self {
        // too big to pass over a thread's stack more than it must
        let notes: Box<[[[AtomicU16; SLOTS]; TRACKS]; PATTERNS]> = (0..PATTERNS).map(|_| std::array::from_fn(|_| std::array::from_fn(|_| AtomicU16::new(EMPTY)))).collect::<Vec<_>>().try_into().unwrap_or_else(|_| unreachable!());
        let c = Self {
            notes, times: std::array::from_fn(|_| AtomicU16::new(Time::default().pack())), song: std::array::from_fn(|_| AtomicU16::new(Step::default().pack())),
            sections: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU16::new(Step::default().pack()))), lines: std::array::from_fn(|_| AtomicU8::new(0)), version: AtomicU32::new(0), record: AtomicBool::new(false), grid: AtomicU8::new(3),
        };
        c.song[0].store(Plan::default().song[0].pack(), Relaxed);
        c
    }
}

impl Composer {
    /// Goes up with every change.
    pub fn version(&self) -> u32 { self.version.load(Acquire) }
    fn changed(&self) { self.version.fetch_add(1, Release); }

    fn cell(&self, pattern: u8, track: usize, slot: usize) -> Option<&AtomicU16> {
        self.notes.get((pattern as usize).wrapping_sub(1))?.get(track)?.get(slot)
    }
    /// Patterns are counted from 1, tracks and slots from 0.
    pub fn note(&self, pattern: u8, track: usize, slot: usize) -> Option<Note> {
        Note::unpack(self.cell(pattern, track, slot)?.load(Relaxed))
    }
    pub fn put(&self, pattern: u8, track: usize, slot: usize, n: Option<Note>) {
        if let Some(c) = self.cell(pattern, track, slot) {
            let v = n.map_or(EMPTY, Note::pack);
            if c.swap(v, Relaxed) != v {
                self.count(pattern, track);
                self.changed();
            }
        }
    }
    fn count(&self, pattern: u8, track: usize) {
        let (cell, bit) = (&self.lines[pattern as usize - 1], 1 << track);
        if (0..SLOTS).any(|s| self.note(pattern, track, s).is_some()) { cell.fetch_or(bit, Relaxed) } else { cell.fetch_and(!bit, Relaxed) };
    }
    /// The tracks that have notes in this pattern, or in any that the song plays, a bit for each. Quick enough for the audio thread.
    pub fn lines(&self, song: bool, pattern: u8) -> u8 {
        let of = |p: u8| self.lines.get((p as usize).wrapping_sub(1)).map_or(0, |l| l.load(Relaxed));
        if !song { return of(pattern) }
        let (mut all, mut todo, mut seen) = (0, 0u32, 0u32);
        let mut list: &[AtomicU16] = &self.song;
        loop {
            for s in list {
                match Step::unpack(s.load(Relaxed)).play { Play::End => break, Play::Pattern(p) => all |= of(p), Play::Section(n) => todo |= 1 << n }
            }
            todo &= !seen;
            if todo == 0 { return all }
            let n = todo.trailing_zeros();
            seen |= 1 << n;
            list = &self.sections[n as usize];
        }
    }
    pub fn time(&self, pattern: u8) -> Time {
        self.times.get((pattern as usize).wrapping_sub(1)).map_or(Time::default(), |t| Time::unpack(t.load(Relaxed)))
    }
    pub fn set_time(&self, pattern: u8, t: Time) {
        if let (Some(c), Some(t)) = (self.times.get((pattern as usize).wrapping_sub(1)), t.checked()) {
            c.store(t.pack(), Relaxed);
            self.changed();
        }
    }
    /// Whether it differs from an empty one.
    pub fn used(&self, pattern: u8) -> bool {
        self.time(pattern) != Time::default() || (0..TRACKS).any(|t| (0..SLOTS).any(|s| self.note(pattern, t, s).is_some()))
    }

    fn list(&self, l: List) -> &[AtomicU16] {
        match l { List::Song => &self.song, List::Section(n) => &self.sections[(n as usize).min(SECTIONS - 1)] }
    }
    pub fn step(&self, l: List, i: usize) -> Step {
        self.list(l).get(i).map_or(Step::default(), |s| Step::unpack(s.load(Relaxed)))
    }
    /// The steps before the end.
    pub fn steps(&self, l: List) -> Vec<Step> {
        self.list(l).iter().map(|s| Step::unpack(s.load(Relaxed))).take_while(|s| s.play != Play::End).collect()
    }
    /// Replaces a list, or says why it can't: it is too long, or a section would call itself.
    pub fn set_steps(&self, l: List, steps: &[Step]) -> Result<(), String> {
        let cells = self.list(l);
        if steps.len() > cells.len() { return Err(format!("too long: it holds {} steps", cells.len())) }
        if let List::Section(n) = l {
            let mut seen = 0u32;
            let mut todo: Vec<u8> = steps.iter().filter_map(|s| if let Play::Section(m) = s.play { Some(m) } else { None }).collect();
            while let Some(m) = todo.pop() {
                if m == n { return Err(format!("section {} would play itself", Play::Section(n).text())) }
                if seen >> m & 1 == 1 { continue }
                seen |= 1 << m;
                todo.extend(self.steps(List::Section(m)).iter().filter_map(|s| if let Play::Section(m) = s.play { Some(m) } else { None }));
            }
        }
        for (i, c) in cells.iter().enumerate() { c.store(steps.get(i).copied().unwrap_or_default().pack(), Relaxed) }
        self.changed();
        Ok(())
    }

    /// How long each section is, in ticks. One that is inside itself, which only two changes at once could make, counts for nothing there.
    fn lengths(&self) -> [u64; SECTIONS] {
        fn of(c: &Composer, n: usize, known: &mut [Option<u64>; SECTIONS]) -> u64 {
            if let Some(x) = known[n] { return x }
            known[n] = Some(0);
            let mut sum = 0u64;
            for s in &c.sections[n] {
                let s = Step::unpack(s.load(Relaxed));
                let one = match s.play { Play::End => break, Play::Pattern(p) => c.time(p).ticks() as u64, Play::Section(m) => of(c, m as usize, known) };
                sum = (sum + span(one, s.times)).min(FOREVER);
            }
            known[n] = Some(sum);
            sum
        }
        let mut known = [None; SECTIONS];
        std::array::from_fn(|n| of(self, n, &mut known))
    }
    /// What plays at a tick of the song; nothing after its end.
    pub fn at(&self, tick: u64) -> Option<Place> {
        let long = self.lengths();
        let (mut list, mut left) = (List::Song, tick);
        let mut place = Place { pattern: 0, tick: 0, step: 0, inner: None };
        // as deep as sections can call each other
        'deep: for _ in 0..=SECTIONS {
            for (i, s) in self.list(list).iter().enumerate() {
                let s = Step::unpack(s.load(Relaxed));
                let one = match s.play { Play::End => return None, Play::Pattern(p) => self.time(p).ticks() as u64, Play::Section(n) => long[n as usize] };
                let all = span(one, s.times);
                if left >= all { left -= all; continue }
                match list { List::Song => place.step = i as u8, List::Section(n) => place.inner = Some((n, i as u8)) }
                left %= one;
                match s.play {
                    Play::Section(n) => { list = List::Section(n); continue 'deep }
                    Play::Pattern(p) => { (place.pattern, place.tick) = (p, left as u32); return Some(place) }
                    Play::End => return None,
                }
            }
            return None;
        }
        None
    }
    /// How long the song is, in ticks; none if it never ends.
    pub fn length(&self) -> Option<u64> {
        let long = self.lengths();
        let sum = self.steps(List::Song).iter().fold(0u64, |sum, s| {
            let one = match s.play { Play::End => 0, Play::Pattern(p) => self.time(p).ticks() as u64, Play::Section(n) => long[n as usize] };
            (sum + span(one, s.times)).min(FOREVER)
        });
        (sum < FOREVER).then_some(sum)
    }

    pub fn plan(&self) -> Plan {
        let patterns = (1..=PATTERNS as u8).filter_map(|p| {
            let notes: Vec<_> = (0..TRACKS).flat_map(|t| (0..SLOTS).filter_map(move |s| Some((t as u8, s as u8, self.note(p, t, s)?)))).collect();
            let time = self.time(p);
            (time != Time::default() || !notes.is_empty()).then_some((p, time, notes))
        }).collect();
        Plan { song: self.steps(List::Song), sections: (0..SECTIONS as u8).map(|n| (n, self.steps(List::Section(n)))).filter(|s| !s.1.is_empty()).collect(), patterns }
    }
    pub fn load(&self, p: &Plan) {
        let mut at = p.patterns.iter().peekable();
        for n in 1..=PATTERNS as u8 {
            let mine = at.next_if(|x| x.0 == n);
            let mut cells = [[EMPTY; SLOTS]; TRACKS];
            for (t, s, note) in mine.iter().flat_map(|m| &m.2) { cells[*t as usize][*s as usize] = note.pack() }
            for (to, from) in self.notes[n as usize - 1].iter().flatten().zip(cells.iter().flatten()) { to.store(*from, Relaxed) }
            self.lines[n as usize - 1].store((0..TRACKS).filter(|t| cells[*t].iter().any(|c| *c != EMPTY)).fold(0, |all, t| all | 1 << t), Relaxed);
            self.times[n as usize - 1].store(mine.map_or(Time::default(), |m| m.1).pack(), Relaxed);
        }
        let fill = |cells: &[AtomicU16], steps: &[Step]| for (i, c) in cells.iter().enumerate() { c.store(steps.get(i).copied().unwrap_or_default().pack(), Relaxed) };
        fill(&self.song, &p.song);
        for (n, cells) in self.sections.iter().enumerate() { fill(cells, p.sections.iter().find(|s| s.0 as usize == n).map_or(&[], |s| &s.1)) }
        self.record.store(false, Relaxed);
        self.changed();
    }
    pub fn text(&self) -> String { self.plan().text() }
}
/// Before the notes: whether it records, the grid, the song, the sections and the times.
const HEAD: usize = 2 + STEPS + SECTIONS * INNER + PATTERNS;
impl Composer {
    /// A cell of the song, the sections or the times.
    fn listed(&self, i: usize) -> &AtomicU16 {
        let i = i - 2;
        if i < STEPS { return &self.song[i] }
        let i = i - STEPS;
        if i < SECTIONS * INNER { &self.sections[i / INNER][i % INNER] } else { &self.times[i - SECTIONS * INNER] }
    }
}
impl crate::mirror::Mirrored for Composer {
    fn numbers(&self) -> usize { HEAD + PATTERNS * TRACKS * SLOTS }
    fn number(&self, i: usize) -> u64 {
        match i {
            0 => self.record.load(Relaxed) as u64,
            1 => self.grid.load(Relaxed) as u64,
            2..HEAD => self.listed(i).load(Relaxed) as u64,
            _ => { let n = i - HEAD; self.notes[n / SLOTS / TRACKS][n / SLOTS % TRACKS][n % SLOTS].load(Relaxed) as u64 }
        }
    }
    fn set_number(&self, i: usize, v: u64) {
        match i {
            0 => return self.record.store(v != 0, Relaxed),
            1 => return self.grid.store(v as u8, Relaxed),
            2..HEAD => self.listed(i).store(v as u16, Relaxed),
            _ => {
                let n = i - HEAD;
                let (pattern, track) = (n / SLOTS / TRACKS, n / SLOTS % TRACKS);
                self.notes[pattern][track][n % SLOTS].store(v as u16, Relaxed);
                self.count(pattern as u8 + 1, track);
            }
        }
        self.changed();
    }
    fn mark(&self) -> Option<u64> { Some((self.version() as u64) << 32 | (self.grid.load(Relaxed) as u64) << 1 | self.record.load(Relaxed) as u64) }
}

fn span(one: u64, times: u8) -> u64 {
    if one == 0 { 0 } else if times == 0 { FOREVER } else { (one * times as u64).min(FOREVER) }
}

fn step_text(s: &Step) -> String {
    if s.times == 1 { s.play.text() } else { format!("{}*{}", s.play.text(), s.times) }
}
impl Plan {
    /// "song 1*4 A*2; A 2 3*0; 1 3/4 1 0:60:8:12 12:62:7:6 2 0:36:8:6": the song and the sections with their steps, each `*` how often (0 is for ever);
    /// then each pattern with its time, unless that is 4/4, and for each track from 1 its notes, as slot from 0, key, velocity 1-8 and length in slots.
    /// A song that isn't there is pattern 1 for ever. What an empty composer has is an empty text.
    pub fn text(&self) -> String {
        let steps = |s: &[Step]| s.iter().map(|s| format!(" {}", step_text(s))).collect::<String>();
        let mut out = Vec::new();
        if self.song != Self::default().song { out.push(format!("song{}", steps(&self.song))) }
        out.extend(self.sections.iter().map(|(n, s)| format!("{}{}", Play::Section(*n).text(), steps(s))));
        for (n, time, notes) in &self.patterns {
            let mut t = n.to_string();
            if *time != Time::default() { t += &format!(" {}/{}", time.beats, time.unit) }
            let mut track = None;
            for (on, slot, x) in notes {
                if track.replace(on) != Some(on) { t += &format!(" {}", on + 1) }
                t += &format!(" {slot}:{}:{}:{}", x.key, x.vel, x.dur);
            }
            out.push(t);
        }
        out.join("; ")
    }
    /// Reads what `text` writes, or says what is wrong with it.
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.trim().is_empty() { return Ok(Self::default()) }
        if text.len() > TEXT { return Err("the sequence is too long".into()) }
        let short = |t: &str| t.trim().chars().take(40).collect::<String>();
        let mut plan = Self::default();
        let mut sang = false;
        for item in text.split(';').filter(|t| !t.trim().is_empty()) {
            let mut words = item.split_whitespace();
            let head = words.next().unwrap_or("");
            let letter = |w: &str| match w.as_bytes() { [c @ b'A'..=b'Z'] => Some(c - b'A'), _ => None };
            if head == "song" || letter(head).is_some() {
                let steps = words.map(|w| {
                    let bad = || format!("\"{}\" must be a pattern 1-255 or a section A-Z, with *TIMES 0-127", short(w));
                    let (what, times) = w.split_once('*').unwrap_or((w, "1"));
                    let play = letter(what).map(Play::Section).or_else(|| what.parse().ok().filter(|n| *n > 0).map(Play::Pattern)).ok_or_else(bad)?;
                    Ok(Step { play, times: times.parse().ok().filter(|n| *n <= 127).ok_or_else(bad)? })
                }).collect::<Result<Vec<_>, String>>()?;
                let most = if head == "song" { STEPS } else { INNER };
                if steps.len() > most { return Err(format!("\"{head}\" holds {most} steps")) }
                match letter(head) {
                    None if !sang => (plan.song, sang) = (steps, true),
                    Some(n) if plan.sections.iter().all(|s| s.0 != n) => plan.sections.push((n, steps)),
                    _ => return Err(format!("\"{head}\" is there twice")),
                }
                continue;
            }
            let bad = |w: &str| format!("\"{}\" must be a pattern's number, its time, a track 1-8, or a note as SLOT:KEY:VELOCITY:LENGTH", short(w));
            let n: u8 = head.parse().ok().filter(|n| *n > 0).ok_or_else(|| bad(head))?;
            if plan.patterns.iter().any(|p| p.0 == n) { return Err(format!("pattern {n} is there twice")) }
            let (mut time, mut track, mut notes) = (Time::default(), None, Vec::new());
            let mut taken = [0u64; TRACKS];
            for w in words {
                if let Some((beats, unit)) = w.split_once('/') {
                    if track.is_some() { return Err(bad(w)) }
                    time = beats.parse().ok().zip(unit.parse().ok()).and_then(|(beats, unit)| Time { beats, unit }.checked()).ok_or_else(|| bad(w))?;
                } else if w.contains(':') {
                    let v: Vec<u8> = w.split(':').map(|x| x.parse().map_err(|_| bad(w))).collect::<Result<_, _>>()?;
                    let (Some(track), &[slot, key, vel, dur]) = (track, &v[..]) else { return Err(bad(w)) };
                    if slot as usize >= SLOTS || key > 127 || !(1..=8).contains(&vel) || dur as usize > SLOTS || taken[track as usize] >> slot & 1 == 1 { return Err(bad(w)) }
                    taken[track as usize] |= 1 << slot;
                    notes.push((track, slot, Note { key, vel, dur }));
                } else {
                    track = Some(w.parse::<u8>().ok().filter(|t| (1..=TRACKS as u8).contains(t)).ok_or_else(|| bad(w))? - 1);
                }
            }
            notes.sort_by_key(|n| (n.0, n.1));
            plan.patterns.push((n, time, notes));
        }
        plan.patterns.retain(|p| p.1 != Time::default() || !p.2.is_empty());
        plan.patterns.sort_by_key(|p| p.0);
        plan.sections.retain(|s| !s.1.is_empty());
        plan.sections.sort_by_key(|s| s.0);
        // a section inside itself would never end
        let calls = |n: u8| plan.sections.iter().filter(move |s| s.0 == n).flat_map(|s| &s.1).filter_map(|s| if let Play::Section(m) = s.play { Some(m) } else { None });
        for (n, _) in &plan.sections {
            let (mut seen, mut todo) = (0u32, calls(*n).collect::<Vec<_>>());
            while let Some(m) = todo.pop() {
                if m == *n { return Err(format!("section {} plays itself", Play::Section(m).text())) }
                if seen >> m & 1 == 0 { seen |= 1 << m; todo.extend(calls(m)) }
            }
        }
        Ok(plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(text: &str) -> Composer {
        let c = Composer::default();
        c.load(&Plan::parse(text).unwrap());
        c
    }

    #[test]
    fn text_comes_back() {
        assert_eq!(Composer::default().text(), "");
        assert_eq!(with("").text(), "");
        let text = "song 1*4 A*2 255*0; A 2 B*3; B 7; 1 3/4 1 0:60:8:12 12:62:7:0 8 35:36:1:48; 7 31/16; 9 2 47:127:8:1";
        let c = with(text);
        assert_eq!(c.text(), text);
        assert_eq!(with("3 1 0:60:8:12").text(), "3 1 0:60:8:12");
        assert_eq!(with(" 9 2 47:127:8:1 ;7 31/16;B 7;A 2 B*3; song 1*4 A*2 255*0;1 3/4 1 12:62:7:0 0:60:8:12 8 35:36:1:48;").text(), text);
        assert_eq!(c.note(1, 0, 12), Some(Note { key: 62, vel: 7, dur: 0 }));
        c.load(&Plan::default());
        assert_eq!((c.text().as_str(), c.used(1), c.used(7)), ("", false, false));
        // a song without a step is not the one it starts with
        assert_eq!(with("song").text(), "song");
        assert_eq!(with("song").at(0), None);
    }

    #[test]
    fn all_of_it_comes_back() {
        let c = Composer::default();
        for p in 1..=255u8 { for t in 0..TRACKS { for s in 0..SLOTS { c.put(p, t, s, Some(Note { key: (s + t) as u8 + p / 4, vel: 1 + (s % 8) as u8, dur: s as u8 + 1 })) } } }
        let text = c.text();
        assert!(text.len() < TEXT, "{}", text.len());
        assert_eq!(Plan::parse(&text).unwrap(), c.plan());
    }

    #[test]
    fn lines_with_notes_are_known() {
        let c = with("song 1*2 A; A 2 B; B 3; 1 1 0:60:8:1; 2 3 0:60:8:1; 3 8 47:60:8:1; 4 5 0:60:8:1");
        assert_eq!((c.lines(false, 1), c.lines(false, 9), c.lines(true, 1)), (1, 0, 0b1000_0101));
        c.put(3, 7, 47, None);
        c.put(1, 1, 3, Some(Note { key: 1, vel: 1, dur: 1 }));
        assert_eq!(c.lines(true, 1), 0b111);
        c.load(&Plan::default());
        assert_eq!(c.lines(true, 1), 0);
    }

    #[test]
    fn damage_is_refused() {
        for text in ["x", "0", "256", "song 0", "song 256", "song a", "song 1*128", "song 1*", "song 1; song 2", "A 1 2 3 4 5 6 7 8 9", "A A", "A B; B C; C A", "1; 1", "1 5/3", "1 9/4", "1 0/4", "1 0:60:8:1",
            "1 9 0:60:8:1", "1 1 48:60:8:1", "1 1 0:128:8:1", "1 1 0:60:0:1", "1 1 0:60:9:1", "1 1 0:60:8:49", "1 1 0:60:8", "1 1 0:60:8:1 0:61:8:1", "1 1 0:60:8:1 3/4", "1 1 -1:60:8:1", "\0", "1 1 0:60:8:1:1"] {
            assert!(Plan::parse(text).is_err_and(|e| e.len() < 160), "{text}: {:?}", Plan::parse(text));
        }
        assert!(Plan::parse(&format!("song{}", " 1".repeat(255))).is_ok() && Plan::parse(&format!("song{}", " 1".repeat(256))).is_err());
        assert!(Plan::parse(&"1 ".repeat(TEXT)).is_err());
    }

    #[test]
    fn a_song_is_found_by_its_place() {
        // the manual's own example of a section used twice, with bars of 4/4
        let c = with("song A 17 A 18; A 10 11 12 13 14 15 16");
        let bar = |n: u64| c.at(n * 96).map(|p| p.pattern);
        assert_eq!((0..17).map(bar).collect::<Vec<_>>(), [10, 11, 12, 13, 14, 15, 16, 17, 10, 11, 12, 13, 14, 15, 16, 18].map(Some).into_iter().chain([None]).collect::<Vec<_>>());
        assert_eq!(c.at(9 * 96 + 5), Some(Place { pattern: 11, tick: 5, step: 2, inner: Some((0, 1)) }));
        assert_eq!(c.length(), Some(16 * 96));
        // bars of other lengths, repeats, and sections in sections
        let c = with("song A*2 3*0 4; A 1*2 B; B 2; 1 3/4; 2 1/8");
        let long = 2 * 72 + 12;
        assert_eq!((c.at(71).unwrap().pattern, c.at(72).unwrap().tick, c.at(144).unwrap().pattern, c.at(long).unwrap().tick), (1, 0, 2, 0));
        assert_eq!(c.at(144).unwrap().inner, Some((1, 0)));
        assert_eq!(c.at(2 * long + 96 * 1_000_003 + 7), Some(Place { pattern: 3, tick: 7, step: 1, inner: None }));
        assert_eq!(c.length(), None);
        // an empty section takes no time
        assert_eq!(with("song C*0 5").at(0).unwrap().pattern, 5);
        assert_eq!(Composer::default().at(u64::MAX / 8).unwrap().pattern, 1);
    }

    #[test]
    fn a_section_cannot_play_itself() {
        let c = with("A 1; B A");
        let to = |n| [Step { play: Play::Section(n), times: 2 }];
        assert!(c.set_steps(List::Section(0), &to(0)).is_err() && c.set_steps(List::Section(0), &to(1)).is_err());
        assert!(c.set_steps(List::Section(0), &to(2)).is_ok() && c.set_steps(List::Song, &to(0)).is_ok());
        assert!(c.set_steps(List::Section(2), &[Step::default(); 9]).is_err());
        // forced past the check, as two changes at once might
        c.sections[2][0].store(to(1)[0].pack(), Relaxed);
        c.sections[2][1].store(to(2)[0].pack(), Relaxed);
        for t in [0, 1, 1000] { c.at(t); }
        c.length();
    }

    #[test]
    fn times() {
        let t = |beats, unit| Time { beats, unit };
        for (time, ticks, slot, slots) in [(t(4, 4), 96, 2, 48), (t(3, 4), 72, 2, 36), (t(6, 8), 72, 2, 36), (t(2, 4), 48, 1, 48), (t(1, 16), 6, 1, 6), (t(8, 4), 192, 4, 48), (t(5, 4), 120, 4, 30), (t(31, 16), 186, 4, 47)] {
            assert_eq!((time.ticks(), time.slot(), time.slots()), (ticks, slot, slots), "{time:?}");
        }
        for unit in [2, 4, 8, 16] { for beats in 1..=2 * unit { assert!(t(beats, unit).checked().is_some_and(|x| x.slots() <= SLOTS && Time::unpack(x.pack()) == x)) } }
    }
}
