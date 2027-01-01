//! What a host sends is let in here. One sample that isn't a number would stay in a filter or an echo for good, and so would one from another plug-in
//! that has gone wrong. What is behind this door needn't look again.

/// 60 dB over full scale. No sound is that loud, and what is only too loud is left alone.
pub const MOST: f32 = 1000.0;

/// What isn't a number becomes silence, and so does what is louder than `MOST`: held at it, it would ring on in an echo.
pub fn let_in(x: &mut [f32]) {
    for x in x { if !(x.abs() <= MOST) { *x = 0.0 } }
}

/// Whether what comes out is a sound: one sum, as any sample that isn't a number makes the sum none.
pub fn is_sound(left: &[f32], right: &[f32]) -> bool {
    (left.iter().sum::<f32>() + right.iter().sum::<f32>()).is_finite()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_no_sound_is_changed() {
        let mut x = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1e30, -1e4, 1000.0, -14.0, 0.1, 1e-40, -0.0];
        let_in(&mut x);
        assert_eq!(x.map(f32::to_bits), [0.0, 0.0, 0.0, 0.0, 0.0, 1000.0, -14.0, 0.1, 1e-40, -0.0f32].map(f32::to_bits));
        assert!(is_sound(&x, &x) && !is_sound(&x, &[0.0, f32::NAN, 0.0]) && !is_sound(&[f32::INFINITY], &[f32::NEG_INFINITY]));
    }
}
