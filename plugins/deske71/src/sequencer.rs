//! The sequencer: a clock that counts to 8192, forwards or backwards, and a memory of 256 events on three layers with two voltages and a key each, and a
//! fourth with a key alone. An event sounds while the clock is within it.

use std::sync::Arc;
use synth_dsp::arp::Transport;
use synth_plugin::{Tape, tape::{COUNTS, EVENTS, Event, LAYERS, MIDDLE, STEPS}};

/// Steps of a voltage to a volt: a semitone each where half a volt is an octave.
const FINE: f32 = 24.0;
/// How far the host's position may be from ours, in beats, before it counts as a jump.
const SLACK: f64 = 0.02;

/// The step nearest to a voltage, and what one gives.
pub fn code(volts: f32) -> u8 {
    (volts * FINE + MIDDLE as f32).round().clamp(0.0, (STEPS - 1) as f32) as u8
}
pub fn volts(code: u8) -> f32 {
    (code as f32 - MIDDLE as f32) / FINE
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Halt {
    #[default]
    Never,
    EachNote,
    NoteEnd,
}
/// The switches, and what comes in at its columns, for one sample.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Counts a second by its own clock, less than 0 for backwards.
    pub hz: f32,
    /// Counts to a beat of the song instead.
    pub by_song: Option<f64>,
    /// A pin feeds the clock: it counts on `clock` alone.
    pub fed: bool,
    pub clock: bool,
    pub reset: bool,
    pub start: bool,
    pub stop: bool,
    pub backwards: bool,
    pub halt: Halt,
    /// Whose notes are recorded, erased and stopped at.
    pub layer: u8,
    pub record: bool,
    /// Only second voltages, into the events there are.
    pub rewrite: bool,
    pub erase: bool,
    pub key: bool,
    pub first: f32,
    pub second: f32,
    /// A pin takes the fourth layer's key to the reset: the first of those is where it goes round.
    pub looped: bool,
}

#[derive(Clone, Copy, Debug)]
struct Layer {
    /// Its event that sounds.
    on: Option<(usize, Event)>,
    first: u8,
    second: u8,
    /// Samples until its key may be on again, after a new event has followed another.
    dip: u32,
}

pub struct Sequencer {
    sr: f32,
    pub tape: Arc<Tape>,
    count: u16,
    /// 1 forwards, -1 backwards, 0 stopped.
    going: i32,
    /// The count hasn't been played yet.
    fresh: bool,
    phase: f64,
    layers: [Layer; LAYERS as usize],
    /// The event that is being recorded.
    open: Option<(usize, Event)>,
    key: bool,
    pulse: u32,
    /// The song: its tempo, where it is, whether it plays, and the last count of it.
    tempo: f64,
    beat: f64,
    playing: bool,
    line: i64,
    /// Its place has to be worked out from the song's again.
    jumped: bool,
    /// What its place comes from: the counts to a beat, a clock from outside, and where it goes round, as last seen in the tape's version.
    by: (Option<f64>, bool, bool),
    length: u16,
    version: Option<u32>,
}

impl Sequencer {
    pub fn new(sr: f32) -> Self {
        Self::with(Arc::default(), sr)
    }
    fn with(tape: Arc<Tape>, sr: f32) -> Self {
        Self {
            sr, tape, count: 0, going: 0, fresh: true, phase: 0.0, layers: [Layer { on: None, first: MIDDLE, second: MIDDLE, dip: 0 }; 4], open: None,
            key: false, pulse: 0, tempo: 120.0, beat: 0.0, playing: false, line: 0, jumped: true,
            by: (None, false, false), length: COUNTS, version: None,
        }
    }
    /// As a new one with this tape in it, without taking memory.
    pub fn renew(&mut self) {
        self.close();
        *self = Self::with(self.tape.clone(), self.sr);
    }
    pub fn count(&self) -> u16 {
        self.count
    }
    pub fn going(&self) -> i32 {
        self.going
    }
    pub fn follow(&mut self, t: &Transport) {
        self.tempo = t.tempo;
        self.jumped |= t.beat.is_some() != self.playing;
        self.playing = t.beat.is_some();
        if let Some(b) = t.beat {
            self.jumped |= (b - self.beat).abs() > SLACK;
            self.beat = b;
        }
    }
    pub fn run(&mut self, way: i32) {
        self.going = way;
        self.phase = 0.0;
        // by a song that plays it starts where that is
        self.jumped |= way != 0;
        if way == 0 { self.close() }
    }
    /// Where it goes round.
    fn end(&self, looped: bool) -> u16 {
        let first = (0..EVENTS).filter_map(|i| self.tape.event(i)).filter(|e| looped && e.layer == LAYERS - 1 && e.start > 0).map(|e| e.start).min();
        first.unwrap_or(COUNTS)
    }
    /// The count a sequence that runs backwards begins at.
    fn last(&self, looped: bool) -> u16 {
        if looped { self.end(true) - 1 } else { (0..EVENTS).filter_map(|i| self.tape.event(i)).map(|e| e.stop - 1).max().unwrap_or(0) }
    }
    /// Back to where it begins, which for a sequence that runs backwards is its end.
    pub fn home(&mut self, backwards: bool, looped: bool) {
        self.count = if backwards { self.last(looped) } else { 0 };
        self.phase = 0.0;
        self.arrive();
    }
    /// It is here now, wherever it came from: what sounds starts anew.
    fn arrive(&mut self) {
        // what it recorded has grown up to where it was
        self.open = None;
        self.fresh = true;
        for l in &mut self.layers {
            if l.on.take().is_some() { l.dip = Self::dip(self.sr) }
        }
    }
    fn dip(sr: f32) -> u32 {
        (0.001 * sr) as u32
    }
    /// All keys up; the voltages stay.
    pub fn rest(&mut self) {
        self.close();
        self.key = false;
        self.layers.iter_mut().for_each(|l| (l.on, l.dip) = (None, 0));
        self.pulse = 0;
    }
    fn close(&mut self) {
        if let Some((i, e)) = self.open.take() && e.stop - e.start > 1 {
            // not the count in which the key came up, at whichever end that is
            let to = if self.count + 1 == e.stop { Event { stop: self.count, ..e } } else if self.count == e.start { Event { start: e.start + 1, ..e } } else { return };
            self.tape.change(i, e, Some(to));
        }
    }

    /// One sample on.
    #[inline]
    pub fn next(&mut self, x: &Input) {
        self.pulse = self.pulse.saturating_sub(1);
        self.layers.iter_mut().for_each(|l| l.dip = l.dip.saturating_sub(1));
        if x.stop { self.run(0) }
        if x.start { self.run(if x.backwards { -1 } else { 1 }) }
        if x.reset {
            // the clock goes on meanwhile, so that a sequence that sends itself back keeps time
            let phase = self.phase;
            self.home(self.going < 0, x.looped);
            self.phase = phase;
        }
        let version = self.tape.version();
        if self.version.replace(version) != Some(version) || self.by.2 != x.looped {
            // someone changed the events, which may be sounding
            self.fresh = true;
            let length = self.end(x.looped);
            self.jumped |= std::mem::replace(&mut self.length, length) != length;
        }
        let by = (x.by_song, x.fed, x.looped);
        self.jumped |= std::mem::replace(&mut self.by, by) != by;
        let ticks = self.ticks(x);
        if ticks != 0 {
            // a held reset, or one in the same sample, wins
            if !x.reset {
                let (was, last) = (self.count as i32, COUNTS as i32);
                self.count = if was + ticks < 0 { self.length - 1 } else { ((was + ticks) % last) as u16 };
                if (was + ticks) != self.count as i32 { self.arrive() }
            }
            self.fresh = true;
        }
        self.record(x);
        if std::mem::take(&mut self.fresh) || x.erase { self.play(x) }
    }

    /// How many counts it moves: -1, 0 or 1.
    #[inline]
    fn ticks(&mut self, x: &Input) -> i32 {
        if let Some(per_beat) = x.by_song && !x.fed {
            let line = (self.beat * per_beat + 1e-5).floor() as i64;
            let moved = line - self.line;
            self.line = line;
            self.beat += self.tempo / 60.0 / self.sr as f64;
            if std::mem::take(&mut self.jumped) && self.playing && self.going != 0 {
                // where it would be had it played from the start of the song
                let round = self.length as i64;
                self.count = if self.going > 0 { line } else { self.last(x.looped) as i64 - line }.rem_euclid(round) as u16;
                self.arrive();
                return 0;
            }
            return if moved > 0 { self.tick() } else { 0 };
        }
        if x.fed { return if x.clock { self.tick() } else { 0 } }
        if self.going == 0 { return 0 }
        self.phase += (x.hz.abs() / self.sr) as f64;
        if self.phase < 1.0 { return 0 }
        self.phase -= 1.0;
        self.tick() * if x.hz < 0.0 { -1 } else { 1 }
    }
    fn tick(&mut self) -> i32 {
        if self.going != 0 { self.pulse = (0.002 * self.sr) as u32 }
        self.going
    }

    /// What the events say about the count it is at.
    fn play(&mut self, x: &Input) {
        if x.erase {
            for i in 0..EVENTS {
                if let Some(e) = self.tape.event(i) && e.layer == x.layer && e.start == self.count { self.tape.change(i, e, None); }
            }
        }
        // the one that started last, if several of a layer hold this count
        let mut found: [Option<(usize, Event)>; LAYERS as usize] = [None; 4];
        for i in 0..EVENTS {
            let Some(e) = self.tape.event(i).filter(|e| e.holds(self.count)) else { continue };
            // the one it records is heard from the keys
            if self.open.is_some_and(|o| o.0 == i) { continue }
            let to = &mut found[e.layer as usize];
            if to.is_none_or(|(_, was)| e.start > was.start) { *to = Some((i, e)) }
        }
        for (n, now) in found.into_iter().enumerate() {
            let l = &mut self.layers[n];
            let was = l.on;
            l.on = now;
            let mine = n == x.layer as usize;
            if let Some((i, e)) = now {
                (l.first, l.second) = (e.first, e.second);
                if was.map(|w| w.0) == Some(i) { continue }
                if was.is_some() {
                    l.dip = Self::dip(self.sr);
                    if mine && x.halt == Halt::NoteEnd { self.going = 0 }
                }
                if mine && x.record && x.rewrite {
                    l.second = code(x.second);
                    let new = Event { second: l.second, ..e };
                    if self.tape.change(i, e, Some(new)) { l.on = Some((i, new)) }
                }
                if mine && x.halt == Halt::EachNote { self.going = 0 }
            } else if was.is_some() && mine && x.halt == Halt::NoteEnd {
                self.going = 0;
            }
        }
    }

    /// Takes the keys down.
    fn record(&mut self, x: &Input) {
        let pressed = !std::mem::replace(&mut self.key, x.key) && x.key;
        if !x.record || x.rewrite || !x.key { self.close() }
        if !x.record || x.rewrite { return }
        if pressed {
            let start = self.count;
            let e = Event { layer: x.layer, start, stop: start + 1, first: code(x.first), second: code(x.second) };
            self.open = self.tape.add(e).map(|i| (i, e));
        } else if let Some((i, e)) = self.open && !e.holds(self.count) {
            // it grows as the clock goes on, either way, for all to see
            let to = Event { start: e.start.min(self.count), stop: e.stop.max(self.count + 1), ..e };
            self.open = self.tape.change(i, e, Some(to)).then_some((i, to));
        }
    }

    /// The two voltages of a layer before its ranges, and whether its key is on.
    #[inline]
    pub fn layer(&self, n: usize) -> (f32, f32, bool) {
        if let Some((_, e)) = self.open && e.layer as usize == n { return (volts(e.first), volts(e.second), true) }
        let l = &self.layers[n];
        (volts(l.first), volts(l.second), l.on.is_some() && l.dip == 0)
    }
    pub fn pulse(&self) -> bool {
        self.pulse > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48000.0;
    /// A clock of 100 counts a second.
    const RUN: Input = Input { hz: 100.0, by_song: None, fed: false, clock: false, reset: false, start: false, stop: false, backwards: false, halt: Halt::Never, layer: 0, record: false,
        rewrite: false, erase: false, key: false, first: 0.0, second: 0.0, looped: false };
    fn with(text: &str) -> Sequencer {
        let mut s = Sequencer::new(SR);
        s.tape.load(&Tape::parse(text).unwrap());
        s.run(1);
        s
    }
    fn go(s: &mut Sequencer, x: &Input, secs: f32) {
        for _ in 0..(secs * SR) as usize { s.next(x) }
    }
    /// When each key of a layer goes on, in counts, and with which step.
    fn starts(s: &mut Sequencer, x: &Input, layer: usize, secs: f32) -> Vec<(u16, u8)> {
        let (mut was, mut all) = (false, Vec::new());
        for _ in 0..(secs * SR) as usize {
            s.next(x);
            let (v, _, on) = s.layer(layer);
            if on && !was { all.push((s.count(), code(v))) }
            was = on;
        }
        all
    }

    #[test]
    fn events_sound_from_their_start_to_their_stop() {
        let mut s = with("1 0 10 24 30, 1 10 15 36 24, 2 5 12 40 24, 4 20 21");
        go(&mut s, &RUN, 0.045);
        assert_eq!((s.count(), s.layer(0), s.layer(1).2), (4, (0.0, 0.25, true), false));
        go(&mut s, &RUN, 0.07);
        assert_eq!((s.count(), s.layer(0).0, s.layer(0).2, s.layer(1).2), (11, 0.5, true, true));
        go(&mut s, &RUN, 0.05);
        assert_eq!((s.count(), s.layer(0), s.layer(1).2), (16, (0.5, 0.0, false), false), "the voltages stay");
        // two that touch are two notes
        assert_eq!(starts(&mut with("1 0 10 24 30, 1 10 15 24 24"), &RUN, 0, 0.3), [(0, 24), (10, 24)]);
    }

    #[test]
    fn it_runs_backwards_either_way() {
        let text = "1 0 10 24 24, 1 10 20 30 24";
        let mut s = with(text);
        s.run(-1);
        s.home(true, false);
        assert_eq!(s.count(), 19);
        assert_eq!(starts(&mut s, &RUN, 0, 0.195), [(19, 30), (9, 24)]);
        // a clock turned to the left does it too, and round past nothing
        let mut s = with(text);
        go(&mut s, &Input { hz: -100.0, ..RUN }, 0.025);
        assert_eq!(s.count(), COUNTS - 2);
    }

    #[test]
    fn the_fourth_layers_key_sends_it_back_in_time() {
        // what the pin does: the key is on one sample, and the reset follows in the next
        let mut s = with("1 0 10 24 24, 4 25 26");
        let (mut all, mut was, mut on) = (Vec::new(), false, false);
        for i in 0..(2.0 * SR) as usize {
            let reset = s.layer(3).2;
            s.next(&Input { reset: reset && !was, looped: true, ..RUN });
            was = reset;
            if s.layer(0).2 && !on { all.push(i as i32) }
            on = s.layer(0).2;
        }
        // 25 counts at 100 a second, every time
        assert_eq!(all.len(), 8);
        assert!(all.windows(2).skip(1).all(|w| (w[1] - w[0] - 12_000).abs() <= 1), "{all:?}");
    }

    #[test]
    fn it_follows_the_song_wherever_that_goes() {
        let x = Input { by_song: Some(4.0), looped: true, ..RUN };
        let mut s = with("1 0 1 24 24, 1 8 9 30 24, 4 16 17");
        let at = |s: &mut Sequencer, beat: f64| {
            s.follow(&Transport { tempo: 120.0, beat: Some(beat) });
            s.next(&x);
            s.count()
        };
        // four counts to a beat, and round after sixteen
        for (beat, count) in [(0.0, 0), (1.0, 4), (2.26, 9), (4.0, 0), (6.0, 8), (100.5, 2), (3.99, 15)] { assert_eq!(at(&mut s, beat), count, "{beat}") }
        // and on by itself between
        at(&mut s, 8.0);
        for k in 1..=32 {
            for _ in 0..6000 / 32 { for _ in 0..32 { s.next(&x) } }
            for _ in 0..6000 % 32 { s.next(&x) }
            if s.count() == 16 { s.home(false, true) }
            s.follow(&Transport { tempo: 120.0, beat: Some(8.0 + 0.25 * k as f64 + 1.0 / 24000.0) });
            assert_eq!(s.count(), (k % 16) as u16);
        }
        // the song stops: it goes on at its tempo
        s.follow(&Transport { tempo: 60.0, beat: None });
        s.home(false, true);
        go(&mut s, &x, 1.01);
        assert_eq!(s.count(), 4);
        // backwards through it
        s.run(-1);
        assert_eq!(at(&mut s, 0.0), 15);
        assert_eq!(at(&mut s, 1.0), 11);
    }

    #[test]
    fn it_goes_round_backwards_and_finds_its_place_again() {
        let text = "1 0 5 24 24, 4 25 26";
        let mut s = with(text);
        s.run(-1);
        s.home(true, true);
        assert_eq!(starts(&mut s, &Input { looped: true, ..RUN }, 0, 1.0).len(), 4);
        // a finer division while the song plays: where it would be had it always been that
        let mut s = with("");
        let beat = |b: f64| Transport { tempo: 120.0, beat: Some(b) };
        let mut x = Input { by_song: Some(4.0), ..RUN };
        s.follow(&beat(5.25));
        s.next(&x);
        assert_eq!(s.count(), 21);
        x.by_song = Some(8.0);
        go(&mut s, &x, 0.001);
        assert_eq!(s.count(), 42);
        // backwards by the song it begins with the last event
        let mut s = with("1 0 5 24 24, 1 30 40 24 24");
        s.run(-1);
        s.follow(&beat(0.0));
        s.next(&x);
        assert_eq!(s.count(), 39);
    }

    #[test]
    fn a_note_keeps_its_length_over_the_end_and_backwards() {
        let x = Input { record: true, key: true, looped: true, ..RUN };
        let mut s = with("4 20 21");
        go(&mut s, &Input { key: false, ..x }, 0.105);
        for _ in 0..(0.12 * SR) as usize {
            let reset = s.layer(3).2;
            s.next(&Input { reset, ..x });
        }
        go(&mut s, &Input { key: false, ..x }, 0.02);
        assert!(s.tape.text().starts_with("1 10 2"), "{}", s.tape.text());
        let mut s = with("");
        s.run(-1);
        s.count = 95;
        go(&mut s, &Input { looped: false, ..x }, 0.205);
        s.next(&Input { looped: false, key: false, ..x });
        assert_eq!(s.tape.text(), "1 76 96 24 24");
    }

    #[test]
    fn it_stops_between_notes_that_touch_and_hears_what_is_changed_while_it_stands() {
        let mut s = with("1 0 10 24 24, 1 10 20 30 24");
        go(&mut s, &Input { halt: Halt::NoteEnd, ..RUN }, 0.5);
        assert_eq!((s.count(), s.going()), (10, 0));
        assert!(s.layer(0).2);
        s.tape.clear(None);
        s.next(&RUN);
        assert!(!s.layer(0).2);
    }

    #[test]
    fn it_records_what_the_keys_do_and_another_layer_plays_meanwhile() {
        let mut s = with("2 0 50 24 24");
        let x = Input { record: true, ..RUN };
        go(&mut s, &x, 0.105);
        for (first, second) in [(0.5, 0.25), (-0.25, 0.75)] {
            let down = Input { key: true, first, second, ..x };
            go(&mut s, &down, 0.05);
            assert_eq!(s.layer(0), (first, second, true));
            assert!(s.layer(1).2);
            go(&mut s, &x, 0.05);
            assert!(!s.layer(0).2);
        }
        s.run(0);
        assert_eq!(s.tape.text(), "2 0 50 24 24, 1 10 15 36 30, 1 20 25 18 42");
        // it plays back as it was played
        let mut again = with(&s.tape.text());
        assert_eq!(starts(&mut again, &RUN, 0, 0.4), [(10, 36), (20, 18)]);
        // voltages out of range stay at the ends
        assert_eq!((code(9.0), code(-9.0)), (63, 0));
    }

    #[test]
    fn second_voltages_can_be_rewritten_and_notes_erased() {
        let mut s = with("1 5 10 24 0, 1 12 14 30 0, 2 5 10 24 0");
        go(&mut s, &Input { record: true, rewrite: true, second: 1.0, ..RUN }, 0.2);
        assert_eq!(s.tape.text(), "1 5 10 24 48, 2 5 10 24 0, 1 12 14 30 48");
        // the count stands at the note while the button is down
        let mut s = with(&s.tape.text());
        let halt = Input { halt: Halt::EachNote, ..RUN };
        go(&mut s, &halt, 0.3);
        assert_eq!((s.count(), s.going()), (5, 0));
        s.next(&Input { erase: true, ..halt });
        assert_eq!(s.tape.text(), "2 5 10 24 0, 1 12 14 30 48");
        assert!(!s.layer(0).2);
        s.run(1);
        go(&mut s, &halt, 0.3);
        assert_eq!(s.count(), 12);
        s.run(1);
        go(&mut s, &Input { halt: Halt::NoteEnd, ..RUN }, 0.3);
        assert_eq!(s.count(), 14);
    }

    #[test]
    fn a_clock_from_outside_counts_only_once_it_was_started() {
        let mut s = with("1 0 5 24 24");
        s.run(0);
        let x = Input { fed: true, ..RUN };
        for _ in 0..3 { s.next(&Input { clock: true, ..x }) }
        assert_eq!(s.count(), 0);
        s.next(&Input { start: true, ..x });
        for _ in 0..3 { s.next(&Input { clock: true, ..x }); s.next(&x) }
        assert_eq!(s.count(), 3);
        s.next(&Input { stop: true, ..x });
        s.next(&Input { clock: true, ..x });
        assert_eq!(s.count(), 3);
        // a reset doesn't stop it, and holds it at the start
        s.next(&Input { start: true, ..x });
        s.next(&Input { reset: true, clock: true, ..x });
        assert_eq!(s.count(), 0);
        s.next(&Input { clock: true, ..x });
        assert_eq!(s.count(), 1);
    }
}
