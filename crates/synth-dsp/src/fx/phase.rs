//! A phaser without an LFO: six all-pass stages in a row, whose delay is set by hand and shortened by the sound's own level. Mixed with the
//! dry sound they cut three notches, 1.9 octaves apart, which slide down together as each note fades. After the drawing of a 1970s studio
//! unit's circuit, where one lamp lights six light sensors, and its data sheet; `notes/phase-unit.md` says which value is from where.
//!
//! `fault` is made from measurements of one broken unit in a film of 1982. It copies what is heard, not a known cause.
use super::*;
use crate::Noise;

/// The delay, here and in the data sheet, is that of the low notes: 12 RC for six stages. High notes are delayed less.
pub const NEAR_S: f32 = 0.1e-3;
pub const FAR_S: f32 = 30.0e-3;

pub const INFO: Info = Info {
    id: "phase",
    name: "Phase",
    knobs: &[
        Knob { id: "delay", name: "Delay", min: NEAR_S, max: FAR_S, default: 3.0e-3, power: 4.0, unit: Unit::Seconds },
        Knob { id: "follow", name: "Follow", min: 0.0, max: 1.0, default: 0.35, power: 1.0, unit: Unit::Share },
        Knob { id: "fault", name: "Fault", min: 0.0, max: 1.0, default: 0.0, power: 1.0, unit: Unit::Share },
        Knob { id: "mix", name: "Mix", min: 0.0, max: 1.0, default: 0.5, power: 1.0, unit: Unit::Share },
    ],
    make: |sr| Box::new(Phase::new(sr)),
};
/// How long the follower takes to let go, and so how long the fault can go on after the sound: 1.5 s after one at full scale, 1.9 after one 20 dB over.
pub const TAIL_S: f32 = 1.9;

const STAGES: usize = 6;
/// The lowest notch at an even mix, as a share of a stage's corner: where six stages turn the phase by half a turn. The others are at 1 and 1 / this.
const LOWEST: f32 = 0.267_949;
/// How far a full-scale sound moves the delay with `follow` at its end, in whole ranges. The data sheet: half a volt moves it over
/// the whole range, and the unit clips at +12 dBm, 4.4 V. That clipping is our full scale is an assumption.
const REACH: f32 = 8.7;
/// The shortest delay a loud sound can force, in whole ranges beyond the knob's end: 0.07 ms, measured in the film.
const PAST: f32 = 0.0625;
/// The delay may shrink by this many seconds a second, and grow by this many. The data sheet gives the time for each millisecond of
/// delay, 0.5 and 10 ms: a light sensor is quick to notice light and slow to forget it.
const SLEW: [f32; 2] = [2.0, 0.1];
/// The follower's capacitor charges through 270 ohms and empties through 100 k, the 100 k sensitivity knob and what that feeds.
const FARADS: f32 = 3.3e-6;
const ATTACK_S: f32 = 270.0 * FARADS;
fn release_s(follow: f32) -> f32 {
    let (low, load) = (1e5 * follow * follow, 1.1e5);
    let knob = 1e5 - low + low * load / (low + load);
    FARADS / (1.0 / 1e5 + 1.0 / knob)
}
/// Below this level the fault is silent and starts over: the same sound after silence gives the same result.
const GATE: f32 = 1e-4;
const SEED: u32 = 968;

/// The peaks of a sound's upper half, as one diode and a capacitor hold them.
struct Follower {
    level: f32,
    rise: f32,
    sr: f32,
}
impl Follower {
    fn new(sr: f32) -> Self {
        Self { level: 0.0, rise: reach_in(ATTACK_S, sr), sr }
    }
    #[inline]
    fn next(&mut self, x: f32, fall: f32) -> f32 {
        let x = x.max(0.0);
        self.level += (x - self.level) * if x > self.level { self.rise } else { fall };
        self.level
    }
}
/// Smoothing per sample for a time constant.
fn reach_in(seconds: f32, sr: f32) -> f32 {
    1.0 - (-1.0 / (seconds * sr)).exp()
}

/// The whistles of the broken unit. Something above hearing is kicked, and passes something else up there on its way: what is heard is the difference,
/// which falls to nothing and rises again, a V. Measured in the film: none while a hit is loud, then 20 to 43 a second in spells, as loud
/// near silence as before it, and slower as the sound dies.
struct Fault {
    noise: Noise,
    /// The loudest the sound has been lately.
    peak: f32,
    /// How many kicks the next one is away.
    wait: f32,
    /// How far the one is above the other, in Hz, how fast that grows before and after they meet, and where it breaks off.
    apart: f32,
    speed: [f32; 2],
    end: f32,
    turn: f32,
    loud: f32,
    level: f32,
    top: f32,
    forget: f32,
    ramp: f32,
    sr: f32,
}
/// Kicks a second in a spell, with `fault` at its end.
const KICKS: f32 = 36.0;
/// One gap in so many is a pause of so many kicks.
const PAUSES: [f32; 2] = [0.03, 20.0];
/// It begins when the sound has fallen to this share of its peak.
const DYING: f32 = 0.63;
/// How loud the loudest whistle is, as a share of the sound's peak in the follower.
const WHISTLE: f32 = 0.24;
/// Hz a second: while the sound is there, and the slowest when it is 40 dB down.
const SPEED: [f32; 2] = [14e6, 1.7e6];
/// Where a whistle starts and ends, in Hz.
const TOP: f32 = 18e3;

impl Fault {
    fn new(sr: f32) -> Self {
        Self {
            noise: Noise::new(SEED), peak: 0.0, wait: 1.0, apart: 0.0, speed: [0.0; 2], end: -1.0, turn: 0.0, loud: 0.0, level: 0.0,
            top: TOP.min(0.42 * sr), forget: (-1.0 / (8.0 * sr)).exp(), ramp: reach_in(0.1e-3, sr), sr,
        }
    }
    fn clear(&mut self) {
        (self.noise, self.peak, self.wait, self.apart, self.end, self.turn, self.level) = (Noise::new(SEED), 0.0, 1.0, 0.0, -1.0, 0.0, 0.0);
    }
    /// 0..1.
    fn chance(&mut self) -> f32 {
        0.5 + 0.5 * self.noise.next()
    }
    fn kick(&mut self, sound: f32) {
        self.wait = -self.chance().max(1e-6).ln();
        if self.chance() < PAUSES[0] { self.wait += PAUSES[1] }
        let down = (0.5 * (self.peak / sound).log10()).clamp(0.0, 1.0);
        let rising = SPEED[0] * (SPEED[1] / SPEED[0]).powf(down * self.chance().sqrt());
        self.speed = [rising * (1.0 + 2.0 * self.chance().powi(2)), rising];
        self.apart = -self.top;
        // a third of them break off on the way
        let whole = self.chance() < 0.65;
        let broken = -0.7 + 1.7 * self.chance();
        self.end = self.top * if whole { 1.0 } else { broken };
        self.loud = WHISTLE * self.peak * (1.0 - 0.8 * self.chance().powi(2));
    }
    /// For a sound at this level.
    #[inline]
    fn next(&mut self, sound: f32, amount: f32) -> f32 {
        self.peak = sound.max(self.peak * self.forget);
        if sound < GATE {
            // a whistle on its way breaks off
            self.end = -self.top;
            if self.level < 1e-7 { self.clear() }
        } else if sound < DYING * self.peak {
            self.wait -= KICKS * amount * amount / self.sr;
            if self.wait <= 0.0 { self.kick(sound) }
        }
        let on = self.apart < self.end;
        if !on && self.level < 1e-7 { return 0.0 }
        // no step where it begins, breaks off or leaves the band
        let goal = if on { self.loud * ((self.top - self.apart.abs()) / 2e3).min(1.0) } else { 0.0 };
        self.level += (goal - self.level) * self.ramp;
        self.turn = (self.turn + self.apart / self.sr).fract();
        if on { self.apart += self.speed[(self.apart > 0.0) as usize] / self.sr }
        self.level * (std::f32::consts::TAU * self.turn).cos()
    }
}

/// The light sensors' delay in samples, before and after the last smoothing.
#[derive(Default)]
pub(super) struct Sensors {
    aim: f32,
    delay: f32,
}
impl Sensors {
    pub(super) fn at(delay: f32) -> Self {
        Self { aim: delay, delay }
    }
    /// One sample of moving to this delay. `settle` is the smoothing that gives the data sheet's 1 kHz.
    #[inline]
    pub(super) fn next(&mut self, to: f32, settle: f32) -> f32 {
        self.aim += (to - self.aim).clamp(-SLEW[0], SLEW[1]);
        self.delay += (self.aim - self.delay) * settle;
        self.delay
    }
}

struct Phase {
    /// What the capacitor of each stage holds, for both sides.
    held: [[f32; STAGES]; 2],
    follower: Follower,
    fault: Fault,
    /// The knobs as they glide: the delay as a share of the range in octaves, then `follow` and `fault`.
    knobs: Option<[f32; 3]>,
    sensors: Sensors,
    glide: f32,
    settle: f32,
    sr: f32,
}
impl Phase {
    fn new(sr: f32) -> Self {
        Self {
            held: [[0.0; STAGES]; 2], follower: Follower::new(sr), fault: Fault::new(sr), knobs: None, sensors: Sensors::default(),
            glide: pole(3.2, sr), settle: pole(1000.0, sr), sr,
        }
    }
    /// The delay in samples at a share of the range.
    fn samples(&self, share: f32) -> f32 {
        NEAR_S * self.sr * (FAR_S / NEAR_S).powf(share)
    }
}
fn share(delay_s: f32) -> f32 {
    (delay_s / NEAR_S).ln() / (FAR_S / NEAR_S).ln()
}

impl Effect for Phase {
    fn run(&mut self, v: &[f32], left: &mut [f32], right: &mut [f32]) {
        let goal = [share(v[0]), v[1], v[2]];
        let fall = reach_in(release_s(v[1]), self.follower.sr);
        if self.knobs.is_none() {
            self.sensors = Sensors::at(self.samples(goal[0]));
        }
        for (l, r) in left.iter_mut().zip(right) {
            let knobs = self.knobs.get_or_insert(goal);
            for (now, goal) in knobs.iter_mut().zip(goal) { *now += (goal - *now) * self.glide }
            let [share, follow, fault] = *knobs;

            // both sides move together, so the picture stays where it was
            let level = self.follower.next(l.max(*r), fall);
            let whistle = self.fault.next(level, fault);

            let to = self.samples((share - REACH * follow * follow * level).clamp(-PAST, 1.0));
            let delay = self.sensors.next(to, self.settle);

            // a stage's corner is 1 / (2 pi RC), and the delay 12 RC. The lowest notch is where it should be at any sample rate; those near the end
            // of the band are somewhat low
            let corner = STAGES as f32 / (std::f32::consts::PI * delay); // as a share of the sample rate
            let g = (std::f32::consts::PI * (LOWEST * corner).min(0.45)).tan() / LOWEST;
            let g = g / (1.0 + g);
            for (x, held) in [l, r].into_iter().zip(&mut self.held) {
                for held in held {
                    // twice what comes through the capacitor, less the input: as loud at every pitch, but turned
                    let step = (*x - *held) * g;
                    let low = *held + step;
                    *held = low + step;
                    *x -= 2.0 * low;
                }
                *x += whistle;
            }
        }
    }
    fn levels(&self, v: &[f32]) -> [f32; 2] {
        // below and above the notches the two are in step, and add up; how much was worked out for pink noise at each delay. Taken where a sound of
        // middling level puts it
        let [dry, wet] = blend(v[3], 1.0);
        let at = (share(v[0]) - REACH * v[1] * v[1] * 0.5).max(-PAST);
        let alike = 0.12 + 1.17 * (at - 0.6).powi(2);
        let scale = 1.0 / (1.0 + 2.0 * dry * wet * alike).sqrt();
        [dry * scale, wet * scale]
    }
    fn gap_s(&self, _: &[f32]) -> f32 {
        TAIL_S
    }
    /// What is turned while nothing plays is there when the next note comes.
    fn wake(&mut self) { self.knobs = None }
    fn clear(&mut self) {
        (self.held, self.knobs, self.follower.level) = ([[0.0; STAGES]; 2], None, 0.0);
        self.fault.clear();
    }
}
