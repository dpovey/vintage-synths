//! Eight bits that reach as far as thirteen: the code of the telephone network's converters (the 255-step mu law), which the drum machines of the
//! early 1980s keep their sounds in. A code is a sign, one of eight segments, each with steps twice as big as the last, and one of 16 steps in it.

/// The highest level, in the law's own units.
const FULL: f32 = 8031.0;

/// What the converter gives for a code, -1..1. The highest bit is the sign.
pub fn level(code: u8) -> f32 {
    let (segment, step) = (code >> 4 & 7, (code & 15) as i32);
    let size = (((2 * step + 33) << segment) - 33) as f32 / FULL;
    if code & 0x80 != 0 { -size } else { size }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_255_levels_that_rise() {
        let up: Vec<f32> = (0..128).map(level).collect();
        assert!(up[0] == 0.0 && up[127] == 1.0 && up.windows(2).all(|w| w[1] > w[0]));
        assert!((0..128).all(|c| level(c | 0x80) == -level(c)));
        // each segment's steps are twice as big as those of the one below
        for s in 1..8 { assert!(((up[s * 16 + 2] - up[s * 16 + 1]) / (up[s * 16 - 14] - up[s * 16 - 15]) - 2.0).abs() < 1e-3) }
    }
}
