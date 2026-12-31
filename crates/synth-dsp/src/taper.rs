//! How a knob's turn becomes a share of its resistance.

/// A potentiometer that is at 15 % when it stands in the middle, as the ones marked A are.
#[inline]
pub fn audio_taper(x: f32) -> f32 {
    const TOP: f32 = 32.1;
    (TOP.powf(x.clamp(0.0, 1.0)) - 1.0) / (TOP - 1.0)
}
