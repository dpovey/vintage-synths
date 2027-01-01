//! Made by `write_the_coils` in `card.rs`: change that instead.

/// Henries that each card's coil has to have, so that it is in tune.
#[cfg(test)]
pub static HENRIES: [f64; 12] = [0.202924, 0.180149, 0.200933, 0.178239, 0.191783, 0.169993, 0.183092, 0.162139, 0.171833, 0.152263, 0.165738, 0.146754];

/// Volts that the vibrato's wire rests at, with nothing on it but the cards.
#[cfg(test)]
pub static REST: f64 = -0.4320;

/// Semitones that each card moves by, with its vibrato wire 2 and 1 volts below where it rests, and 1 and 2 above.
#[rustfmt::skip]
pub static PULL: [[f32; 4]; 12] = [
    [-0.1845, -0.0900, 0.0912, 0.1874],
    [-0.1816, -0.0878, 0.0878, 0.1797],
    [-0.1929, -0.0951, 0.0977, 0.2019],
    [-0.1873, -0.0916, 0.0930, 0.1914],
    [-0.2134, -0.1063, 0.1110, 0.2311],
    [-0.2051, -0.1013, 0.1049, 0.2179],
    [-0.1932, -0.0975, 0.1050, 0.2216],
    [-0.1798, -0.0901, 0.0962, 0.2026],
    [-0.1684, -0.0830, 0.0864, 0.1782],
    [-0.1574, -0.0772, 0.0791, 0.1628],
    [-0.1940, -0.0956, 0.1006, 0.2073],
    [-0.1807, -0.0887, 0.0920, 0.1894],
];
