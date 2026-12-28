//! Page R of the monitor look: the pattern editor, with eight staves of notes, and the song editor, with the lists of patterns and sections.

use super::*;
use synth_surface::composer::{Composer, INNER, List, Note, PATTERNS, Plan, Play, SECTIONS, SLOTS, STEPS, Step, Time, TRACKS};

/// Where the engine puts what Page R shows on the `Screen`, after the voices: the key played last and how hard (1 to 8), whether it runs, the pattern that
/// plays, the tick it is at, the step of the song, the section and the step in that, each from 0, or -1.
pub(crate) const CELLS: usize = 3 * VOICES;
/// The steps of the song that are on the screen, in rows of 16.
pub(crate) const WINDOW: usize = 48;
/// Slots between the lines that notes are drawn on.
pub(crate) const GRIDS: [u8; 8] = [24, 12, 8, 6, 4, 3, 2, 1];
/// A place in the lists: the song's steps, then the sections'.
const PLACES: usize = STEPS + SECTIONS * INNER;

#[derive(Clone)]
enum Clip {
    Line(Vec<Option<Note>>),
    Bar(Time, Vec<Vec<Option<Note>>>),
}
struct Grip {
    from: Pos2,
    pattern: u8,
    track: usize,
    slot: usize,
    note: Note,
    /// Which way it goes, once it does.
    sideways: Option<bool>,
}
/// What Page R remembers.
pub(crate) struct Paper {
    /// The song editor is up, not the pattern editor.
    pub song: bool,
    pub erase: bool,
    /// The note editing table: what the next note will be, or what the chosen one is.
    pub note: Note,
    /// The chosen note, by its slot, on the chosen sound's staff.
    pub slot: Option<usize>,
    /// The chosen place in the lists.
    pub place: usize,
    pub scroll: usize,
    /// The pattern on the screen: the one that plays in a song, or the chosen one.
    pub pattern: u8,
    pub used: usize,
    pub length: Option<u64>,
    seen: Option<u32>,
    key: (f32, f32),
    /// The panel plays a note itself, or did until just now: that isn't a key that was played.
    own: Option<Instant>,
    /// While a song plays, the page shows the pattern that plays.
    pub follow: bool,
    /// The sound and the pattern that were chosen when it last looked.
    chosen: (usize, u8),
    clip: Option<Clip>,
    before: Option<Plan>,
    /// What the mouse went down on: goes to `before` once that changes something.
    down: Option<Plan>,
    /// When RECORD was pressed: goes to `before` with the first note that is recorded.
    armed: Option<(u32, Plan)>,
    grip: Option<Grip>,
    /// The step that is dragged, and what it was.
    pull: Option<(f32, u16)>,
}
impl Default for Paper {
    fn default() -> Self {
        Self {
            song: false, erase: false, note: Note { key: 60, vel: 8, dur: 6 }, slot: None, place: 0, scroll: 0, pattern: 1, used: 0, length: None, seen: None, key: (0.0, 0.0), own: None, follow: true, chosen: (0, 0), clip: None, before: None, down: None, armed: None,
            grip: None, pull: None,
        }
    }
}

impl Paper {
    /// The mouse has changed something: UNDO goes back to before it went down.
    fn recorded(&mut self, c: &Composer) { if let Some((_, was)) = self.armed.take_if(|a| a.0 != c.version()) { self.before = Some(was) } }
    fn changed(&mut self) { if let Some(p) = self.down.take() { self.before = Some(p) } }
}

// where things are
pub(crate) fn staff(track: usize) -> Rect {
    Rect::from_min_size(pos2(236.0, 98.0 + 38.0 * track as f32), vec2(804.0, 36.0))
}
/// The middle of a slot.
pub(crate) fn slot_x(slot: f32, slots: usize) -> f32 {
    let r = staff(0);
    r.min.x + 22.0 + (slot + 0.5) * (r.width() - 26.0) / slots as f32
}
fn slot_at(x: f32, slots: usize) -> usize {
    (((x - slot_x(-0.5, slots)) / (slot_x(1.0, slots) - slot_x(0.0, slots))) as isize).clamp(0, slots as isize - 1) as usize
}
pub(crate) fn name(track: usize) -> Rect {
    Rect::from_min_size(pos2(76.0, 98.0 + 38.0 * track as f32), vec2(156.0, 36.0))
}
pub(crate) fn grid(n: u8) -> Rect {
    Rect::from_min_size(pos2(236.0 + 66.0 * n as f32, 446.0), vec2(60.0, 23.0))
}
pub(crate) fn place(i: usize, scroll: usize) -> Rect {
    if i < STEPS {
        let k = i.wrapping_sub(scroll);
        if k >= WINDOW { return Rect::NOTHING }
        return Rect::from_min_size(pos2(112.0 + 58.0 * (k % 16) as f32, 98.0 + 34.0 * (k / 16) as f32), vec2(56.0, 31.0));
    }
    let (n, k) = ((i - STEPS) / INNER, (i - STEPS) % INNER);
    Rect::from_min_size(pos2([98.0, 592.0][n / 13] + 56.0 * k as f32, 218.0 + 18.0 * (n % 13) as f32), vec2(54.0, 17.0))
}
/// The rows of numbers with buttons: the note's key, velocity and length, the bar's time, what a step plays and how often, and the window over the song.
pub(crate) const KEY: u8 = 2;
pub(crate) const VEL: u8 = 3;
pub(crate) const DUR: u8 = 4;
pub(crate) const BEATS: u8 = 5;
pub(crate) const UNIT: u8 = 6;
pub(crate) const WHAT: u8 = 7;
pub(crate) const TIMES_: u8 = 8;
pub(crate) const MOVE: u8 = 9;
pub(crate) fn rows(song: bool) -> &'static [u8] {
    if song { &[WHAT, TIMES_, MOVE] } else { &[KEY, VEL, DUR, BEATS, UNIT] }
}
/// Where a row starts: its name, then its value, then two buttons.
pub(crate) fn row(n: u8) -> Pos2 {
    match n {
        KEY => pos2(76.0, 426.0), VEL => pos2(262.0, 426.0), DUR => pos2(448.0, 426.0), BEATS => pos2(662.0, 426.0), UNIT => pos2(862.0, 426.0),
        WHAT => pos2(112.0, 472.0), TIMES_ => pos2(332.0, 472.0), _ => pos2(582.0, 472.0),
    }
}
pub(crate) fn button(n: u8, more: bool) -> Rect {
    Rect::from_center_size(row(n) + vec2(if more { 160.0 } else { 132.0 }, 0.0), vec2(25.0, 22.0))
}
pub(crate) fn list_of(place: usize) -> (List, usize) {
    if place < STEPS { (List::Song, place) } else { (List::Section(((place - STEPS) / INNER) as u8), (place - STEPS) % INNER) }
}
/// How long so many ticks are, as a note.
pub(crate) fn length_name(ticks: u32) -> String {
    let (n, triplet) = if ticks.is_multiple_of(3) { (96 / ticks.max(1), "") } else { (64 / ticks.max(1), "T") };
    if n == 0 { "2/1".into() } else { format!("1/{n}{triplet}") }
}

pub(crate) fn at(d: &Paper, p: Pos2) -> Option<Part> {
    if let Some(n) = rows(d.song).iter().find(|n| button(**n, false).contains(p)) { return Some(Part::Less(*n)) }
    if let Some(n) = rows(d.song).iter().find(|n| button(**n, true).contains(p)) { return Some(Part::More(*n)) }
    if d.song { return (0..PLACES).find(|i| place(*i, d.scroll).contains(p)).map(|i| Part::Place(i as u16)) }
    (0..TRACKS).find(|t| name(*t).contains(p)).map(|t| Part::Slot(t as u8)).or_else(|| (0..TRACKS).find(|t| staff(*t).contains(p)).map(|t| Part::Staff(t as u8)))
        .or_else(|| (0..GRIDS.len() as u8).find(|n| grid(*n).contains(p)).map(Part::Grid))
}
pub(crate) fn says(d: &Paper, part: Part) -> String {
    match part {
        Part::Staff(_) if d.erase => "TAKES THE NOTES OUT THAT THE MOUSE GOES OVER".into(),
        Part::Staff(_) => "CLICK FOR A NOTE; DRAG IT UP OR DOWN FOR ITS KEY, ALONG FOR ITS LENGTH".into(),
        Part::Grid(_) => "WHAT NEW NOTES ARE LINED UP WITH, DRAWN OR RECORDED".into(),
        Part::Place(_) => "WHAT PLAYS HERE: DRAG UP OR DOWN. A LETTER PLAYS A SECTION".into(),
        Part::Less(n) | Part::More(n) => match n {
            KEY => "THE NOTE'S KEY, A SEMITONE AT A TIME; A KEY THAT IS PLAYED SETS IT TOO",
            VEL => "HOW HARD IT IS PLAYED, 1 TO 8",
            DUR => "HOW LONG IT IS, IN SLOTS OF THE BAR; THE NEXT NOTE ENDS IT TOO",
            BEATS | UNIT => "THE BAR'S TIME. A SHORT BAR HAS FINER SLOTS, A LONG ONE COARSER",
            WHAT => "THE PATTERN OR SECTION THIS STEP PLAYS",
            TIMES_ => "HOW OFTEN; BELOW 1 IS FOR EVER",
            _ => "MOVES THE WINDOW OVER THE SONG",
        }.into(),
        _ => String::new(),
    }
}

/// Once a frame on this page: which pattern is up, and the key that was played last.
pub(crate) fn attend(sh: &Shared, m: &Monitor, ps: &[P1], d: &mut Paper) {
    let Some(c) = &sh.composer else { return };
    let cell = |i| sh.screen.get(CELLS + i);
    d.recorded(c);
    let song = ps[m.plays as usize].plain() > 0.5;
    if d.grip.is_none() {
        let (sound, pattern) = (ps[m.sound as usize].plain() as usize, ps[m.pattern as usize].plain().round().clamp(1.0, PATTERNS as f32) as u8);
        let plays = song && cell(2) > 0.5 && cell(3) >= 1.0;
        if sound != d.chosen.0 { d.slot = None }
        // who chooses a pattern while another plays wants to see it
        if pattern != d.chosen.1 && d.chosen.1 > 0 && plays { d.follow = false }
        d.chosen = (sound, pattern);
        let now = if plays && d.follow { cell(3) as u8 } else { pattern };
        if now != d.pattern { (d.pattern, d.slot) = (now, None) }
    }
    let key = (cell(0), cell(1));
    if key != d.key {
        d.key = key;
        let own = d.grip.is_some() || d.own.is_some_and(|t| t.elapsed().as_millis() < 250);
        if key.1 >= 1.0 && !own { (d.note.key, d.note.vel, d.slot) = (key.0 as u8, key.1 as u8, None) }
    }
    if d.seen != Some(c.version()) {
        d.seen = Some(c.version());
        d.used = (1..=PATTERNS as u8).filter(|p| c.used(*p)).count();
        d.length = c.length();
    }
}
pub(crate) fn digest(sh: &Shared, d: &Paper, now: &mut Vec<u32>) {
    let Some(c) = &sh.composer else { return };
    now.extend([c.version(), c.record.load(Relaxed) as u32 | (c.grid.load(Relaxed) as u32) << 8 | (d.song as u32) << 16 | (d.erase as u32) << 17 | (d.follow as u32) << 18, d.slot.map_or(99, |s| s as u32) | (d.pattern as u32) << 8,
        d.note.key as u32 | (d.note.vel as u32) << 8 | (d.note.dur as u32) << 16, d.place as u32 | (d.scroll as u32) << 16]);
}

fn grid_now(c: &Composer) -> usize {
    c.grid.load(Relaxed).clamp(1, SLOTS as u8) as usize
}
fn line_of(c: &Composer, pattern: u8, track: usize) -> Vec<Option<Note>> {
    (0..SLOTS).map(|s| c.note(pattern, track, s)).collect()
}
fn write(c: &Composer, pattern: u8, track: usize, line: &[Option<Note>]) {
    for (s, n) in line.iter().enumerate() { c.put(pattern, track, s, *n) }
}
/// Changes the notes of a staff, or only the chosen one.
fn each(c: &Composer, d: &mut Paper, track: usize, f: impl Fn(&mut Note)) {
    for s in 0..SLOTS {
        if d.slot.is_some_and(|k| k != s) { continue }
        if let Some(mut n) = c.note(d.pattern, track, s) {
            f(&mut n);
            c.put(d.pattern, track, s, Some(n));
            if d.slot == Some(s) { d.note = n }
        }
    }
}
fn set_step(c: &Composer, d: &Paper, change: impl Fn(&mut Step)) -> Result<(), String> {
    let (list, i) = list_of(d.place);
    let mut all = c.steps(list);
    let i = i.min(all.len());
    if i == all.len() { all.push(Step { play: Play::End, times: 1 }) }
    change(&mut all[i]);
    // whatever comes after an end is never played
    if all[i].play == Play::End { all.truncate(i) }
    c.set_steps(list, &all)
}

/// True if it is one of this page's. `track` is the chosen sound.
pub(super) fn press(sh: &Shared, s: &ParamSetter, m: &Monitor, ps: &[P1], desk: &mut Desk, track: usize, part: Part, at: Pos2) -> bool {
    let Some(c) = &sh.composer else { return false };
    let d = &mut desk.paper;
    let mut wrong = None;
    match part {
        Part::Staff(t) => {
            let t = t as usize;
            if t != track { set(s, &ps[m.sound as usize], t as f32) }
            d.chosen.0 = t;
            d.down = Some(c.plan());
            let slots = c.time(d.pattern).slots();
            let (exact, grid) = (slot_at(at.x, slots), grid_now(c));
            if d.erase {
                d.grip = Some(Grip { from: at, pattern: d.pattern, track: t, slot: exact, note: d.note, sideways: None });
                drag(sh, s, ps, desk, part, at);
                return true;
            }
            // the note under the mouse, or a new one on the grid
            let line = exact / grid * grid;
            let near = if grid > 1 { 3 } else { 1 };
            let there = [exact, exact.wrapping_sub(1), exact + 1].into_iter().take(near).find(|k| *k < slots && c.note(d.pattern, t, *k).is_some());
            let slot = there.unwrap_or(line);
            match c.note(d.pattern, t, slot) {
                Some(n) => d.note = n,
                None => {
                    c.put(d.pattern, t, slot, Some(d.note));
                    d.changed();
                }
            }
            d.slot = Some(slot);
            d.grip = Some(Grip { from: at, pattern: d.pattern, track: t, slot, note: d.note, sideways: None });
            d.own = Some(Instant::now());
            if !c.record.load(Relaxed) { sh.panel_note.store(d.note.key, Relaxed) }
        }
        Part::Grid(n) => c.grid.store(GRIDS[n as usize], Relaxed),
        Part::Place(i) => {
            let (list, k) = list_of(i as usize);
            // the first free one, if it is after the end
            let k = k.min(c.steps(list).len());
            d.place = i as usize - list_of(i as usize).1 + k;
            d.down = Some(c.plan());
            d.pull = Some((at.y, c.step(list, k).play.number()));
        }
        Part::Less(n) | Part::More(n) if n >= KEY => {
            let up = matches!(part, Part::More(_));
            let by = |x: u8, lo: u8, hi: u8| if up { x.saturating_add(1).min(hi) } else { x.saturating_sub(1).max(lo) };
            let was = (n != MOVE).then(|| (c.version(), c.plan()));
            match n {
                KEY | VEL | DUR => {
                    // it may be another by now
                    if let Some(n) = d.slot.and_then(|k| c.note(d.pattern, track, k)) { d.note = n }
                    match n { KEY => d.note.key = by(d.note.key, 0, 127), VEL => d.note.vel = by(d.note.vel, 1, 8), _ => d.note.dur = by(d.note.dur, 0, SLOTS as u8) }
                    if let Some(k) = d.slot && c.note(d.pattern, track, k).is_some() { c.put(d.pattern, track, k, Some(d.note)) }
                }
                BEATS | UNIT => {
                    let t = c.time(d.pattern);
                    let t = match n {
                        BEATS => Time { beats: by(t.beats, 1, 2 * t.unit), ..t },
                        _ => { let unit = if up { (t.unit * 2).min(16) } else { (t.unit / 2).max(2) }; Time { unit, beats: t.beats.min(2 * unit) } }
                    };
                    c.set_time(d.pattern, t);
                    d.slot = None;
                }
                WHAT => wrong = set_step(c, d, |s| { let n = s.play.number(); s.play = Play::from(if up { (n + 1).min(Play::ALL - 1) } else { n.saturating_sub(1) }) }).err(),
                TIMES_ => wrong = set_step(c, d, |s| s.times = by(s.times, 0, 127)).err(),
                _ => d.scroll = if up { (d.scroll + 16).min(STEPS / 16 * 16 - 32) } else { d.scroll.saturating_sub(16) },
            }
            if let Some((version, was)) = was && version != c.version() {
                d.before = Some(was);
                cables::changed(s, ps);
            }
        }
        _ => return false,
    }
    if let Some(e) = wrong { desk.say(e) }
    true
}
pub(super) fn drag(sh: &Shared, _: &ParamSetter, _: &[P1], desk: &mut Desk, part: Part, at: Pos2) {
    let Some(c) = &sh.composer else { return };
    let d = &mut desk.paper;
    match part {
        Part::Staff(_) => {
            let Some(g) = &mut d.grip else { return };
            let slots = c.time(g.pattern).slots();
            if d.erase {
                // everything between here and where it was
                let k = slot_at(at.x, slots);
                let mut any = false;
                for i in k.min(g.slot)..=k.max(g.slot) {
                    any |= c.note(g.pattern, g.track, i).is_some();
                    c.put(g.pattern, g.track, i, None);
                }
                (g.slot, d.slot) = (k, None);
                if any { d.changed() }
                return;
            }
            let by = at - g.from;
            if g.sideways.is_none() && by.length() > 5.0 { g.sideways = Some(by.x.abs() > by.y.abs()) }
            let wide = slot_x(1.0, slots) - slot_x(0.0, slots);
            let n = match g.sideways {
                None => return,
                Some(true) => Note { dur: (g.note.dur as f32 + by.x / wide).round().clamp(0.0, SLOTS as f32) as u8, ..g.note },
                Some(false) => Note { key: (g.note.key as f32 - by.y / 4.0).round().clamp(0.0, 127.0) as u8, ..g.note },
            };
            if n == d.note { return }
            c.put(g.pattern, g.track, g.slot, Some(n));
            if n.key != d.note.key && !c.record.load(Relaxed) { sh.panel_note.store(n.key, Relaxed) }
            d.note = n;
            d.changed();
        }
        Part::Place(_) => {
            let Some((from, was)) = d.pull else { return };
            let to = Play::from((was as f32 + (from - at.y) / 5.0).round().clamp(0.0, Play::ALL as f32 - 1.0) as u16);
            let (list, k) = list_of(d.place);
            if c.step(list, k).play == to { return }
            // through the end and back out the steps after it would be gone
            let done = if to == Play::End { Ok(()) } else { set_step(c, d, |s| s.play = to) };
            match done { Ok(()) if to != Play::End => d.changed(), Ok(()) => {} Err(e) => desk.say(e) }
        }
        _ => {}
    }
}
pub(super) fn release(sh: &Shared, s: &ParamSetter, ps: &[P1], d: &mut Paper) {
    if d.grip.is_some() { d.own = Some(Instant::now()) }
    let moved = (d.grip.take().is_some() | d.pull.take().is_some()) && d.down.take().is_none();
    d.down = None;
    sh.panel_note.store(0xff, Relaxed);
    if moved { cables::changed(s, ps) }
}

/// A button at the right of the page. What went wrong, if anything did.
pub(super) fn work(sh: &Shared, s: &ParamSetter, m: &Monitor, ps: &[P1], d: &mut Paper, track: usize, what: Do) -> Result<(), String> {
    let Some(c) = &sh.composer else { return Ok(()) };
    let p = d.pattern;
    match what {
        Do::Editor => { d.song = !d.song; return Ok(()) }
        Do::Erase => { (d.erase, d.slot) = (!d.erase, None); return Ok(()) }
        // UNDO takes back all that was recorded
        Do::Record => {
            d.recorded(c);
            d.armed = (!c.record.fetch_xor(true, Relaxed)).then(|| (c.version(), c.plan()));
            return Ok(());
        }
        Do::Follow => { d.follow = !d.follow; return Ok(()) }
        Do::CopyLine => { d.clip = Some(Clip::Line(line_of(c, p, track))); return Ok(()) }
        Do::CopyBar => { d.clip = Some(Clip::Bar(c.time(p), (0..TRACKS).map(|t| line_of(c, p, t)).collect())); return Ok(()) }
        Do::Open => {
            let (list, k) = list_of(d.place);
            let Play::Pattern(n) = c.step(list, k).play else { return Err("choose a step that plays a pattern".into()) };
            set(s, &ps[m.pattern as usize], n as f32);
            // it stays there while the song goes on
            if sh.screen.get(CELLS + 2) > 0.5 { d.follow = false }
            d.song = false;
            return Ok(());
        }
        Do::Undo => {
            d.recorded(c);
            d.armed = None;
            let now = c.plan();
            let Some(was) = d.before.replace(now) else { return Err("nothing to undo".into()) };
            let armed = c.record.load(Relaxed);
            c.load(&was);
            c.record.store(armed, Relaxed);
            d.slot = None;
            cables::changed(s, ps);
            return Ok(());
        }
        _ => {}
    }
    let (version, before) = (c.version(), c.plan());
    let (list, k) = list_of(d.place);
    let mut steps = c.steps(list);
    let k = k.min(steps.len());
    match what {
        Do::Fill => {
            let slots = c.time(p).slots();
            for i in 0..SLOTS { c.put(p, track, i, (i < slots && i % grid_now(c) == 0).then_some(d.note)) }
        }
        Do::Zero => write(c, p, track, &[None; SLOTS]),
        Do::ZeroAll => {
            for t in 0..TRACKS { write(c, p, t, &[None; SLOTS]) }
            c.set_time(p, Time::default());
        }
        Do::Paste => match &d.clip {
            None => return Err("copy a line or a bar first".into()),
            Some(Clip::Line(l)) => write(c, p, track, l),
            Some(Clip::Bar(time, lines)) => {
                c.set_time(p, *time);
                for (t, l) in lines.iter().enumerate() { write(c, p, t, l) }
            }
        },
        Do::Up => each(c, d, track, |n| n.key = (n.key + 1).min(127)),
        Do::Down => each(c, d, track, |n| n.key = n.key.saturating_sub(1)),
        Do::Harder => each(c, d, track, |n| n.vel = (n.vel + 1).min(8)),
        Do::Softer => each(c, d, track, |n| n.vel = (n.vel - 1).max(1)),
        Do::Insert => {
            steps.insert(k, steps.get(k).copied().unwrap_or(Step { play: Play::Pattern(p), times: 1 }));
            c.set_steps(list, &steps)?;
        }
        Do::Delete => if k < steps.len() {
            steps.remove(k);
            c.set_steps(list, &steps)?;
        },
        Do::End => c.set_steps(list, &steps[..k])?,
        // the next eight steps, or as many as there are, become a section, which takes their place
        Do::Make => {
            let part: Vec<Step> = steps.iter().skip(k).take(INNER).copied().collect();
            if part.is_empty() { return Err("choose a step that plays something".into()) }
            let free = (0..SECTIONS as u8).find(|n| c.steps(List::Section(*n)).is_empty() && list != List::Section(*n)).ok_or("all sections are in use")?;
            c.set_steps(List::Section(free), &part)?;
            steps.splice(k..k + part.len(), [Step { play: Play::Section(free), times: 1 }]);
            c.set_steps(list, &steps)?;
        }
        _ => return Ok(()),
    }
    if matches!(what, Do::Fill | Do::Zero | Do::ZeroAll | Do::Paste) { d.slot = None }
    if c.version() == version { return Ok(()) }
    d.before = Some(before);
    cables::changed(s, ps);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_lengths() {
        for (ticks, name) in [(96, "1/1"), (48, "1/2"), (24, "1/4"), (16, "1/4T"), (12, "1/8"), (8, "1/8T"), (6, "1/16"), (4, "1/16T"), (3, "1/32"), (2, "1/32T"), (1, "1/64T"), (32, "1/2T")] {
            assert_eq!(length_name(ticks), name);
        }
    }

    /// Every slot and step has a place of its own that the mouse finds, inside the page.
    #[test]
    fn places_are_apart() {
        for slots in [6, 30, 36, 48] { for s in 0..slots { assert_eq!(slot_at(slot_x(s as f32, slots), slots), s) } }
        let mut d = Paper { song: true, scroll: 16, ..Paper::default() };
        for i in (16..16 + WINDOW).chain(STEPS..PLACES) {
            let r = place(i, 16);
            assert!(graph(SOUNDS).expand2(vec2(20.0, 1.0)).contains_rect(r), "{i}: {r:?}");
            assert_eq!(at(&d, r.center()), Some(Part::Place(i as u16)));
        }
        for n in rows(true) { assert!(matches!(at(&d, button(*n, false).center()), Some(Part::Less(k)) if k == *n)) }
        d.song = false;
        for n in rows(false) { assert!(matches!(at(&d, button(*n, true).center()), Some(Part::More(k)) if k == *n)) }
        for n in 0..8 {
            assert_eq!(at(&d, grid(n).center()), Some(Part::Grid(n)));
            assert_eq!(at(&d, staff(n as usize).center()), Some(Part::Staff(n)));
        }
    }

    #[test]
    fn steps_change_where_they_are() {
        let c = Composer::default();
        let mut d = Paper { place: 3, ..Paper::default() };
        // after the end is the end
        set_step(&c, &d, |s| s.play = Play::Pattern(9)).unwrap();
        assert_eq!(c.text(), "song 1*0 9");
        d.place = 0;
        set_step(&c, &d, |s| s.times = 2).unwrap();
        d.place = STEPS + INNER;
        set_step(&c, &d, |s| s.play = Play::Pattern(4)).unwrap();
        assert!(set_step(&c, &d, |s| s.play = Play::Section(1)).is_err());
        assert_eq!(c.text(), "song 1*2 9; B 4");
        d.place = 0;
        set_step(&c, &d, |s| s.play = Play::End).unwrap();
        assert_eq!(c.text(), "song; B 4");
    }

    struct Host;
    impl nih_plug::prelude::GuiContext for Host {
        fn plugin_api(&self) -> nih_plug::prelude::PluginApi { nih_plug::prelude::PluginApi::Clap }
        fn request_resize(&self) -> bool { true }
        unsafe fn raw_begin_set_parameter(&self, _: ParamPtr) {}
        unsafe fn raw_set_parameter_normalized(&self, _: ParamPtr, _: f32) {}
        unsafe fn raw_end_set_parameter(&self, _: ParamPtr) {}
        fn get_state(&self) -> nih_plug::prelude::PluginState { unimplemented!() }
        fn set_state(&self, _: nih_plug::prelude::PluginState) {}
    }
    const M: Monitor = Monitor { sound: 0, looped: |_| [0; 4], pattern: 1, plays: 2 };

    /// A panel without a window. What the host would do, setting parameters, the test does.
    struct Rig {
        sh: Shared,
        c: std::sync::Arc<Composer>,
        desk: Desk,
        params: Vec<IntParam>,
    }
    impl Rig {
        fn new(text: &str) -> Self {
            let c = std::sync::Arc::new(Composer::default());
            c.load(&Plan::parse(text).unwrap());
            let mut sh = Shared::default();
            sh.composer = Some(c.clone());
            c.grid.store(3, Relaxed);
            let mut r = Self { sh, c, desk: Desk::default(), params: Vec::new() };
            r.now(0, 1, false);
            r
        }
        /// The sound, the pattern and whether the song is what plays.
        fn now(&mut self, sound: i32, pattern: i32, song: bool) {
            let p = |v, max| IntParam::new("x", v, IntRange::Linear { min: 0, max });
            self.params = vec![p(sound, 7), p(pattern, 255), p(song as i32, 1)];
            self.look();
        }
        fn ps(&self) -> Vec<P1> { self.params.iter().map(|p| P1 { id: String::new(), ptr: p.as_ptr() }).collect() }
        fn look(&mut self) { let ps = self.ps(); attend(&self.sh, &M, &ps, &mut self.desk.paper) }
        fn track(&self) -> usize { self.params[0].value() as usize }
        fn down(&mut self, part: Part, at: Pos2) {
            let (ps, t) = (self.ps(), self.track());
            press(&self.sh, &ParamSetter::new(&Host), &M, &ps, &mut self.desk, t, part, at);
        }
        fn up(&mut self) { let ps = self.ps(); release(&self.sh, &ParamSetter::new(&Host), &ps, &mut self.desk.paper) }
        fn click(&mut self, part: Part) {
            self.down(part, pos2(0.0, 0.0));
            self.up();
            self.look();
        }
        fn slot(&mut self, track: u8, slot: usize) {
            self.down(Part::Staff(track), pos2(slot_x(slot as f32, 48), staff(track as usize).center().y));
            self.up();
            self.look();
        }
        fn tool(&mut self, what: Do) {
            let (ps, t) = (self.ps(), self.track());
            work(&self.sh, &ParamSetter::new(&Host), &M, &ps, &mut self.desk.paper, t, what).unwrap();
        }
        fn cells(&mut self, cells: &[(usize, f32)]) {
            for (i, v) in cells { self.sh.screen.put(CELLS + i, *v) }
            self.look();
        }
    }

    #[test]
    fn a_note_s_buttons_change_only_the_note() {
        let mut r = Rig::new("1 1 12:60:8:6");
        r.slot(0, 12);
        r.click(Part::More(KEY));
        assert_eq!(r.c.text(), "1 1 12:61:8:6");
        // another sound is chosen: none of its notes is
        r.now(2, 1, false);
        for n in [KEY, VEL, DUR] { r.click(Part::Less(n)) }
        assert_eq!(r.c.text(), "1 1 12:61:8:6");
        // another note is in its place, as after a patch
        r.now(0, 1, false);
        r.slot(0, 12);
        r.c.load(&Plan::parse("1 1 12:40:3:2").unwrap());
        r.click(Part::More(KEY));
        assert_eq!(r.c.text(), "1 1 12:41:3:2");
    }

    #[test]
    fn a_drawn_note_stays_chosen_and_a_played_key_does_not() {
        let mut r = Rig::new("");
        r.slot(0, 12);
        // the engine tells of the key that the panel played
        r.cells(&[(0, 60.0), (1, 7.0)]);
        assert_eq!((r.desk.paper.slot, r.desk.paper.note.vel), (Some(12), 8));
        r.desk.paper.own = None;
        r.cells(&[(0, 64.0), (1, 5.0)]);
        assert_eq!((r.desk.paper.slot, r.desk.paper.note.key, r.desk.paper.note.vel), (None, 64, 5));
    }

    #[test]
    fn undo_goes_back_to_the_last_change() {
        let mut r = Rig::new("song 1 2; 1 1 0:60:8:6 12:62:8:6");
        let was = r.c.text();
        r.tool(Do::ZeroAll);
        // choosing changes nothing
        r.click(Part::Place(1));
        r.click(Part::Less(KEY));
        r.tool(Do::Undo);
        assert_eq!(r.c.text(), was);
        r.tool(Do::Zero);
        r.tool(Do::Undo);
        r.slot(0, 12);
        r.tool(Do::Undo);
        assert!(!r.c.used(1), "UNDO again puts the last one back");
        r.tool(Do::Undo);
        // RECORD alone changes nothing
        r.tool(Do::ZeroAll);
        r.tool(Do::Record);
        r.look();
        r.tool(Do::Undo);
        assert_eq!(r.c.text(), was);
        r.tool(Do::Record);
        // what is recorded goes at once, and what was there before stays
        r.tool(Do::Record);
        r.c.put(1, 3, 6, Some(Note { key: 50, vel: 8, dur: 3 }));
        r.tool(Do::Undo);
        assert_eq!(r.c.text(), was);
        // a click on an empty line, and a drag, count
        r.slot(0, 24);
        r.tool(Do::Undo);
        assert_eq!(r.c.text(), was);
    }

    #[test]
    fn a_pattern_that_is_opened_stays_up_while_the_song_plays() {
        let mut r = Rig::new("song 1*4 9; 1 1 0:60:8:6");
        r.now(0, 1, true);
        r.cells(&[(2, 1.0), (3, 1.0)]);
        r.click(Part::Place(1));
        r.tool(Do::Open);
        r.now(0, 9, true);
        assert_eq!(r.desk.paper.pattern, 9);
        r.tool(Do::Fill);
        assert!(r.c.used(9) && r.c.note(1, 0, 3).is_none());
        r.tool(Do::Follow);
        r.look();
        assert_eq!(r.desk.paper.pattern, 1);
        // so does one that is chosen by its number
        r.now(0, 5, true);
        assert_eq!(r.desk.paper.pattern, 5);
    }

    #[test]
    fn notes_can_be_side_by_side_on_the_finest_grid() {
        let mut r = Rig::new("");
        r.c.grid.store(1, Relaxed);
        for s in 0..6 { r.slot(0, s) }
        assert!((0..6).all(|s| r.c.note(1, 0, s).is_some()));
    }
}
