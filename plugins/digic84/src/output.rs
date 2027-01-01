//! From the chip's 16-bit sum to the volume control: the converter with its five ranges, what holds a sample until the next, the low-pass filter and the
//! follower behind it. All values are from the service notes' drawing but for the inside of the filter, a sealed part. notes/digi-c84.md

use synth_dsp::circuit::{Circuit, Filter, GROUND, Node};
use synth_dsp::phase_distortion::RATE;

/// The converter has 12 bits, and a divider behind it that makes its steps 1, 2, 4, 8 or 16 times as large: what a loud sample loses at its lower end is
/// 78 dB below it. Which way it rounds is not in the drawing; dropping the bits is what takes no parts.
#[inline]
pub fn converted(x: i32) -> f32 {
    let bits = 32 - (x ^ x >> 31).leading_zeros();
    let drop = bits.saturating_sub(11);
    (x >> drop << drop) as f32
}

/// The circuit is worked out this many times a sample of the chip's, and every second one of these is read.
const STEPS: usize = 8;
const READ: usize = 4;
/// Samples a second that `Output::next` gives.
pub const OUT: f64 = RATE * (STEPS / READ) as f64;
/// What the filter's two resistors and the follower take off, 6.33 dB, is given back, so that full scale stays 1.
const GAIN: f32 = 2.073;
/// Group delay of the filter in the middle of its range, in seconds.
pub const DELAY: f64 = 38.8e-6;

/// The filter: the part is marked LPF17K and has six pins in use, but no maker publishes what is in it. Three coils tuned away and their capacitors, as such parts
/// were built, laid out for 17 kHz between the two 3.3 k resistors, with the 2.2 nF outside as its first capacitor: that leaves 0.06 dB of ripple and 60 dB
/// from 22.7 kHz, just under the lowest image of 17 kHz.
const COILS: [(f64, f64); 3] = [(31.4e-3, 1.1e-9), (31.7e-3, 1.5e-9), (40.5e-3, 311e-12)];
const BETWEEN: [f64; 3] = [4.03e-9, 4.44e-9, 2.81e-9];
/// Hertz, where it is steepest.
const EDGE: f64 = 18e3;

/// Where the held sample comes in and where the volume control is. The steps of a calculation at `rate` move what a coil and a capacitor do together down by
/// 1 % at the filter's edge, where it is steepest; the parts are smaller by as much.
pub fn drawing(rate: f64) -> (Circuit, Node, Node) {
    let turn = std::f64::consts::PI * EDGE / rate;
    let by = turn / turn.tan();
    let mut c = Circuit::default();
    let input = c.source();
    let mut n = c.node();
    c.resistor(input, n, 3.3e3);
    c.capacitor(n, GROUND, 2.2e-9 * by);
    for ((henries, across), farads) in COILS.into_iter().zip(BETWEEN) {
        let next = c.node();
        c.inductor(n, next, henries * by);
        c.capacitor(n, next, across * by);
        c.capacitor(next, GROUND, farads * by);
        n = next;
    }
    c.resistor(n, GROUND, 3.3e3);
    // the follower, at half a milliampere
    let (base, emitter, out) = (c.node(), c.node(), c.node());
    c.capacitor(n, base, 1e-6);
    c.resistor(base, GROUND, 220e3);
    c.transistor(base, GROUND, emitter, 0.5e-3, 200.0);
    c.resistor(emitter, GROUND, 5.1e3);
    c.capacitor(emitter, out, 3.3e-6);
    // the volume control has no value in the drawing
    c.resistor(out, GROUND, 10e3);
    (c, input, out)
}

#[derive(Clone)]
pub struct Output {
    filter: Filter<1, 1>,
}

impl Default for Output {
    fn default() -> Self {
        let rate = RATE * STEPS as f64;
        let (c, input, out) = drawing(rate);
        Self { filter: c.build([input], [out], rate) }
    }
}

impl Output {
    /// What comes out while this sample is held; at full scale, 1.
    #[inline]
    pub fn next(&mut self, x: i32) -> [f32; STEPS / READ] {
        let x = [converted(x) / 32768.0];
        std::array::from_fn(|_| {
            let [y] = self.filter.process(x);
            for _ in 1..READ { self.filter.advance(x) }
            y * GAIN
        })
    }
    pub fn reset(&mut self) { self.filter.reset() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_converter_keeps_twelve_bits_of_every_size() {
        for x in [0, 1, -1, 2047, -2048, 1234] { assert_eq!(converted(x), x as f32) }
        for (x, step) in [(2048, 2), (-2049, 2), (4095, 2), (4096, 4), (8192, 8), (16384, 16), (32767, 16), (-32768, 16)] {
            let y = converted(x) as i32;
            assert!(y <= x && x - y < step && y % step == 0, "{x}: {y}");
            assert!((y / step + 2048) as u32 <= 4095, "{x} needs more than 12 bits");
        }
        assert_eq!((converted(4095), converted(-2049)), (4094.0, -2050.0));
    }

    /// Decibels and degrees of a steady sine at the filter's own rate.
    fn answer(hz: f64) -> (f64, f64) {
        let rate = RATE * STEPS as f64;
        let (c, input, out) = drawing(rate);
        let mut f = c.build::<1, 1>([input], [out], rate);
        let n = (rate * (0.02f64).max(8.0 / hz)) as usize;
        let (mut a, mut b, mut w) = (0.0, 0.0, 0.0);
        for i in 0..5 * n {
            let (s, k) = (std::f64::consts::TAU * hz * i as f64 / rate).sin_cos();
            let y = f.process([s as f32])[0] as f64;
            if i >= 4 * n {
                let window = 1.0 - (std::f64::consts::TAU * (i - 4 * n) as f64 / n as f64).cos();
                (a, b, w) = (a + y * s * window, b + y * k * window, w + window);
            }
        }
        (20.0 * (2.0 * a.hypot(b) / w).log10(), b.atan2(a).to_degrees())
    }

    /// Settles for as long as the coupling capacitors need, then takes the loudest of a tone or of nothing.
    #[test]
    fn it_neither_blows_up_nor_hums() {
        let mut o = Output::default();
        let mut most = |f: &dyn Fn(usize) -> i32, n: usize| (0..n).fold(0.0f32, |m, i| o.next(f(i)).iter().fold(m, |m, y| m.max(y.abs())));
        let mut loud = 1u32;
        assert_eq!(most(&|_| 0, 4000), 0.0);
        let square = |i: usize| if i / 20 % 2 == 0 { 32767 } else { -32768 };
        assert!((0.9..1.9).contains(&most(&square, 40_000)));
        let noise: Vec<i32> = (0..40_000).map(|_| { loud = loud.wrapping_mul(1664525).wrapping_add(1013904223); (loud >> 16) as i32 - 32768 }).collect();
        assert!(most(&|i| noise[i], 40_000) < 2.5);
        most(&|_| 0, 400_000);
        assert!(most(&|_| 0, 4000) < 1e-5);
    }

    /// The images of what the chip plays lie above 23 kHz, and what is left of them there is 60 dB down.
    #[test]
    fn a_steady_tone_keeps_its_level_and_loses_its_images() {
        let mut o = Output::default();
        let y: Vec<f64> = (0..40_000).flat_map(|i| o.next((20_000.0 * (std::f64::consts::TAU * 1000.0 * i as f64 / RATE).sin()) as i32)).map(|y| y as f64).collect();
        let level = |hz: f64| {
            let y = &y[40_000..];
            let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let (s, k) = (std::f64::consts::TAU * hz * i as f64 / OUT).sin_cos(); (a + y * s, b + y * k) });
            2.0 * a.hypot(b) / y.len() as f64
        };
        assert!((level(1000.0) / (20_000.0 / 32768.0) - 1.0).abs() < 0.01, "{}", level(1000.0));
        assert!(level(39_000.0) < 1e-4, "{}", level(39_000.0));
    }

    /// `scripts/cz_output_circuit.py` types the same parts for ngspice; these are its numbers.
    #[test]
    fn the_filter_is_the_one_ngspice_has() {
        const WANT: [(f64, f64); 14] = [
            (5.0, -9.34), (20.0, -6.58), (100.0, -6.33), (1000.0, -6.33), (5000.0, -6.37), (10000.0, -6.35), (15000.0, -6.35), (17000.0, -6.39), (18000.0, -10.60),
            (20000.0, -30.77), (23000.0, -83.79), (25000.0, -67.19), (30000.0, -67.89), (40000.0, -73.35),
        ];
        for (hz, want) in WANT {
            let (db, _) = answer(hz);
            println!("{hz:>6} Hz: {db:.2} dB, ngspice {want:.2}");
            // at 40 kHz our steps are coarse, and a held sample has nothing there
            assert!((db - want).abs() < if want < -70.0 && hz > 30e3 { 5.0 } else if want < -30.0 { 1.0 } else { 0.1 }, "{hz}: {db} for {want}");
        }
    }
}
