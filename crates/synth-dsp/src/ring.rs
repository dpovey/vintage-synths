//! Ring modulator: the product of two signals, so only sums and differences of their frequencies come out.
//!
//! For two pulses that swing between -1 and 1 the product is what an exclusive-or gate makes of them, which is how some
//! synths do it (the gate's output is the same upside down). Pulses must come with their mean left in, or their carriers
//! leak through. Bandlimited pulses stay so, except where two of their edges fall within a sample or two of each other.

#[inline]
pub fn ring(a: f32, b: f32) -> f32 {
    a * b
}

#[cfg(test)]
mod tests {
    use super::ring;

    #[test]
    fn is_an_exclusive_or_gate_for_pulses() {
        for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
            let v = |x: bool| if x { 1.0 } else { -1.0 };
            assert_eq!(ring(v(a), v(b)), -v(a ^ b));
        }
    }

    #[test]
    fn leaves_only_sum_and_difference() {
        let sine = |hz: f64, i: usize| (std::f64::consts::TAU * hz * i as f64 / 48000.0).sin() as f32;
        let x: Vec<f32> = (0..48000).map(|i| ring(sine(1000.0, i), sine(300.0, i))).collect();
        let level = |hz: f64| {
            let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
                let a = std::f64::consts::TAU * hz * i as f64 / 48000.0;
                (re + *v as f64 * a.cos(), im + *v as f64 * a.sin())
            });
            (re * re + im * im).sqrt() / 24000.0
        };
        assert!((level(700.0) - 0.5).abs() < 1e-3 && (level(1300.0) - 0.5).abs() < 1e-3);
        assert!(level(1000.0) < 1e-3 && level(300.0) < 1e-3);
    }
}
