//! Page R: plays the composer's patterns and songs in the host's time, a track to a voice card, and records what is played.

use synth_dsp::arp::{Clock, Transport};
use synth_plugin::composer::{Composer, Note, Place, SLOTS, TICKS, TRACKS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// Velocity 0..1.
    On { track: usize, key: u8, velocity: f32 },
    Off { track: usize },
}

/// What is to play.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plays {
    /// Whether the host's song plays or not.
    pub run: bool,
    /// While the host's song plays.
    pub with_host: bool,
    /// The composer's song, or else this pattern over and over.
    pub song: bool,
    pub pattern: u8,
}

/// A key that is down while it is recorded.
#[derive(Clone, Copy)]
struct Open {
    pattern: u8,
    slot: usize,
    note: Note,
    /// In ticks, as it was played.
    from: f64,
    size: u32,
}

const STEP: f64 = 1.0 / TICKS as f64;
/// Started at most this far after a tick, it still plays what is there.
const LATE: f64 = 0.25;

#[derive(Default)]
pub struct Player {
    clock: Clock,
    host: bool,
    /// Where the host will be if it goes on, in beats.
    next: f64,
    on: bool,
    fresh: bool,
    /// The last tick that played.
    last: i64,
    /// When each track's note ends, in ticks.
    ends: [Option<f64>; TRACKS],
    open: [Option<Open>; TRACKS],
    /// The tick of a note that was just recorded a little ahead of its place, where it has sounded already.
    skip: [Option<i64>; TRACKS],
    place: Option<Place>,
}

fn find(c: &Composer, p: &Plays, tick: i64) -> Option<Place> {
    if tick < 0 { return None }
    if p.song { return c.at(tick as u64) }
    Some(Place { pattern: p.pattern, tick: tick.rem_euclid(c.time(p.pattern).ticks() as i64) as u32, step: 0, inner: None })
}

impl Player {
    pub fn follow(&mut self, t: &Transport) {
        self.host = t.beat.is_some();
        self.clock.follow(t);
        // after a jump the line it lands on plays, however little time the last one has had: they are close together here
        if let Some(b) = t.beat && (b - self.next).abs() > 0.02 { self.clock.join() }
    }
    pub fn running(&self) -> bool { self.on }
    /// Where it is, while it runs and until the song ends.
    pub fn place(&self) -> Option<Place> { self.place.filter(|_| self.on) }

    /// The tracks with notes in the pattern that plays, or that would play first, a bit for each.
    pub fn lines(&self, c: &Composer, p: &Plays) -> u32 {
        if !(p.run || p.with_host) { return 0 }
        let Some(at) = self.place().or_else(|| find(c, p, 0)) else { return 0 };
        (0..TRACKS).filter(|t| (0..SLOTS).any(|s| c.note(at.pattern, *t, s).is_some())).fold(0, |all, t| all | 1 << t)
    }

    /// Starts or stops as the settings say. True if it has just stopped.
    pub fn set(&mut self, p: &Plays, c: &Composer) -> bool {
        let on = p.run || p.with_host && self.host;
        if on == self.on { return false }
        self.on = on;
        if on {
            if self.host { self.clock.join() } else { self.clock.restart(STEP) }
            (self.fresh, self.last, self.place) = (true, i64::MIN, None);
        } else {
            self.drop_all(c);
        }
        !on
    }
    fn drop_all(&mut self, c: &Composer) {
        for t in 0..TRACKS { self.close(c, t, self.last as f64 + 1.0) }
        (self.ends, self.skip) = Default::default();
    }
    /// The song goes on at `line` and not after the last one. A note that was recorded just before, a little ahead of its place, goes along if its place does, as
    /// when the host cycles over whole bars.
    fn jump(&mut self, c: &Composer, p: &Plays, line: i64) {
        self.ends = Default::default();
        let by = line.wrapping_sub(self.last.wrapping_add(1));
        let same = |a: i64, b: i64| find(c, p, a).zip(find(c, p, b)).is_some_and(|(a, b)| (a.pattern, a.tick) == (b.pattern, b.tick));
        for t in 0..TRACKS {
            let ahead = self.skip[t].take().filter(|s| *s > self.last && same(*s, *s + by));
            match (ahead, &mut self.open[t]) {
                (Some(s), open) => {
                    self.skip[t] = Some(s + by);
                    if let Some(o) = open { o.from += by as f64 }
                }
                _ => self.close(c, t, self.last as f64 + 1.0),
            }
        }
    }
    pub fn reset(&mut self) {
        (self.on, self.ends, self.open, self.skip, self.place) = Default::default();
    }

    /// One sample on, also while it is stopped.
    #[inline]
    pub fn next(&mut self, c: &Composer, p: &Plays, sr: f32, out: &mut impl FnMut(Event)) {
        let tick = self.clock.next(STEP, sr);
        self.next = self.now() * STEP;
        if !self.on { return }
        let line = self.clock.line();
        if std::mem::take(&mut self.fresh) && self.clock.progress() < LATE || tick {
            if line != self.last.wrapping_add(1) {
                // the song jumped
                for (track, e) in self.ends.iter().enumerate() { if e.is_some() { out(Event::Off { track }) } }
                self.jump(c, p, line);
            }
            self.last = line;
            self.place = find(c, p, line);
            if let Some(at) = self.place {
                let size = c.time(at.pattern).slot();
                if at.tick.is_multiple_of(size) { for track in 0..TRACKS {
                    let Some(n) = c.note(at.pattern, track, (at.tick / size) as usize) else { continue };
                    if self.skip[track].take_if(|s| *s <= line) == Some(line) { continue }
                    out(Event::On { track, key: n.key, velocity: n.vel as f32 / 8.0 });
                    self.ends[track] = Some(line as f64 + size as f64 * if n.dur == 0 { 0.5 } else { n.dur as f64 });
                } }
            }
        }
        let now = line as f64 + self.clock.progress();
        for (track, end) in self.ends.iter_mut().enumerate() {
            if end.take_if(|e| now >= *e).is_some() { out(Event::Off { track }) }
        }
    }

    fn now(&self) -> f64 { self.clock.line() as f64 + self.clock.progress() }

    /// A key that is played goes into the pattern that plays, at the nearest line of the grid.
    pub fn record(&mut self, c: &Composer, p: &Plays, track: usize, key: u8, velocity: f32) {
        let now = self.now();
        self.close(c, track, now);
        let Some(here) = find(c, p, now.floor() as i64).filter(|_| self.on) else { return };
        let bar = now.floor() - here.tick as f64;
        let time = c.time(here.pattern);
        let grid = c.grid.load(std::sync::atomic::Ordering::Relaxed).clamp(1, SLOTS as u8) as f64 * time.slot() as f64;
        let at = (bar + (((now - bar) / grid).round() * grid).min(time.ticks() as f64)) as i64;
        let Some(place) = find(c, p, at) else { return };
        let size = c.time(place.pattern).slot();
        let note = Note { key, vel: (velocity * 8.0).ceil().clamp(1.0, 8.0) as u8, dur: 1 };
        let slot = (place.tick / size) as usize;
        c.put(place.pattern, track, slot, Some(note));
        if at > self.last { self.skip[track] = Some(at) }
        self.open[track] = Some(Open { pattern: place.pattern, slot, note, from: now, size });
    }
    /// A key is up, now.
    pub fn stop(&mut self, c: &Composer, key: u8) {
        for t in 0..TRACKS { if self.open[t].is_some_and(|o| o.note.key == key) { self.close(c, t, self.now()) } }
    }
    fn close(&mut self, c: &Composer, track: usize, now: f64) {
        let Some(o) = self.open[track].take() else { return };
        // unless somebody has changed it meanwhile
        if c.note(o.pattern, track, o.slot) != Some(o.note) { return }
        let dur = ((now - o.from) / o.size as f64).round().clamp(1.0, SLOTS as f64) as u8;
        c.put(o.pattern, track, o.slot, Some(Note { dur, ..o.note }));
    }
}

#[cfg(test)]
mod tests;
