//! A channel vocoder in parts: a `Listener` measures a voice in 16 bands and says whether it is voiced, a `Speaker` gives another
//! sound those levels, a `Hiss` makes a sound with a pitch fit for consonants, and a `Stuffer` fills the pauses.
//! After the circuits of a 16-band vocoder of 1977.

pub mod bands;

pub use bands::{BANDS, Levels, Use, centre_hz};
use bands::{Bank, Row, Shelf, step, tau};

/// The lift before both banks: 20 dB more treble, where speech is weak. `Speaker` takes it off again.
fn lift(sr: f32) -> Shelf {
    Shelf::new(0.97, 264.0, 2680.0, sr)
}

/// How the levels follow the voice.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motion {
    /// 0 barely moves, 1 is as fast as it goes.
    pub speed: f32,
    /// Quick to rise whatever the speed, and only then slow.
    pub quick_rise: bool,
    pub freeze: bool,
}

/// A follower's time constant times its band's frequency.
const SMOOTH_CYCLES: f32 = 2.9;
/// The slew stages: the longest and shortest time constants for small moves, and how large a move goes at a constant rate instead.
const SLEW_S: [f32; 2] = [6.0, 0.0015];
const SLEW_KNEE: f32 = 0.08;
/// The lowest band's stage is this much slower than the top ones'.
const SLOWEST: f32 = 18.0 / 220.0;
/// The levels go no higher than this.
const CEILING: f32 = 2.0;
/// A voice this near its last peak counts as rising, and how long the peak is remembered.
const NEAR_PEAK: f32 = 0.91;
const PEAK_S: f32 = 0.33;

/// The bands that tell a voiced sound, and how much of the highest band outweighs them.
const VOICED: [usize; 6] = [0, 1, 3, 5, 7, 9];
const UNVOICED_TRIM: f32 = 0.55;
/// The one must beat the other by this to change the decision.
const HYSTERESIS: f32 = 1.25;
/// Quieter than this, nothing is decided.
const HUSH: f32 = 3e-4;

#[derive(Clone)]
pub struct Listener {
    sr: f32,
    lift: Shelf,
    bank: Bank,
    notches: Row,
    smooth_k: Levels,
    followed: Levels,
    scale: Levels,
    levels: Levels,
    /// Step sizes, worked out when the speed changes.
    motion: Motion,
    slew_k: Levels,
    fast_k: Levels,
    loud: f32,
    loud_k: f32,
    peak: f32,
    peak_k: f32,
    sums: [f32; 2],
    sum_k: [f32; 2],
    voiced: bool,
}
impl Listener {
    pub fn new(sr: f32) -> Self {
        let scale = std::array::from_fn(|b| (centre_hz(b) / centre_hz(BANDS - 2)).clamp(SLOWEST, 1.0));
        let motion = Motion { speed: 1.0, quick_rise: false, freeze: false };
        Self {
            sr,
            lift: lift(sr),
            bank: Bank::new(Use::Listen, sr),
            notches: Row::notches(sr),
            smooth_k: std::array::from_fn(|b| step(SMOOTH_CYCLES / centre_hz(b), sr)),
            followed: [0.0; BANDS],
            levels: [0.0; BANDS],
            slew_k: slew(1.0, &scale, sr),
            fast_k: slew(1.0, &scale, sr),
            scale,
            motion,
            loud: 0.0,
            loud_k: step(0.005, sr),
            peak: 0.0,
            peak_k: step(PEAK_S, sr),
            sums: [0.0; 2],
            sum_k: [step(0.0078, sr), step(0.011, sr)],
            voiced: true,
        }
    }
    #[inline]
    pub fn next(&mut self, voice: f32, motion: &Motion) {
        if motion.speed != self.motion.speed { self.slew_k = slew(motion.speed, &self.scale, self.sr) }
        self.motion = *motion;
        let x = self.lift.next(voice);
        let mut y = self.bank.split(x).map(f32::abs);

        // voiced or not
        let low: f32 = VOICED.iter().map(|b| y[*b]).sum::<f32>() / VOICED.len() as f32;
        for (s, (x, k)) in self.sums.iter_mut().zip([(low, self.sum_k[0]), (UNVOICED_TRIM * y[BANDS - 1], self.sum_k[1])]) { *s += (x - *s) * k }

        self.notches.next(&mut y);
        for ((f, x), k) in self.followed.iter_mut().zip(&y).zip(&self.smooth_k) { *f += (x - *f) * k }

        self.loud += (x.abs() - self.loud) * self.loud_k;
        self.peak = if self.loud > self.peak { self.loud } else { self.peak - self.peak * self.peak_k };
        if motion.freeze { return }
        let [low, high] = self.sums;
        if low.max(high) > HUSH {
            if low > high * HYSTERESIS { self.voiced = true } else if high > low * HYSTERESIS { self.voiced = false }
        }
        let k = if motion.quick_rise && self.loud > NEAR_PEAK * self.peak { &self.fast_k } else { &self.slew_k };
        for ((l, f), k) in self.levels.iter_mut().zip(&self.followed).zip(k) {
            let d = (f.clamp(0.0, CEILING) - *l) * (1.0 / SLEW_KNEE);
            // a stage that runs out of current: in proportion for small moves, at one rate for large ones
            *l += k * d / (1.0 + d * d).sqrt();
        }
    }
    /// How loud each band is, after slewing or freezing.
    pub fn levels(&self) -> &Levels {
        &self.levels
    }
    /// The last decision; it stands through silence.
    pub fn voiced(&self) -> bool {
        self.voiced
    }
    pub fn clear(&mut self) {
        *self = Self { motion: self.motion, slew_k: self.slew_k, ..Self::new(self.sr) };
    }
}

fn slew(speed: f32, scale: &Levels, sr: f32) -> Levels {
    let t = SLEW_S[0] * (SLEW_S[1] / SLEW_S[0]).powf(speed.clamp(0.0, 1.0));
    scale.map(|s| SLEW_KNEE * step(t / s, sr))
}

/// The highest band has no upper edge, so it holds far more than its neighbours of anything with treble in it. The circuit's own trim isn't known.
const TOP_TRIM: f32 = 0.4;

/// Gives a sound the levels it is told.
#[derive(Clone)]
pub struct Speaker {
    lift: Shelf,
    bank: Bank,
    drop: Shelf,
}
impl Speaker {
    pub fn new(sr: f32) -> Self {
        Self { lift: lift(sr), bank: Bank::new(Use::Speak, sr), drop: Shelf::new(1.0, 1064.0, 251.0, sr) }
    }
    #[inline]
    pub fn next(&mut self, x: f32, levels: &Levels) -> f32 {
        let x = self.lift.next(x);
        let mut levels = *levels;
        levels[BANDS - 1] *= TOP_TRIM;
        self.drop.next(self.bank.shape(x, &levels))
    }
    pub fn clear(&mut self) {
        self.lift.clear();
        self.bank.clear();
        self.drop.clear();
    }
}

/// Keeps what is above a corner.
#[derive(Clone)]
struct Thin {
    low: f32,
    k: f32,
}
impl Thin {
    fn new(hz: f32, sr: f32) -> Self {
        Self { low: 0.0, k: step(tau(hz), sr) }
    }
    #[inline]
    fn next(&mut self, x: f32) -> f32 {
        self.low += (x - self.low) * self.k;
        x - self.low
    }
}
/// Turns a sound with a pitch into something more like an s: its treble, rectified, which doubles it and fills in what lies between.
#[derive(Clone)]
pub struct Hiss([Thin; 2]);
impl Hiss {
    pub fn new(sr: f32) -> Self {
        Self([Thin::new(1000.0, sr), Thin::new(1000.0, sr)])
    }
    #[inline]
    pub fn next(&mut self, x: f32) -> f32 {
        let x = self.0[0].next(x).abs();
        self.0[1].next(x)
    }
    pub fn clear(&mut self) {
        for t in &mut self.0 { t.low = 0.0 }
    }
}

/// How far to open another signal while this one is silent: shut at once when it is back, open slowly when it has gone.
#[derive(Clone)]
pub struct Stuffer {
    held: f32,
    shut_k: f32,
    sr: f32,
}
/// A sound this loud shuts it fully.
const STUFF_AT: f32 = 0.02;
impl Stuffer {
    pub fn new(sr: f32) -> Self {
        Self { held: 0.0, shut_k: step(0.0047, sr), sr }
    }
    /// 0 shut, 1 open. `open_s`: the time constant for opening.
    #[inline]
    pub fn next(&mut self, x: f32, open_s: f32) -> f32 {
        let x = (x.abs() / STUFF_AT).min(1.0);
        self.held += (x - self.held) * if x > self.held { self.shut_k } else { 1.0 / (open_s * self.sr) };
        1.0 - self.held
    }
    pub fn clear(&mut self) {
        self.held = 0.0;
    }
}

#[cfg(test)]
mod tests;
