//! The two keyboards. Each gives the highest key held as three voltages: its pitch, how fast it was struck, and that one is down. The first two stay
//! when the key comes up.

use synth_dsp::notes::NoteStack;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Share {
    Both,
    /// From this key up it is the upper one.
    Split(u8),
    /// The highest key goes to the upper one, the lowest to the lower one.
    Ends,
}

pub struct Manual {
    held: NoteStack,
    pub key: f32,
    pub velocity: f32,
    pub down: bool,
    /// Samples for which the key's voltage still drops, so that what it feeds starts again.
    dip: u32,
    /// The key's voltage was there in the last sample.
    gave: bool,
}
impl Default for Manual {
    fn default() -> Self {
        Self { held: NoteStack::highest_first(), key: 60.0, velocity: 0.0, down: false, dip: 0, gave: false }
    }
}
impl Manual {
    /// Reads what is held; `again`: a new pitch counts as a new key. `struck`: the key that was pressed just now.
    fn follow(&mut self, struck: Option<u8>, again: bool, dip: u32) {
        let now = self.held.current();
        // let go and struck in the same sample, or struck again while the pedal held it
        if self.gave && let Some(h) = now && (!self.down || self.key == h.note as f32 && struck == Some(h.note)) { self.dip = dip }
        if let Some(h) = now && (!self.down || self.key != h.note as f32) {
            if self.down && again { self.dip = dip }
            (self.key, self.velocity) = (h.note as f32, h.velocity);
        }
        self.down = now.is_some();
    }
    /// Whether the key's voltage is there in this sample.
    #[inline]
    pub fn gate(&mut self) -> bool {
        let dips = self.dip > 0;
        self.dip -= dips as u32;
        self.gave = self.down && !dips;
        self.gave
    }
}

pub struct Manuals {
    /// Upper and lower.
    pub each: [Manual; 2],
    share: Share,
    pedal: bool,
    dip: u32,
}
impl Manuals {
    pub fn new(sr: f32) -> Self {
        Self { each: Default::default(), share: Share::Both, pedal: false, dip: (0.001 * sr) as u32 }
    }
    /// As a new one, but the pedal stays as it is.
    pub fn renew(&mut self, sr: f32) {
        *self = Self { pedal: self.pedal, ..Self::new(sr) };
        self.each.iter_mut().for_each(|m| m.held.pedal(self.pedal));
    }
    /// How the keys are shared; whatever is held is let go when that changes.
    pub fn share(&mut self, share: Share) {
        if share == self.share { return }
        self.share = share;
        self.clear();
        self.each[1].held = if share == Share::Ends { NoteStack::lowest_first() } else { NoteStack::highest_first() };
        self.each[1].held.pedal(self.pedal);
    }
    pub fn on(&mut self, note: u8, velocity: f32, again: [bool; 2]) {
        for (i, m) in self.each.iter_mut().enumerate() {
            if let Share::Split(from) = self.share && (note >= from) != (i == 0) { continue }
            m.held.on(note, velocity);
            m.follow(Some(note), again[i], self.dip);
        }
    }
    pub fn off(&mut self, note: u8, again: [bool; 2]) {
        for (m, a) in self.each.iter_mut().zip(again) {
            m.held.off(note);
            m.follow(None, a, self.dip);
        }
    }
    pub fn pedal(&mut self, on: bool, again: [bool; 2]) {
        self.pedal = on;
        for (m, a) in self.each.iter_mut().zip(again) {
            m.held.pedal(on);
            m.follow(None, a, self.dip);
        }
    }
    pub fn clear(&mut self) {
        for m in &mut self.each {
            m.held.clear();
            m.down = false;
        }
    }
    pub fn down(&self) -> bool {
        self.each.iter().any(|m| m.down)
    }
    pub fn sounding(&self) -> u128 {
        self.each.iter().filter(|m| m.down).map(|m| 1u128 << (m.key as u32 & 127)).fold(0, |a, b| a | b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(share: Share, keys: &[u8]) -> [f32; 2] {
        let mut m = Manuals::new(48000.0);
        m.share(share);
        keys.iter().for_each(|k| m.on(*k, 1.0, [true; 2]));
        [0, 1].map(|i| if m.each[i].down { m.each[i].key } else { 0.0 })
    }

    #[test]
    fn keys_are_shared_as_the_switch_says() {
        assert_eq!(held(Share::Both, &[60, 72, 48]), [72.0, 72.0], "the highest wins");
        assert_eq!(held(Share::Split(60), &[60, 72, 48, 50]), [72.0, 50.0]);
        assert_eq!(held(Share::Split(60), &[48]), [0.0, 48.0]);
        assert_eq!(held(Share::Ends, &[60, 72, 48]), [72.0, 48.0]);
    }

    #[test]
    fn a_key_struck_again_starts_again_however_close() {
        for again in [false, true] {
            let mut m = Manuals::new(48000.0);
            m.on(60, 1.0, [again; 2]);
            assert!(m.each[0].gate());
            // a note that ends where the next begins
            m.off(60, [again; 2]);
            m.on(62, 1.0, [again; 2]);
            assert!(!m.each[0].gate());
            assert!((0..48).any(|_| m.each[0].gate()));
            // the same key under the pedal
            m.pedal(true, [again; 2]);
            m.off(62, [again; 2]);
            assert!(m.each[0].gate());
            m.on(62, 1.0, [again; 2]);
            assert!(!m.each[0].gate());
        }
        // the pedal goes on holding both keyboards when they are shared another way
        let mut m = Manuals::new(48000.0);
        m.pedal(true, [false; 2]);
        m.share(Share::Split(60));
        for k in [50, 70] { m.on(k, 1.0, [false; 2]); m.off(k, [false; 2]) }
        assert!(m.each.iter().all(|m| m.down));
    }

    #[test]
    fn a_new_pitch_drops_the_key_voltage_for_a_moment_if_asked() {
        for again in [false, true] {
            let mut m = Manuals::new(48000.0);
            m.on(60, 1.0, [again; 2]);
            assert!(m.each[0].gate());
            // a lower key changes nothing
            m.on(55, 1.0, [again; 2]);
            assert!(m.each[0].gate());
            m.on(64, 1.0, [again; 2]);
            assert_eq!((0..48).filter(|_| !m.each[0].gate()).count(), if again { 48 } else { 0 });
            assert!(m.each[0].gate());
        }
        let mut m = Manuals::new(48000.0);
        m.on(60, 0.7, [true; 2]);
        m.off(60, [true; 2]);
        assert_eq!((m.each[1].key, m.each[1].velocity, m.down(), m.sounding()), (60.0, 0.7, false, 0), "the pitch stays");
    }
}
