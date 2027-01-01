//! Made by `write_the_coils` in `card.rs`: change that instead.

/// Henries that each card's coil has to have, so that it is in tune.
#[cfg(test)]
pub static HENRIES: [f64; 12] = [0.202545, 0.179814, 0.200519, 0.177878, 0.191331, 0.169603, 0.182669, 0.161781, 0.171451, 0.151938, 0.165306, 0.146391];

/// Volts that the vibrato's wire rests at, with nothing on it but the cards.
#[cfg(test)]
pub static REST: f64 = -0.3692;

/// Semitones that each card moves by, with its vibrato wire 2 and 1 volts below where it rests, and 1 and 2 above.
#[rustfmt::skip]
pub static PULL: [[f32; 4]; 12] = [
    [-0.1962, -0.0950, 0.0958, 0.1968],
    [-0.1937, -0.0928, 0.0923, 0.1887],
    [-0.2047, -0.1003, 0.1027, 0.2120],
    [-0.1992, -0.0967, 0.0977, 0.2011],
    [-0.2258, -0.1118, 0.1164, 0.2423],
    [-0.2176, -0.1068, 0.1100, 0.2286],
    [-0.2038, -0.1024, 0.1101, 0.2327],
    [-0.1901, -0.0949, 0.1010, 0.2129],
    [-0.1788, -0.0877, 0.0910, 0.1876],
    [-0.1673, -0.0818, 0.0834, 0.1716],
    [-0.2058, -0.1009, 0.1058, 0.2180],
    [-0.1921, -0.0938, 0.0968, 0.1994],
];
