use super::*;

const SR: f32 = 48000.0;
/// A buzz: harmonics up to 5 kHz, each `slope` dB an octave weaker, the fundamental at `first`.
fn buzz(hz: f32, first: f32, i: usize) -> f32 {
    let t = (hz * i as f32 / SR).fract();
    (1..=(5000.0 / hz) as usize).map(|n| if n == 1 { first } else { 1.0 / n as f32 } * (TAU * (n as f32 * t).fract() + n as f32).sin()).sum::<f32>() * 0.2
}
fn cents(r: &PitchReader, hz: f32) -> f32 {
    1200.0 * (r.octaves() - hz.log2())
}

#[test]
fn reads_buzzes_from_50_to_1000_hz() {
    for hz in [50.0, 82.4, 110.0, 146.8, 220.0, 329.6, 440.0, 698.5, 1000.0f32] {
        let quality = (1.4 * hz).clamp(100.0, 1000.0);
        let mut r = PitchReader::new(261.6, SR);
        for i in 0..24000 { r.next(buzz(hz, 1.0, i), quality, true) }
        assert!(cents(&r, hz).abs() < 5.0, "{hz}: {} cents off", cents(&r, hz));
    }
}

#[test]
fn a_fundamental_with_3_percent_of_the_power_is_enough() {
    // the brochure's figure. The other harmonics from the second have a sum of squares of about 0.64
    let first = (0.03 * 0.64f32 / 0.97).sqrt();
    for hz in [100.0, 150.0, 220.0] {
        let mut r = PitchReader::new(261.6, SR);
        for i in 0..24000 { r.next(buzz(hz, first, i), hz, true) }
        assert!(cents(&r, hz).abs() < 100.0, "{hz}: {} cents off", cents(&r, hz));
    }
}

#[test]
fn it_settles_in_five_cycles_or_20_ms_and_holds() {
    for (from, to) in [(110.0, 165.0), (220.0, 147.0), (400.0, 600.0), (75.0, 60.0)] {
        let mut r = PitchReader::new(261.6, SR);
        let quality = (1.5 * f32::max(from, to)).clamp(100.0, 1000.0);
        let mut phase = 0.0f32;
        let mut sing = |r: &mut PitchReader, hz: f32| {
            phase = (phase + hz / SR).fract();
            r.next(0.3 * (0..4).map(|n| (TAU * phase * (n + 1) as f32).sin() / (n + 1) as f32).sum::<f32>(), quality, true);
        };
        for _ in 0..24000 { sing(&mut r, from) }
        // from the change: when is it within 6 % for good?
        let mut late = 0;
        for i in 0..24000 { sing(&mut r, to); if cents(&r, to).abs() > 101.0 { late = i + 1 } }
        let (got, allowed) = (late as f32 / SR, (5.0 / to).max(0.020));
        println!("{from} to {to}: {:.1} ms, allowed {:.1}", 1e3 * got, 1e3 * allowed);
        assert!(got <= allowed, "{from} to {to}: {got} s");
        // through noise that is called unvoiced, and through silence
        let mut n = crate::Noise::new(3);
        for i in 0..24000 { r.next(if i < 12000 { 0.2 * n.next() } else { 0.0 }, quality, i > 12500) }
        assert!(cents(&r, to).abs() < 20.0, "held: {}", cents(&r, to));
    }
}

#[test]
fn rubbish_does_no_harm() {
    for sr in [1000.0, 22050.0, 192000.0] {
        let mut r = PitchReader::new(261.6, sr);
        let mut n = crate::Noise::new(3);
        for i in 0..40000 {
            r.next(if i % 9000 < 8000 { 8.0 * n.next() } else { 0.0 }, 100.0 + (i % 900) as f32, i % 7 > 0);
            assert!(r.octaves().is_finite() && r.octaves() > 5.0 && r.octaves() < 11.0);
        }
        r.clear();
    }
}
