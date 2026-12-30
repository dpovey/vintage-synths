//! Keeps two copies of what a panel and an engine both change the same, where they can't share memory: as numbered cells, of which only the changed ones are sent.
//! So an edit arrives as that edit, and a load as a load, because the counters of loads are cells too.

/// Something made of cells that a panel and an engine share.
pub trait Mirrored {
    fn numbers(&self) -> usize;
    fn number(&self, i: usize) -> u64;
    /// As another copy has it. Whoever watches this one's version sees a change.
    fn set_number(&self, i: usize, v: u64);
    /// Another number after any change, or nothing if only a look at every cell can tell.
    fn mark(&self) -> Option<u64>;
}

/// What the other copy has, as far as this one knows. Both start with the same.
pub struct Mirror {
    there: Vec<u64>,
    seen: Option<u64>,
}
impl Mirror {
    pub fn new(of: &dyn Mirrored) -> Self {
        Self { there: (0..of.numbers()).map(|i| of.number(i)).collect(), seen: of.mark() }
    }
    /// Says each cell that has changed here since.
    pub fn news(&mut self, of: &dyn Mirrored, mut say: impl FnMut(u32, u64)) {
        let mark = of.mark();
        if mark.is_some() && mark == self.seen { return }
        self.seen = mark;
        for (i, there) in self.there.iter_mut().enumerate() {
            let v = of.number(i);
            if v != std::mem::replace(there, v) { say(i as u32, v) }
        }
    }
    pub fn hear(&mut self, of: &dyn Mirrored, i: usize, v: u64) {
        let Some(there) = self.there.get_mut(i) else { return };
        *there = v;
        of.set_number(i, v);
    }
}

impl Mirrored for synth_samples::Bank {
    fn numbers(&self) -> usize { Self::NUMBERS }
    fn number(&self, i: usize) -> u64 { self.number(i) as u64 }
    fn set_number(&self, i: usize, v: u64) { self.set_number(i, v as u32) }
    fn mark(&self) -> Option<u64> { Some(self.version() as u64) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cables::{Board, Jack}, composer::{Composer, Note, Plan}, score::Score, tape::{Event, Tape}};

    /// Tells `to` what changed in `from`, and how many cells that took. Nothing may come back.
    fn tell(from: (&dyn Mirrored, &mut Mirror), to: (&dyn Mirrored, &mut Mirror)) -> usize {
        let mut news = Vec::new();
        from.1.news(from.0, |i, v| news.push((i, v)));
        for (i, v) in &news { to.1.hear(to.0, *i as usize, *v) }
        to.1.news(to.0, |i, _| panic!("cell {i} came back"));
        assert!((0..from.0.numbers()).all(|i| from.0.number(i) == to.0.number(i)));
        news.len()
    }
    fn two<T: Mirrored + Default>() -> (T, Mirror, T, Mirror) {
        let (a, b) = (T::default(), T::default());
        let (x, y) = (Mirror::new(&a), Mirror::new(&b));
        (a, x, b, y)
    }

    #[test]
    fn an_edit_of_the_pins_is_no_load_and_a_load_is_one() {
        const J: &[Jack] = &[Jack::out("a", "A"), Jack::out("b", "B"), Jack::input("c", "C"), Jack::input("d", "D")];
        for new in [Board::new as fn(_) -> _, Board::matrix] {
            let (a, b) = (new(J), new(J));
            let (mut x, mut y) = (Mirror::new(&a), Mirror::new(&b));
            a.plug((0, 2, 0));
            assert_eq!(tell((&a, &mut x), (&b, &mut y)), 1);
            assert_eq!((b.cables(), b.loads()), (vec![(0, 2, 0)], 0));
            a.set(&[(1, 3, 0)]);
            tell((&a, &mut x), (&b, &mut y));
            assert_eq!((b.cables(), b.loads()), (vec![(1, 3, 0)], 2));
        }
    }
    #[test]
    fn a_tape_keeps_the_places_of_its_events_both_ways() {
        let (a, mut x, b, mut y) = two::<Tape>();
        let e = |start| Event { layer: 0, start, stop: start + 9, first: 1, second: 2 };
        a.load(&[e(50), e(20)]);
        tell((&a, &mut x), (&b, &mut y));
        let at = b.add(e(5)).unwrap();
        assert_eq!(tell((&b, &mut y), (&a, &mut x)), 1);
        assert_eq!((a.event(0), a.event(1), a.event(at), a.loads()), (Some(e(50)), Some(e(20)), Some(e(5)), 1));
    }
    #[test]
    fn a_composer_records_on_the_other_side() {
        let (a, mut x, b, mut y) = two::<Composer>();
        a.record.store(true, std::sync::atomic::Ordering::Relaxed);
        a.grid.store(6, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(tell((&a, &mut x), (&b, &mut y)), 2);
        b.put(3, 7, 47, Some(Note { key: 60, vel: 8, dur: 4 }));
        assert_eq!(tell((&b, &mut y), (&a, &mut x)), 1);
        assert_eq!((a.lines(false, 3), a.record.load(std::sync::atomic::Ordering::Relaxed)), (1 << 7, true));
        a.load(&Plan::parse("song 2*4 A; A 255 3*0; 255 3/4 8 0:60:8:12 47:62:7:6").unwrap());
        tell((&a, &mut x), (&b, &mut y));
        assert_eq!((b.text(), b.lines(true, 1), b.record.load(std::sync::atomic::Ordering::Relaxed)), (a.text(), a.lines(true, 1), false));
    }
    #[test]
    fn a_score_that_was_recorded_over_is_replaced_by_a_load() {
        let (a, mut x, b, mut y) = two::<Score>();
        let patch = Score::parse("500: 60 0 100, 62 200 300").unwrap();
        a.load(&patch);
        tell((&a, &mut x), (&b, &mut y));
        b.clear();
        b.put(0, crate::score::Note { key: 40, start: 1.0, stop: 2.0 });
        tell((&b, &mut y), (&a, &mut x));
        assert_eq!((a.text(), a.version()), (b.text(), 1), "no load");
        a.load(&patch);
        tell((&a, &mut x), (&b, &mut y));
        assert_eq!((b.text(), b.version()), (a.text(), 2));
    }
    #[test]
    fn a_drawn_sound_plays_on_and_a_new_one_does_not() {
        use synth_samples::{Bank, bank::Heard};
        let (a, mut x, b, mut y) = two::<Bank>();
        a.edit(3, |s| s.wave[5] = 7);
        // the bank that heard of it has no names to tell
        let mut tell = || { let mut n = 0; x.news(&a, |i, v| { n += 1; y.hear(&b, i as usize, v) }); y.news(&b, |i, _| panic!("cell {i} came back")); n };
        assert_eq!(tell(), 1);
        assert_eq!((b.loads_of(3), b.version_of(3), b.version_of(2)), (0, 1, 0));
        let mut h = Heard::default();
        b.read(3, &mut h);
        assert_eq!(h.wave[5], 7);
        a.put(3, synth_samples::Sound { cycles: 2, ..Default::default() });
        tell();
        b.read(3, &mut h);
        assert_eq!((b.loads_of(3), h.cycles, h.wave[5]), (1, 2, a.sound(3).wave[5]));
    }
}
