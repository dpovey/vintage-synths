//! Which note a mono synth plays: the newest key still down, with the sustain pedal holding released keys.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Held {
    pub note: u8,
    pub velocity: f32,
    down: bool,
}

#[derive(Clone)]
pub struct NoteStack {
    held: [Held; 128],
    n: usize,
    pedal: bool,
}

impl Default for NoteStack {
    fn default() -> Self {
        Self { held: [Held { note: 0, velocity: 0.0, down: false }; 128], n: 0, pedal: false }
    }
}

impl NoteStack {
    pub fn on(&mut self, note: u8, velocity: f32) {
        self.remove(|h| h.note == note);
        // a new key takes over from notes only the pedal is holding
        self.remove(|h| !h.down);
        if self.n < self.held.len() {
            self.held[self.n] = Held { note, velocity, down: true };
            self.n += 1;
        }
    }
    pub fn off(&mut self, note: u8) {
        if self.pedal {
            // the pedal holds the sounding note; keys underneath it are let go
            let top = self.n.saturating_sub(1);
            if self.n > 0 && self.held[top].note == note {
                self.held[top].down = false;
                return;
            }
        }
        self.remove(|h| h.note == note);
    }
    pub fn pedal(&mut self, on: bool) {
        self.pedal = on;
        if !on {
            self.remove(|h| !h.down);
        }
    }
    pub fn clear(&mut self) {
        self.n = 0;
    }
    pub fn current(&self) -> Option<Held> {
        self.n.checked_sub(1).map(|i| self.held[i])
    }
    fn remove(&mut self, gone: impl Fn(&Held) -> bool) {
        let mut w = 0;
        for r in 0..self.n {
            if !gone(&self.held[r]) {
                self.held[w] = self.held[r];
                w += 1;
            }
        }
        self.n = w;
    }
}
