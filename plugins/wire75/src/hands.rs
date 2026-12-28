//! Two hands: the right one moves the pitch, the left one presses the intensity key.

/// The right hand on its way to a note: it starts at the place and speed it has, and arrives at rest.
#[derive(Clone, Copy)]
struct Way {
    to: f64,
    c: [f64; 6],
    /// How far along it is, 0..1, and how much of it a sample is.
    at: f64,
    step: f64,
}

/// Where the ring is, as a note with its fraction.
#[derive(Clone)]
pub struct Hand {
    pub at: f64,
    /// Semitones a second, and a second again.
    speed: f64,
    pull: f64,
    way: Option<Way>,
    /// The finger it follows, if one is on the ring.
    finger: Option<f64>,
    sr: f64,
}

/// How closely the ring follows a finger. A mouse says where it is 60 to 120 times a second; this is what makes a line of that.
const CLOSE_S: f64 = 0.011;

impl Hand {
    pub fn new(sr: f32) -> Self {
        Self { at: 60.0, speed: 0.0, pull: 0.0, way: None, finger: None, sr: sr as f64 }
    }
    /// It is there at once.
    pub fn jump(&mut self, note: f64) {
        (self.at, self.speed, self.pull, self.way, self.finger) = (note, 0.0, 0.0, None, None);
    }
    /// The quickest smooth way there in this time: least jerk, from the place and speed it has.
    pub fn glide(&mut self, note: f64, seconds: f64) {
        // what follows a finger is thrown about more than a hand that glides, and only its speed is taken over
        if self.finger.take().is_some() { self.pull = 0.0 }
        let n = seconds * self.sr;
        if n < 1.0 { return self.jump(note) }
        let h = note - self.at;
        // a long glide must not carry on for long the way a quick move went
        let most = 2.0 * h.abs() + 1.0;
        let (v, a) = ((self.speed * seconds).clamp(-most, most), (self.pull * seconds * seconds).clamp(-6.0 * most, 6.0 * most));
        self.way = Some(Way { to: note, c: [self.at, v, 0.5 * a, 10.0 * h - 6.0 * v - 1.5 * a, -15.0 * h + 8.0 * v + 1.5 * a, 6.0 * h - 3.0 * v - 0.5 * a], at: 0.0, step: 1.0 / n });
    }
    /// Where it is going.
    pub fn target(&self) -> f64 { self.finger.or(self.way.as_ref().map(|w| w.to)).unwrap_or(self.at) }
    pub fn follow(&mut self, note: f64) {
        self.way = None;
        self.finger = Some(note);
    }
    /// The finger is gone; the ring stays where it is.
    pub fn let_go(&mut self) {
        if self.finger.take().is_some() { (self.speed, self.pull) = (0.0, 0.0) }
    }
    pub fn next(&mut self) -> f64 {
        if let Some(w) = &mut self.way {
            w.at += w.step;
            let (t, c) = (w.at, &w.c);
            if t >= 1.0 {
                (self.at, self.speed, self.pull) = (w.to, 0.0, 0.0);
                self.way = None;
            } else {
                self.at = c[0] + t * (c[1] + t * (c[2] + t * (c[3] + t * (c[4] + t * c[5]))));
                let rate = w.step * self.sr;
                self.speed = rate * (c[1] + t * (2.0 * c[2] + t * (3.0 * c[3] + t * (4.0 * c[4] + t * 5.0 * c[5]))));
                self.pull = rate * rate * (2.0 * c[2] + t * (6.0 * c[3] + t * (12.0 * c[4] + t * 20.0 * c[5])));
            }
        } else if let Some(to) = self.finger {
            let dt = 1.0 / self.sr;
            self.pull = (to - self.at) / (CLOSE_S * CLOSE_S) - 2.0 * self.speed / CLOSE_S;
            self.speed += self.pull * dt;
            self.at += self.speed * dt;
        }
        self.at
    }
}

/// How long a hand takes for this many semitones, if it takes `octave` seconds for twelve.
pub fn travel_s(semitones: f64, octave: f64) -> f64 {
    octave * (0.4 + 0.6 * (semitones.abs() / 12.0).sqrt())
}

/// A real intensity key: millimetres down, and the level in decibels below full (Quartier and others, 2014). Its contact opens at about the
/// first of these.
const KEY: [(f32, f32); 8] = [(2.3, -55.0), (4.3, -50.0), (5.3, -41.7), (5.9, -33.4), (6.4, -25.0), (6.8, -16.7), (7.3, -8.4), (8.8, 0.0)];
/// Where the key rests above its contact.
const REST_MM: f32 = 1.9;

/// The level, 0..1, for a key this far down, 0..1. `even`: 0 for the travel of a real one, 1 for a volume control's, quieter by 12 dB halfway.
pub fn level(down: f32, even: f32) -> f32 {
    if down <= 0.0 { return 0.0 }
    let down = down.min(1.0);
    let mm = REST_MM + (KEY[7].0 - REST_MM) * down;
    let i = KEY.iter().rposition(|k| k.0 <= mm).unwrap_or(0).min(KEY.len() - 2);
    let ((a, x), (b, y)) = (KEY[i], KEY[i + 1]);
    let real = x + (y - x) * ((mm - a) / (b - a)).clamp(0.0, 1.0);
    let db = real + (40.0 * down.log10() - real) * even;
    // the contact itself: nothing below it, and a short way in which it closes
    10f32.powf(db / 20.0) * (down / 0.06).min(1.0)
}

/// A level that a hand moves: it starts and ends without a corner. Two equal poles.
#[derive(Clone, Copy, Default)]
pub struct Press([f32; 2]);
impl Press {
    /// `s`: how long it takes for most of the way.
    #[inline]
    pub fn next(&mut self, to: f32, s: f32, sr: f32) -> f32 {
        let k = 1.0 - (-3.9 / (s * sr).max(3.9)).exp();
        self.0[0] += (to - self.0[0]) * k;
        self.0[1] += (self.0[0] - self.0[1]) * k;
        if self.0[1].abs() < 1e-7 && to == 0.0 { self.0 = [0.0; 2] }
        self.0[1]
    }
    pub fn now(&self) -> f32 { self.0[1] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glide_has_no_corner_even_when_it_is_turned_round() {
        let sr = 48000.0;
        let mut h = Hand::new(sr);
        h.glide(72.0, 0.3);
        let mut all = vec![h.at];
        for i in 0..40_000 {
            if i == 6000 { h.glide(50.0, 0.4) }
            if i == 18_000 { h.follow(64.0) }
            if i == 26_000 { h.glide(60.0, 0.2) }
            all.push(h.next());
        }
        assert_eq!(all[39_999], 60.0);
        let speed: Vec<f64> = all.windows(2).map(|w| (w[1] - w[0]) * sr as f64).collect();
        // a finger is quick, but even it can't kick
        let kick = speed.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max);
        assert!(kick < 4.0, "{kick} semitones a second from one sample to the next");
        let (lo, hi) = all.iter().fold((99.0f64, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(hi < 72.01 && lo > 45.0, "{lo} to {hi}");
    }

    #[test]
    fn a_glide_out_of_a_quick_move_goes_straight_there() {
        for (wait, seconds) in [(20, 3.0), (96, 1.0), (96, 0.3), (400, 3.0), (900, 0.1)] {
            let mut h = Hand::new(48000.0);
            h.follow(72.0);
            for _ in 0..wait { h.next(); }
            let from = h.at;
            h.glide(65.0, seconds);
            for _ in 0..(seconds * 48000.0) as usize + 1 {
                let at = h.next();
                assert!(at > from.min(65.0) - 2.0 && at < from.max(65.0) + 3.0, "{at}, from {from} to 65 in {seconds} s, {wait} samples after");
            }
            assert_eq!(h.at, 65.0);
        }
    }

    #[test]
    fn the_key_goes_from_nothing_to_full_without_a_step() {
        for even in [0.0, 0.5, 1.0] {
            assert_eq!((level(0.0, even), level(1.0, even)), (0.0, 1.0));
            let all: Vec<f32> = (0..=1000).map(|i| level(i as f32 / 1000.0, even)).collect();
            assert!(all.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.02), "{even}");
        }
        // the measured points
        for (mm, db) in KEY { assert!((20.0 * level((mm - REST_MM) / (8.8 - REST_MM), 0.0).log10() - db).abs() < 0.6, "{mm} mm") }
    }
}
