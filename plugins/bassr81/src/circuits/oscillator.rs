//! C33 empties at a rate that the pitch sets, and is filled again within microseconds. A follower repeats that saw, and one transistor makes a square of it.
//!
//! The reset is two transistors that switch each other on, far too fast to solve as it plays. From C1 to C4 it hardly depends on the pitch, so C33 goes by its
//! law here, with what `scripts/tb303.py` finds for the whole oscillator in ngspice. The follower and the square's transistor are solved as they play, at a high
//! rate: that transistor switches in microseconds too.

use super::{Board, oscillator_code};
use synth_dsp::{note_hz, oversample::Decimate, solver::{In, Which}, steps::Steps};

/// C33's volts at the top, and where the reset begins to lift it.
const TOP: f64 = 10.835;
const BOTTOM: f64 = 5.343;
/// Seconds from there to the top, and in which it gets to 1/e of the way.
const RESET_S: f64 = 10e-6;
const RISE_S: f64 = 2.3e-6;
/// The fall is this much steeper at the start than on average, and as much flatter at its end: the Early effect of Q26.
const BOW: f64 = 0.029;

/// The rate at which the follower and the square are solved, at least.
const FINE_HZ: f64 = 350e3;

const ON: f64 = 1e-2;
const OFF: f64 = 1e-10;

/// How far trimmer TM5 has every octave too wide, in cents, and how flat the reset's time makes a note for each hertz: the two hardly differ over the
/// original's range. Above C5 the drawing's oscillator stops, by an amount that depends on strays it doesn't give, so there the error stays as it is at C5.
const WIDE: f32 = 1.27;
const FLAT: f32 = 1731.0 * 9e-6;

/// The pitch it gives with 110 Hz in tune, as the service notes ask.
fn hertz(note: f32) -> f64 {
    let hz = note_hz(note);
    let cents = WIDE * (note.min(72.0) - 45.0) / 12.0 - FLAT * (hz.min(523.25) - 110.0);
    (hz * (cents / 1200.0).exp2()) as f64
}

/// How far C33 has fallen, by how far through its fall it is: the integral, so that a step can have the mean.
#[inline]
fn fallen(x: f64) -> f64 {
    // of (1 + BOW) x - BOW x^2
    x * x * (0.5 * (1.0 + BOW) - BOW * x / 3.0)
}

#[derive(Clone)]
pub struct Oscillator {
    pub steps: Steps<1>,
    wave: [Which; 2],
    c17: usize,
    square: Option<bool>,
    /// Seconds a step, and steps for each sample that comes out.
    h: f64,
    fine: usize,
    down: Decimate,
    /// How far through its fall C33 is, 0..1, or since when it rises, in seconds; below 0 it falls.
    fallen: f64,
    rising: f64,
}

/// Q28 and Q8. In: C33. Out: the wave that the switch lets through, with the filter's R62 on it.
fn waves(sample_rate: f64) -> (Steps<1>, [Which; 2], usize) {
    let mut b = Board::new();
    let c33 = b.source("c33");
    let (twelve, saw) = (b.at("+12"), b.at("saw"));
    b.c.n_channel(c33, twelve, saw, 1e-3, 1.3); // Q28
    b.r("saw", "gnd", 10e3); // R105
    b.r("saw", "b8", 100e3); // R35
    b.c("saw", "c10", 0.01e-6); // C10
    b.r("c10", "b8", 10e3); // R34
    b.pnp("square", "b8", "e8");
    b.r("+12", "e8", 22e3); // R45
    b.c("e8", "gnd", 1e-6); // C11
    b.r("square", "+5.3", 10e3); // R36
    let wave = [b.moving("saw", "wave"), b.moving("square", "wave")];
    b.r("wave", "c17", 220e3); // R62
    let c17 = b.c("c17", "r70", 1e-6); // C17
    b.r("r70", "gnd", 2.2e3); // R70
    let out = b.volts("wave");
    (b.rested(oscillator_code::WRITTEN, &[(In::Volts(c33), 0.5 * (TOP + BOTTOM))], &[out], &[(wave[0], ON), (wave[1], OFF)], sample_rate), wave, c17)
}

impl Oscillator {
    /// It allocates. `sample_rate`: of what comes out.
    pub fn new(sample_rate: f64) -> Self {
        let mut fine = 1;
        while fine as f64 * sample_rate < FINE_HZ { fine *= 2 }
        let (steps, wave, c17) = waves(fine as f64 * sample_rate);
        Self { steps, wave, c17, square: None, h: 1.0 / (fine as f64 * sample_rate), fine, down: Decimate::new(fine), fallen: 0.0, rising: -1.0 }
    }
    /// C33's mean over the next step, in volts. It keeps its charge when the pitch moves.
    #[inline]
    fn c33(&mut self, period: f64) -> f64 {
        let fall = period - RESET_S;
        let (mut left, mut sum) = (self.h, 0.0);
        while left > 0.0 {
            if self.rising < 0.0 {
                let rest = (1.0 - self.fallen) * fall;
                let far = left.min(rest);
                let to = if far < rest { self.fallen + far / fall } else { 1.0 };
                sum += TOP * far - (TOP - BOTTOM) * fall * (fallen(to) - fallen(self.fallen));
                (self.fallen, self.rising) = if far < rest { (to, -1.0) } else { (0.0, 0.0) };
                left -= far;
            } else {
                let far = left.min(RESET_S - self.rising);
                let to = self.rising + far;
                sum += TOP * far - (TOP - BOTTOM) * RISE_S * ((-self.rising / RISE_S).exp() - (-to / RISE_S).exp());
                self.rising = if to < RESET_S { to } else { -1.0 };
                left -= far;
            }
        }
        sum / self.h
    }
    pub fn settle(&mut self) {
        self.steps.reset();
        self.down.reset();
        (self.fallen, self.rising) = (0.0, -1.0);
    }
    /// Gives C17 the wave's mean, as `bass_filter::Loaded::rest` does.
    pub fn rest(&mut self, volts: f64) {
        self.steps.charge(self.c17, 0, volts);
    }
    #[cfg(test)]
    pub fn from_the_top(&mut self) {
        (self.fallen, self.rising) = (0.0, -1.0);
    }
    /// It runs all the time: goes on by so many samples that aren't heard.
    pub fn pass(&mut self, note: f32, samples: usize) {
        if self.rising >= 0.0 { (self.fallen, self.rising) = (0.0, -1.0) }
        self.fallen = (self.fallen + hertz(note) * self.h * (self.fine * samples) as f64).fract();
    }
    /// In volts, as it stands on the filter's input.
    #[inline]
    pub fn next(&mut self, note: f32, square: bool) -> f64 {
        if self.square != Some(square) {
            for (which, on) in self.wave.into_iter().zip([!square, square]) { self.steps.size(which, 0, if on { ON } else { OFF }) }
            self.square = Some(square);
        }
        let period = 1.0 / hertz(note);
        for _ in 0..self.fine {
            let x = self.c33(period);
            self.steps.input(2, 0, x);
            self.steps.process();
            self.down.push(self.steps.output(0)[0] as f32);
        }
        self.down.value() as f64
    }
}
