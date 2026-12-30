//! A channel vocoder in parts: a `Listener` measures a voice in 16 bands and says whether it is voiced, a `Speaker` gives another
//! sound those levels, a `Hiss` makes a sound with a pitch fit for consonants, and a `Stuffer` fills the pauses.
//! After the circuits of a 16-band vocoder of 1977. `full` has the 22 bands of its larger sibling, and the same followers.

pub mod bands;
pub mod full;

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
/// The stages of bands from here up are the fastest, and the lowest band's is this much slower.
const FASTEST_HZ: f32 = 4100.0;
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

/// Which bands tell a voiced sound, and which of the highest ones outweigh them, by how much.
#[derive(Clone, Copy)]
struct Ears {
    voiced: &'static [usize],
    unvoiced: &'static [usize],
    trim: f32,
}

/// From the bands of a voice, how loud each is, slewed or frozen, and whether it is voiced.
#[derive(Clone)]
struct Follow<const N: usize> {
    sr: f32,
    ears: Ears,
    centres: [f32; N],
    notches: Row<N>,
    smooth_k: [f32; N],
    followed: [f32; N],
    scale: [f32; N],
    levels: [f32; N],
    /// Step sizes, worked out when the speed changes.
    motion: Motion,
    slew_k: [f32; N],
    fast_k: [f32; N],
    loud: f32,
    loud_k: f32,
    peak: f32,
    peak_k: f32,
    sums: [f32; 2],
    sum_k: [f32; 2],
    voiced: bool,
}
impl<const N: usize> Follow<N> {
    fn new(centres: [f32; N], ears: Ears, sr: f32) -> Self {
        let scale = centres.map(|hz| (hz / FASTEST_HZ).clamp(SLOWEST, 1.0));
        let motion = Motion { speed: 1.0, quick_rise: false, freeze: false };
        Self {
            sr,
            ears,
            notches: Row::notches(&centres, sr),
            smooth_k: centres.map(|hz| step(SMOOTH_CYCLES / hz, sr)),
            followed: [0.0; N],
            levels: [0.0; N],
            slew_k: slew(1.0, &scale, sr),
            fast_k: slew(1.0, &scale, sr),
            scale,
            centres,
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
    /// `x`: the lifted voice; `y`: its bands, rectified.
    #[inline]
    fn next(&mut self, x: f32, mut y: [f32; N], motion: &Motion) {
        if motion.speed != self.motion.speed { self.slew_k = slew(motion.speed, &self.scale, self.sr) }
        self.motion = *motion;

        // voiced or not
        let low: f32 = self.ears.voiced.iter().map(|b| y[*b]).sum::<f32>() / self.ears.voiced.len() as f32;
        let high: f32 = self.ears.unvoiced.iter().map(|b| y[*b]).sum::<f32>();
        for (s, (x, k)) in self.sums.iter_mut().zip([(low, self.sum_k[0]), (self.ears.trim * high, self.sum_k[1])]) { *s += (x - *s) * k }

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
    fn clear(&mut self) {
        *self = Self { motion: self.motion, slew_k: self.slew_k, ..Self::new(self.centres, self.ears, self.sr) };
    }
}

#[derive(Clone)]
pub struct Listener {
    lift: Shelf,
    bank: Bank,
    follow: Follow<BANDS>,
}
impl Listener {
    pub fn new(sr: f32) -> Self {
        let ears = Ears { voiced: &VOICED, unvoiced: &[BANDS - 1], trim: UNVOICED_TRIM };
        Self { lift: lift(sr), bank: Bank::new(Use::Listen, sr), follow: Follow::new(std::array::from_fn(centre_hz), ears, sr) }
    }
    #[inline]
    pub fn next(&mut self, voice: f32, motion: &Motion) {
        let x = self.lift.next(voice);
        let y = self.bank.split(x).map(f32::abs);
        self.follow.next(x, y, motion);
    }
    /// How loud each band is, after slewing or freezing.
    pub fn levels(&self) -> &Levels {
        &self.follow.levels
    }
    /// The last decision; it stands through silence.
    pub fn voiced(&self) -> bool {
        self.follow.voiced
    }
    pub fn clear(&mut self) {
        self.lift.clear();
        self.bank.clear();
        self.follow.clear();
    }
}

fn slew<const N: usize>(speed: f32, scale: &[f32; N], sr: f32) -> [f32; N] {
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
